use std::collections::HashSet;

use contrato::v1;
use contrato::v1::TipoDeEvento as Tipo;
use contrato::v1::jogo_client::JogoClient;
use serde::Deserialize;
use servidor_minimo::CASO_PADRAO;
use tokio::net::TcpListener;
use tonic::Code;
use tonic::codec::CompressionEncoding;
use tonic::transport::Channel;

#[derive(Deserialize)]
struct Vidas {
    id: usize,
    cheias: Vec<f64>,
    finais: Vec<f64>,
}

fn vidas_do_arquivo() -> Vec<Vidas> {
    include_str!("../testes/vidas.jsonl")
        .lines()
        .map(|linha| serde_json::from_str(linha).unwrap())
        .collect()
}

async fn conectar() -> JogoClient<Channel> {
    let ouvinte = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let endereco = ouvinte.local_addr().unwrap();
    tokio::spawn(servidor_minimo::servir(ouvinte));
    JogoClient::connect(format!("http://{endereco}"))
        .await
        .unwrap()
        .accept_compressed(CompressionEncoding::Gzip)
}

fn pedido(chave: &str) -> v1::LutarPedido {
    v1::LutarPedido {
        chave: chave.to_owned(),
        tipo: v1::TipoDeLuta::Treino.into(),
        forca: v1::ForcaDoTreino::Parecido.into(),
    }
}

fn chave_do_caso(caso: usize) -> String {
    format!("00000000-0000-4000-8000-{caso:012}")
}

/// O que o leitor do app faz: só repassa a vida que cada evento traz.
fn vidas_finais(luta: &v1::Luta) -> Vec<f64> {
    let eventos = luta.eventos.as_ref().unwrap();
    let mut vidas = luta.vidas.clone();
    for (i, tipo) in eventos.tipos().enumerate() {
        if matches!(tipo, Tipo::Dano | Tipo::Conserto | Tipo::Volta) {
            vidas[eventos.pecas[i] as usize] = eventos.valores[i];
        }
    }
    vidas
}

#[tokio::test]
async fn vida_final_das_200_lutas_e_a_do_arquivo() {
    let mut cliente = conectar().await;
    let esperadas = vidas_do_arquivo();
    assert_eq!(esperadas.len(), 200);

    for esperada in esperadas {
        let chave = chave_do_caso(esperada.id);
        let luta = cliente.lutar(pedido(&chave)).await.unwrap().into_inner();

        assert_ne!(luta.id, chave);
        assert_eq!(luta.vidas, esperada.cheias, "caso {}", esperada.id);
        assert_eq!(vidas_finais(&luta), esperada.finais, "caso {}", esperada.id);
    }
}

#[tokio::test]
async fn chave_qualquer_traz_a_luta_padrao_com_12_pecas_e_todos_os_eventos() {
    let mut cliente = conectar().await;
    let chave = "8d2c0a52-4a7f-4c5e-9a55-0b8a5f7d1e11";

    let resposta = cliente.lutar(pedido(chave)).await.unwrap();

    let compressao = resposta.metadata().get("grpc-encoding").unwrap();
    assert_eq!(compressao, "gzip");
    let luta = resposta.into_inner();
    let rival = luta.rival.as_ref().unwrap();
    assert_eq!(rival.apelido, format!("Luta gravada {CASO_PADRAO}"));
    assert_eq!(luta.resultado(), v1::ResultadoDaLuta::Derrota);
    assert_eq!(luta.passos, 365);
    assert_eq!(luta.vidas.len(), 12);
    let numeros = luta.numeros_b.as_ref().unwrap();
    assert_eq!(
        (numeros.naves_vivas, numeros.consertado),
        (0, 402.34000000000003)
    );
    let queda = v1::MomentoDecisivo {
        tipo: v1::TipoDeMomento::Queda.into(),
        passo: 52,
        peca: 2,
        distancia: 3,
        defletor: v1::DefletorNaQueda::Gasto.into(),
        hangar: true,
        arma: v1::Disparo::NaoInformado.into(),
        classe: v1::ClasseDaNave::Interceptador.into(),
    };
    assert_eq!(luta.momento, Some(queda));
    let eventos = luta.eventos.unwrap();
    assert_eq!(eventos.passos.len(), 1134);
    let tipos: HashSet<Tipo> = eventos.tipos().collect();
    assert_eq!(tipos.len(), 8, "{tipos:?}");
    assert!(!tipos.contains(&Tipo::NaoInformado));
}

#[tokio::test]
async fn chave_malformada_e_caso_que_nao_existe_sao_recusados() {
    let mut cliente = conectar().await;
    let casos = [
        ("abc".to_owned(), "chave_invalida"),
        (chave_do_caso(200), "caso_invalido"),
        (
            "00000000-0000-4000-8000-00000000000a".to_owned(),
            "caso_invalido",
        ),
    ];
    for (chave, erro) in casos {
        let status = cliente.lutar(pedido(&chave)).await.unwrap_err();

        let curto = status.metadata().get("erro").unwrap();
        assert_eq!(
            (status.code(), curto.to_str().unwrap()),
            (Code::InvalidArgument, erro)
        );
    }
}

#[tokio::test]
async fn os_outros_metodos_nao_existem_aqui() {
    let mut cliente = conectar().await;

    let status = cliente
        .ver_campanha(v1::VerCampanhaPedido::default())
        .await
        .unwrap_err();

    assert_eq!(status.code(), Code::Unimplemented);
}
