//! Erro das regras e a conversão dele para status gRPC.
//!
//! A tabela de códigos está em "Comunicação", em `docs/arquitetura.md`.

use motor::ErroMontagem;
use tonic::metadata::{MetadataMap, MetadataValue};
use tonic::{Code, Status};

#[derive(Debug, thiserror::Error)]
pub enum Erro {
    /// Recusa esperada, que o jogador entende.
    #[error("{codigo}: {mensagem}")]
    Recusa {
        motivo: Motivo,
        /// Código curto, como `encaixes_demais`. O app decide por ele, nunca pelo texto.
        codigo: &'static str,
        /// Frase para o jogador.
        mensagem: String,
    },
    /// Falha do servidor. O detalhe fica no registro e não chega ao app.
    #[error("falha no banco: {0}")]
    Banco(#[from] sqlx::Error),
    /// Outra falha do servidor, também só no registro.
    #[error("falha interna: {0}")]
    Interno(String),
    #[error("o pedido passou do prazo")]
    Prazo,
}

impl Erro {
    pub fn recusa(motivo: Motivo, codigo: &'static str, mensagem: impl Into<String>) -> Self {
        Self::Recusa {
            motivo,
            codigo,
            mensagem: mensagem.into(),
        }
    }
}

/// O motor já traz o código curto e a frase para o jogador.
impl From<ErroMontagem> for Erro {
    fn from(erro: ErroMontagem) -> Self {
        Self::recusa(Motivo::CondicaoNaoAtendida, erro.codigo(), erro.to_string())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Motivo {
    PedidoMalformado,
    TokenInvalido,
    ContaSuspensa,
    /// Já existe, como um apelido em uso.
    EmUso,
    /// Moedas insuficientes, formação que quebra uma regra ou app antigo demais.
    CondicaoNaoAtendida,
    PedidosDemais,
}

impl From<Motivo> for Code {
    fn from(motivo: Motivo) -> Self {
        match motivo {
            Motivo::PedidoMalformado => Self::InvalidArgument,
            Motivo::TokenInvalido => Self::Unauthenticated,
            Motivo::ContaSuspensa => Self::PermissionDenied,
            Motivo::EmUso => Self::AlreadyExists,
            Motivo::CondicaoNaoAtendida => Self::FailedPrecondition,
            Motivo::PedidosDemais => Self::ResourceExhausted,
        }
    }
}

impl From<Erro> for Status {
    fn from(erro: Erro) -> Self {
        let (status, codigo, mensagem) = match erro {
            Erro::Recusa {
                motivo,
                codigo,
                mensagem,
            } => (motivo.into(), codigo, mensagem),
            Erro::Prazo => (
                Code::DeadlineExceeded,
                "prazo_esgotado",
                "O servidor demorou demais. Tente de novo.".to_owned(),
            ),
            falha @ (Erro::Banco(_) | Erro::Interno(_)) => {
                tracing::error!(%falha, "o servidor falhou");
                (
                    Code::Internal,
                    "interno",
                    "O servidor falhou. Tente de novo.".to_owned(),
                )
            }
        };
        let mut metadados = MetadataMap::new();
        metadados.insert("erro", MetadataValue::from_static(codigo));
        Self::with_metadata(status, mensagem, metadados)
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    fn codigo_curto(status: &Status) -> Option<&str> {
        status.metadata().get("erro")?.to_str().ok()
    }

    #[test]
    fn recusa_leva_status_codigo_curto_e_mensagem() {
        for (motivo, esperado) in [
            (Motivo::PedidoMalformado, Code::InvalidArgument),
            (Motivo::TokenInvalido, Code::Unauthenticated),
            (Motivo::ContaSuspensa, Code::PermissionDenied),
            (Motivo::EmUso, Code::AlreadyExists),
            (Motivo::CondicaoNaoAtendida, Code::FailedPrecondition),
            (Motivo::PedidosDemais, Code::ResourceExhausted),
        ] {
            let status = Status::from(Erro::recusa(
                motivo,
                "encaixes_demais",
                "A formação usa 6 encaixes.",
            ));

            assert_eq!(status.code(), esperado);
            assert_eq!(codigo_curto(&status), Some("encaixes_demais"));
            assert_eq!(status.message(), "A formação usa 6 encaixes.");
        }
    }

    #[test]
    fn falha_do_banco_nao_conta_o_detalhe_ao_app() {
        let status = Status::from(Erro::from(sqlx::Error::Protocol("detalhe interno".into())));

        assert_eq!(status.code(), Code::Internal);
        assert_eq!(codigo_curto(&status), Some("interno"));
        assert_eq!(status.message(), "O servidor falhou. Tente de novo.");
    }
}
