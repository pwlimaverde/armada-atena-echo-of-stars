//! gRPC e HTTP na mesma porta.

use std::future::Future;
use std::io;
use std::time::Duration;

use axum::extract::State;
use axum::http::StatusCode;
use axum::routing::get;
use axum::serve::ListenerExt;
use axum::{Json, Router, middleware};
use contrato::v1::jogo_server::{Jogo, JogoServer};
use serde_json::{Value, json};
use sqlx::PgPool;
use tokio::net::TcpListener;
use tokio::time::timeout;
use tonic::service::Routes;

use crate::{banco, registro};

const PRAZO_DA_SAUDE: Duration = Duration::from_secs(2);

/// Borda gRPC: converte a mensagem, chama a regra e converte de volta.
struct ServicoJogo;

impl Jogo for ServicoJogo {}

/// Atende até `parada` terminar, e então conclui os pedidos em andamento.
pub async fn servir(
    ouvinte: TcpListener,
    banco: PgPool,
    parada: impl Future<Output = ()> + Send + 'static,
) -> io::Result<()> {
    // Sem isto, a resposta pequena pode esperar para ser enviada junto com a próxima.
    let ouvinte = ouvinte.tap_io(|conexao| {
        if let Err(erro) = conexao.set_nodelay(true) {
            tracing::debug!(%erro, "não foi possível ligar o TCP_NODELAY");
        }
    });
    axum::serve(ouvinte, rotas(banco))
        .with_graceful_shutdown(parada)
        .await
}

fn rotas(banco: PgPool) -> Router {
    Routes::new(JogoServer::new(ServicoJogo))
        .into_axum_router()
        .route("/saude", get(saude).with_state(banco))
        .layer(middleware::from_fn(registro::registrar))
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
