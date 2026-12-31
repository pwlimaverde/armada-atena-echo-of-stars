//! Borda gRPC: confere os metadados, converte a mensagem, chama a regra e
//! converte de volta.

use std::net::{IpAddr, SocketAddr};
use std::time::{Instant, SystemTime};

use axum::extract::ConnectInfo;
use contrato::v1;
use contrato::v1::jogo_server::Jogo;
use motor::batalha::{Disparo, Evento, Fim, TipoDeEvento, Vencedor};
use motor::constantes::Arma;
use motor::formacao::Codigo;
use sqlx::PgPool;
use tonic::metadata::MetadataMap;
use tonic::{Extensions, Request, Response, Status};
use uuid::Uuid;

use crate::arena::{self, Forca, Luta, Pedido, Tipo, TipoGravado};
use crate::conta::{Apelido, Plataforma};
use crate::erro::{Erro, Motivo};
use crate::eu::{Eu, NaveSalva, Troca};
use crate::formacoes::{self, Montagem, Vaga};
use crate::limites::{ContasPorDia, FalhasDeToken, PorMinuto, UmaLutaPorSegundo};
use crate::motor_ativo::MotorAtivo;
use crate::pecas::{self, Peca};
use crate::regras::Regras;
use crate::servidor::Opcoes;
use crate::versao::Versao;
use crate::{banco, conta, eu, time};

pub struct ServicoJogo {
    banco: PgPool,
    regras: Regras,
    motor: MotorAtivo,
    opcoes: Opcoes,
    por_minuto: PorMinuto,
    uma_luta_por_segundo: UmaLutaPorSegundo,
    falhas_de_token: FalhasDeToken,
    contas_por_dia: ContasPorDia,
}

impl ServicoJogo {
    pub fn novo(banco: PgPool, regras: Regras, motor: MotorAtivo, opcoes: Opcoes) -> Self {
        Self {
            banco,
            regras,
            motor,
            opcoes,
            por_minuto: PorMinuto::default(),
            uma_luta_por_segundo: UmaLutaPorSegundo::default(),
            falhas_de_token: FalhasDeToken::default(),
            contas_por_dia: ContasPorDia::default(),
        }
    }

    /// Todo método começa por aqui ou por [`Self::identificar`].
    fn conferir_versao(&self, metadados: &MetadataMap) -> Result<(), Erro> {
        let versao = texto(metadados, "x-versao")
            .and_then(Versao::ler)
            .ok_or_else(|| {
                Erro::recusa(
                    Motivo::PedidoMalformado,
                    "versao_invalida",
                    "O jogo não informou a versão dele.",
                )
            })?;
        if versao < self.opcoes.versao_minima {
            return Err(Erro::recusa(
                Motivo::CondicaoNaoAtendida,
                "versao_antiga",
                "Atualize o jogo para continuar.",
            ));
        }
        Ok(())
    }

    /// Confere versão, token e limite de pedidos, e devolve o jogador.
    async fn identificar(
        &self,
        metadados: &MetadataMap,
        extensoes: &Extensions,
    ) -> Result<Uuid, Erro> {
        self.conferir_versao(metadados)?;
        let token =
            texto(metadados, "authorization").and_then(|valor| valor.strip_prefix("Bearer "));
        let jogador = conta::autenticar(&self.banco, token)
            .await
            .inspect_err(|erro| self.contar_falha(erro, metadados, extensoes))?;
        if !self.por_minuto.permitir(jogador, Instant::now()) {
            return Err(Erro::recusa(
                Motivo::PedidosDemais,
                "pedidos_demais",
                "Você fez pedidos demais. Espere um minuto.",
            ));
        }
        Ok(jogador)
    }

    fn contar_falha(&self, erro: &Erro, metadados: &MetadataMap, extensoes: &Extensions) {
        let token_invalido = matches!(
            erro,
            Erro::Recusa {
                motivo: Motivo::TokenInvalido,
                ..
            }
        );
        if token_invalido
            && let Ok(endereco) = self.endereco(metadados, extensoes)
            && self.falhas_de_token.avisar(endereco, Instant::now())
        {
            // O endereço é dado pessoal: fica fora do registro.
            tracing::warn!("30 tokens inválidos em um minuto, do mesmo endereço");
        }
    }

    fn endereco(&self, metadados: &MetadataMap, extensoes: &Extensions) -> Result<IpAddr, Erro> {
        if self.opcoes.atras_de_proxy {
            // O último é o que o nosso proxy viu. Os anteriores, o jogador pode inventar.
            let informado = metadados
                .get_all("x-forwarded-for")
                .iter()
                .next_back()
                .and_then(|valor| valor.to_str().ok())
                .and_then(|valor| valor.rsplit(',').next())
                .and_then(|valor| valor.trim().parse().ok());
            return informado
                .ok_or_else(|| Erro::Interno("o proxy não enviou x-forwarded-for".to_owned()));
        }
        extensoes
            .get::<ConnectInfo<SocketAddr>>()
            .map(|ConnectInfo(endereco)| endereco.ip())
            .ok_or_else(|| Erro::Interno("conexão sem endereço".to_owned()))
    }

    async fn eu(&self, jogador: Uuid) -> Result<Response<v1::Eu>, Status> {
        let eu = eu::ver(&self.banco, &self.regras, jogador, SystemTime::now()).await?;
        Ok(Response::new(eu.into()))
    }
}

fn texto<'a>(metadados: &'a MetadataMap, nome: &str) -> Option<&'a str> {
    metadados.get(nome)?.to_str().ok()
}

#[tonic::async_trait]
impl Jogo for ServicoJogo {
    async fn criar_conta(
        &self,
        pedido: Request<v1::CriarContaPedido>,
    ) -> Result<Response<v1::CriarContaResposta>, Status> {
        self.conferir_versao(pedido.metadata())?;
        let endereco = self.endereco(pedido.metadata(), pedido.extensions())?;
        let mensagem = pedido.into_inner();
        let plataforma = plataforma(mensagem.plataforma())?;
        let apelido = Apelido::ler(&mensagem.apelido)?;

        let dia = banco::dia_de_brasilia(&self.banco, SystemTime::now())
            .await
            .map_err(Erro::from)?;
        let vaga = self.contas_por_dia.reservar(endereco, dia).ok_or_else(|| {
            Erro::recusa(
                Motivo::PedidosDemais,
                "contas_demais",
                "Muitas contas novas hoje. Tente amanhã.",
            )
        })?;
        let nova = &self.regras.conta_nova;
        let token = conta::criar(&self.banco, nova, &apelido, plataforma).await?;
        vaga.confirmar();
        Ok(Response::new(v1::CriarContaResposta {
            token: token.texto(),
        }))
    }

    async fn ver_eu(&self, pedido: Request<v1::VerEuPedido>) -> Result<Response<v1::Eu>, Status> {
        let jogador = self
            .identificar(pedido.metadata(), pedido.extensions())
            .await?;
        self.eu(jogador).await
    }

    async fn alterar_eu(
        &self,
        pedido: Request<v1::AlterarEuPedido>,
    ) -> Result<Response<v1::Eu>, Status> {
        let jogador = self
            .identificar(pedido.metadata(), pedido.extensions())
            .await?;
        let mensagem = pedido.into_inner();
        let troca = Troca {
            apelido: mensagem.apelido.as_deref().map(Apelido::ler).transpose()?,
            tema: mensagem.tema,
        };
        eu::alterar(&self.banco, jogador, &troca).await?;
        self.eu(jogador).await
    }

    async fn liberar_modelo(
        &self,
        pedido: Request<v1::LiberarModeloPedido>,
    ) -> Result<Response<v1::Eu>, Status> {
        let jogador = self
            .identificar(pedido.metadata(), pedido.extensions())
            .await?;
        let peca = Peca::ler(&pedido.into_inner().peca)?;
        pecas::liberar(&self.banco, &self.regras.custos, jogador, &peca).await?;
        self.eu(jogador).await
    }

    async fn subir_modelo(
        &self,
        pedido: Request<v1::SubirModeloPedido>,
    ) -> Result<Response<v1::Eu>, Status> {
        let jogador = self
            .identificar(pedido.metadata(), pedido.extensions())
            .await?;
        let mensagem = pedido.into_inner();
        let peca = Peca::ler(&mensagem.peca)?;
        let custos = &self.regras.custos;
        let (nivel, atributo) = (mensagem.nivel, &mensagem.atributo);
        pecas::subir(&self.banco, custos, jogador, &peca, nivel, atributo).await?;
        self.eu(jogador).await
    }

    async fn trocar_atributos(
        &self,
        pedido: Request<v1::TrocarAtributosPedido>,
    ) -> Result<Response<v1::Eu>, Status> {
        let jogador = self
            .identificar(pedido.metadata(), pedido.extensions())
            .await?;
        let mensagem = pedido.into_inner();
        let peca = Peca::ler(&mensagem.peca)?;
        pecas::trocar_atributos(&self.banco, jogador, &peca, &mensagem.atributos).await?;
        self.eu(jogador).await
    }

    async fn salvar_formacao(
        &self,
        pedido: Request<v1::SalvarFormacaoPedido>,
    ) -> Result<Response<v1::Eu>, Status> {
        let jogador = self
            .identificar(pedido.metadata(), pedido.extensions())
            .await?;
        let mensagem = pedido.into_inner();
        let vaga = Vaga::ler(mensagem.rank, mensagem.vaga)?;
        let naves = mensagem
            .naves
            .into_iter()
            .map(|nave| NaveSalva {
                peca: nave.peca,
                quadrante: nave.quadrante,
                defletor: nave.defletor,
            })
            .collect();
        let montagem = Montagem::ler(naves, mensagem.modulos)?;
        formacoes::salvar(
            &self.banco,
            self.motor.constantes(),
            jogador,
            vaga,
            &montagem,
        )
        .await?;
        self.eu(jogador).await
    }

    async fn ativar_formacao(
        &self,
        pedido: Request<v1::AtivarFormacaoPedido>,
    ) -> Result<Response<v1::Eu>, Status> {
        let jogador = self
            .identificar(pedido.metadata(), pedido.extensions())
            .await?;
        let mensagem = pedido.into_inner();
        let vaga = Vaga::ler(mensagem.rank, mensagem.vaga)?;
        formacoes::ativar(&self.banco, self.motor.constantes(), jogador, vaga).await?;
        self.eu(jogador).await
    }

    async fn lutar(&self, pedido: Request<v1::LutarPedido>) -> Result<Response<v1::Luta>, Status> {
        let jogador = self
            .identificar(pedido.metadata(), pedido.extensions())
            .await?;
        let pedido = ler_luta(&pedido.into_inner())?;
        let limite = &self.uma_luta_por_segundo;
        if !limite.permitir(jogador, pedido.chave, Instant::now()) {
            return Err(Erro::recusa(
                Motivo::PedidosDemais,
                "lutas_demais",
                "Espere um segundo para lutar de novo.",
            )
            .into());
        }
        let agora = SystemTime::now();
        let (motor, regras) = (&self.motor, &self.regras);
        let luta = arena::lutar(&self.banco, motor, regras, jogador, &pedido, agora).await?;
        Ok(Response::new(luta.into()))
    }
}

fn plataforma(recebida: v1::Plataforma) -> Result<Plataforma, Erro> {
    match recebida {
        v1::Plataforma::Android => Ok(Plataforma::Android),
        v1::Plataforma::Steam => Ok(Plataforma::Steam),
        v1::Plataforma::Dev => Ok(Plataforma::Dev),
        v1::Plataforma::NaoInformada => Err(Erro::recusa(
            Motivo::PedidoMalformado,
            "plataforma_invalida",
            "O jogo não informou a plataforma.",
        )),
    }
}

fn ler_luta(mensagem: &v1::LutarPedido) -> Result<Pedido, Erro> {
    let malformado =
        |codigo, mensagem: &str| Erro::recusa(Motivo::PedidoMalformado, codigo, mensagem);
    let chave = Uuid::parse_str(&mensagem.chave)
        .map_err(|_| malformado("chave_invalida", "O jogo não identificou a luta."))?;
    let tipo = match (mensagem.tipo(), mensagem.forca()) {
        (v1::TipoDeLuta::Premio, _) => Tipo::Premio,
        (v1::TipoDeLuta::Treino, v1::ForcaDoTreino::Facil) => Tipo::Treino(Forca::Facil),
        (v1::TipoDeLuta::Treino, v1::ForcaDoTreino::Parecido) => Tipo::Treino(Forca::Parecido),
        (v1::TipoDeLuta::Treino, v1::ForcaDoTreino::Dificil) => Tipo::Treino(Forca::Dificil),
        (v1::TipoDeLuta::Treino, v1::ForcaDoTreino::NaoInformada) => {
            return Err(malformado("forca_invalida", "Escolha a força do treino."));
        }
        (v1::TipoDeLuta::NaoInformado, _) => {
            return Err(malformado("tipo_invalido", "Escolha o tipo da luta."));
        }
    };
    Ok(Pedido { chave, tipo })
}

impl From<Luta> for v1::Luta {
    fn from(luta: Luta) -> Self {
        let tipo = match luta.tipo {
            TipoGravado::Premio => v1::TipoDeLuta::Premio,
            TipoGravado::Treino => v1::TipoDeLuta::Treino,
        };
        let resultado = match luta.resultado.vencedor {
            Vencedor::A => v1::ResultadoDaLuta::Vitoria,
            Vencedor::B => v1::ResultadoDaLuta::Derrota,
            Vencedor::Empate => v1::ResultadoDaLuta::Empate,
        };
        let como = match luta.resultado.fim {
            Fim::NaveMaeDestruida => v1::FimDaLuta::NaveMaeDestruida,
            Fim::Tempo => v1::FimDaLuta::Tempo,
        };
        Self {
            id: luta.id.to_string(),
            motor: luta.motor,
            tipo: tipo.into(),
            rival: Some(v1::Rival {
                apelido: luta.rival.apelido,
                nivel: luta.rival.nivel.into(),
                nivel_medio: luta.rival.nivel_medio,
                computador: true,
                motivo: v1::MotivoDoRival::Computador.into(),
                tema: luta.rival.tema,
            }),
            time_a: luta.time_a.iter().map(peca_da_luta).collect(),
            time_b: luta.time_b.iter().map(peca_da_luta).collect(),
            resultado: resultado.into(),
            como: como.into(),
            passos: luta.resultado.passos,
            eventos: Some(eventos(&luta.resultado.eventos)),
            ganhou: Some(v1::Ganho {
                xp: luta.ganhou.xp.into(),
                moedas: luta.ganhou.moedas.into(),
            }),
            eu: Some(v1::Placar {
                nivel: luta.eu.nivel.into(),
                xp: luta.eu.xp,
                moedas: luta.eu.moedas,
                lutas_restantes: luta.eu.lutas_restantes,
            }),
        }
    }
}

fn peca_da_luta(peca: &motor::Peca) -> v1::PecaDaLuta {
    // O motor usa -1 no setor do módulo, que não ocupa lugar no cubo.
    let modulo = matches!(peca.codigo, Codigo::Modulo(_));
    v1::PecaDaLuta {
        peca: time::codigo(peca.codigo).to_owned(),
        setor: if modulo { 0 } else { peca.setor.into() },
        espaco: peca.espaco.into(),
        nivel: peca.nivel.into(),
        atributos: time::atributos(peca),
        defletor: peca.defletor.into(),
    }
}

/// Uma linha por evento, em colunas de mesmo tamanho.
fn eventos(lista: &[Evento]) -> v1::EventosDaLuta {
    let mut colunas = v1::EventosDaLuta::default();
    for evento in lista {
        let (mut alvo, mut celula, mut disparo, mut valor) = (0, 0, v1::Disparo::NaoInformado, 0.0);
        let tipo = match evento.tipo {
            TipoDeEvento::Avanco { celula: destino } => {
                celula = destino;
                v1::TipoDeEvento::Avanco
            }
            TipoDeEvento::Tiro {
                alvo: atingida,
                disparo: saiu,
            } => {
                alvo = atingida;
                disparo = match saiu {
                    Disparo::Arma(Arma::Laser) => v1::Disparo::Laser,
                    Disparo::Arma(Arma::Missil) => v1::Disparo::Missil,
                    Disparo::Arma(Arma::Bomba) => v1::Disparo::Bomba,
                    Disparo::Pulso => v1::Disparo::Pulso,
                };
                v1::TipoDeEvento::Tiro
            }
            TipoDeEvento::Dano { vida } => {
                valor = vida;
                v1::TipoDeEvento::Dano
            }
            TipoDeEvento::Conserto { vida } => {
                valor = vida;
                v1::TipoDeEvento::Conserto
            }
            TipoDeEvento::Defletor { carga } => {
                valor = carga;
                v1::TipoDeEvento::Defletor
            }
            TipoDeEvento::Queda => v1::TipoDeEvento::Queda,
            TipoDeEvento::Volta {
                vida,
                celula: destino,
            } => {
                valor = vida;
                celula = destino;
                v1::TipoDeEvento::Volta
            }
            TipoDeEvento::Destruicao => v1::TipoDeEvento::Destruicao,
        };
        colunas.passos.push(evento.passo);
        colunas.tipos.push(tipo.into());
        // Poucas dezenas de peças e de quadrantes: cabem com folga.
        colunas.pecas.push(evento.peca as u32);
        colunas.alvos.push(alvo as u32);
        colunas.celulas.push(celula as u32);
        colunas.disparos.push(disparo.into());
        colunas.valores.push(valor);
    }
    colunas
}

impl From<Eu> for v1::Eu {
    fn from(eu: Eu) -> Self {
        Self {
            apelido: eu.apelido,
            nivel: eu.nivel.into(),
            xp: eu.xp,
            moedas: eu.moedas,
            modelos: eu
                .modelos
                .into_iter()
                .map(|modelo| v1::Modelo {
                    peca: modelo.peca,
                    nivel: modelo.nivel.into(),
                    atributos: modelo.atributos,
                })
                .collect(),
            formacoes: eu
                .formacoes
                .into_iter()
                .map(|formacao| v1::Formacao {
                    rank: formacao.rank.into(),
                    vaga: formacao.vaga.into(),
                    ativa: formacao.ativa,
                    naves: formacao
                        .naves
                        .0
                        .into_iter()
                        .map(|nave| v1::NaveMontada {
                            peca: nave.peca,
                            quadrante: nave.quadrante,
                            defletor: nave.defletor,
                        })
                        .collect(),
                    modulos: formacao.modulos.0,
                })
                .collect(),
            lutas_restantes: eu.lutas_restantes,
            tema: eu.tema,
            temas: eu.temas,
        }
    }
}
