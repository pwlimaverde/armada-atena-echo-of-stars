use std::future::pending;
use std::process::ExitCode;

use api::configuracao::{Configuracao, ErroConfiguracao};
use api::{banco, servidor};
use tokio::net::TcpListener;
use tracing_subscriber::EnvFilter;

#[derive(Debug, thiserror::Error)]
enum ErroAoRodar {
    #[error(transparent)]
    Configuracao(#[from] ErroConfiguracao),
    #[error("não foi possível conectar ao banco: {0}")]
    Banco(#[from] sqlx::Error),
    #[error("não foi possível migrar o banco: {0}")]
    Migracao(#[from] sqlx::migrate::MigrateError),
    #[error("falha na rede: {0}")]
    Rede(#[from] std::io::Error),
}

#[tokio::main]
async fn main() -> ExitCode {
    let filtro = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info"));
    tracing_subscriber::fmt().with_env_filter(filtro).init();

    match rodar().await {
        Ok(()) => ExitCode::SUCCESS,
        Err(erro) => {
            tracing::error!(%erro, "o servidor parou");
            ExitCode::FAILURE
        }
    }
}

async fn rodar() -> Result<(), ErroAoRodar> {
    let configuracao = Configuracao::do_ambiente()?;
    let banco = banco::conectar(configuracao.banco).await?;
    banco::migrar(&banco).await?;

    let ouvinte = TcpListener::bind(configuracao.endereco).await?;
    tracing::info!(endereco = %ouvinte.local_addr()?, "servidor no ar");
    servidor::servir(ouvinte, banco, configuracao.opcoes, sinal_de_parada()).await?;
    tracing::info!("servidor encerrado");
    Ok(())
}

/// Ctrl+C no terminal, ou o SIGTERM que o Docker envia ao parar.
async fn sinal_de_parada() {
    let interrupcao = async {
        if let Err(erro) = tokio::signal::ctrl_c().await {
            tracing::warn!(%erro, "sem aviso de Ctrl+C");
            pending::<()>().await;
        }
    };

    #[cfg(unix)]
    let termino = async {
        use tokio::signal::unix::{SignalKind, signal};
        match signal(SignalKind::terminate()) {
            Ok(mut sinal) => {
                sinal.recv().await;
            }
            Err(erro) => {
                tracing::warn!(%erro, "sem aviso de SIGTERM");
                pending::<()>().await;
            }
        }
    };
    #[cfg(not(unix))]
    let termino = pending::<()>();

    tokio::select! {
        () = interrupcao => {}
        () = termino => {}
    }
}
