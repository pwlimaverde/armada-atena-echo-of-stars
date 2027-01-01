//! Borda gRPC: confere os metadados, converte a mensagem, chama a regra e
//! converte de volta.

use std::future::Future;
use std::net::{IpAddr, SocketAddr};
use std::time::{Instant, SystemTime};

use axum::extract::ConnectInfo;
use contrato::v1;
use contrato::v1::jogo_server::Jogo;
use motor::batalha::{Disparo, Evento, Fim, Resultado, TipoDeEvento, Vencedor};
use motor::constantes::{Arma, Classe};
use motor::formacao::Codigo;
use sqlx::PgPool;
use tonic::metadata::MetadataMap;
use tonic::{Extensions, Request, Response, Status};
use uuid::Uuid;

use crate::arena::{self, Forca, Pedido, Tipo};
use crate::campanha::{self, PedidoDeLicao, PedidoDeMissao, Progresso};
use crate::conta::{Apelido, HashDoToken, Plataforma};
use crate::conteudo::{Capitulo, Conteudo, Licao, Missao};
use crate::erro::{Erro, Motivo};
use crate::eu::{Eu, NaveSalva, Troca};
use crate::formacoes::{self, Montagem, Vaga};
use crate::limites::{Anonimos, ContasPorDia, PorMinuto, TentativasDeCodigo, UmaLutaPorSegundo};
use crate::luta::{Luta, Placar, Recursos, TipoGravado};
use crate::motor_ativo::{Calculo, MotorAtivo};
use crate::pecas::{self, Peca};
use crate::provas::{self, Provas};
use crate::regras::{Premio, Regras};
use crate::resumo::{CriterioDoTempo, Defletor, Momento};
use crate::servidor::Opcoes;
use crate::versao::Versao;
use crate::vinculo::{self, CodigoDeVinculo};
use crate::{banco, conta, eu, progresso, time};

pub struct ServicoJogo {
    banco: PgPool,
    regras: Regras,
    conteudo: Conteudo,
    motor: MotorAtivo,
    opcoes: Opcoes,
    por_minuto: PorMinuto,
    uma_luta_por_segundo: UmaLutaPorSegundo,
    anonimos: Anonimos,
    contas_por_dia: ContasPorDia,
    tentativas_de_codigo: TentativasDeCodigo,
}

impl ServicoJogo {
    pub fn novo(
        banco: PgPool,
        regras: Regras,
        conteudo: Conteudo,
        motor: MotorAtivo,
        opcoes: Opcoes,
    ) -> Self {
        Self {
            banco,
            regras,
            conteudo,
            motor,
            opcoes,
            por_minuto: PorMinuto::default(),
            uma_luta_por_segundo: UmaLutaPorSegundo::default(),
            anonimos: Anonimos::default(),
            contas_por_dia: ContasPorDia::default(),
            tentativas_de_codigo: TentativasDeCodigo::default(),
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
        let hash = conta::hash_do_token(token);
        if let Some(hash) = hash
            && let Some(jogador) = self.anonimos.dono(&hash)
        {
            // Antes do banco, para um token que vale também não o ocupar sem limite.
            self.conferir_minuto(jogador)?;
            let jogador = conta::autenticar(&self.banco, Some(hash)).await;
            if matches!(jogador, Err(Erro::Recusa { .. })) {
                self.anonimos.esquecer(&hash);
            }
            return jogador;
        }
        let endereco = self.endereco(metadados, extensoes)?;
        let jogador = self.autenticar_anonimo(hash, endereco).await?;
        self.conferir_minuto(jogador)?;
        Ok(jogador)
    }

    fn conferir_minuto(&self, jogador: Uuid) -> Result<(), Erro> {
        if self.por_minuto.permitir(jogador, Instant::now()) {
            Ok(())
        } else {
            Err(pedidos_demais())
        }
    }

    /// O token ainda não provou nada: o pedido conta no limite do endereço, e só
    /// então o banco é consultado.
    async fn autenticar_anonimo(
        &self,
        hash: Option<HashDoToken>,
        endereco: IpAddr,
    ) -> Result<Uuid, Erro> {
        let agora = Instant::now();
        if !self.anonimos.ocupar(endereco, agora) {
            return Err(pedidos_demais());
        }
        let jogador = conta::autenticar(&self.banco, hash).await;
        match &jogador {
            Ok(jogador) => {
                self.anonimos.devolver(endereco, agora);
                if let Some(hash) = hash {
                    self.anonimos.lembrar(hash, *jogador);
                }
            }
            Err(Erro::Recusa {
                motivo: Motivo::TokenInvalido,
                ..
            }) => {
                if self.anonimos.falhou(endereco, agora) {
                    // O endereço é dado pessoal: fica fora do registro.
                    tracing::warn!("30 tokens inválidos em um minuto, do mesmo endereço");
                }
            }
            // Conta suspensa segue contando no endereço.
            Err(Erro::Recusa { .. }) => {}
            Err(_) => self.anonimos.devolver(endereco, agora),
        }
        jogador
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
        let k = self.motor.constantes();
        let limites = formacoes::limites_por_rank(k, eu.nivel).map_err(Erro::from)?;
        let (do_nivel, do_proximo) = progresso::faixa_de_xp(k, eu.nivel)?;
        let limites = limites.into_iter().map(|limite| v1::LimitesDoRank {
            rank: limite.rank.into(),
            naves: limite.naves.into(),
            encaixes: limite.encaixes.into(),
            vagas: limite.vagas.into(),
        });
        let dos_modulos = k.modulos.iter().map(|&modulo| v1::LimiteDoModulo {
            peca: time::codigo(Codigo::Modulo(modulo)).to_owned(),
            maximo: k.batalha.limite_de_modulos.do_modulo(modulo).into(),
        });
        let custos = self.regras.custos.por_nivel();
        let pecas = pecas::todas().map(|(peca, atributos)| v1::PecaDoJogo {
            peca: peca.to_owned(),
            custos: custos.to_vec(),
            atributos: atributos.to_owned(),
        });
        Ok(Response::new(v1::Eu {
            limites: limites.collect(),
            limites_dos_modulos: dos_modulos.collect(),
            pecas: pecas.collect(),
            xp_do_nivel: do_nivel,
            xp_do_proximo_nivel: do_proximo.unwrap_or_default(),
            ..eu.into()
        }))
    }

    fn recursos(&self) -> Recursos<'_> {
        Recursos {
            banco: &self.banco,
            motor: &self.motor,
            regras: &self.regras,
            conteudo: &self.conteudo,
        }
    }

    /// Aplica o limite de uma luta por segundo, somados todos os modos. Recusa não
    /// é luta, e por isso não ocupa o segundo.
    async fn uma_por_segundo<T, R: From<T>>(
        &self,
        jogador: Uuid,
        chave: Uuid,
        luta: impl Future<Output = Result<T, Erro>> + Send,
    ) -> Result<Response<R>, Status> {
        let vez = self
            .uma_luta_por_segundo
            .ocupar(jogador, chave, Instant::now())
            .ok_or_else(|| {
                Erro::recusa(
                    Motivo::PedidosDemais,
                    "lutas_demais",
                    "Espere um segundo para lutar de novo.",
                )
            })?;
        let resposta = luta.await;
        if matches!(resposta, Err(Erro::Recusa { .. })) {
            vez.recusar();
        }
        Ok(Response::new(resposta?.into()))
    }
}

fn pedidos_demais() -> Erro {
    Erro::recusa(
        Motivo::PedidosDemais,
        "pedidos_demais",
        "Você fez pedidos demais. Espere um minuto.",
    )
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
        if !self.anonimos.ocupar(endereco, Instant::now()) {
            return Err(pedidos_demais().into());
        }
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

    async fn criar_codigo(
        &self,
        pedido: Request<v1::CriarCodigoPedido>,
    ) -> Result<Response<v1::CriarCodigoResposta>, Status> {
        let jogador = self
            .identificar(pedido.metadata(), pedido.extensions())
            .await?;
        let codigo = vinculo::criar(&self.banco, jogador).await?;
        Ok(Response::new(v1::CriarCodigoResposta {
            codigo: codigo.texto().to_owned(),
            validade_em_segundos: vinculo::VALIDADE_EM_SEGUNDOS,
        }))
    }

    async fn entrar_com_codigo(
        &self,
        pedido: Request<v1::EntrarComCodigoPedido>,
    ) -> Result<Response<v1::EntrarComCodigoResposta>, Status> {
        self.conferir_versao(pedido.metadata())?;
        let endereco = self.endereco(pedido.metadata(), pedido.extensions())?;
        let agora = Instant::now();
        if !self.anonimos.ocupar(endereco, agora) {
            return Err(pedidos_demais().into());
        }
        let mensagem = pedido.into_inner();
        let plataforma = plataforma(mensagem.plataforma())?;
        let codigo = CodigoDeVinculo::ler(&mensagem.codigo)?;

        if !self.tentativas_de_codigo.ocupar(endereco, agora) {
            return Err(Erro::recusa(
                Motivo::PedidosDemais,
                "tentativas_demais",
                "Muitos códigos errados. Espere 10 minutos e tente de novo.",
            )
            .into());
        }
        let token = vinculo::entrar(&self.banco, &codigo, plataforma).await;
        let errado = matches!(
            token,
            Err(Erro::Recusa {
                motivo: Motivo::CondicaoNaoAtendida,
                ..
            })
        );
        if !errado {
            self.tentativas_de_codigo.devolver(endereco, agora);
        }
        Ok(Response::new(v1::EntrarComCodigoResposta {
            token: token?.texto(),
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
        let luta = arena::lutar(self.recursos(), jogador, &pedido, SystemTime::now());
        self.uma_por_segundo(jogador, pedido.chave, luta).await
    }

    async fn ver_campanha(
        &self,
        pedido: Request<v1::VerCampanhaPedido>,
    ) -> Result<Response<v1::Campanha>, Status> {
        let jogador = self
            .identificar(pedido.metadata(), pedido.extensions())
            .await?;
        let pedido = pedido.into_inner();
        let progresso = if pedido.so_academia || pedido.sem_copiar {
            campanha::ver_sem_copiar(self.recursos(), jogador).await?
        } else {
            campanha::ver(self.recursos(), jogador).await?
        };
        let vista = if pedido.so_academia {
            academia_vista(&self.conteudo, &progresso)
        } else {
            campanha_vista(&self.conteudo, &progresso)
        };
        Ok(Response::new(vista))
    }

    async fn lutar_licao(
        &self,
        pedido: Request<v1::LutarLicaoPedido>,
    ) -> Result<Response<v1::Luta>, Status> {
        let jogador = self
            .identificar(pedido.metadata(), pedido.extensions())
            .await?;
        let mensagem = pedido.into_inner();
        let pedido = PedidoDeLicao {
            chave: ler_chave(&mensagem.chave)?,
            licao: mensagem.licao,
            opcao: mensagem.opcao,
        };
        let luta = campanha::lutar_licao(self.recursos(), jogador, &pedido, SystemTime::now());
        self.uma_por_segundo(jogador, pedido.chave, luta).await
    }

    async fn lutar_missao(
        &self,
        pedido: Request<v1::LutarMissaoPedido>,
    ) -> Result<Response<v1::Luta>, Status> {
        let jogador = self
            .identificar(pedido.metadata(), pedido.extensions())
            .await?;
        let mensagem = pedido.into_inner();
        let pedido = PedidoDeMissao {
            chave: ler_chave(&mensagem.chave)?,
            missao: mensagem.missao,
        };
        let luta = campanha::lutar_missao(self.recursos(), jogador, &pedido, SystemTime::now());
        self.uma_por_segundo(jogador, pedido.chave, luta).await
    }

    async fn lutar_provas(
        &self,
        pedido: Request<v1::LutarProvasPedido>,
    ) -> Result<Response<v1::Provas>, Status> {
        let jogador = self
            .identificar(pedido.metadata(), pedido.extensions())
            .await?;
        let mensagem = pedido.into_inner();
        let pedido = provas::Pedido::ler(mensagem.rank, mensagem.vaga_a, mensagem.vaga_b)?;
        let provas = provas::lutar(self.recursos(), jogador, pedido, SystemTime::now());
        // Nada fica gravado para repetir: cada pedido é outra luta.
        self.uma_por_segundo(jogador, Uuid::new_v4(), provas).await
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

fn ler_chave(texto: &str) -> Result<Uuid, Erro> {
    Uuid::parse_str(texto).map_err(|_| {
        Erro::recusa(
            Motivo::PedidoMalformado,
            "chave_invalida",
            "O jogo não identificou a luta.",
        )
    })
}

fn ler_luta(mensagem: &v1::LutarPedido) -> Result<Pedido, Erro> {
    let malformado =
        |codigo, mensagem: &str| Erro::recusa(Motivo::PedidoMalformado, codigo, mensagem);
    let chave = ler_chave(&mensagem.chave)?;
    let tipo = match (mensagem.tipo(), mensagem.forca()) {
        (v1::TipoDeLuta::Premio, _) => Tipo::Premio,
        (v1::TipoDeLuta::Treino, v1::ForcaDoTreino::Facil) => Tipo::Treino(Forca::Facil),
        (v1::TipoDeLuta::Treino, v1::ForcaDoTreino::Parecido) => Tipo::Treino(Forca::Parecido),
        (v1::TipoDeLuta::Treino, v1::ForcaDoTreino::Dificil) => Tipo::Treino(Forca::Dificil),
        (v1::TipoDeLuta::Treino, v1::ForcaDoTreino::NaoInformada) => {
            return Err(malformado("forca_invalida", "Escolha a força do treino."));
        }
        // Lição, missão e campo de provas têm métodos próprios.
        (
            v1::TipoDeLuta::NaoInformado
            | v1::TipoDeLuta::Licao
            | v1::TipoDeLuta::Missao
            | v1::TipoDeLuta::Provas,
            _,
        ) => {
            return Err(malformado("tipo_invalido", "Escolha o tipo da luta."));
        }
    };
    Ok(Pedido { chave, tipo })
}

impl From<Luta> for v1::Luta {
    fn from(luta: Luta) -> Self {
        let (tipo, motivo) = match luta.tipo {
            TipoGravado::Premio => (v1::TipoDeLuta::Premio, v1::MotivoDoRival::Computador),
            TipoGravado::Treino => (v1::TipoDeLuta::Treino, v1::MotivoDoRival::Computador),
            TipoGravado::Licao => (v1::TipoDeLuta::Licao, v1::MotivoDoRival::NaoInformado),
            TipoGravado::Missao => (v1::TipoDeLuta::Missao, v1::MotivoDoRival::NaoInformado),
        };
        let calculo = Calculo {
            resultado: luta.resultado,
            vidas: luta.vidas,
            resumo: luta.resumo,
        };
        Self {
            id: luta.id.to_string(),
            tipo: tipo.into(),
            rival: Some(v1::Rival {
                apelido: luta.rival.apelido,
                nivel: luta.rival.nivel.into(),
                nivel_medio: luta.rival.nivel_medio,
                computador: true,
                motivo: motivo.into(),
                tema: luta.rival.tema,
            }),
            ganhou: Some(ganho(luta.ganhou)),
            estrelas: luta.estrelas.into(),
            eu: Some(luta.eu.into()),
            ..calculada(luta.motor, &luta.time_a, &luta.time_b, calculo)
        }
    }
}

impl From<Provas> for v1::Provas {
    fn from(provas: Provas) -> Self {
        let [a, b] = &provas.times;
        let vista = |time_a: &[motor::Peca], time_b: &[motor::Peca], calculo| v1::Luta {
            id: Uuid::new_v4().to_string(),
            tipo: v1::TipoDeLuta::Provas.into(),
            rival: Some(v1::Rival {
                nivel: provas.nivel.into(),
                nivel_medio: time::nivel_medio(time_b),
                tema: provas.tema.clone(),
                ..Default::default()
            }),
            ganhou: Some(v1::Ganho::default()),
            eu: Some(provas.eu.clone().into()),
            ..calculada(provas.motor, time_a, time_b, calculo)
        };
        Self {
            luta: Some(vista(a, b, provas.luta)),
            trocada: Some(vista(b, a, provas.trocada)),
        }
    }
}

impl From<Placar> for v1::Placar {
    fn from(eu: Placar) -> Self {
        Self {
            nivel: eu.nivel.into(),
            xp: eu.xp,
            moedas: eu.moedas,
            lutas_restantes: eu.lutas_restantes,
        }
    }
}

/// O que sai do motor. O resto da mensagem depende do modo.
fn calculada(
    motor: i32,
    time_a: &[motor::Peca],
    time_b: &[motor::Peca],
    calculo: Calculo,
) -> v1::Luta {
    let Calculo {
        resultado,
        vidas,
        resumo,
    } = calculo;
    let vencedor = match resultado.vencedor {
        Vencedor::A => v1::ResultadoDaLuta::Vitoria,
        Vencedor::B => v1::ResultadoDaLuta::Derrota,
        Vencedor::Empate => v1::ResultadoDaLuta::Empate,
    };
    let como = match resultado.fim {
        Fim::NaveMaeDestruida => v1::FimDaLuta::NaveMaeDestruida,
        Fim::Tempo => v1::FimDaLuta::Tempo,
    };
    let criterio = match resumo.criterio_do_tempo {
        None => v1::CriterioDoTempo::NaoInformado,
        Some(CriterioDoTempo::NaveMae) => v1::CriterioDoTempo::NaveMae,
        Some(CriterioDoTempo::Naves) => v1::CriterioDoTempo::Naves,
    };
    v1::Luta {
        motor,
        time_a: pecas_da_luta(time_a),
        time_b: pecas_da_luta(time_b),
        resultado: vencedor.into(),
        como: como.into(),
        passos: resultado.passos,
        eventos: Some(eventos(&resultado.eventos)),
        vidas,
        numeros_a: Some(numeros(&resultado, 0)),
        numeros_b: Some(numeros(&resultado, 1)),
        momento: Some(momento(resumo.momento)),
        criterio_do_tempo: criterio.into(),
        ..Default::default()
    }
}

fn numeros(resultado: &Resultado, lado: usize) -> v1::NumerosDoLado {
    let dano = &resultado.dano_por_disparo[lado];
    v1::NumerosDoLado {
        vida_da_nave_mae: resultado.vida_da_nave_mae[lado],
        // Poucas naves por lado: cabe com folga.
        naves_vivas: resultado.naves_vivas[lado] as i32,
        laser: dano.laser,
        missil: dano.missil,
        bomba: dano.bomba,
        segurado_por_defletor: resultado.segurado_por_defletor[lado],
        segurado_por_escudo: resultado.segurado_por_escudo[lado],
        consertado: resultado.consertado[lado],
    }
}

fn momento(momento: Momento) -> v1::MomentoDecisivo {
    let queda = match momento {
        Momento::Queda(queda) => queda,
        Momento::Parelho => return sem_queda(v1::TipoDeMomento::Parelho),
        Momento::Virada => return sem_queda(v1::TipoDeMomento::Virada),
    };
    let defletor = match queda.defletor {
        Defletor::Sem => v1::DefletorNaQueda::Sem,
        Defletor::Gasto => v1::DefletorNaQueda::Gasto,
        Defletor::Carregado => v1::DefletorNaQueda::Carregado,
        Defletor::Atravessado => v1::DefletorNaQueda::Atravessado,
    };
    let classe = match queda.classe {
        Classe::Interceptador => v1::ClasseDaNave::Interceptador,
        Classe::Cruzador => v1::ClasseDaNave::Cruzador,
        Classe::Artilheiro => v1::ClasseDaNave::Artilheiro,
    };
    let arma = queda.arma.map_or(v1::Disparo::NaoInformado, arma);
    v1::MomentoDecisivo {
        tipo: v1::TipoDeMomento::Queda.into(),
        passo: queda.passo,
        peca: queda.peca as u32,
        distancia: queda.distancia.into(),
        defletor: defletor.into(),
        hangar: queda.hangar,
        arma: arma.into(),
        classe: classe.into(),
    }
}

fn sem_queda(tipo: v1::TipoDeMomento) -> v1::MomentoDecisivo {
    v1::MomentoDecisivo {
        tipo: tipo.into(),
        ..Default::default()
    }
}

fn arma(arma: Arma) -> v1::Disparo {
    match arma {
        Arma::Laser => v1::Disparo::Laser,
        Arma::Missil => v1::Disparo::Missil,
        Arma::Bomba => v1::Disparo::Bomba,
    }
}

fn ganho(premio: Premio) -> v1::Ganho {
    v1::Ganho {
        xp: premio.xp.into(),
        moedas: premio.moedas.into(),
    }
}

/// O conteúdo do jogo, com o que este jogador já fez e pode fazer.
fn campanha_vista(conteudo: &Conteudo, progresso: &Progresso) -> v1::Campanha {
    let missoes = conteudo.missoes_e_capitulos();
    v1::Campanha {
        capitulos: conteudo
            .capitulos
            .iter()
            .map(|capitulo| v1::Capitulo {
                nome: capitulo.nome.clone(),
                rank: capitulo.rank.into(),
                tema: capitulo.tema.clone(),
            })
            .collect(),
        missoes: missoes
            .map(|(missao, capitulo)| missao_vista(missao, capitulo, progresso))
            .collect(),
        ..academia_vista(conteudo, progresso)
    }
}

/// Sem capítulos nem missões.
fn academia_vista(conteudo: &Conteudo, progresso: &Progresso) -> v1::Campanha {
    let licoes = conteudo.licoes.iter();
    v1::Campanha {
        prologo: conteudo.prologo.clone(),
        farois: conteudo.farois.clone(),
        licoes: licoes.map(|licao| licao_vista(licao, progresso)).collect(),
        ..Default::default()
    }
}

fn licao_vista(licao: &Licao, progresso: &Progresso) -> v1::Licao {
    let aberta = progresso.licao_aberta(licao.numero);
    let se_aberta = |frota: &[motor::Peca]| {
        if aberta {
            pecas_da_luta(frota)
        } else {
            Vec::new()
        }
    };
    v1::Licao {
        numero: licao.numero.into(),
        titulo: licao.titulo.clone(),
        situacao: licao.situacao.clone(),
        explicacao: licao.explicacao.clone(),
        premio: Some(ganho(licao.premio())),
        aberta,
        feita: progresso.fez_a_licao(licao.numero),
        opcoes: (1..)
            .zip(&licao.opcoes)
            .map(|(numero, opcao)| v1::OpcaoDaLicao {
                numero,
                texto: opcao.texto.clone(),
                frota: se_aberta(&opcao.frota),
            })
            .collect(),
        rival: se_aberta(&licao.rival),
    }
}

fn missao_vista(missao: &Missao, capitulo: &Capitulo, progresso: &Progresso) -> v1::Missao {
    let aberta = progresso.missao_aberta(missao);
    let frota = missao.frota.as_ref().or(progresso.eco.as_ref());
    v1::Missao {
        numero: missao.numero.into(),
        farol: missao.farol.into(),
        nivel_minimo: missao.nivel_minimo.into(),
        rank: capitulo.rank.into(),
        titulo: missao.titulo.clone(),
        historia: missao.historia.clone(),
        dica: missao.dica.clone(),
        premio: Some(ganho(capitulo.premio())),
        aberta,
        estrelas: progresso.estrelas(missao.numero).into(),
        frota: match frota {
            Some(frota) if aberta => pecas_da_luta(frota),
            _ => Vec::new(),
        },
    }
}

fn pecas_da_luta(time: &[motor::Peca]) -> Vec<v1::PecaDaLuta> {
    time.iter().map(peca_da_luta).collect()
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
                    Disparo::Arma(qual) => arma(qual),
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
            // Quem conhece os limites, os custos e os níveis é [`ServicoJogo::eu`].
            limites: Vec::new(),
            limites_dos_modulos: Vec::new(),
            pecas: Vec::new(),
            xp_do_nivel: 0,
            xp_do_proximo_nivel: 0,
        }
    }
}
