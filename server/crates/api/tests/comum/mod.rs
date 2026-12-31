use std::future::pending;
use std::net::SocketAddr;

use api::servidor::Opcoes;
use sqlx::PgPool;
use tokio::net::TcpListener;

/// Sobe o servidor de verdade em uma porta livre. Ele termina com o teste.
pub async fn subir(banco: PgPool, opcoes: Opcoes) -> SocketAddr {
    let ouvinte = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let endereco = ouvinte.local_addr().unwrap();
    tokio::spawn(api::servidor::servir(ouvinte, banco, opcoes, pending()));
    endereco
}
