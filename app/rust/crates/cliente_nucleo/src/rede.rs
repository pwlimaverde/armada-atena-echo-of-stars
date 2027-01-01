use std::time::Duration;

use contrato::v1;
use contrato::v1::jogo_client::JogoClient;
use tokio::time::{sleep, timeout};
use tonic::codec::CompressionEncoding;
use tonic::metadata::{Ascii, MetadataValue};
use tonic::transport::{Certificate, Channel, ClientTlsConfig, Endpoint};
use tonic::{Request, Response, Status};
use uuid::Uuid;

use crate::academia::Academia;
use crate::campanha::Campanha;
use crate::conta::Token;
use crate::erro::Erro;
use crate::evolucao::Mudanca;
use crate::frota::{Formacao, Jogador, Vaga};
use crate::luta::Luta;
use crate::pedido::{Escolha, PedidoDeLuta};
use crate::vinculo::CodigoDeVinculo;

const PRAZO_DA_CONEXAO: Duration = Duration::from_secs(5);
/// Um pouco mais que o do servidor, que é de 10 s: quem desiste primeiro é ele.
const PRAZO_DO_PEDIDO: Duration = Duration::from_secs(12);
const TENTATIVAS: u32 = 3;
const ESPERA_ENTRE_TENTATIVAS: Duration = Duration::from_millis(500);
/// O servidor aceita uma luta por segundo por conta: sair da luta e pedir outra logo
/// em seguida passa disso.
const ESPERA_ENTRE_LUTAS: Duration = Duration::from_millis(1100);
/// Vale duas vezes, no intervalo e na espera: a conexão que morreu com o app em
/// segundo plano cai antes do prazo do pedido, e a repetição já abre outra.
const CONFERIR_CONEXAO: Duration = Duration::from_secs(4);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Plataforma {
    Android,
    Steam,
    /// Fora das lojas.
    Dev,
}

impl From<Plataforma> for v1::Plataforma {
    fn from(plataforma: Plataforma) -> Self {
        match plataforma {
            Plataforma::Android => Self::Android,
            Plataforma::Steam => Self::Steam,
            Plataforma::Dev => Self::Dev,
        }
    }
}

/// O canal do app com o servidor: um só, reaproveitado, que reconecta sozinho.
#[derive(Debug, Clone)]
pub struct Conexao {
    cliente: JogoClient<Channel>,
    versao: MetadataValue<Ascii>,
    autorizacao: Option<MetadataValue<Ascii>>,
    prazo: Duration,
}

impl Conexao {
    /// Não espera a rede: a conexão abre no primeiro pedido. Chame dentro do tokio.
    ///
    /// Em `https://`, só vale certificado emitido por `autoridade`, em PEM. As
    /// autoridades públicas ficam de fora: nenhuma delas pode se passar pelo servidor.
    pub fn nova(endereco: &str, autoridade: Option<&str>, versao: &str) -> Result<Self, Erro> {
        let invalida = |motivo: String| Erro::Configuracao(format!("{endereco}: {motivo}"));
        let mut ponto = Endpoint::from_shared(endereco.to_owned())
            .map_err(|erro| invalida(erro.to_string()))?
            .connect_timeout(PRAZO_DA_CONEXAO)
            .http2_keep_alive_interval(CONFERIR_CONEXAO)
            .keep_alive_timeout(CONFERIR_CONEXAO);
        match ponto.uri().scheme_str() {
            Some("http") => {}
            Some("https") => {
                // Um PEM sem certificado passaria, e todo pedido falharia como falta de rede.
                let autoridade = autoridade
                    .filter(|pem| pem.contains("-----BEGIN CERTIFICATE-----"))
                    .ok_or_else(|| invalida("falta o certificado da autoridade".to_owned()))?;
                let tls = ClientTlsConfig::new().ca_certificate(Certificate::from_pem(autoridade));
                ponto = ponto
                    .tls_config(tls)
                    .map_err(|erro| invalida(erro.to_string()))?;
            }
            _ => return Err(invalida("precisa começar com http:// ou https://".into())),
        }
        let versao = MetadataValue::try_from(versao)
            .map_err(|_| Erro::Configuracao(format!("versão do app: {versao:?}")))?;
        Ok(Self {
            cliente: JogoClient::new(ponto.connect_lazy())
                .accept_compressed(CompressionEncoding::Gzip),
            versao,
            autorizacao: None,
            prazo: PRAZO_DO_PEDIDO,
        })
    }

    pub fn com_prazo(self, prazo: Duration) -> Self {
        Self { prazo, ..self }
    }

    /// O mesmo canal, com os pedidos em nome do dono do token.
    pub fn com_token(self, token: &Token) -> Result<Self, Erro> {
        // O motivo não leva o token: ele iria para o registro.
        let mut autorizacao = MetadataValue::try_from(format!("Bearer {}", token.texto()))
            .map_err(|_| Erro::Configuracao("token malformado".to_owned()))?;
        autorizacao.set_sensitive(true);
        Ok(Self {
            autorizacao: Some(autorizacao),
            ..self
        })
    }

    /// Devolve o token, que o servidor só mostra esta vez. Não se repete sozinho:
    /// sem `chave`, a repetição poderia criar outra conta.
    pub async fn criar_conta(&self, apelido: &str, plataforma: Plataforma) -> Result<Token, Erro> {
        let pedido = self.montar(v1::CriarContaPedido {
            apelido: apelido.to_owned(),
            plataforma: v1::Plataforma::from(plataforma).into(),
        });
        let mut cliente = self.cliente.clone();
        let resposta = self.esperar(cliente.criar_conta(pedido)).await?;
        Token::ler(&resposta.token)
            .ok_or_else(|| Erro::RespostaInvalida("token malformado".to_owned()))
    }

    /// O código para usar esta conta em outro aparelho. Repetir só troca o anterior.
    pub async fn criar_codigo(&self) -> Result<CodigoDeVinculo, Erro> {
        let resposta = self
            .repetir(|| {
                let mut cliente = self.cliente.clone();
                let pedido = self.montar(v1::CriarCodigoPedido {});
                async move { cliente.criar_codigo(pedido).await }
            })
            .await?;
        CodigoDeVinculo::ler(resposta)
            .ok_or_else(|| Erro::RespostaInvalida("código malformado".to_owned()))
    }

    /// Gasta o código e devolve o token deste aparelho. Não se repete sozinho: se só a
    /// resposta se perdeu, o código já foi gasto.
    pub async fn entrar_com_codigo(
        &self,
        codigo: &str,
        plataforma: Plataforma,
    ) -> Result<Token, Erro> {
        // Quem entra é o dono do código, e não o da conta que está aqui.
        let sem_token = Self {
            autorizacao: None,
            ..self.clone()
        };
        let pedido = sem_token.montar(v1::EntrarComCodigoPedido {
            codigo: codigo.to_owned(),
            plataforma: v1::Plataforma::from(plataforma).into(),
        });
        let mut cliente = self.cliente.clone();
        let resposta = self.esperar(cliente.entrar_com_codigo(pedido)).await?;
        Token::ler(&resposta.token)
            .ok_or_else(|| Erro::RespostaInvalida("token malformado".to_owned()))
    }

    pub async fn ver_jogador(&self) -> Result<Jogador, Erro> {
        let eu = self
            .repetir(|| {
                let mut cliente = self.cliente.clone();
                let pedido = self.montar(v1::VerEuPedido {});
                async move { cliente.ver_eu(pedido).await }
            })
            .await?;
        Ok(eu.into())
    }

    /// Só as lições: não copia a frota do jogador para o Eco, como faria a campanha inteira.
    pub async fn ver_academia(&self) -> Result<Academia, Erro> {
        let campanha = self
            .repetir(|| {
                let mut cliente = self.cliente.clone();
                let pedido = self.montar(v1::VerCampanhaPedido {
                    so_academia: true,
                    ..Default::default()
                });
                async move { cliente.ver_campanha(pedido).await }
            })
            .await?;
        Academia::nova(campanha).ok_or_else(|| Erro::RespostaInvalida("sem lições".to_owned()))
    }

    /// Lições e missões, para a Base. Não copia a frota do jogador para o Eco.
    pub async fn ver_base(&self) -> Result<(Academia, Campanha), Erro> {
        let campanha = self
            .repetir(|| {
                let mut cliente = self.cliente.clone();
                let pedido = self.montar(v1::VerCampanhaPedido {
                    sem_copiar: true,
                    ..Default::default()
                });
                async move { cliente.ver_campanha(pedido).await }
            })
            .await?;
        let academia = Academia::nova(campanha.clone());
        academia
            .zip(Campanha::nova(campanha))
            .ok_or_else(|| Erro::RespostaInvalida("sem lições ou sem missões".to_owned()))
    }

    /// Só para as telas da campanha: com a última missão aberta, a primeira chamada copia a
    /// frota do jogador para o Eco. Repetir não muda mais nada.
    pub async fn ver_campanha(&self) -> Result<Campanha, Erro> {
        let campanha = self
            .repetir(|| {
                let mut cliente = self.cliente.clone();
                let pedido = self.montar(v1::VerCampanhaPedido {
                    so_academia: false,
                    ..Default::default()
                });
                async move { cliente.ver_campanha(pedido).await }
            })
            .await?;
        Campanha::nova(campanha).ok_or_else(|| Erro::RespostaInvalida("sem missões".to_owned()))
    }

    /// Grava por cima do que está na vaga. Repetir não muda nada.
    pub async fn salvar_formacao(&self, vaga: Vaga, formacao: &Formacao) -> Result<Jogador, Erro> {
        let naves = formacao.naves.iter().map(|nave| v1::NaveMontada {
            peca: nave.peca.clone(),
            quadrante: nave.quadrante.clone(),
            defletor: nave.defletor,
        });
        let corpo = v1::SalvarFormacaoPedido {
            rank: vaga.rank,
            vaga: vaga.numero,
            naves: naves.collect(),
            modulos: formacao.modulos.clone(),
        };
        let eu = self
            .repetir(|| {
                let mut cliente = self.cliente.clone();
                let pedido = self.montar(corpo.clone());
                async move { cliente.salvar_formacao(pedido).await }
            })
            .await?;
        Ok(eu.into())
    }

    /// Escolhe, entre as salvas, a que ataca e defende no rank. Repetir não muda nada.
    pub async fn ativar_formacao(&self, vaga: Vaga) -> Result<Jogador, Erro> {
        let eu = self
            .repetir(|| {
                let mut cliente = self.cliente.clone();
                let pedido = self.montar(v1::AtivarFormacaoPedido {
                    rank: vaga.rank,
                    vaga: vaga.numero,
                });
                async move { cliente.ativar_formacao(pedido).await }
            })
            .await?;
        Ok(eu.into())
    }

    /// Repetir não cobra de novo: o pedido diz o nível a que a peça chega.
    pub async fn evoluir(&self, mudanca: &Mudanca) -> Result<Jogador, Erro> {
        let eu = match mudanca {
            Mudanca::Liberar { peca } => {
                self.repetir(|| {
                    let mut cliente = self.cliente.clone();
                    let pedido = self.montar(v1::LiberarModeloPedido { peca: peca.clone() });
                    async move { cliente.liberar_modelo(pedido).await }
                })
                .await?
            }
            Mudanca::Subir {
                peca,
                nivel,
                atributo,
            } => {
                self.repetir(|| {
                    let mut cliente = self.cliente.clone();
                    let pedido = self.montar(v1::SubirModeloPedido {
                        peca: peca.clone(),
                        nivel: *nivel,
                        atributo: atributo.clone(),
                    });
                    async move { cliente.subir_modelo(pedido).await }
                })
                .await?
            }
            Mudanca::Trocar { peca, atributos } => {
                self.repetir(|| {
                    let mut cliente = self.cliente.clone();
                    let pedido = self.montar(v1::TrocarAtributosPedido {
                        peca: peca.clone(),
                        atributos: atributos.clone(),
                    });
                    async move { cliente.trocar_atributos(pedido).await }
                })
                .await?
            }
        };
        Ok(eu.into())
    }

    /// Repete sozinho quando a rede falha ou quando a luta anterior acabou de sair: a
    /// `chave` impede pagar duas vezes, e o campo de provas não paga.
    pub async fn lutar(&self, pedido: PedidoDeLuta) -> Result<Luta, Erro> {
        for _ in 1..TENTATIVAS {
            match self.lutar_agora(pedido).await {
                Err(erro) if erro.codigo() == "lutas_demais" => sleep(ESPERA_ENTRE_LUTAS).await,
                resposta => return resposta,
            }
        }
        self.lutar_agora(pedido).await
    }

    async fn lutar_agora(&self, pedido: PedidoDeLuta) -> Result<Luta, Erro> {
        let resposta = match pedido.escolha {
            Escolha::Arena => {
                let forca = v1::ForcaDoTreino::NaoInformada;
                self.pedir_luta(pedido.chave, v1::TipoDeLuta::Premio, forca)
                    .await?
            }
            Escolha::Treino(forca) => {
                self.pedir_luta(pedido.chave, v1::TipoDeLuta::Treino, forca.into())
                    .await?
            }
            Escolha::Licao { licao, opcao } => {
                self.repetir(|| {
                    let mut cliente = self.cliente.clone();
                    let pedido = self.montar(v1::LutarLicaoPedido {
                        chave: pedido.chave.to_string(),
                        licao,
                        opcao,
                    });
                    async move { cliente.lutar_licao(pedido).await }
                })
                .await?
            }
            Escolha::Missao { missao } => {
                self.repetir(|| {
                    let mut cliente = self.cliente.clone();
                    let pedido = self.montar(v1::LutarMissaoPedido {
                        chave: pedido.chave.to_string(),
                        missao,
                    });
                    async move { cliente.lutar_missao(pedido).await }
                })
                .await?
            }
            // Sem `chave`: nada fica gravado, e a mesma dupla dá a mesma luta.
            Escolha::Provas { rank, vaga, rival } => {
                let provas = self
                    .repetir(|| {
                        let mut cliente = self.cliente.clone();
                        let pedido = self.montar(v1::LutarProvasPedido {
                            rank,
                            vaga_a: vaga,
                            vaga_b: rival,
                        });
                        async move { cliente.lutar_provas(pedido).await }
                    })
                    .await?;
                return Ok(Luta::das_provas(provas, vaga, rival)?);
            }
        };
        Ok(Luta::try_from(resposta)?)
    }

    async fn pedir_luta(
        &self,
        chave: Uuid,
        tipo: v1::TipoDeLuta,
        forca: v1::ForcaDoTreino,
    ) -> Result<v1::Luta, Erro> {
        self.repetir(|| {
            let mut cliente = self.cliente.clone();
            let pedido = self.montar(v1::LutarPedido {
                chave: chave.to_string(),
                tipo: tipo.into(),
                forca: forca.into(),
            });
            async move { cliente.lutar(pedido).await }
        })
        .await
    }

    fn montar<T>(&self, corpo: T) -> Request<T> {
        let mut pedido = Request::new(corpo);
        pedido
            .metadata_mut()
            .insert("x-versao", self.versao.clone());
        if let Some(autorizacao) = &self.autorizacao {
            pedido
                .metadata_mut()
                .insert("authorization", autorizacao.clone());
        }
        pedido
    }

    async fn esperar<T>(
        &self,
        resposta: impl Future<Output = Result<Response<T>, Status>>,
    ) -> Result<T, Erro> {
        match timeout(self.prazo, resposta).await {
            Ok(Ok(resposta)) => Ok(resposta.into_inner()),
            Ok(Err(status)) => Err(status.into()),
            Err(_) => Err(Erro::Prazo),
        }
    }

    /// Só para leitura, pedido com `chave` ou pedido que, repetido, dá no mesmo.
    async fn repetir<T, R>(&self, chamar: impl Fn() -> R) -> Result<T, Erro>
    where
        R: Future<Output = Result<Response<T>, Status>>,
    {
        let mut tentativa = 1;
        loop {
            let erro = match self.esperar(chamar()).await {
                Ok(resposta) => return Ok(resposta),
                Err(erro) => erro,
            };
            if tentativa == TENTATIVAS || !erro.vale_repetir() {
                return Err(erro);
            }
            sleep(ESPERA_ENTRE_TENTATIVAS * tentativa).await;
            tentativa += 1;
        }
    }
}
