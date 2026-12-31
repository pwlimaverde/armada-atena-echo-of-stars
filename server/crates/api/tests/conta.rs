//! Conta, token e consulta do próprio jogador, pelo cliente que o app usa.

mod comum;

use std::time::{Duration, SystemTime, UNIX_EPOCH};

use api::regras::Regras;
use api::servidor::Opcoes;
use api::versao::Versao;
use contrato::v1::jogo_client::JogoClient;
use contrato::v1::{
    AlterarEuPedido, CriarContaPedido, Formacao, NaveMontada, Plataforma, VerEuPedido,
};
use sqlx::PgPool;
use tonic::transport::Channel;
use tonic::{Code, Request, Status};

type Cliente = JogoClient<Channel>;

async fn conectar(banco: &PgPool, opcoes: Opcoes) -> Cliente {
    let endereco = comum::subir(banco.clone(), opcoes).await;
    JogoClient::connect(format!("http://{endereco}"))
        .await
        .unwrap()
}

fn com_token<T>(mensagem: T, token: &str) -> Request<T> {
    let mut pedido = versionado(mensagem);
    let valor = format!("Bearer {token}").parse().unwrap();
    pedido.metadata_mut().insert("authorization", valor);
    pedido
}

fn versionado<T>(mensagem: T) -> Request<T> {
    let mut pedido = Request::new(mensagem);
    pedido
        .metadata_mut()
        .insert("x-versao", "1.2.3".parse().unwrap());
    pedido
}

fn conta(apelido: &str) -> Request<CriarContaPedido> {
    versionado(CriarContaPedido {
        apelido: apelido.to_owned(),
        plataforma: Plataforma::Dev.into(),
    })
}

async fn criar(cliente: &mut Cliente, apelido: &str) -> String {
    let resposta = cliente.criar_conta(conta(apelido)).await.unwrap();
    resposta.into_inner().token
}

#[track_caller]
fn conferir_recusa(status: &Status, codigo: Code, erro: &str) {
    let curto = status.metadata().get("erro").unwrap().to_str().unwrap();
    assert_eq!((status.code(), curto), (codigo, erro), "{status:?}");
}

async fn jogadores(banco: &PgPool) -> i64 {
    sqlx::query_scalar!(r#"SELECT count(*) AS "total!" FROM jogador"#)
        .fetch_one(banco)
        .await
        .unwrap()
}

#[sqlx::test(migrator = "api::banco::MIGRADOR")]
async fn conta_nova_consulta_o_estado_inicial(banco: PgPool) {
    let mut cliente = conectar(&banco, Opcoes::default()).await;
    let token = criar(&mut cliente, "  Bia  Cometa ").await;

    let resposta = cliente.ver_eu(com_token(VerEuPedido {}, &token)).await;

    let eu = resposta.unwrap().into_inner();
    assert_eq!(eu.apelido, "Bia Cometa");
    assert_eq!((eu.nivel, eu.xp, eu.moedas), (1, 0, 40));
    assert_eq!(eu.lutas_restantes, 10);
    assert_eq!(
        (eu.tema.as_str(), eu.temas),
        ("neb", vec!["neb".to_owned()])
    );
    let modelos: Vec<_> = eu
        .modelos
        .iter()
        .map(|m| (m.peca.as_str(), m.nivel, m.atributos.as_str()))
        .collect();
    assert_eq!(
        modelos,
        [
            ("al", 1, ""),
            ("br", 1, ""),
            ("fc", 1, "L"),
            ("m", 1, ""),
            ("sa", 1, "B"),
            ("si", 1, "M"),
        ]
    );
    let nave = |peca: &str, quadrante: &str, defletor| NaveMontada {
        peca: peca.to_owned(),
        quadrante: quadrante.to_owned(),
        defletor,
    };
    assert_eq!(
        eu.formacoes,
        [Formacao {
            rank: 0,
            vaga: 1,
            ativa: true,
            naves: vec![nave("fc", "C1T", true), nave("sa", "I3T", false)],
            modulos: vec!["al".to_owned(), "br".to_owned()],
        }]
    );
}

#[sqlx::test(migrator = "api::banco::MIGRADOR")]
async fn moedas_iniciais_tem_movimento_e_o_token_nao_fica_no_banco(banco: PgPool) {
    let mut cliente = conectar(&banco, Opcoes::default()).await;
    let token = criar(&mut cliente, "Cometa").await;

    let linha = sqlx::query!(
        r#"SELECT j.moedas, (SELECT sum(valor)::integer FROM movimento_moedas) AS "soma!",
                  encode(s.token_hash, 'hex') AS "guardado!",
                  encode(sha256(decode($1, 'hex')), 'hex') AS "esperado!"
           FROM jogador j JOIN sessao s ON s.jogador_id = j.id"#,
        token
    )
    .fetch_one(&banco)
    .await
    .unwrap();

    assert_eq!((linha.moedas, linha.soma), (40, 40));
    assert_eq!(linha.guardado, linha.esperado);
    assert_ne!(linha.guardado, token);
}

#[sqlx::test(migrator = "api::banco::MIGRADOR")]
async fn apelido_em_uso_e_recusado_mesmo_em_pedidos_simultaneos(banco: PgPool) {
    let cliente = conectar(&banco, Opcoes::default()).await;
    let (mut a, mut b, mut c) = (cliente.clone(), cliente.clone(), cliente);

    let respostas = tokio::join!(
        a.criar_conta(conta("Cometa")),
        b.criar_conta(conta("COMETA")),
        c.criar_conta(conta("cometa")),
    );

    let respostas = [respostas.0, respostas.1, respostas.2];
    let recusas: Vec<_> = respostas.iter().filter_map(|r| r.as_ref().err()).collect();
    assert_eq!(recusas.len(), 2);
    for recusa in recusas {
        conferir_recusa(recusa, Code::AlreadyExists, "apelido_em_uso");
    }
    assert_eq!(jogadores(&banco).await, 1);
}

#[sqlx::test(migrator = "api::banco::MIGRADOR")]
async fn pedido_de_conta_malformado_nao_cria_nada(banco: PgPool) {
    let mut cliente = conectar(&banco, Opcoes::default()).await;

    let curto = cliente.criar_conta(conta("ab")).await.unwrap_err();
    conferir_recusa(&curto, Code::InvalidArgument, "apelido_invalido");

    let sem_plataforma = versionado(CriarContaPedido {
        apelido: "Cometa".to_owned(),
        plataforma: 0,
    });
    let status = cliente.criar_conta(sem_plataforma).await.unwrap_err();
    conferir_recusa(&status, Code::InvalidArgument, "plataforma_invalida");

    assert_eq!(jogadores(&banco).await, 0);
}

#[sqlx::test(migrator = "api::banco::MIGRADOR")]
async fn sem_token_valido_nao_consulta_nem_altera(banco: PgPool) {
    let mut cliente = conectar(&banco, Opcoes::default()).await;
    criar(&mut cliente, "Cometa").await;

    for pedido in [
        versionado(VerEuPedido {}),
        com_token(VerEuPedido {}, "abc"),
        com_token(VerEuPedido {}, &"0".repeat(64)),
    ] {
        let status = cliente.ver_eu(pedido).await.unwrap_err();
        conferir_recusa(&status, Code::Unauthenticated, "token_invalido");
    }
    let troca = AlterarEuPedido {
        apelido: Some("Outro".to_owned()),
        tema: None,
    };
    let status = cliente.alterar_eu(versionado(troca)).await.unwrap_err();
    conferir_recusa(&status, Code::Unauthenticated, "token_invalido");
}

#[sqlx::test(migrator = "api::banco::MIGRADOR")]
async fn versao_ausente_ou_antiga_e_recusada(banco: PgPool) {
    let minima = |texto| Opcoes {
        versao_minima: Versao::ler(texto).unwrap(),
        ..Opcoes::default()
    };
    let mut igual = conectar(&banco, minima("1.2.3")).await;
    let mut acima = conectar(&banco, minima("1.2.4")).await;

    let status = igual
        .ver_eu(Request::new(VerEuPedido {}))
        .await
        .unwrap_err();
    conferir_recusa(&status, Code::InvalidArgument, "versao_invalida");

    let token = criar(&mut igual, "Cometa").await;
    let status = acima.criar_conta(conta("Nova")).await.unwrap_err();
    conferir_recusa(&status, Code::FailedPrecondition, "versao_antiga");
    let status = acima
        .ver_eu(com_token(VerEuPedido {}, &token))
        .await
        .unwrap_err();
    conferir_recusa(&status, Code::FailedPrecondition, "versao_antiga");
}

#[sqlx::test(migrator = "api::banco::MIGRADOR")]
async fn pedido_61_da_conta_no_minuto_e_recusado_sem_afetar_outra(banco: PgPool) {
    let mut cliente = conectar(&banco, Opcoes::default()).await;
    let token = criar(&mut cliente, "Cometa").await;
    let outra = criar(&mut cliente, "Quasar").await;
    for _ in 0..60 {
        cliente
            .ver_eu(com_token(VerEuPedido {}, &token))
            .await
            .unwrap();
    }

    let status = cliente
        .ver_eu(com_token(VerEuPedido {}, &token))
        .await
        .unwrap_err();

    conferir_recusa(&status, Code::ResourceExhausted, "pedidos_demais");
    let eu = cliente.ver_eu(com_token(VerEuPedido {}, &outra)).await;
    assert_eq!(eu.unwrap().into_inner().apelido, "Quasar");
}

fn conta_de(apelido: &str, encaminhado: &str) -> Request<CriarContaPedido> {
    let mut pedido = conta(apelido);
    pedido
        .metadata_mut()
        .insert("x-forwarded-for", encaminhado.parse().unwrap());
    pedido
}

#[sqlx::test(migrator = "api::banco::MIGRADOR")]
async fn sexta_conta_do_endereco_no_dia_e_recusada(banco: PgPool) {
    let mut cliente = conectar(&banco, Opcoes::default()).await;
    for i in 0..5 {
        criar(&mut cliente, &format!("Cometa {i}")).await;
        // A recusa não gasta vaga.
        cliente.criar_conta(conta("Cometa 0")).await.unwrap_err();
    }

    // Sem proxy, o endereço que o jogador diz ter não vale.
    let status = cliente
        .criar_conta(conta_de("Cometa 5", "192.0.2.9"))
        .await
        .unwrap_err();

    conferir_recusa(&status, Code::ResourceExhausted, "contas_demais");
    assert_eq!(jogadores(&banco).await, 5);
}

#[sqlx::test(migrator = "api::banco::MIGRADOR")]
async fn atras_do_proxy_conta_o_ultimo_endereco_encaminhado(banco: PgPool) {
    let opcoes = Opcoes {
        atras_de_proxy: true,
        ..Opcoes::default()
    };
    let mut cliente = conectar(&banco, opcoes).await;
    for i in 0..5 {
        // O começo muda a cada pedido, como faria quem tenta enganar o limite.
        let pedido = conta_de(
            &format!("Cometa {i}"),
            &format!("198.51.100.{i}, 192.0.2.1"),
        );
        cliente.criar_conta(pedido).await.unwrap();
    }

    let status = cliente
        .criar_conta(conta_de("Cometa 5", "198.51.100.9, 192.0.2.1"))
        .await
        .unwrap_err();
    conferir_recusa(&status, Code::ResourceExhausted, "contas_demais");

    cliente
        .criar_conta(conta_de("Cometa 6", "192.0.2.2"))
        .await
        .unwrap();
}

#[sqlx::test(migrator = "api::banco::MIGRADOR")]
async fn mensagem_grande_demais_e_recusada(banco: PgPool) {
    let mut cliente = conectar(&banco, Opcoes::default()).await;

    let status = cliente
        .criar_conta(conta(&"a".repeat(17 * 1024)))
        .await
        .unwrap_err();

    assert_eq!(status.code(), Code::OutOfRange, "{status:?}");
}

#[sqlx::test(migrator = "api::banco::MIGRADOR")]
async fn pedido_que_passa_do_prazo_termina_sem_criar_conta(banco: PgPool) {
    let opcoes = Opcoes {
        prazo: Duration::from_millis(300),
        ..Opcoes::default()
    };
    let mut cliente = conectar(&banco, opcoes).await;
    let mut trava = banco.begin().await.unwrap();
    sqlx::query("LOCK TABLE sessao IN ACCESS EXCLUSIVE MODE")
        .execute(&mut *trava)
        .await
        .unwrap();

    let status = cliente.criar_conta(conta("Cometa")).await.unwrap_err();

    conferir_recusa(&status, Code::DeadlineExceeded, "prazo_esgotado");
    trava.rollback().await.unwrap();
    assert_eq!(jogadores(&banco).await, 0);
}

#[sqlx::test(migrator = "api::banco::MIGRADOR")]
async fn troca_de_apelido_e_tema_muda_so_o_proprio_jogador(banco: PgPool) {
    let mut cliente = conectar(&banco, Opcoes::default()).await;
    let token = criar(&mut cliente, "Cometa").await;
    let outra = criar(&mut cliente, "Quasar").await;
    let trocar = |apelido: Option<&str>, tema: Option<&str>| {
        let troca = AlterarEuPedido {
            apelido: apelido.map(str::to_owned),
            tema: tema.map(str::to_owned),
        };
        com_token(troca, &token)
    };

    // Só mudar a caixa do próprio apelido não é conflito.
    let eu = cliente.alterar_eu(trocar(Some("COMETA"), None)).await;
    assert_eq!(eu.unwrap().into_inner().apelido, "COMETA");

    for (pedido, codigo, erro) in [
        (
            trocar(None, None),
            Code::InvalidArgument,
            "nada_para_alterar",
        ),
        (
            trocar(Some("a"), None),
            Code::InvalidArgument,
            "apelido_invalido",
        ),
        (
            trocar(Some("quasar"), None),
            Code::AlreadyExists,
            "apelido_em_uso",
        ),
        // O apelido é válido, mas o pedido inteiro cai com o tema.
        (
            trocar(Some("Pulsar"), Some("cin")),
            Code::FailedPrecondition,
            "tema_nao_liberado",
        ),
    ] {
        let status = cliente.alterar_eu(pedido).await.unwrap_err();
        conferir_recusa(&status, codigo, erro);
    }

    // Compra paga libera; compra pendente, não.
    sqlx::query!(
        "INSERT INTO compra (jogador_id, loja, comprovante, item, estado)
         SELECT id, 'steam', item, item, estado FROM jogador,
                (VALUES ('cin', 'paga'), ('rui', 'pendente')) AS c (item, estado)
         WHERE apelido = 'COMETA'"
    )
    .execute(&banco)
    .await
    .unwrap();
    let eu = cliente.alterar_eu(trocar(None, Some("cin"))).await.unwrap();
    let eu = eu.into_inner();
    assert_eq!((eu.apelido.as_str(), eu.tema.as_str()), ("COMETA", "cin"));
    assert_eq!(eu.temas, ["neb", "cin"]);
    let status = cliente.alterar_eu(trocar(None, Some("rui"))).await;
    conferir_recusa(
        &status.unwrap_err(),
        Code::FailedPrecondition,
        "tema_nao_liberado",
    );

    let eu = cliente.ver_eu(com_token(VerEuPedido {}, &outra)).await;
    let eu = eu.unwrap().into_inner();
    assert_eq!((eu.apelido.as_str(), eu.tema.as_str()), ("Quasar", "neb"));
}

#[sqlx::test(migrator = "api::banco::MIGRADOR")]
async fn lutas_restantes_viram_a_meia_noite_de_brasilia(banco: PgPool) {
    let id = sqlx::query_scalar!("INSERT INTO jogador (apelido) VALUES ('Cometa') RETURNING id")
        .fetch_one(&banco)
        .await
        .unwrap();
    sqlx::query!("INSERT INTO motor_versao (versao, constantes) VALUES (1, '{}')")
        .execute(&banco)
        .await
        .unwrap();
    // 11 com prêmio no dia 30, para conferir que não fica negativo; 3 no dia 31, e 1 de treino.
    sqlx::query!(
        "INSERT INTO batalha (tipo, chave, atacante_id, nivel, time_a, time_b, motor, resultado, passos, dia)
         SELECT tipo, gen_random_uuid(), $1, 1, '[]', '[]', 1, 0, 1, dia
         FROM (VALUES ('premio', DATE '2026-12-30', 11), ('premio', DATE '2026-12-31', 3),
                      ('treino', DATE '2026-12-31', 1)) AS l (tipo, dia, vezes),
              generate_series(1, vezes)",
        id
    )
    .execute(&banco)
    .await
    .unwrap();
    let regras = Regras::embutidas().unwrap();
    // 31/12/2026 às 3h em UTC, que é meia-noite em Brasília.
    let virada = UNIX_EPOCH + Duration::from_secs(1_798_686_000);
    let restantes = async |agora: SystemTime| {
        let eu = api::eu::ver(&banco, &regras, id, agora).await.unwrap();
        eu.lutas_restantes
    };

    assert_eq!(restantes(virada - Duration::from_secs(1)).await, 0);
    assert_eq!(restantes(virada).await, 7);
}

#[sqlx::test(migrator = "api::banco::MIGRADOR")]
async fn conta_suspensa_e_recusada_em_todo_metodo_autenticado(banco: PgPool) {
    let mut cliente = conectar(&banco, Opcoes::default()).await;
    let token = criar(&mut cliente, "Cometa").await;
    let outra = criar(&mut cliente, "Quasar").await;
    sqlx::query!("UPDATE jogador SET situacao = 'suspenso' WHERE apelido = 'Cometa'")
        .execute(&banco)
        .await
        .unwrap();

    let ver = cliente.ver_eu(com_token(VerEuPedido {}, &token)).await;
    conferir_recusa(&ver.unwrap_err(), Code::PermissionDenied, "conta_suspensa");
    let troca = AlterarEuPedido {
        apelido: Some("Pulsar".to_owned()),
        tema: None,
    };
    let alterar = cliente.alterar_eu(com_token(troca, &token)).await;
    conferir_recusa(
        &alterar.unwrap_err(),
        Code::PermissionDenied,
        "conta_suspensa",
    );

    let pulsar =
        sqlx::query_scalar!(r#"SELECT count(*) AS "total!" FROM jogador WHERE apelido = 'Pulsar'"#);
    assert_eq!(pulsar.fetch_one(&banco).await.unwrap(), 0);
    cliente
        .ver_eu(com_token(VerEuPedido {}, &outra))
        .await
        .unwrap();
}

#[sqlx::test(migrator = "api::banco::MIGRADOR")]
async fn token_invalido_repetido_nao_bloqueia_o_endereco(banco: PgPool) {
    let mut cliente = conectar(&banco, Opcoes::default()).await;
    let token = criar(&mut cliente, "Cometa").await;

    for _ in 0..70 {
        let status = cliente.ver_eu(com_token(VerEuPedido {}, "abc")).await;
        conferir_recusa(
            &status.unwrap_err(),
            Code::Unauthenticated,
            "token_invalido",
        );
    }

    cliente
        .ver_eu(com_token(VerEuPedido {}, &token))
        .await
        .unwrap();
}

#[sqlx::test(migrator = "api::banco::MIGRADOR")]
async fn uso_so_e_gravado_depois_de_uma_hora(banco: PgPool) {
    let mut cliente = conectar(&banco, Opcoes::default()).await;
    let token = criar(&mut cliente, "Cometa").await;

    for (minutos, grava) in [(59, false), (61, true)] {
        sqlx::query!(
            "WITH s AS (UPDATE sessao SET usada_em = now() - make_interval(mins => $1))
             UPDATE jogador SET visto_em = now() - make_interval(mins => $1)",
            minutos
        )
        .execute(&banco)
        .await
        .unwrap();

        cliente
            .ver_eu(com_token(VerEuPedido {}, &token))
            .await
            .unwrap();

        let uso = sqlx::query!(
            r#"SELECT usada_em > now() - interval '1 minute' AS "usada!",
                      visto_em > now() - interval '1 minute' AS "visto!"
               FROM sessao JOIN jogador ON jogador.id = jogador_id"#
        )
        .fetch_one(&banco)
        .await
        .unwrap();
        assert_eq!((uso.usada, uso.visto), (grava, grava), "{minutos} minutos");
    }
}
