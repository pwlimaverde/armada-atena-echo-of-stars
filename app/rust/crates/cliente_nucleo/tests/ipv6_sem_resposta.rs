//! O nome do servidor tem IPv4 e IPv6, e o IPv6 pode não responder: o pacote é descartado,
//! sem recusa. O app não pode esperar por ele.

use std::time::{Duration, Instant};

use cliente_nucleo::Conexao;
use tokio::net::{TcpStream, lookup_host};
use tokio::time::timeout;

fn variavel(nome: &str) -> String {
    std::env::var(nome).unwrap_or_else(|_| panic!("falta {nome}"))
}

#[tokio::test]
#[ignore = "precisa do servidor com HTTPS, em SERVIDOR_HTTPS e AUTORIDADE, e do IPv6 dele mudo"]
async fn sem_resposta_no_ipv6_o_app_entra_pelo_ipv4() {
    let servidor = variavel("SERVIDOR_HTTPS");
    let nome = servidor.trim_start_matches("https://");

    // O cenário é o de verdade: o IPv6 vem primeiro e fica mudo.
    let primeiro = lookup_host(nome).await.unwrap().next().unwrap();
    assert!(primeiro.is_ipv6(), "o IPv4 veio primeiro");
    let direto = timeout(Duration::from_secs(2), TcpStream::connect(primeiro)).await;
    assert!(direto.is_err(), "o IPv6 respondeu ou recusou");

    let conexao = Conexao::nova(&servidor, Some(&variavel("AUTORIDADE")), "0.1.0").unwrap();
    let inicio = Instant::now();
    let erro = conexao.ver_jogador().await.unwrap_err();
    // Sem token, o servidor recusa: o pedido chegou a ele.
    assert_eq!(erro.codigo(), "token_invalido");
    assert!(
        inicio.elapsed() < Duration::from_secs(2),
        "demorou {:?}",
        inicio.elapsed()
    );
}
