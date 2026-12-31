use tonic::{Code, Status};

use crate::luta::LutaInvalida;

/// Por que um pedido não deu certo.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum Erro {
    /// O servidor não foi alcançado, ou a conexão caiu antes da resposta.
    #[error("sem conexão com o servidor: {0}")]
    SemConexao(String),
    #[error("o servidor não respondeu a tempo")]
    Prazo,
    /// O servidor respondeu com um código curto e a frase para o jogador.
    #[error("{codigo}: {mensagem}")]
    Recusado { codigo: String, mensagem: String },
    #[error("resposta que este app não entende: {0}")]
    RespostaInvalida(String),
    #[error("configuração inválida: {0}")]
    Configuracao(String),
    #[error("a conta guardada não abriu: {0}")]
    ContaNaoLida(String),
    #[error("o aparelho não guardou a conta: {0}")]
    ContaNaoGuardada(String),
    #[error("falha do app: {0}")]
    Interno(String),
}

impl Erro {
    /// O código curto: o do servidor ou, se a falha foi do lado do app, um destes.
    pub fn codigo(&self) -> &str {
        match self {
            Self::SemConexao(_) => "sem_conexao",
            Self::Prazo => "sem_resposta",
            Self::Recusado { codigo, .. } => codigo,
            Self::RespostaInvalida(_) => "resposta_invalida",
            Self::Configuracao(_) => "configuracao_invalida",
            Self::ContaNaoLida(_) => "conta_nao_lida",
            Self::ContaNaoGuardada(_) => "conta_nao_guardada",
            Self::Interno(_) => "falha_do_app",
        }
    }

    /// A frase do servidor para o jogador. Sem ela, o texto é o do app, pelo código.
    pub fn mensagem(&self) -> Option<&str> {
        match self {
            Self::Recusado { mensagem, .. } => Some(mensagem),
            _ => None,
        }
    }

    pub(crate) fn vale_repetir(&self) -> bool {
        matches!(self, Self::SemConexao(_) | Self::Prazo)
    }

    /// Não se sabe se o servidor atendeu: só a mesma `chave` evita pagar de novo.
    pub(crate) fn deixa_duvida(&self) -> bool {
        match self {
            Self::SemConexao(_) | Self::Prazo | Self::Interno(_) => true,
            Self::Recusado { codigo, .. } => codigo == "interno" || codigo == "prazo_esgotado",
            Self::RespostaInvalida(_)
            | Self::Configuracao(_)
            | Self::ContaNaoLida(_)
            | Self::ContaNaoGuardada(_) => false,
        }
    }
}

impl From<Status> for Erro {
    fn from(status: Status) -> Self {
        // Toda recusa do servidor do jogo leva o metadado. Sem ele, a falha é do caminho.
        if let Some(codigo) = status.metadata().get("erro").and_then(|c| c.to_str().ok()) {
            return Self::Recusado {
                codigo: codigo.to_owned(),
                mensagem: status.message().to_owned(),
            };
        }
        match status.code() {
            Code::Unavailable
            | Code::Unknown
            | Code::Cancelled
            | Code::Internal
            | Code::DeadlineExceeded => Self::SemConexao(status.to_string()),
            _ => Self::RespostaInvalida(status.to_string()),
        }
    }
}

impl From<LutaInvalida> for Erro {
    fn from(erro: LutaInvalida) -> Self {
        Self::RespostaInvalida(erro.to_string())
    }
}
