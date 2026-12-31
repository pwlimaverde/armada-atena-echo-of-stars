//! O cliente contra o servidor de verdade, com banco. No CI, o job `jogo no Godot` o sobe.

use cliente_nucleo::{
    Conexao, Erro, ErroDeMontagem, Escolha, Evolucao, ForcaDoTreino, Leitor, Luta, MotivoDoRival,
    Mudanca, Oficina, PedidoDeLuta, Plataforma, Recusa, Resultado, Vaga,
};
use uuid::Uuid;

fn pedido(escolha: Escolha) -> PedidoDeLuta {
    PedidoDeLuta {
        chave: Uuid::new_v4(),
        escolha,
    }
}

async fn conta_nova(apelido: &str) -> Conexao {
    let endereco = std::env::var("SERVIDOR_DO_JOGO").unwrap();
    let autoridade = std::env::var("AUTORIDADE").ok();
    let conexao = Conexao::nova(&endereco, autoridade.as_deref(), "0.1.0").unwrap();
    let token = conexao.criar_conta(apelido, Plataforma::Dev).await.unwrap();
    conexao.com_token(&token).unwrap()
}

fn codigo_do_servidor<T>(resposta: Result<T, Erro>) -> String {
    match resposta {
        Err(Erro::Recusado { codigo, .. }) => codigo,
        Err(erro) => panic!("{erro}"),
        Ok(_) => "aceita".to_owned(),
    }
}

/// RF02: o que a montagem deixa fazer, o servidor guarda igual, e a luta usa.
#[tokio::test]
#[ignore = "precisa do servidor api no ar, no endereço de SERVIDOR_DO_JOGO"]
async fn formacao_montada_no_app_e_salva_e_ativada() {
    let conexao = conta_nova("Oficina Um").await;
    let mut oficina = Oficina::nova(conexao.ver_jogador().await.unwrap()).unwrap();
    let vaga = Vaga { rank: 0, numero: 2 };
    assert!(oficina.abrir(vaga));
    for (nave, quadrante) in [("si", "S1F"), ("fc", "C3M")] {
        oficina.escolher(nave);
        oficina.tocar(quadrante).unwrap();
    }
    oficina.trocar_defletor("si").unwrap();
    oficina.acoplar("br").unwrap();
    oficina.acoplar("br").unwrap();
    let montada = oficina.formacao().clone();

    let salvo = conexao.salvar_formacao(vaga, &montada).await.unwrap();
    oficina.atualizar(salvo);
    assert!(!oficina.mudou());
    assert_eq!(oficina.ativa(), Some(1));

    oficina.atualizar(conexao.ativar_formacao(vaga).await.unwrap());
    assert_eq!(oficina.ativa(), Some(2));
    let antes = conexao.ver_jogador().await.unwrap();
    let de_novo = Oficina::nova(antes.clone()).unwrap();
    assert_eq!(de_novo.vaga(), vaga);
    assert_eq!(*de_novo.formacao(), montada);

    // RF20, na mesma conta: as duas formações lutam, sem prêmio e sem gastar luta do dia.
    let provas = Escolha::Provas {
        rank: 0,
        vaga: 1,
        rival: 2,
    };
    let luta = conexao.lutar(pedido(provas)).await.unwrap();
    let trocada = pedido(provas.com_lados_trocados());
    let trocada = conexao.lutar(trocada).await.unwrap();
    let do_outro_lado = |luta: &Luta| luta.provas.unwrap().trocada;
    assert_eq!(do_outro_lado(&luta), trocada.resultado);
    assert_eq!(do_outro_lado(&trocada), luta.resultado);
    let naves = luta.frota_do_rival.iter().map(|nave| nave.peca.as_str());
    assert_eq!(naves.collect::<Vec<_>>(), ["si", "fc"]);
    let chave = |chave: &str| chave.to_owned();
    assert_eq!(luta.texto_do_premio(&chave), "RESULTADO_SEM_PREMIO");
    assert!(!luta.da_arena && !luta.frase(&chave).is_empty());
    let vaga_vazia = pedido(Escolha::Provas {
        rank: 0,
        vaga: 1,
        rival: 3,
    });
    let recusada = conexao.lutar(vaga_vazia).await;
    assert_eq!(codigo_do_servidor(recusada), "vaga_vazia");
    assert_eq!(conexao.ver_jogador().await.unwrap(), antes);
}

/// RF03: a formação que a tela recusa vai ao servidor do jeito que ficaria, e ele a
/// recusa pelo mesmo motivo.
#[tokio::test]
#[ignore = "precisa do servidor api no ar, no endereço de SERVIDOR_DO_JOGO"]
async fn servidor_recusa_a_mesma_formacao_que_a_montagem() {
    let conexao = conta_nova("Oficina Dois").await;
    let inicial = Oficina::nova(conexao.ver_jogador().await.unwrap()).unwrap();
    let vaga = inicial.vaga();
    let na_vaga = |oficina: &mut Oficina, nave: &str, quadrante: &str| {
        oficina.escolher(nave);
        oficina.tocar(quadrante)
    };

    let mut recusas: Vec<(&str, Box<Recusa>)> = Vec::new();
    let mut oficina = inicial.clone();
    let recusa = na_vaga(&mut oficina, "si", "S1F").unwrap_err();
    recusas.push(("naves_demais", recusa));
    let mut oficina = inicial.clone();
    let recusa = na_vaga(&mut oficina, "fc", "C2T").unwrap_err();
    recusas.push(("quadrante_da_nave_mae", recusa));
    let mut oficina = inicial.clone();
    let recusa = na_vaga(&mut oficina, "fc", "I3T").unwrap_err();
    recusas.push(("quadrante_repetido", recusa));
    let mut oficina = inicial.clone();
    recusas.push(("encaixes_demais", oficina.acoplar("br").unwrap_err()));
    oficina.desacoplar("al");
    let recusa = oficina.acoplar("ha").unwrap_err();
    recusas.push(("peca_nao_liberada", recusa));
    oficina.acoplar("br").unwrap();
    recusas.push(("modulos_demais", oficina.acoplar("br").unwrap_err()));

    for (codigo, recusa) in recusas {
        assert_eq!(recusa.erro.codigo(), codigo);
        let resposta = conexao.salvar_formacao(vaga, &recusa.formacao).await;
        assert_eq!(codigo_do_servidor(resposta), codigo);
    }

    // Com nave faltando, os dois deixam salvar, e os dois não deixam usar na luta.
    let mut oficina = inicial.clone();
    oficina.escolher("sa");
    oficina.tirar_escolhida();
    let falta = oficina.conferir_para_lutar().unwrap_err();
    assert!(matches!(falta, ErroDeMontagem::NavesFaltando { .. }));
    let outra = Vaga { rank: 0, numero: 3 };
    let salva = conexao.salvar_formacao(outra, oficina.formacao()).await;
    assert_eq!(codigo_do_servidor(salva), "aceita");
    let ativada = conexao.ativar_formacao(outra).await;
    assert_eq!(codigo_do_servidor(ativada), falta.codigo());

    let depois = Oficina::nova(conexao.ver_jogador().await.unwrap()).unwrap();
    assert_eq!(depois.formacao(), inicial.formacao());
}

/// RF04: com saldo para uma vez só, uma segunda cobrança seria recusada. RF05: trocar não
/// cobra, e o que a tela recusa o servidor também recusa, pelo mesmo motivo.
#[tokio::test]
#[ignore = "precisa do servidor api no ar, no endereço de SERVIDOR_DO_JOGO"]
async fn liberar_duas_vezes_cobra_uma_e_trocar_e_gratis() {
    let conexao = conta_nova("Hangar Um").await;
    let mut evolucao = Evolucao::nova(conexao.ver_jogador().await.unwrap()).unwrap();
    assert!(evolucao.escolher("fi"));
    let antes = evolucao.jogador().moedas;
    let custo = evolucao.custo_de("fi").unwrap();
    assert!(antes < custo * 2, "o saldo paga duas vezes");
    let compra = evolucao.compra().unwrap();

    let (um, dois) = tokio::join!(conexao.evoluir(&compra), conexao.evoluir(&compra));
    um.unwrap();
    dois.unwrap();
    // Como o app faz quando a resposta se perde.
    evolucao.atualizar(conexao.evoluir(&compra).await.unwrap());

    assert_eq!(evolucao.jogador().moedas, antes - custo);
    assert_eq!((evolucao.nivel(), evolucao.atributos()), (1, "L"));

    // RF05, na mesma conta: o servidor só aceita 5 contas por dia deste endereço.
    assert!(evolucao.escolher("fc"));
    let antes = evolucao.jogador().moedas;

    let troca = evolucao.troca(0, "B").unwrap().unwrap();
    evolucao.atualizar(conexao.evoluir(&troca).await.unwrap());
    assert_eq!(
        (evolucao.atributos(), evolucao.jogador().moedas),
        ("B", antes)
    );

    let sem_arma = Mudanca::Trocar {
        peca: "fc".to_owned(),
        atributos: "b".to_owned(),
    };
    let subir = |atributo: &str| Mudanca::Subir {
        peca: "fc".to_owned(),
        nivel: 2,
        atributo: atributo.to_owned(),
    };
    let sem_atributo = evolucao.compra().unwrap_err();
    evolucao.escolher_atributo("l").unwrap();
    let recusas = [
        (evolucao.troca(0, "b").unwrap_err(), sem_arma),
        (sem_atributo, subir("")),
        (evolucao.escolher_atributo("B").unwrap_err(), subir("B")),
        (evolucao.compra().unwrap_err(), subir("l")),
    ];
    for (erro, mudanca) in recusas {
        let resposta = conexao.evoluir(&mudanca).await;
        assert_eq!(codigo_do_servidor(resposta), erro.codigo());
    }
    let depois = Evolucao::nova(conexao.ver_jogador().await.unwrap()).unwrap();
    assert_eq!(depois.jogador().modelos, evolucao.jogador().modelos);
    assert_eq!(depois.jogador().moedas, antes);
}

#[tokio::test]
#[ignore = "precisa do servidor api no ar, no endereço de SERVIDOR_DO_JOGO"]
async fn conta_nova_vence_a_licao_1_e_treina() {
    let conexao = conta_nova("Eco do Núcleo").await;
    let jogador = conexao.ver_jogador().await.unwrap();
    assert_eq!(jogador.apelido, "Eco do Núcleo");

    let licao = Escolha::Licao { licao: 1, opcao: 1 };
    let vencida = conexao.lutar(pedido(licao)).await.unwrap();
    assert_eq!(vencida.resultado, Resultado::Vitoria);

    // O servidor aceita uma luta por segundo por conta. Quem espera é a conexão.
    let treino = pedido(Escolha::Treino(ForcaDoTreino::Parecido));
    let luta = conexao.lutar(treino).await.unwrap();
    let repetida = conexao.lutar(treino).await.unwrap();

    // RF31: as três forças, sem prêmio e sem gastar luta do dia, que a Arena conta abaixo.
    let facil = pedido(Escolha::Treino(ForcaDoTreino::Facil));
    let facil = conexao.lutar(facil).await.unwrap();
    let dificil = pedido(Escolha::Treino(ForcaDoTreino::Dificil));
    let dificil = conexao.lutar(dificil).await.unwrap();
    // Com todas as peças no nível 1, o Fácil não tem para onde descer.
    assert!(facil.rival.nivel_medio <= luta.rival.nivel_medio);
    assert!(luta.rival.nivel_medio < dificil.rival.nivel_medio);
    for treino in [&facil, &luta, &dificil] {
        assert_eq!(treino.rival.motivo, Some(MotivoDoRival::Computador));
        assert_eq!(treino.resumo.lutas_restantes, Some(10));
        let premio = treino.texto_do_premio(&|chave| chave.to_owned());
        assert_eq!(premio, "RESULTADO_SEM_PREMIO");
    }

    // Na Arena, a luta chega com o motivo do rival, o prêmio e o resumo.
    let da_arena = conexao.lutar(pedido(Escolha::Arena)).await.unwrap();
    assert!(da_arena.da_arena && !luta.da_arena);
    assert_eq!(da_arena.rival.motivo, Some(MotivoDoRival::Computador));
    assert_eq!(da_arena.resumo.lutas_restantes, Some(9));
    let chave = |chave: &str| chave.to_owned();
    assert!(!da_arena.frase(&chave).is_empty());
    assert_eq!(da_arena.tabela_dos_numeros(&chave).len(), 24);
    assert_eq!(da_arena.texto_do_premio(&chave), "RESULTADO_PREMIO");
    assert!(!da_arena.frota_do_rival.is_empty());

    assert_ne!(luta.id, treino.chave.to_string());
    assert_eq!(repetida, luta);
    let mut leitor = Leitor::novo(luta);
    assert!(!leitor.pular().is_empty());
    assert!(leitor.terminou());

    // RF15: o código leva a mesma conta a outro aparelho, uma vez, e este segue conectado.
    let codigo = conexao.criar_codigo().await.unwrap();
    assert_eq!(codigo.validade.as_secs(), 600);
    let digitado = codigo.em_grupos().to_lowercase();
    let token = conexao
        .entrar_com_codigo(&digitado, Plataforma::Dev)
        .await
        .unwrap();
    let outro = conexao.clone().com_token(&token).unwrap();
    assert_eq!(
        outro.ver_jogador().await.unwrap(),
        conexao.ver_jogador().await.unwrap()
    );
    let de_novo = conexao.entrar_com_codigo(&digitado, Plataforma::Dev).await;
    assert_eq!(codigo_do_servidor(de_novo), "codigo_invalido");
    let curto = conexao.entrar_com_codigo("abc", Plataforma::Dev).await;
    assert_eq!(codigo_do_servidor(curto), "codigo_malformado");
}
