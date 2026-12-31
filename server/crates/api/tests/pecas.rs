//! Liberar, subir e trocar atributos, pelo cliente que o app usa.

#[path = "comum/cliente.rs"]
mod cliente;
mod comum;

use api::servidor::Opcoes;
use cliente::{Cliente, com_token, conectar, conferir_recusa, criar, versionado};
use contrato::v1::{
    Eu, LiberarModeloPedido, SubirModeloPedido, TrocarAtributosPedido, VerEuPedido,
};
use sqlx::PgPool;
use tokio::task::JoinSet;
use tonic::{Code, Status};

async fn liberar(cliente: &mut Cliente, token: &str, peca: &str) -> Result<Eu, Status> {
    let pedido = LiberarModeloPedido {
        peca: peca.to_owned(),
    };
    let resposta = cliente.liberar_modelo(com_token(pedido, token)).await?;
    Ok(resposta.into_inner())
}

async fn subir(
    cliente: &mut Cliente,
    token: &str,
    (peca, nivel, atributo): (&str, i32, &str),
) -> Result<Eu, Status> {
    let pedido = SubirModeloPedido {
        peca: peca.to_owned(),
        nivel,
        atributo: atributo.to_owned(),
    };
    let resposta = cliente.subir_modelo(com_token(pedido, token)).await?;
    Ok(resposta.into_inner())
}

async fn trocar(
    cliente: &mut Cliente,
    token: &str,
    peca: &str,
    atributos: &str,
) -> Result<Eu, Status> {
    let pedido = TrocarAtributosPedido {
        peca: peca.to_owned(),
        atributos: atributos.to_owned(),
    };
    let resposta = cliente.trocar_atributos(com_token(pedido, token)).await?;
    Ok(resposta.into_inner())
}

async fn ver(cliente: &mut Cliente, token: &str) -> Eu {
    let resposta = cliente.ver_eu(com_token(VerEuPedido {}, token)).await;
    resposta.unwrap().into_inner()
}

/// Nível e atributos da peça.
fn modelo<'a>(eu: &'a Eu, peca: &str) -> Option<(i32, &'a str)> {
    let achado = eu.modelos.iter().find(|modelo| modelo.peca == peca)?;
    Some((achado.nivel, &achado.atributos))
}

/// Dá moedas a todos, com o movimento.
async fn dar_moedas(banco: &PgPool, valor: i32) {
    sqlx::query!(
        "WITH dadas AS (UPDATE jogador SET moedas = moedas + $1 RETURNING id)
         INSERT INTO movimento_moedas (jogador_id, valor, motivo, referencia)
         SELECT id, $1, 'correcao', 'teste' FROM dadas",
        valor
    )
    .execute(banco)
    .await
    .unwrap();
}

/// Os gastos na ordem, depois de conferir que os movimentos somam o saldo.
async fn gastos(banco: &PgPool) -> Vec<(String, String, i32)> {
    let diferentes = sqlx::query_scalar!(
        r#"SELECT count(*) AS "total!" FROM jogador j
           WHERE moedas <> (SELECT sum(valor) FROM movimento_moedas WHERE jogador_id = j.id)"#
    )
    .fetch_one(banco)
    .await
    .unwrap();
    assert_eq!(diferentes, 0, "saldo diferente da soma dos movimentos");

    sqlx::query!(
        "SELECT motivo, referencia, valor FROM movimento_moedas WHERE valor < 0 ORDER BY id"
    )
    .fetch_all(banco)
    .await
    .unwrap()
    .into_iter()
    .map(|linha| (linha.motivo, linha.referencia, linha.valor))
    .collect()
}

fn gasto(motivo: &str, referencia: &str, valor: i32) -> (String, String, i32) {
    (motivo.to_owned(), referencia.to_owned(), valor)
}

#[sqlx::test(migrator = "api::banco::MIGRADOR")]
async fn nave_liberada_vem_com_laser_e_repetir_nao_cobra(banco: PgPool) {
    let mut cliente = conectar(&banco, Opcoes::default()).await;
    let token = criar(&mut cliente, "Cometa").await;

    for _ in 0..2 {
        let eu = liberar(&mut cliente, &token, "fi").await.unwrap();
        assert_eq!((eu.moedas, modelo(&eu, "fi")), (10, Some((1, "L"))));
    }
    // Já é da conta nova: também não cobra, nem devolve a arma ao laser.
    let eu = liberar(&mut cliente, &token, "sa").await.unwrap();

    assert_eq!((eu.moedas, modelo(&eu, "sa")), (10, Some((1, "B"))));
    assert_eq!(gastos(&banco).await, [gasto("liberar", "fi:1", -30)]);
}

/// O app mostra estes custos: precisam ser os que o servidor cobra.
#[sqlx::test(migrator = "api::banco::MIGRADOR")]
async fn eu_traz_todas_as_pecas_com_o_custo_que_e_cobrado(banco: PgPool) {
    let mut cliente = conectar(&banco, Opcoes::default()).await;
    let token = criar(&mut cliente, "Cometa").await;
    dar_moedas(&banco, 1000).await;

    let pecas = ver(&mut cliente, &token).await.pecas;
    assert_eq!(pecas.len(), 18);
    assert_eq!(pecas.iter().filter(|x| x.atributos == "LMBlmb").count(), 9);
    let nave = pecas.iter().find(|x| x.peca == "ni").unwrap();
    liberar(&mut cliente, &token, "ni").await.unwrap();
    for (nivel, atributo) in [(2, "M"), (3, "b")] {
        let subida = subir(&mut cliente, &token, ("ni", nivel, atributo)).await;
        subida.unwrap();
    }
    let cobrados: Vec<_> = gastos(&banco).await.iter().map(|x| -x.2).collect();
    assert_eq!(nave.custos, cobrados);
}

#[sqlx::test(migrator = "api::banco::MIGRADOR")]
async fn modulo_e_liberado_sem_atributo(banco: PgPool) {
    let mut cliente = conectar(&banco, Opcoes::default()).await;
    let token = criar(&mut cliente, "Cometa").await;

    let eu = liberar(&mut cliente, &token, "ha").await.unwrap();

    assert_eq!((eu.moedas, modelo(&eu, "ha")), (10, Some((1, ""))));
}

#[sqlx::test(migrator = "api::banco::MIGRADOR")]
async fn pedidos_simultaneos_de_liberar_cobram_uma_vez(banco: PgPool) {
    let mut cliente = conectar(&banco, Opcoes::default()).await;
    let token = criar(&mut cliente, "Cometa").await;
    // Com saldo para cobrar todos: só a repetição segura impede.
    dar_moedas(&banco, 1000).await;

    let mut pedidos = JoinSet::new();
    for _ in 0..10 {
        let (mut cliente, token) = (cliente.clone(), token.clone());
        pedidos.spawn(async move { liberar(&mut cliente, &token, "fi").await });
    }
    for resposta in pedidos.join_all().await {
        assert_eq!(resposta.unwrap().moedas, 1010);
    }

    assert_eq!(gastos(&banco).await, [gasto("liberar", "fi:1", -30)]);
}

#[sqlx::test(migrator = "api::banco::MIGRADOR")]
async fn pedidos_simultaneos_de_subir_cobram_uma_vez(banco: PgPool) {
    let mut cliente = conectar(&banco, Opcoes::default()).await;
    let token = criar(&mut cliente, "Cometa").await;
    dar_moedas(&banco, 1000).await;

    let mut pedidos = JoinSet::new();
    for _ in 0..10 {
        let (mut cliente, token) = (cliente.clone(), token.clone());
        pedidos.spawn(async move { subir(&mut cliente, &token, ("fc", 2, "M")).await });
    }
    for resposta in pedidos.join_all().await {
        let eu = resposta.unwrap();
        assert_eq!((eu.moedas, modelo(&eu, "fc")), (940, Some((2, "LM"))));
    }

    assert_eq!(gastos(&banco).await, [gasto("subir", "fc:2", -100)]);
}

#[sqlx::test(migrator = "api::banco::MIGRADOR")]
async fn compras_simultaneas_diferentes_nao_passam_do_saldo(banco: PgPool) {
    let mut cliente = conectar(&banco, Opcoes::default()).await;
    let token = criar(&mut cliente, "Cometa").await;
    let (mut a, mut b) = (cliente.clone(), cliente.clone());

    // 40 moedas: dá para uma só.
    let (x, y) = tokio::join!(liberar(&mut a, &token, "fi"), liberar(&mut b, &token, "bo"));

    let (certas, erradas): (Vec<_>, Vec<_>) = [x, y].into_iter().partition(Result::is_ok);
    assert_eq!((certas.len(), erradas.len()), (1, 1));
    for recusa in erradas {
        conferir_recusa(
            &recusa.unwrap_err(),
            Code::FailedPrecondition,
            "moedas_insuficientes",
        );
    }
    assert_eq!(ver(&mut cliente, &token).await.moedas, 10);
    assert_eq!(gastos(&banco).await.len(), 1);
}

#[sqlx::test(migrator = "api::banco::MIGRADOR")]
async fn nave_modulo_e_defletor_sobem_ate_o_nivel_3(banco: PgPool) {
    let mut cliente = conectar(&banco, Opcoes::default()).await;
    let token = criar(&mut cliente, "Cometa").await;
    dar_moedas(&banco, 1010).await;

    for pedido in [("fc", 2, "m"), ("fc", 3, "B"), ("al", 2, ""), ("al", 3, "")] {
        subir(&mut cliente, &token, pedido).await.unwrap();
    }
    let eu = subir(&mut cliente, &token, ("m", 2, "")).await.unwrap();

    assert_eq!(modelo(&eu, "fc"), Some((3, "LmB")));
    assert_eq!(modelo(&eu, "al"), Some((3, "")));
    assert_eq!(modelo(&eu, "m"), Some((2, "")));
    assert_eq!(eu.moedas, 250);
    // Pedido atrasado de um nível que já passou não cobra nem rebaixa.
    let eu = subir(&mut cliente, &token, ("fc", 2, "m")).await.unwrap();
    assert_eq!((eu.moedas, modelo(&eu, "fc")), (250, Some((3, "LmB"))));
    assert_eq!(
        gastos(&banco).await,
        [
            gasto("subir", "fc:2", -100),
            gasto("subir", "fc:3", -250),
            gasto("subir", "al:2", -100),
            gasto("subir", "al:3", -250),
            gasto("subir", "m:2", -100),
        ]
    );
}

#[sqlx::test(migrator = "api::banco::MIGRADOR")]
async fn subida_recusada_nao_muda_nada(banco: PgPool) {
    let mut cliente = conectar(&banco, Opcoes::default()).await;
    let token = criar(&mut cliente, "Cometa").await;
    let sem_saldo = subir(&mut cliente, &token, ("fc", 2, "M")).await;
    conferir_recusa(
        &sem_saldo.unwrap_err(),
        Code::FailedPrecondition,
        "moedas_insuficientes",
    );
    dar_moedas(&banco, 1000).await;
    let antes = ver(&mut cliente, &token).await;

    use Code::{FailedPrecondition, InvalidArgument};
    for (pedido, codigo, erro) in [
        (("fc", 3, "M"), FailedPrecondition, "nivel_pulado"),
        (("fi", 2, "M"), FailedPrecondition, "peca_nao_liberada"),
        (("fc", 2, ""), FailedPrecondition, "atributos_incompletos"),
        (("fc", 2, "MB"), FailedPrecondition, "atributos_incompletos"),
        (("fc", 2, "L"), FailedPrecondition, "atributo_repetido"),
        (("fc", 2, "x"), InvalidArgument, "atributo_invalido"),
        (("al", 2, "M"), InvalidArgument, "peca_sem_atributo"),
        (("fc", 0, "M"), InvalidArgument, "nivel_invalido"),
        (("fc", 4, "M"), InvalidArgument, "nivel_invalido"),
        (("xx", 2, "M"), InvalidArgument, "peca_invalida"),
    ] {
        let status = subir(&mut cliente, &token, pedido).await.unwrap_err();
        conferir_recusa(&status, codigo, erro);
    }

    assert_eq!(ver(&mut cliente, &token).await, antes);
    assert!(gastos(&banco).await.is_empty());
}

#[sqlx::test(migrator = "api::banco::MIGRADOR")]
async fn trocar_atributos_e_gratis_e_segue_as_regras(banco: PgPool) {
    let mut cliente = conectar(&banco, Opcoes::default()).await;
    let token = criar(&mut cliente, "Cometa").await;
    dar_moedas(&banco, 60).await;
    subir(&mut cliente, &token, ("fc", 2, "M")).await.unwrap();

    let eu = trocar(&mut cliente, &token, "fc", "Bl").await.unwrap();
    assert_eq!((eu.moedas, modelo(&eu, "fc")), (0, Some((2, "Bl"))));

    use Code::{FailedPrecondition, InvalidArgument};
    for (peca, atributos, codigo, erro) in [
        ("fc", "B", FailedPrecondition, "atributos_incompletos"),
        ("fc", "BlM", FailedPrecondition, "atributos_incompletos"),
        ("fc", "BB", FailedPrecondition, "atributo_repetido"),
        ("fc", "lB", FailedPrecondition, "primeiro_atributo_sem_arma"),
        ("fc", "Bx", InvalidArgument, "atributo_invalido"),
        ("fi", "L", FailedPrecondition, "peca_nao_liberada"),
        ("al", "L", InvalidArgument, "peca_sem_atributo"),
        ("", "L", InvalidArgument, "peca_invalida"),
    ] {
        let status = trocar(&mut cliente, &token, peca, atributos).await;
        conferir_recusa(&status.unwrap_err(), codigo, erro);
    }

    assert_eq!(ver(&mut cliente, &token).await, eu);
    assert_eq!(gastos(&banco).await, [gasto("subir", "fc:2", -100)]);
}

#[sqlx::test(migrator = "api::banco::MIGRADOR")]
async fn subir_refaz_o_nivel_medio_so_do_dono(banco: PgPool) {
    let mut cliente = conectar(&banco, Opcoes::default()).await;
    let token = criar(&mut cliente, "Cometa").await;
    let outro = criar(&mut cliente, "Quasar").await;
    dar_moedas(&banco, 1000).await;
    let antes = ver(&mut cliente, &outro).await;

    // A formação inicial usa 5 modelos: fc, sa, al, br e o defletor.
    subir(&mut cliente, &token, ("m", 2, "")).await.unwrap();
    // Fora da formação: não conta.
    subir(&mut cliente, &token, ("si", 2, "L")).await.unwrap();

    let medios = sqlx::query_scalar!(
        r#"SELECT nivel_medio::text AS "medio!" FROM formacao
           JOIN jogador ON jogador.id = jogador_id ORDER BY apelido"#
    )
    .fetch_all(&banco)
    .await
    .unwrap();
    assert_eq!(medios, ["1.200", "1.000"]);
    assert_eq!(ver(&mut cliente, &outro).await, antes);
}

#[sqlx::test(migrator = "api::banco::MIGRADOR")]
async fn sem_token_nada_e_evoluido(banco: PgPool) {
    let mut cliente = conectar(&banco, Opcoes::default()).await;
    criar(&mut cliente, "Cometa").await;
    let peca = || "fc".to_owned();

    let liberar = versionado(LiberarModeloPedido { peca: peca() });
    let subir = versionado(SubirModeloPedido {
        peca: peca(),
        nivel: 2,
        atributo: "M".to_owned(),
    });
    let trocar = versionado(TrocarAtributosPedido {
        peca: peca(),
        atributos: "M".to_owned(),
    });

    for status in [
        cliente.liberar_modelo(liberar).await.unwrap_err(),
        cliente.subir_modelo(subir).await.unwrap_err(),
        cliente.trocar_atributos(trocar).await.unwrap_err(),
    ] {
        conferir_recusa(&status, Code::Unauthenticated, "token_invalido");
    }
}
