//! O código de uso único que leva a conta a outro aparelho.

use std::time::Duration;

use contrato::v1;

/// Quem tiver o código entra na conta. O servidor só o mostra uma vez.
#[derive(Clone, PartialEq, Eq)]
pub struct CodigoDeVinculo {
    texto: String,
    /// A partir da resposta do servidor.
    pub validade: Duration,
}

/// Sem o valor: um registro qualquer entregaria a conta.
impl std::fmt::Debug for CodigoDeVinculo {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("CodigoDeVinculo(…)")
    }
}

impl CodigoDeVinculo {
    /// `None` se não houver o que mostrar ao jogador.
    pub(crate) fn ler(resposta: v1::CriarCodigoResposta) -> Option<Self> {
        let texto = resposta.codigo;
        let serve = !texto.is_empty() && texto.bytes().all(|letra| letra.is_ascii_alphanumeric());
        let segundos = u64::try_from(resposta.validade_em_segundos).ok()?;
        (serve && segundos > 0).then(|| Self {
            texto,
            validade: Duration::from_secs(segundos),
        })
    }

    /// Em grupos de 4, mais fáceis de ditar. O servidor aceita o hífen de volta.
    pub fn em_grupos(&self) -> String {
        let mut grupos = String::new();
        for (i, letra) in self.texto.chars().enumerate() {
            if i > 0 && i % 4 == 0 {
                grupos.push('-');
            }
            grupos.push(letra);
        }
        grupos
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    fn resposta(codigo: &str, validade_em_segundos: i32) -> v1::CriarCodigoResposta {
        v1::CriarCodigoResposta {
            codigo: codigo.to_owned(),
            validade_em_segundos,
        }
    }

    #[test]
    fn codigo_aparece_em_grupos_de_quatro_e_nao_vai_para_o_registro() {
        let codigo = CodigoDeVinculo::ler(resposta("ABCD2345", 600)).unwrap();

        assert_eq!(codigo.em_grupos(), "ABCD-2345");
        assert_eq!(codigo.validade, Duration::from_secs(600));
        assert!(!format!("{codigo:?}").contains("ABCD"));
    }

    #[test]
    fn resposta_sem_codigo_ou_sem_validade_nao_serve() {
        for (codigo, validade) in [("", 600), ("AB CD", 600), ("ABCD2345", 0), ("ABCD2345", -1)] {
            assert_eq!(CodigoDeVinculo::ler(resposta(codigo, validade)), None);
        }
    }
}
