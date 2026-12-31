//! O cliente de verdade contra o servidor mínimo da P1, pela rede.

use std::net::SocketAddr;
use std::sync::Arc;
use std::time::Duration;

use cliente_nucleo::{
    Acao, Conexao, Erro, Escolha, Evento, ForcaDoTreino, Leitor, Luta, PedidoDeLuta, Resultado,
};
use serde::Deserialize;
use tokio::io::copy_bidirectional;
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::Notify;
use tokio::task::JoinHandle;
use uuid::Uuid;

#[derive(Deserialize)]
struct Vidas {
    id: usize,
    cheias: Vec<f64>,
    finais: Vec<f64>,
}

fn vidas_do_arquivo() -> Vec<Vidas> {
    include_str!("../../../../../server/crates/servidor_minimo/testes/vidas.jsonl")
        .lines()
        .map(|linha| serde_json::from_str(linha).unwrap())
        .collect()
}

async fn subir(endereco: &str) -> (SocketAddr, JoinHandle<()>) {
    let ouvinte = TcpListener::bind(endereco).await.unwrap();
    let endereco = ouvinte.local_addr().unwrap();
    let servidor = tokio::spawn(async move { servidor_minimo::servir(ouvinte).await.unwrap() });
    (endereco, servidor)
}

fn conectar(endereco: SocketAddr) -> Conexao {
    Conexao::nova(&format!("http://{endereco}"), "0.1.0").unwrap()
}

fn caso(numero: usize) -> PedidoDeLuta {
    PedidoDeLuta {
        chave: format!("00000000-0000-4000-8000-{numero:012}")
            .parse()
            .unwrap(),
        escolha: Escolha::Treino(ForcaDoTreino::Parecido),
    }
}

/// O que a cena faz: começa na vida cheia e só troca pelo valor que o evento traz.
fn desenhar(vidas: &mut [f64], eventos: &[Evento]) {
    for evento in eventos {
        if let Acao::Dano { vida } | Acao::Conserto { vida } | Acao::Volta { vida, .. } =
            evento.acao
        {
            vidas[evento.peca] = vida;
        }
    }
}

fn assistir(luta: &Luta, velocidade: f64, segundos_ate_pular: f64) -> Vec<f64> {
    let mut leitor = Leitor::novo(luta.clone());
    leitor.mudar_velocidade(velocidade);
    let mut vidas: Vec<f64> = luta.pecas.iter().map(|peca| peca.vida_cheia).collect();
    let mut segundos = 0.0;
    while !leitor.terminou() {
        let eventos = if segundos < segundos_ate_pular {
            leitor.avancar(1.0 / 60.0)
        } else {
            leitor.pular()
        };
        desenhar(&mut vidas, eventos);
        segundos += 1.0 / 60.0;
    }
    vidas
}

#[tokio::test]
async fn vida_final_das_200_lutas_e_a_do_arquivo_em_1x_2x_e_pulando() {
    let (endereco, _servidor) = subir("127.0.0.1:0").await;
    let conexao = conectar(endereco);
    let esperadas = vidas_do_arquivo();
    assert_eq!(esperadas.len(), 200);

    for esperada in esperadas {
        let luta = conexao.lutar(caso(esperada.id)).await.unwrap();

        let cheias: Vec<f64> = luta.pecas.iter().map(|peca| peca.vida_cheia).collect();
        assert_eq!(cheias, esperada.cheias, "caso {}", esperada.id);
        for (velocidade, ate_pular) in [(1.0, f64::MAX), (2.0, f64::MAX), (1.0, 3.0)] {
            assert_eq!(
                assistir(&luta, velocidade, ate_pular),
                esperada.finais,
                "caso {}, {velocidade}x, pulando em {ate_pular} s",
                esperada.id
            );
        }
    }
}

#[tokio::test]
async fn chave_nova_traz_a_luta_de_12_pecas() {
    let (endereco, _servidor) = subir("127.0.0.1:0").await;
    let pedido = PedidoDeLuta {
        chave: Uuid::new_v4(),
        ..caso(0)
    };

    let luta = conectar(endereco).lutar(pedido).await.unwrap();

    assert_eq!(luta.chave, pedido.chave.to_string());
    assert_eq!(luta.pecas.len(), 12);
    assert_eq!(luta.pecas.iter().filter(|peca| peca.nave_mae()).count(), 2);
    assert_eq!((luta.passos, luta.eventos.len()), (365, 1134));
    assert_eq!(luta.resultado, Resultado::Derrota);
}

#[tokio::test]
async fn recusa_do_servidor_chega_com_codigo_e_frase() {
    let (endereco, _servidor) = subir("127.0.0.1:0").await;

    let erro = conectar(endereco).lutar(caso(200)).await.unwrap_err();

    assert_eq!(erro.codigo(), "caso_invalido");
    assert_eq!(erro.mensagem(), Some("Esta luta gravada não existe."));
}

#[tokio::test]
async fn servidor_que_demora_a_subir_e_alcancado_sem_novo_toque() {
    let reserva = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let endereco = reserva.local_addr().unwrap();
    drop(reserva);
    let conexao = conectar(endereco);

    let (luta, _servidor) = tokio::join!(conexao.lutar(caso(7)), async {
        tokio::time::sleep(Duration::from_millis(250)).await;
        subir(&endereco.to_string()).await
    });

    assert_eq!(luta.unwrap().chave, caso(7).chave.to_string());
}

#[tokio::test]
async fn sem_servidor_o_erro_e_de_conexao_e_o_canal_continua_servindo() {
    let reserva = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let endereco = reserva.local_addr().unwrap();
    drop(reserva);
    let conexao = conectar(endereco);

    let erro = conexao.lutar(caso(7)).await.unwrap_err();
    assert_eq!(erro.codigo(), "sem_conexao", "{erro}");
    assert_eq!(erro.mensagem(), None);

    let _servidor = subir(&endereco.to_string()).await;
    assert!(conexao.lutar(caso(7)).await.is_ok());
}

#[tokio::test]
async fn servidor_mudo_esgota_o_prazo() {
    // Aceita a conexão no sistema operacional, mas ninguém responde.
    let mudo = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let conexao = conectar(mudo.local_addr().unwrap()).com_prazo(Duration::from_millis(100));

    assert_eq!(conexao.lutar(caso(7)).await.unwrap_err(), Erro::Prazo);
}

/// Como ao voltar do segundo plano: a conexão antiga não responde nem avisa que caiu.
#[tokio::test]
async fn conexao_que_morreu_calada_e_trocada_sem_novo_toque() {
    let (servidor, _servidor) = subir("127.0.0.1:0").await;
    let porta = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let endereco = porta.local_addr().unwrap();
    let calar = Arc::new(Notify::new());
    let avisado = Arc::clone(&calar);
    tokio::spawn(async move {
        loop {
            let (mut app, _) = porta.accept().await.unwrap();
            let mut destino = TcpStream::connect(servidor).await.unwrap();
            let calar = Arc::clone(&avisado);
            tokio::spawn(async move {
                tokio::select! {
                    _ = copy_bidirectional(&mut app, &mut destino) => {}
                    // Continua aberta, sem passar mais nada.
                    () = calar.notified() => std::future::pending().await,
                }
            });
        }
    });
    let conexao = conectar(endereco);
    conexao.lutar(caso(7)).await.unwrap();

    calar.notify_waiters();
    let luta = conexao.lutar(caso(42)).await.unwrap();

    assert_eq!(luta.chave, caso(42).chave.to_string());
}

#[tokio::test]
async fn endereco_errado_e_falha_de_configuracao() {
    for endereco in ["", "127.0.0.1:50051", "ftp://127.0.0.1"] {
        let erro = Conexao::nova(endereco, "0.1.0").unwrap_err();
        assert_eq!(erro.codigo(), "configuracao_invalida", "{endereco}: {erro}");
    }
    assert!(Conexao::nova("https://exemplo.invalid", "0.1.0").is_ok());
}
