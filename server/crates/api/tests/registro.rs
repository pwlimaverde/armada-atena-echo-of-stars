//! O registro não leva texto de quem pede. Um teste só: ele troca o registro da thread.

mod comum;

use std::io;
use std::sync::{Arc, Mutex};

use api::servidor::Opcoes;
use sqlx::postgres::PgPoolOptions;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;

#[derive(Clone, Default)]
struct Linhas(Arc<Mutex<Vec<u8>>>);

impl io::Write for Linhas {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.0.lock().unwrap().extend_from_slice(bytes);
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

#[tokio::test]
async fn caminho_metodo_e_cabecalho_inventados_nao_chegam_ao_registro() {
    let linhas = Linhas::default();
    let escrita = linhas.clone();
    let registro = tracing_subscriber::fmt()
        .with_ansi(false)
        .with_writer(move || escrita.clone())
        .finish();
    let _guarda = tracing::subscriber::set_default(registro);
    let banco = PgPoolOptions::new()
        .connect_lazy("postgres://ninguem@127.0.0.1:1/nada")
        .unwrap();
    let endereco = comum::subir(banco, Opcoes::default()).await;

    let mut conexao = TcpStream::connect(endereco).await.unwrap();
    let lixo = "INVASOR".repeat(1000);
    let pedido = format!(
        "INVASOR /{lixo} HTTP/1.1\r\nHost: INVASOR\r\nx-versao: INVASOR\r\nConnection: close\r\n\r\n"
    );
    conexao.write_all(pedido.as_bytes()).await.unwrap();
    let mut resposta = Vec::new();
    conexao.read_to_end(&mut resposta).await.unwrap();

    let texto = String::from_utf8(linhas.0.lock().unwrap().clone()).unwrap();
    assert!(texto.contains("pedido atendido"), "{texto}");
    assert!(texto.contains(r#"caminho="desconhecido""#), "{texto}");
    assert!(texto.contains(r#"metodo="outro""#), "{texto}");
    assert!(!texto.contains("INVASOR"), "{texto}");
}
