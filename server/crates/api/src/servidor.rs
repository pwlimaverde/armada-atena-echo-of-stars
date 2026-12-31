//! gRPC e HTTP na mesma porta.

use std::future::Future;
use std::io;
use std::net::SocketAddr;
use std::sync::Arc;
use std::time::Duration;

use axum::body::Body;
use axum::extract::{Request, State};
use axum::http::StatusCode;
use axum::middleware::Next;
use axum::response::Response;
use axum::routing::get;
use axum::serve::ListenerExt;
use axum::{Json, Router, middleware};
use contrato::v1::jogo_server::JogoServer;
use serde_json::{Value, json};
use sqlx::PgPool;
use tokio::net::TcpListener;
use tokio::time::timeout;
use tonic::Status;
use tonic::codec::CompressionEncoding;
use tonic::service::Routes;

use crate::conteudo::Conteudo;
use crate::erro::Erro;
use crate::grpc::ServicoJogo;
use crate::motor_ativo::MotorAtivo;
use crate::registro::Orcamento;
use crate::regras::{CONSTANTES, Regras};
use crate::versao::Versao;
use crate::{banco, registro};

const PRAZO_DA_SAUDE: Duration = Duration::from_secs(2);

/// O maior pedido previsto é uma formação, com menos de 1 KiB. O padrão do tonic é 4 MiB.
const MAIOR_MENSAGEM: usize = 16 * 1024;

#[derive(Debug, Clone)]
pub struct Opcoes {
    /// App mais antigo que isto recebe `versao_antiga`.
    pub versao_minima: Versao,
    /// Ligada, o endereço do jogador vem do `x-forwarded-for`. Só ligue se o
    /// servidor estiver mesmo atrás de um proxy: sem ele, o jogador inventa o endereço.
    pub atras_de_proxy: bool,
    /// Tempo máximo de um pedido gRPC. Passou, a transação é desfeita.
    pub prazo: Duration,
}

impl Default for Opcoes {
    fn default() -> Self {
        Self {
            versao_minima: Versao::INICIAL,
            atras_de_proxy: false,
            prazo: Duration::from_secs(10),
        }
    }
}

/// Atende até `parada` terminar, e então conclui os pedidos em andamento.
pub async fn servir(
    ouvinte: TcpListener,
    banco: PgPool,
    opcoes: Opcoes,
    parada: impl Future<Output = ()> + Send + 'static,
) -> io::Result<()> {
    // Sem isto, a resposta pequena pode esperar para ser enviada junto com a próxima.
    let ouvinte = ouvinte.tap_io(|conexao| {
        if let Err(erro) = conexao.set_nodelay(true) {
            tracing::debug!(%erro, "não foi possível ligar o TCP_NODELAY");
        }
    });
    let prazo = opcoes.prazo;
    let jogo = ServicoJogo::novo(
        banco.clone(),
        Regras::embutidas()?,
        Conteudo::embutido().map_err(io::Error::other)?,
        MotorAtivo::ler(CONSTANTES).map_err(io::Error::other)?,
        opcoes,
    );
    let rotas = rotas(banco, jogo, prazo);
    axum::serve(
        ouvinte,
        rotas.into_make_service_with_connect_info::<SocketAddr>(),
    )
    .with_graceful_shutdown(parada)
    .await
}

fn rotas(banco: PgPool, jogo: ServicoJogo, prazo: Duration) -> Router {
    let jogo = JogoServer::new(jogo)
        // Só para o app que diz aceitar. A resposta da luta cai a uma fração.
        .send_compressed(CompressionEncoding::Gzip)
        .max_decoding_message_size(MAIOR_MENSAGEM);
    Routes::new(jogo)
        .into_axum_router()
        // Antes de /saude, que tem prazo próprio.
        .layer(middleware::from_fn_with_state(prazo, limitar_prazo))
        .route("/saude", get(saude).with_state(banco))
        .layer(middleware::from_fn_with_state(
            Arc::new(Orcamento::default()),
            registro::registrar,
        ))
}

async fn limitar_prazo(State(prazo): State<Duration>, pedido: Request, seguinte: Next) -> Response {
    match timeout(prazo, seguinte.run(pedido)).await {
        Ok(resposta) => resposta,
        Err(_) => Status::from(Erro::Prazo).into_http::<Body>(),
    }
}

/// Diz se servidor e banco respondem. O verificador externo decide pelo código HTTP.
async fn saude(State(banco): State<PgPool>) -> (StatusCode, Json<Value>) {
    let falha = match timeout(PRAZO_DA_SAUDE, banco::responde(&banco)).await {
        Ok(Ok(())) => {
            return (
                StatusCode::OK,
                Json(json!({"servidor": "ok", "banco": "ok"})),
            );
        }
        Ok(Err(erro)) => erro.to_string(),
        Err(prazo) => prazo.to_string(),
    };
    tracing::error!(falha, "o banco não respondeu");
    (
        StatusCode::SERVICE_UNAVAILABLE,
        Json(json!({"servidor": "ok", "banco": "fora"})),
    )
}
