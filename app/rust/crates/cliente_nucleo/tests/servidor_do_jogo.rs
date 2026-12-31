//! O cliente contra o servidor de verdade, com banco. No CI, o job `jogo no Godot` o sobe.

use std::time::Duration;

use cliente_nucleo::{
    Conexao, Escolha, ForcaDoTreino, Leitor, PedidoDeLuta, Plataforma, Resultado,
};
use uuid::Uuid;

fn pedido(escolha: Escolha) -> PedidoDeLuta {
    PedidoDeLuta {
        chave: Uuid::new_v4(),
        escolha,
    }
}

#[tokio::test]
#[ignore = "precisa do servidor api no ar, no endereço de SERVIDOR_DO_JOGO"]
async fn conta_nova_vence_a_licao_1_e_treina() {
    let endereco = std::env::var("SERVIDOR_DO_JOGO").unwrap();
    let autoridade = std::env::var("AUTORIDADE").ok();
    let conexao = Conexao::nova(&endereco, autoridade.as_deref(), "0.1.0").unwrap();
    let token = conexao
        .criar_conta("Eco do Núcleo", Plataforma::Dev)
        .await
        .unwrap();
    let conexao = conexao.com_token(&token).unwrap();
    let jogador = conexao.ver_jogador().await.unwrap();
    assert_eq!(jogador.apelido, "Eco do Núcleo");

    let licao = Escolha::Licao { licao: 1, opcao: 1 };
    let vencida = conexao.lutar(pedido(licao)).await.unwrap();
    assert_eq!(vencida.resultado, Resultado::Vitoria);

    // Uma luta por segundo por conta.
    tokio::time::sleep(Duration::from_millis(1100)).await;
    let treino = pedido(Escolha::Treino(ForcaDoTreino::Parecido));
    let luta = conexao.lutar(treino).await.unwrap();
    let repetida = conexao.lutar(treino).await.unwrap();

    assert_ne!(luta.id, treino.chave.to_string());
    assert_eq!(repetida, luta);
    let mut leitor = Leitor::novo(luta);
    assert!(!leitor.pular().is_empty());
    assert!(leitor.terminou());
}
