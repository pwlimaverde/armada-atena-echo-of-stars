//! Configuração do servidor, lida das variáveis de ambiente.

use std::net::{Ipv4Addr, SocketAddr};

use sqlx::postgres::PgConnectOptions;

/// Sem `Debug`, de propósito: `banco` leva a senha.
pub struct Configuracao {
    /// `DATABASE_URL`, obrigatória.
    pub banco: PgConnectOptions,
    /// `ENDERECO`. O padrão só aceita conexão da própria máquina.
    pub endereco: SocketAddr,
}

/// As mensagens não repetem o valor recebido, que pode conter a senha.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum ErroConfiguracao {
    #[error("falta a variável de ambiente DATABASE_URL")]
    SemBanco,
    #[error("DATABASE_URL inválida: use postgres://usuario:senha@endereco:porta/banco")]
    BancoInvalido,
    #[error("ENDERECO inválido: use ip:porta, como 127.0.0.1:8080")]
    EnderecoInvalido,
}

impl Configuracao {
    pub fn do_ambiente() -> Result<Self, ErroConfiguracao> {
        Self::ler(|nome| std::env::var(nome).ok())
    }

    fn ler(variavel: impl Fn(&str) -> Option<String>) -> Result<Self, ErroConfiguracao> {
        let banco = variavel("DATABASE_URL")
            .ok_or(ErroConfiguracao::SemBanco)?
            .parse()
            .map_err(|_| ErroConfiguracao::BancoInvalido)?;
        let endereco = match variavel("ENDERECO") {
            Some(texto) => texto
                .parse()
                .map_err(|_| ErroConfiguracao::EnderecoInvalido)?,
            None => SocketAddr::from((Ipv4Addr::LOCALHOST, 8080)),
        };
        Ok(Self { banco, endereco })
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    const BANCO: &str = "postgres://jogo@localhost:5432/armada";

    fn ler(banco: Option<&str>, endereco: Option<&str>) -> Result<SocketAddr, ErroConfiguracao> {
        Configuracao::ler(|nome| {
            match nome {
                "DATABASE_URL" => banco,
                "ENDERECO" => endereco,
                _ => None,
            }
            .map(str::to_owned)
        })
        .map(|configuracao| configuracao.endereco)
    }

    #[test]
    fn sem_endereco_so_aceita_a_propria_maquina() {
        assert_eq!(
            ler(Some(BANCO), None),
            Ok(SocketAddr::from(([127, 0, 0, 1], 8080)))
        );
    }

    #[test]
    fn endereco_vem_do_ambiente() {
        assert_eq!(
            ler(Some(BANCO), Some("0.0.0.0:9000")),
            Ok(SocketAddr::from(([0, 0, 0, 0], 9000)))
        );
    }

    #[test]
    fn variavel_ausente_ou_invalida_tem_erro_proprio() {
        assert_eq!(ler(None, None), Err(ErroConfiguracao::SemBanco));
        assert_eq!(
            ler(Some("não é endereço"), None),
            Err(ErroConfiguracao::BancoInvalido)
        );
        assert_eq!(
            ler(Some(BANCO), Some("8080")),
            Err(ErroConfiguracao::EnderecoInvalido)
        );
    }
}
