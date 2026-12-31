//! O cliente de verdade contra o servidor mínimo da P1, pela rede.

use std::collections::HashMap;
use std::net::SocketAddr;
use std::sync::Arc;
use std::time::Duration;

use cliente_nucleo::{
    Acao, Celula, Conexao, Disparo, Erro, Escolha, Evento, ForcaDoTreino, Leitor, Luta,
    PedidoDeLuta, Plataforma, Resultado,
};
use serde::Deserialize;
use serde_json::{Value, json};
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
    Conexao::nova(&format!("http://{endereco}"), None, "0.1.0").unwrap()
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

#[derive(Deserialize)]
struct Gravada {
    ev: Vec<Value>,
}

fn numero_da_celula(celula: Celula) -> f64 {
    let [direita, cima, frente] = celula.do_centro();
    f64::from((2 - cima) * 35 + (frente + 3) * 5 + direita + 2)
}

/// Como no arquivo do motor de referência, com o nome que a contagem usa.
fn como_no_arquivo(evento: &Evento) -> (&'static str, Value) {
    let (p, i) = (evento.passo, evento.peca);
    match evento.acao {
        Acao::Avanco { celula } => ("m", json!([p, "m", i, numero_da_celula(celula)])),
        Acao::Tiro { alvo, disparo } => {
            let (nome, letra) = match disparo {
                Disparo::Laser => ("s de laser", "L"),
                Disparo::Missil => ("s de míssil", "M"),
                Disparo::Bomba => ("s de bomba", "B"),
                Disparo::Pulso => ("s de pulso", "T"),
            };
            (nome, json!([p, "s", i, alvo, letra]))
        }
        Acao::Dano { vida } => ("d", json!([p, "d", i, vida])),
        Acao::Conserto { vida } => ("h", json!([p, "h", i, vida])),
        Acao::Defletor { carga } => ("e", json!([p, "e", i, carga])),
        Acao::Queda => ("q", json!([p, "q", i])),
        Acao::Volta { vida, celula } => ("r", json!([p, "r", i, vida, numero_da_celula(celula)])),
        Acao::Destruicao { .. } => ("x", json!([p, "x", i])),
    }
}

/// O arquivo escreve 650 e o app guarda 650.0: aqui os dois são o mesmo número.
fn com_decimal(evento: &Value) -> Vec<Value> {
    let itens = evento.as_array().unwrap().iter();
    itens
        .map(|item| item.as_f64().map_or_else(|| item.clone(), Value::from))
        .collect()
}

#[tokio::test]
async fn cada_evento_das_200_lutas_e_lido_como_no_arquivo() {
    let (endereco, _servidor) = subir("127.0.0.1:0").await;
    let conexao = conectar(endereco);
    let gravadas =
        include_str!("../../../../../doc_dev/planejamento_inicial/motor/testes/casos_200.jsonl");
    let mut quantos: HashMap<&str, usize> = HashMap::new();

    for (numero, linha) in gravadas.lines().enumerate() {
        let gravada: Gravada = serde_json::from_str(linha).unwrap();
        let luta = conexao.lutar(caso(numero)).await.unwrap();

        assert_eq!(luta.eventos.len(), gravada.ev.len(), "caso {numero}");
        for (evento, esperado) in luta.eventos.iter().zip(&gravada.ev) {
            let (nome, lido) = como_no_arquivo(evento);
            assert_eq!(com_decimal(&lido), com_decimal(esperado), "caso {numero}");
            *quantos.entry(nome).or_default() += 1;
            if matches!(evento.acao, Acao::Defletor { .. }) {
                // A cena já começa com a bolha de quem tem defletor.
                assert!(luta.pecas[evento.peca].defletor > 0, "caso {numero}");
            }
        }
    }

    // Os 8 tipos, com o tiro separado por arma.
    println!("{quantos:?}");
    assert_eq!(quantos.len(), 11, "{quantos:?}");
}

#[tokio::test]
async fn chave_nova_traz_a_luta_de_12_pecas() {
    let (endereco, _servidor) = subir("127.0.0.1:0").await;
    let pedido = PedidoDeLuta {
        chave: Uuid::new_v4(),
        ..caso(0)
    };

    let luta = conectar(endereco).lutar(pedido).await.unwrap();

    assert_ne!(luta.id, pedido.chave.to_string());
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

    assert_eq!(luta.unwrap().rival.apelido, "Luta gravada 7");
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

    assert_eq!(luta.rival.apelido, "Luta gravada 42");
}

#[tokio::test]
async fn endereco_errado_e_falha_de_configuracao() {
    for endereco in ["", "127.0.0.1:50051", "ftp://127.0.0.1"] {
        let erro = Conexao::nova(endereco, None, "0.1.0").unwrap_err();
        assert_eq!(erro.codigo(), "configuracao_invalida", "{endereco}: {erro}");
    }
}

#[tokio::test]
async fn https_sem_a_autoridade_do_jogo_nem_abre() {
    for autoridade in [None, Some(""), Some("não é um certificado")] {
        let erro = Conexao::nova("https://exemplo.invalid", autoridade, "0.1.0").unwrap_err();
        assert_eq!(erro.codigo(), "configuracao_invalida", "{erro}");
    }
}

#[tokio::test]
async fn cria_a_conta_e_o_token_vai_nos_pedidos() {
    let (endereco, _servidor) = subir("127.0.0.1:0").await;
    let conexao = conectar(endereco);
    let sem_conta = conexao.ver_jogador().await.unwrap_err();
    assert_eq!(sem_conta.codigo(), "token_invalido");

    let token = conexao.criar_conta("Bia", Plataforma::Dev).await.unwrap();
    let conexao = conexao.com_token(&token).unwrap();

    let jogador = conexao.ver_jogador().await.unwrap();
    assert_eq!(jogador.apelido, "Luta gravada");
}
