//! O cliente pela entrada com TLS. No CI, os certificados são os de `publicacao/certificado.sh`.
//!
//! As falhas mostram só o código curto: o endereço de verdade não vai para o registro.

use std::time::Duration;

use cliente_nucleo::Conexao;

fn variavel(nome: &str) -> String {
    std::env::var(nome).unwrap_or_else(|_| panic!("falta {nome}"))
}

/// Sem token, o servidor recusa e não grava nada: prova o caminho inteiro.
async fn ver_jogador(endereco: &str, autoridade: &str) -> String {
    let conexao = Conexao::nova(endereco, Some(autoridade), "0.1.0");
    let resposta = match conexao {
        Ok(conexao) => {
            let conexao = conexao.com_prazo(Duration::from_secs(8));
            conexao.ver_jogador().await.map(|_| ())
        }
        Err(erro) => Err(erro),
    };
    resposta.map_or_else(|erro| erro.codigo().to_owned(), |()| "aceito".to_owned())
}

#[tokio::test]
#[ignore = "precisa do servidor com HTTPS, em SERVIDOR_HTTPS e AUTORIDADE"]
async fn a_autoridade_embutida_alcanca_o_servidor() {
    let codigo = ver_jogador(&variavel("SERVIDOR_HTTPS"), &variavel("AUTORIDADE")).await;
    assert_eq!(codigo, "token_invalido");
}

#[tokio::test]
#[ignore = "precisa também de OUTRA_AUTORIDADE e OUTRO_NOME"]
async fn outra_autoridade_e_outro_nome_sao_recusados() {
    let (servidor, autoridade) = (variavel("SERVIDOR_HTTPS"), variavel("AUTORIDADE"));
    let (outra, outro_nome) = (variavel("OUTRA_AUTORIDADE"), variavel("OUTRO_NOME"));

    // Antes e depois: a recusa não é porque o servidor caiu.
    assert_eq!(ver_jogador(&servidor, &autoridade).await, "token_invalido");
    assert_eq!(ver_jogador(&servidor, &outra).await, "sem_conexao");
    assert_eq!(ver_jogador(&outro_nome, &autoridade).await, "sem_conexao");
    assert_eq!(ver_jogador(&servidor, &autoridade).await, "token_invalido");
}
