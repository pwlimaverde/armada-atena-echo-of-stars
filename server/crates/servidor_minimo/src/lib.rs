//! Servidor de prova da P1: responde `Lutar` com uma luta de `casos_200.jsonl`.
//!
//! Tem uma conta de mentira e não tem banco, prêmio nem motor, e não entra na imagem publicada.
//! Como usar está no `README.md` ao lado.

mod gravadas;
mod jogo;

use std::io;

use contrato::v1::jogo_server::JogoServer;
use tokio::net::TcpListener;
use tonic::codec::CompressionEncoding;
use tonic::service::Routes;

/// Luta entregue quando a `chave` não escolhe outra: 12 peças em campo e os 8
/// tipos de evento.
pub const CASO_PADRAO: usize = 42;

/// Atende até a tarefa ser encerrada.
pub async fn servir(ouvinte: TcpListener) -> io::Result<()> {
    let lutas = gravadas::ler().map_err(io::Error::other)?;
    let jogo =
        JogoServer::new(jogo::LutaGravada::nova(lutas)).send_compressed(CompressionEncoding::Gzip);
    axum::serve(ouvinte, Routes::new(jogo).into_axum_router()).await
}
