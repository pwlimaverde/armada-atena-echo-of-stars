//! Borda gRPC: confere os metadados, converte a mensagem, chama a regra e
//! converte de volta.

use std::net::{IpAddr, SocketAddr};
use std::time::{Instant, SystemTime};

use axum::extract::ConnectInfo;
use contrato::v1;
use contrato::v1::jogo_server::Jogo;
use sqlx::PgPool;
use tonic::metadata::MetadataMap;
use tonic::{Request, Response, Status};
use uuid::Uuid;

use crate::conta::{Apelido, Plataforma};
use crate::erro::{Erro, Motivo};
use crate::eu::{Eu, Troca};
use crate::limites::{ContasPorDia, PorMinuto};
use crate::regras::Regras;
use crate::servidor::Opcoes;
use crate::versao::Versao;
use crate::{banco, conta, eu};

pub struct ServicoJogo {
    banco: PgPool,
    regras: Regras,
    opcoes: Opcoes,
    por_minuto: PorMinuto,
    contas_por_dia: ContasPorDia,
}

impl ServicoJogo {
    pub fn novo(banco: PgPool, regras: Regras, opcoes: Opcoes) -> Self {
        Self {
            banco,
            regras,
            opcoes,
            por_minuto: PorMinuto::default(),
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
        if self
            .opcoes
            .versao_minima
            .is_some_and(|minima| versao < minima)
        {
            return Err(Erro::recusa(
                Motivo::CondicaoNaoAtendida,
                "versao_antiga",
                "Atualize o jogo para continuar.",
            ));
        }
        Ok(())
    }

    /// Confere versão, token e limite de pedidos, e devolve o jogador.
    async fn identificar(&self, metadados: &MetadataMap) -> Result<Uuid, Erro> {
        self.conferir_versao(metadados)?;
        let token =
            texto(metadados, "authorization").and_then(|valor| valor.strip_prefix("Bearer "));
        let jogador = conta::autenticar(&self.banco, token).await?;
        if !self.por_minuto.permitir(jogador, Instant::now()) {
            return Err(Erro::recusa(
                Motivo::PedidosDemais,
                "pedidos_demais",
                "Você fez pedidos demais. Espere um minuto.",
            ));
        }
        Ok(jogador)
    }

    fn endereco<T>(&self, pedido: &Request<T>) -> Result<IpAddr, Erro> {
        if self.opcoes.atras_de_proxy {
            // O último é o que o nosso proxy viu. Os anteriores, o jogador pode inventar.
            let informado = pedido
                .metadata()
                .get_all("x-forwarded-for")
                .iter()
                .next_back()
                .and_then(|valor| valor.to_str().ok())
                .and_then(|valor| valor.rsplit(',').next())
                .and_then(|valor| valor.trim().parse().ok());
            return informado
                .ok_or_else(|| Erro::Interno("o proxy não enviou x-forwarded-for".to_owned()));
        }
        pedido
            .extensions()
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
        let endereco = self.endereco(&pedido)?;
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
        let jogador = self.identificar(pedido.metadata()).await?;
        self.eu(jogador).await
    }

    async fn alterar_eu(
        &self,
        pedido: Request<v1::AlterarEuPedido>,
    ) -> Result<Response<v1::Eu>, Status> {
        let jogador = self.identificar(pedido.metadata()).await?;
        let mensagem = pedido.into_inner();
        let troca = Troca {
            apelido: mensagem.apelido.as_deref().map(Apelido::ler).transpose()?,
            tema: mensagem.tema,
        };
        eu::alterar(&self.banco, jogador, &troca).await?;
        self.eu(jogador).await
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
