//! Um registro por pedido, com código de rastreio.

use std::time::Instant;

use axum::extract::Request;
use axum::middleware::Next;
use axum::response::Response;
use tracing::Instrument;
use uuid::Uuid;

/// Só grava método, caminho, resultado e duração. Cabeçalho e corpo ficam fora:
/// levam o token e a formação. O que for registrado durante o pedido sai com o
/// mesmo `rastreio`.
pub async fn registrar(pedido: Request, seguinte: Next) -> Response {
    let trecho = tracing::info_span!(
        "pedido",
        rastreio = %Uuid::new_v4(),
        metodo = %pedido.method(),
        caminho = pedido.uri().path(),
    );
    async move {
        let inicio = Instant::now();
        let resposta = seguinte.run(pedido).await;
        // No gRPC, o HTTP é sempre 200. O erro vem neste cabeçalho.
        let grpc = resposta
            .headers()
            .get("grpc-status")
            .and_then(|valor| valor.to_str().ok());
        tracing::info!(
            http = resposta.status().as_u16(),
            grpc,
            duracao = ?inicio.elapsed(),
            "pedido atendido"
        );
        resposta
    }
    .instrument(trecho)
    .await
}
