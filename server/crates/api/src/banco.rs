//! Conexão com o PostgreSQL e migrações.

use std::time::Duration;

use sqlx::PgPool;
use sqlx::migrate::{MigrateError, Migrator};
use sqlx::postgres::{PgConnectOptions, PgPoolOptions};

/// Migrações embutidas no programa. Só se acrescenta: o sqlx recusa iniciar se
/// uma migração já aplicada mudar.
pub static MIGRADOR: Migrator = sqlx::migrate!("./migracoes");

/// Vale para abrir a primeira conexão, repetindo enquanto o PostgreSQL ainda
/// inicia, e para esperar uma conexão livre.
const ESPERA_POR_CONEXAO: Duration = Duration::from_secs(10);

pub async fn conectar(opcoes: PgConnectOptions) -> Result<PgPool, sqlx::Error> {
    PgPoolOptions::new()
        .acquire_timeout(ESPERA_POR_CONEXAO)
        .connect_with(opcoes)
        .await
}

/// Aplica o que falta. Repetir não muda nada.
pub async fn migrar(banco: &PgPool) -> Result<(), MigrateError> {
    MIGRADOR.run(banco).await
}

pub async fn responde(banco: &PgPool) -> Result<(), sqlx::Error> {
    sqlx::query("SELECT 1").execute(banco).await?;
    Ok(())
}
