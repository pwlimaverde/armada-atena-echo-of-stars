//! Migrações em um PostgreSQL de verdade. O `query!` confere o SQL na compilação.

use sqlx::PgPool;

#[sqlx::test(migrations = false)]
async fn migracao_cria_o_banco_vazio_e_pode_repetir(banco: PgPool) {
    api::banco::migrar(&banco).await.unwrap();
    api::banco::migrar(&banco).await.unwrap();

    let jogador = sqlx::query!(
        "INSERT INTO jogador (apelido) VALUES ($1) RETURNING xp, moedas, pontos",
        "Cometa"
    )
    .fetch_one(&banco)
    .await
    .unwrap();
    assert_eq!((jogador.xp, jogador.moedas, jogador.pontos), (0, 40, 1000));
}

#[sqlx::test(migrator = "api::banco::MIGRADOR")]
async fn apelido_repetido_e_recusado_mesmo_com_outra_caixa(banco: PgPool) {
    sqlx::query!("INSERT INTO jogador (apelido) VALUES ('Cometa')")
        .execute(&banco)
        .await
        .unwrap();

    let erro = sqlx::query!("INSERT INTO jogador (apelido) VALUES ('COMETA')")
        .execute(&banco)
        .await
        .unwrap_err();

    let erro = erro.as_database_error().unwrap();
    assert!(erro.is_unique_violation(), "{erro}");
    assert_eq!(erro.constraint(), Some("jogador_apelido"));
}
