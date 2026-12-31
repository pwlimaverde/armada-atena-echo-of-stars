use contrato::v1;
use uuid::Uuid;

use crate::erro::Erro;
use crate::luta::Luta;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Escolha {
    Arena,
    Treino(ForcaDoTreino),
    /// Os números são os do contrato.
    Licao {
        licao: i32,
        opcao: i32,
    },
    /// O número é o do contrato. O servidor usa a formação ativa do rank do capítulo.
    Missao {
        missao: i32,
    },
    /// Duas formações do jogador, do mesmo rank: a que ele comanda e a do outro lado.
    Provas {
        rank: i32,
        vaga: i32,
        rival: i32,
    },
}

impl Escolha {
    /// No campo de provas, a mesma luta com os lados trocados. As outras não mudam.
    pub fn com_lados_trocados(self) -> Self {
        match self {
            Self::Provas { rank, vaga, rival } => Self::Provas {
                rank,
                vaga: rival,
                rival: vaga,
            },
            outra => outra,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ForcaDoTreino {
    Facil,
    Parecido,
    Dificil,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PedidoDeLuta {
    pub chave: Uuid,
    pub escolha: Escolha,
}

impl From<ForcaDoTreino> for v1::ForcaDoTreino {
    fn from(forca: ForcaDoTreino) -> Self {
        match forca {
            ForcaDoTreino::Facil => Self::Facil,
            ForcaDoTreino::Parecido => Self::Parecido,
            ForcaDoTreino::Dificil => Self::Dificil,
        }
    }
}

/// Guarda a `chave` até o servidor responder. Quem tenta de novo depois de uma
/// falha de rede recebe a mesma luta, sem pagar duas vezes.
///
/// Há uma por escolha: treinar depois da falha não perde a luta da Arena, que pode já
/// estar paga.
#[derive(Debug, Default)]
pub struct LutaPendente(Vec<PedidoDeLuta>);

impl LutaPendente {
    pub fn pedir(&mut self, escolha: Escolha) -> PedidoDeLuta {
        if let Some(pedido) = self.0.iter().find(|pedido| pedido.escolha == escolha) {
            return *pedido;
        }
        let pedido = PedidoDeLuta {
            chave: Uuid::new_v4(),
            escolha,
        };
        self.0.push(pedido);
        pedido
    }

    pub fn tem(&self, escolha: Escolha) -> bool {
        self.0.iter().any(|pedido| pedido.escolha == escolha)
    }

    /// `chave` é a do pedido respondido: a resposta de outra luta não solta a pendente.
    pub fn responder(&mut self, chave: Uuid, resposta: &Result<Luta, Erro>) {
        if !resposta.as_ref().is_err_and(Erro::deixa_duvida) {
            self.0.retain(|pedido| pedido.chave != chave);
        }
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    const TREINO: Escolha = Escolha::Treino(ForcaDoTreino::Parecido);

    fn recusado(codigo: &str) -> Result<Luta, Erro> {
        Err(Erro::Recusado {
            codigo: codigo.to_owned(),
            mensagem: String::new(),
        })
    }

    #[test]
    fn sem_saber_se_o_servidor_atendeu_a_chave_continua_a_mesma() {
        let mut pendente = LutaPendente::default();
        let primeiro = pendente.pedir(TREINO);

        for resposta in [
            Err(Erro::Prazo),
            Err(Erro::SemConexao(String::new())),
            recusado("interno"),
            recusado("prazo_esgotado"),
        ] {
            pendente.responder(primeiro.chave, &resposta);
            assert_eq!(pendente.pedir(TREINO), primeiro, "{resposta:?}");
        }
    }

    #[test]
    fn resposta_de_outra_luta_nao_apaga_a_chave_pendente() {
        let mut pendente = LutaPendente::default();
        let primeiro = pendente.pedir(TREINO);
        pendente.responder(primeiro.chave, &Err(Erro::SemConexao(String::new())));

        pendente.responder(Uuid::new_v4(), &recusado("luta_sem_replay"));

        assert_eq!(pendente.pedir(TREINO), primeiro);
    }

    #[test]
    fn treinar_depois_da_falha_nao_perde_a_luta_da_arena() {
        let mut pendente = LutaPendente::default();
        let arena = pendente.pedir(Escolha::Arena);
        pendente.responder(arena.chave, &Err(Erro::SemConexao(String::new())));

        let treino = pendente.pedir(TREINO);
        pendente.responder(treino.chave, &recusado("luta_sem_replay"));

        assert_ne!(treino.chave, arena.chave);
        assert!(pendente.tem(Escolha::Arena) && !pendente.tem(TREINO));
        assert_eq!(pendente.pedir(Escolha::Arena), arena);

        pendente.responder(arena.chave, &recusado("luta_sem_replay"));
        assert!(!pendente.tem(Escolha::Arena));
        assert_ne!(pendente.pedir(Escolha::Arena), arena);
    }

    #[test]
    fn luta_respondida_ou_escolha_nova_troca_a_chave() {
        let mut pendente = LutaPendente::default();
        let primeiro = pendente.pedir(TREINO);
        pendente.responder(primeiro.chave, &recusado("premios_do_dia_encerrados"));

        let segundo = pendente.pedir(TREINO);
        let arena = pendente.pedir(Escolha::Arena);

        assert_ne!(segundo.chave, primeiro.chave);
        assert_ne!(arena.chave, segundo.chave);
    }
}
