//! `/saude` e gRPC na mesma porta, por uma conexão de verdade.

mod comum;

use std::net::SocketAddr;

use api::servidor::Opcoes;
use contrato::v1::jogo_client::JogoClient;
use sqlx::PgPool;
use sqlx::postgres::PgPoolOptions;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;
use tonic::codegen::http::uri::PathAndQuery;
use tonic::transport::Endpoint;
use tonic::{Code, Request};
use tonic_prost::ProstCodec;

async fn pedir_saude(endereco: SocketAddr) -> (String, String) {
    let mut conexao = TcpStream::connect(endereco).await.unwrap();
    conexao
        .write_all(b"GET /saude HTTP/1.1\r\nHost: teste\r\nConnection: close\r\n\r\n")
        .await
        .unwrap();
    let mut resposta = String::new();
    conexao.read_to_string(&mut resposta).await.unwrap();
    let (cabecalho, corpo) = resposta.split_once("\r\n\r\n").unwrap();
    let situacao = cabecalho.lines().next().unwrap();
    (situacao.to_owned(), corpo.to_owned())
}

#[sqlx::test(migrator = "api::banco::MIGRADOR")]
async fn saude_responde_com_o_banco_no_ar(banco: PgPool) {
    let endereco = comum::subir(banco, Opcoes::default()).await;

    let (situacao, corpo) = pedir_saude(endereco).await;

    assert_eq!(situacao, "HTTP/1.1 200 OK");
    assert_eq!(corpo, r#"{"banco":"ok","servidor":"ok"}"#);
}

#[tokio::test]
async fn saude_avisa_que_o_banco_esta_fora() {
    // A porta 1 não tem PostgreSQL: a conexão é recusada até acabar o prazo da saúde.
    let banco = PgPoolOptions::new()
        .connect_lazy("postgres://ninguem@127.0.0.1:1/nada")
        .unwrap();
    let endereco = comum::subir(banco, Opcoes::default()).await;

    let (situacao, corpo) = pedir_saude(endereco).await;

    assert_eq!(situacao, "HTTP/1.1 503 Service Unavailable");
    assert_eq!(corpo, r#"{"banco":"fora","servidor":"ok"}"#);
}

#[sqlx::test(migrator = "api::banco::MIGRADOR")]
async fn grpc_atende_na_mesma_porta_e_recusa_metodo_desconhecido(banco: PgPool) {
    let endereco = comum::subir(banco, Opcoes::default()).await;
    let url = format!("http://{endereco}");
    // O cliente gerado, o mesmo que o app usa, abre a conexão.
    JogoClient::connect(url.clone()).await.unwrap();

    let canal = Endpoint::from_shared(url).unwrap().connect().await.unwrap();
    let mut cliente = tonic::client::Grpc::new(canal);
    cliente.ready().await.unwrap();
    let status = cliente
        .unary(
            Request::new(()),
            PathAndQuery::from_static("/armada.v1.Jogo/NaoExiste"),
            ProstCodec::<(), ()>::default(),
        )
        .await
        .unwrap_err();

    assert_eq!(status.code(), Code::Unimplemented);
    // A mesma porta continua atendendo HTTP comum.
    assert_eq!(pedir_saude(endereco).await.0, "HTTP/1.1 200 OK");
}
