//! Conexão com o PostgreSQL e migrações.

use std::time::{Duration, SystemTime, UNIX_EPOCH};

use sqlx::migrate::{MigrateError, Migrator};
use sqlx::postgres::{PgConnectOptions, PgPoolOptions};
use sqlx::{Connection, PgPool};

/// Migrações embutidas no programa. Só se acrescenta: o sqlx recusa iniciar se
/// uma migração já aplicada mudar.
pub static MIGRADOR: Migrator = sqlx::migrate!("./migracoes");

/// Vale para abrir a primeira conexão, repetindo enquanto o PostgreSQL ainda
/// inicia, e para esperar uma conexão livre.
const ESPERA_POR_CONEXAO: Duration = Duration::from_secs(10);

const CONEXOES: u32 = 10;

pub async fn conectar(opcoes: PgConnectOptions) -> Result<PgPool, sqlx::Error> {
    PgPoolOptions::new()
        .max_connections(CONEXOES)
        .acquire_timeout(ESPERA_POR_CONEXAO)
        .connect_with(opcoes)
        .await
}

/// Aplica o que falta. Repetir não muda nada.
pub async fn migrar(banco: &PgPool) -> Result<(), MigrateError> {
    // Uma conexão à parte: o prazo por consulta do usuário do banco vale para os
    // pedidos, e uma migração pode demorar mais.
    let mut conexao = banco.acquire().await?.detach();
    sqlx::query("SET statement_timeout = 0")
        .execute(&mut conexao)
        .await?;
    MIGRADOR.run(&mut conexao).await?;
    conexao.close().await?;
    Ok(())
}

/// Instante como o `to_timestamp` do PostgreSQL recebe.
pub fn segundos(agora: SystemTime) -> f64 {
    agora
        .duration_since(UNIX_EPOCH)
        .map_or(0.0, |desde| desde.as_secs_f64())
}

/// Dia no horário de Brasília, contado desde 1970. O fuso fica com o PostgreSQL,
/// o mesmo que decide o dia das lutas.
pub async fn dia_de_brasilia(banco: &PgPool, agora: SystemTime) -> Result<i32, sqlx::Error> {
    sqlx::query_scalar!(
        r#"SELECT (to_timestamp($1) AT TIME ZONE 'America/Sao_Paulo')::date
                  - DATE '1970-01-01' AS "dia!""#,
        segundos(agora)
    )
    .fetch_one(banco)
    .await
}

pub async fn responde(banco: &PgPool) -> Result<(), sqlx::Error> {
    sqlx::query("SELECT 1").execute(banco).await?;
    Ok(())
}
