use contrato::v1;
use uuid::Uuid;

use crate::erro::Erro;
use crate::luta::Luta;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Escolha {
    Arena,
    Treino(ForcaDoTreino),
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

impl From<PedidoDeLuta> for v1::LutarPedido {
    fn from(pedido: PedidoDeLuta) -> Self {
        let (tipo, forca) = match pedido.escolha {
            Escolha::Arena => (v1::TipoDeLuta::Premio, v1::ForcaDoTreino::NaoInformada),
            Escolha::Treino(forca) => (
                v1::TipoDeLuta::Treino,
                match forca {
                    ForcaDoTreino::Facil => v1::ForcaDoTreino::Facil,
                    ForcaDoTreino::Parecido => v1::ForcaDoTreino::Parecido,
                    ForcaDoTreino::Dificil => v1::ForcaDoTreino::Dificil,
                },
            ),
        };
        Self {
            chave: pedido.chave.to_string(),
            tipo: tipo.into(),
            forca: forca.into(),
        }
    }
}

/// Guarda a `chave` até o servidor responder. Quem tenta de novo depois de uma
/// falha de rede recebe a mesma luta, sem pagar duas vezes.
#[derive(Debug, Default)]
pub struct LutaPendente(Option<PedidoDeLuta>);

impl LutaPendente {
    pub fn pedir(&mut self, escolha: Escolha) -> PedidoDeLuta {
        match self.0 {
            Some(pedido) if pedido.escolha == escolha => pedido,
            _ => *self.0.insert(PedidoDeLuta {
                chave: Uuid::new_v4(),
                escolha,
            }),
        }
    }

    /// `chave` é a do pedido respondido: a resposta de outra luta não solta a pendente.
    pub fn responder(&mut self, chave: Uuid, resposta: &Result<Luta, Erro>) {
        let e_a_pendente = self.0.is_some_and(|pedido| pedido.chave == chave);
        if e_a_pendente && !resposta.as_ref().is_err_and(Erro::deixa_duvida) {
            self.0 = None;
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
