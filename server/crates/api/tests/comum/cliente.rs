//! O cliente que o app usa, para os testes dos métodos.

use api::servidor::Opcoes;
use contrato::v1::jogo_client::JogoClient;
use contrato::v1::{CriarContaPedido, Plataforma};
use sqlx::PgPool;
use tonic::transport::Channel;
use tonic::{Code, Request, Status};

use crate::comum;

pub type Cliente = JogoClient<Channel>;

pub async fn conectar(banco: &PgPool, opcoes: Opcoes) -> Cliente {
    let endereco = comum::subir(banco.clone(), opcoes).await;
    JogoClient::connect(format!("http://{endereco}"))
        .await
        .unwrap()
}

pub fn com_token<T>(mensagem: T, token: &str) -> Request<T> {
    let mut pedido = versionado(mensagem);
    let valor = format!("Bearer {token}").parse().unwrap();
    pedido.metadata_mut().insert("authorization", valor);
    pedido
}

pub fn versionado<T>(mensagem: T) -> Request<T> {
    let mut pedido = Request::new(mensagem);
    pedido
        .metadata_mut()
        .insert("x-versao", "1.2.3".parse().unwrap());
    pedido
}

pub fn conta(apelido: &str) -> Request<CriarContaPedido> {
    versionado(CriarContaPedido {
        apelido: apelido.to_owned(),
        plataforma: Plataforma::Dev.into(),
    })
}

pub async fn criar(cliente: &mut Cliente, apelido: &str) -> String {
    let resposta = cliente.criar_conta(conta(apelido)).await.unwrap();
    resposta.into_inner().token
}

#[track_caller]
pub fn conferir_recusa(status: &Status, codigo: Code, erro: &str) {
    let curto = status.metadata().get("erro").unwrap().to_str().unwrap();
    assert_eq!((status.code(), curto), (codigo, erro), "{status:?}");
}
