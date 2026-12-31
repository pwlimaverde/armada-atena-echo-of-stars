//! Configuração do servidor, lida das variáveis de ambiente.

use std::net::{Ipv4Addr, SocketAddr};

use sqlx::postgres::PgConnectOptions;

use crate::servidor::Opcoes;
use crate::versao::Versao;

/// Sem `Debug`, de propósito: `banco` leva a senha.
pub struct Configuracao {
    /// `DATABASE_URL`, obrigatória.
    pub banco: PgConnectOptions,
    /// `ENDERECO`. O padrão só aceita conexão da própria máquina.
    pub endereco: SocketAddr,
    /// `VERSAO_MINIMA` e `ATRAS_DE_PROXY`.
    pub opcoes: Opcoes,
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
    #[error("VERSAO_MINIMA inválida: use três números, como 1.2.3")]
    VersaoInvalida,
    #[error("ATRAS_DE_PROXY inválida: use sim ou nao")]
    ProxyInvalido,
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
        let versao_minima = match variavel("VERSAO_MINIMA") {
            Some(texto) => Versao::ler(&texto).ok_or(ErroConfiguracao::VersaoInvalida)?,
            None => Versao::INICIAL,
        };
        let atras_de_proxy = match variavel("ATRAS_DE_PROXY").as_deref() {
            None | Some("nao") => false,
            Some("sim") => true,
            Some(_) => return Err(ErroConfiguracao::ProxyInvalido),
        };
        Ok(Self {
            banco,
            endereco,
            opcoes: Opcoes {
                versao_minima,
                atras_de_proxy,
                ..Opcoes::default()
            },
        })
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

    fn opcoes(nome: &str, valor: &str) -> Result<Opcoes, ErroConfiguracao> {
        Configuracao::ler(|pedida| match pedida {
            "DATABASE_URL" => Some(BANCO.to_owned()),
            _ => (pedida == nome).then(|| valor.to_owned()),
        })
        .map(|configuracao| configuracao.opcoes)
    }

    #[test]
    fn versao_minima_e_proxy_vem_do_ambiente() {
        let padrao = opcoes("OUTRA", "").unwrap();
        assert_eq!(Some(padrao.versao_minima), Versao::ler("0.1.0"));
        assert!(!padrao.atras_de_proxy);

        let versao = opcoes("VERSAO_MINIMA", "1.2.3").unwrap().versao_minima;
        assert_eq!(Some(versao), Versao::ler("1.2.3"));
        assert!(opcoes("ATRAS_DE_PROXY", "sim").unwrap().atras_de_proxy);

        assert_eq!(
            opcoes("VERSAO_MINIMA", "nova").err(),
            Some(ErroConfiguracao::VersaoInvalida)
        );
        assert_eq!(
            opcoes("ATRAS_DE_PROXY", "talvez").err(),
            Some(ErroConfiguracao::ProxyInvalido)
        );
    }
}
