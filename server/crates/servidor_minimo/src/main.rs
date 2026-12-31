use std::error::Error;
use std::net::Ipv4Addr;

use tokio::net::TcpListener;

const PORTA: u16 = 50051;

/// Só a própria máquina alcança este servidor: o endereço não é configurável.
#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    let porta = match std::env::args().nth(1) {
        Some(texto) => texto.parse()?,
        None => PORTA,
    };
    let ouvinte = TcpListener::bind((Ipv4Addr::LOCALHOST, porta)).await?;
    println!("luta gravada em http://{}", ouvinte.local_addr()?);
    servidor_minimo::servir(ouvinte).await?;
    Ok(())
}
