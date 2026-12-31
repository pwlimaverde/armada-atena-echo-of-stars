//! Código para levar a conta a outro aparelho, pelo cliente que o app usa.

#[path = "comum/cliente.rs"]
mod cliente;
mod comum;

use api::servidor::Opcoes;
use cliente::{Cliente, com_token, conectar, conferir_recusa, conta, criar, versionado};
use contrato::v1::{
    CriarCodigoPedido, CriarCodigoResposta, EntrarComCodigoPedido, Plataforma, VerEuPedido,
};
use sqlx::PgPool;
use tonic::{Code, Request, Status};

/// Tem a forma de um código, mas ninguém o criou.
const ERRADO: &str = "ABCD2345";

async fn criar_codigo(cliente: &mut Cliente, token: &str) -> CriarCodigoResposta {
    let resposta = cliente.criar_codigo(com_token(CriarCodigoPedido {}, token));
    resposta.await.unwrap().into_inner()
}

fn com_codigo(codigo: &str) -> Request<EntrarComCodigoPedido> {
    versionado(EntrarComCodigoPedido {
        codigo: codigo.to_owned(),
        plataforma: Plataforma::Steam.into(),
    })
}

async fn entrar(cliente: &mut Cliente, codigo: &str) -> Result<String, Status> {
    let resposta = cliente.entrar_com_codigo(com_codigo(codigo)).await?;
    Ok(resposta.into_inner().token)
}

async fn apelido(cliente: &mut Cliente, token: &str) -> String {
    let eu = cliente.ver_eu(com_token(VerEuPedido {}, token)).await;
    eu.unwrap().into_inner().apelido
}

async fn sessoes(banco: &PgPool) -> i64 {
    sqlx::query_scalar!(r#"SELECT count(*) AS "total!" FROM sessao"#)
        .fetch_one(banco)
        .await
        .unwrap()
}

#[sqlx::test(migrator = "api::banco::MIGRADOR")]
async fn codigo_leva_a_conta_uma_vez_e_o_primeiro_aparelho_segue_conectado(banco: PgPool) {
    let mut cliente = conectar(&banco, Opcoes::default()).await;
    let primeiro = criar(&mut cliente, "Cometa").await;
    criar(&mut cliente, "Quasar").await;
    let criado = criar_codigo(&mut cliente, &primeiro).await;
    assert_eq!((criado.codigo.len(), criado.validade_em_segundos), (8, 600));

    let digitado = criado.codigo.to_lowercase();
    let digitado = format!("{} {}", &digitado[..4], &digitado[4..]);
    let segundo = entrar(&mut cliente, &digitado).await.unwrap();

    assert_ne!(primeiro, segundo);
    assert_eq!(apelido(&mut cliente, &segundo).await, "Cometa");
    assert_eq!(apelido(&mut cliente, &primeiro).await, "Cometa");
    let plataformas = sqlx::query_scalar!(
        "SELECT plataforma FROM sessao JOIN jogador ON jogador.id = jogador_id
         WHERE apelido = 'Cometa' ORDER BY plataforma"
    );
    assert_eq!(
        plataformas.fetch_all(&banco).await.unwrap(),
        ["dev", "steam"]
    );

    let status = entrar(&mut cliente, &criado.codigo).await.unwrap_err();
    conferir_recusa(&status, Code::FailedPrecondition, "codigo_invalido");
    assert_eq!(sessoes(&banco).await, 3);
}

#[sqlx::test(migrator = "api::banco::MIGRADOR")]
async fn banco_guarda_so_o_hash_e_a_validade_de_10_minutos(banco: PgPool) {
    let mut cliente = conectar(&banco, Opcoes::default()).await;
    let token = criar(&mut cliente, "Cometa").await;
    let codigo = criar_codigo(&mut cliente, &token).await.codigo;

    let linha = sqlx::query!(
        r#"SELECT codigo_hash = sha256(convert_to($1, 'UTF8')) AS "hash!",
                  expira_em > now() + interval '9 minutes' AS "vale!",
                  expira_em <= now() + interval '10 minutes' AS "vence!"
           FROM codigo_vinculo"#,
        codigo
    )
    .fetch_one(&banco)
    .await
    .unwrap();

    assert!(linha.hash && linha.vale && linha.vence);
}

#[sqlx::test(migrator = "api::banco::MIGRADOR")]
async fn codigo_novo_cancela_o_anterior(banco: PgPool) {
    let mut cliente = conectar(&banco, Opcoes::default()).await;
    let token = criar(&mut cliente, "Cometa").await;
    let antigo = criar_codigo(&mut cliente, &token).await.codigo;
    let novo = criar_codigo(&mut cliente, &token).await.codigo;

    let status = entrar(&mut cliente, &antigo).await.unwrap_err();

    conferir_recusa(&status, Code::FailedPrecondition, "codigo_invalido");
    entrar(&mut cliente, &novo).await.unwrap();
}

#[sqlx::test(migrator = "api::banco::MIGRADOR")]
async fn codigo_vencido_nao_entra(banco: PgPool) {
    let mut cliente = conectar(&banco, Opcoes::default()).await;
    let token = criar(&mut cliente, "Cometa").await;
    let codigo = criar_codigo(&mut cliente, &token).await.codigo;
    sqlx::query!("UPDATE codigo_vinculo SET expira_em = expira_em - interval '10 minutes'")
        .execute(&banco)
        .await
        .unwrap();

    let status = entrar(&mut cliente, &codigo).await.unwrap_err();

    conferir_recusa(&status, Code::FailedPrecondition, "codigo_invalido");
    assert_eq!(sessoes(&banco).await, 1);
}

#[sqlx::test(migrator = "api::banco::MIGRADOR")]
async fn de_pedidos_simultaneos_com_o_mesmo_codigo_so_um_entra(banco: PgPool) {
    let mut cliente = conectar(&banco, Opcoes::default()).await;
    let token = criar(&mut cliente, "Cometa").await;
    let codigo = criar_codigo(&mut cliente, &token).await.codigo;
    let (mut a, mut b, mut c) = (cliente.clone(), cliente.clone(), cliente);

    let respostas = tokio::join!(
        entrar(&mut a, &codigo),
        entrar(&mut b, &codigo),
        entrar(&mut c, &codigo),
    );

    let respostas = [respostas.0, respostas.1, respostas.2];
    let recusas: Vec<_> = respostas.iter().filter_map(|r| r.as_ref().err()).collect();
    assert_eq!(recusas.len(), 2);
    for recusa in recusas {
        conferir_recusa(recusa, Code::FailedPrecondition, "codigo_invalido");
    }
    assert_eq!(sessoes(&banco).await, 2);
}

#[sqlx::test(migrator = "api::banco::MIGRADOR")]
async fn depois_de_5_codigos_errados_nem_o_certo_entra_do_mesmo_endereco(banco: PgPool) {
    let opcoes = Opcoes {
        atras_de_proxy: true,
        ..Opcoes::default()
    };
    let mut cliente = conectar(&banco, opcoes).await;
    fn de<T>(mut pedido: Request<T>, endereco: &str) -> Request<T> {
        let valor = endereco.parse().unwrap();
        pedido.metadata_mut().insert("x-forwarded-for", valor);
        pedido
    }
    let resposta = cliente.criar_conta(de(conta("Cometa"), "192.0.2.1")).await;
    let token = resposta.unwrap().into_inner().token;
    let pedido = de(com_token(CriarCodigoPedido {}, &token), "192.0.2.1");
    let codigo = cliente.criar_codigo(pedido).await.unwrap();
    let codigo = codigo.into_inner().codigo;

    // O que nem tem a forma de um código não gasta tentativa.
    let malformado = cliente.entrar_com_codigo(de(com_codigo("abc"), "192.0.2.1"));
    conferir_recusa(
        &malformado.await.unwrap_err(),
        Code::InvalidArgument,
        "codigo_malformado",
    );
    for _ in 0..5 {
        let errado = cliente.entrar_com_codigo(de(com_codigo(ERRADO), "192.0.2.1"));
        conferir_recusa(
            &errado.await.unwrap_err(),
            Code::FailedPrecondition,
            "codigo_invalido",
        );
    }

    let barrado = cliente.entrar_com_codigo(de(com_codigo(&codigo), "192.0.2.1"));
    conferir_recusa(
        &barrado.await.unwrap_err(),
        Code::ResourceExhausted,
        "tentativas_demais",
    );
    // O código não foi gasto: de outro endereço, entra.
    let outro = cliente.entrar_com_codigo(de(com_codigo(&codigo), "192.0.2.2"));
    outro.await.unwrap();
}

#[sqlx::test(migrator = "api::banco::MIGRADOR")]
async fn conta_suspensa_nao_cria_codigo_nem_entra_com_o_que_ja_tinha(banco: PgPool) {
    let mut cliente = conectar(&banco, Opcoes::default()).await;
    let token = criar(&mut cliente, "Cometa").await;
    let codigo = criar_codigo(&mut cliente, &token).await.codigo;
    sqlx::query!("UPDATE jogador SET situacao = 'suspenso'")
        .execute(&banco)
        .await
        .unwrap();

    let status = entrar(&mut cliente, &codigo).await.unwrap_err();
    conferir_recusa(&status, Code::PermissionDenied, "conta_suspensa");
    let criado = cliente.criar_codigo(com_token(CriarCodigoPedido {}, &token));
    conferir_recusa(
        &criado.await.unwrap_err(),
        Code::PermissionDenied,
        "conta_suspensa",
    );

    assert_eq!(sessoes(&banco).await, 1);
}

#[sqlx::test(migrator = "api::banco::MIGRADOR")]
async fn sem_token_nao_cria_codigo_e_sem_plataforma_nao_entra(banco: PgPool) {
    let mut cliente = conectar(&banco, Opcoes::default()).await;

    let sem_token = cliente.criar_codigo(versionado(CriarCodigoPedido {}));
    conferir_recusa(
        &sem_token.await.unwrap_err(),
        Code::Unauthenticated,
        "token_invalido",
    );
    let sem_plataforma = cliente.entrar_com_codigo(versionado(EntrarComCodigoPedido {
        codigo: ERRADO.to_owned(),
        plataforma: 0,
    }));
    conferir_recusa(
        &sem_plataforma.await.unwrap_err(),
        Code::InvalidArgument,
        "plataforma_invalida",
    );
}

#[sqlx::test(migrator = "api::banco::MIGRADOR")]
async fn aparelho_21_tira_o_que_esta_parado_ha_mais_tempo(banco: PgPool) {
    let mut cliente = conectar(&banco, Opcoes::default()).await;
    let token = criar(&mut cliente, "Cometa").await;
    // Mais 19, usados há 1, 2, ... 19 dias.
    sqlx::query!(
        "INSERT INTO sessao (token_hash, jogador_id, plataforma, usada_em)
         SELECT sha256(convert_to(i::text, 'UTF8')), jogador.id, 'dev', now() - make_interval(days => i)
         FROM jogador, generate_series(1, 19) AS i"
    )
    .execute(&banco)
    .await
    .unwrap();
    let codigo = criar_codigo(&mut cliente, &token).await.codigo;

    let novo = entrar(&mut cliente, &codigo).await.unwrap();

    let parada = sqlx::query_scalar!(
        r#"SELECT count(*) AS "total!" FROM sessao WHERE usada_em < now() - interval '18 days 12 hours'"#
    );
    assert_eq!(parada.fetch_one(&banco).await.unwrap(), 0);
    assert_eq!(sessoes(&banco).await, 20);
    assert_eq!(apelido(&mut cliente, &token).await, "Cometa");
    assert_eq!(apelido(&mut cliente, &novo).await, "Cometa");
}
