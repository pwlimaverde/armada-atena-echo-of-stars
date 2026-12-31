use crate::erro::Erro;

/// O servidor mínimo, na própria máquina.
const DA_PROPRIA_MAQUINA: &str = "http://127.0.0.1:50051";

/// Com que servidor o app fala.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Destino {
    pub endereco: String,
    /// Falso só para o endereço definido na compilação. A conta de teste fica em
    /// outro arquivo, para nunca ocupar o lugar da de verdade.
    pub de_teste: bool,
}

impl Destino {
    /// `local` é o da configuração do aparelho, que vale mais. `embutido` é o da compilação.
    pub fn escolher(local: &str, embutido: Option<&str>) -> Result<Self, Erro> {
        let preenchido = |texto: &str| {
            let texto = texto.trim();
            (!texto.is_empty()).then(|| texto.to_owned())
        };
        if let Some(endereco) = preenchido(local) {
            return Ok(Self {
                endereco,
                de_teste: true,
            });
        }
        match embutido.and_then(preenchido) {
            // Sem TLS, o token iria aberto pela internet.
            Some(endereco) if !endereco.starts_with("https://") => Err(Erro::Configuracao(
                "o endereço da compilação precisa de https://".to_owned(),
            )),
            Some(endereco) => Ok(Self {
                endereco,
                de_teste: false,
            }),
            None => Ok(Self {
                endereco: DA_PROPRIA_MAQUINA.to_owned(),
                de_teste: true,
            }),
        }
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    const OFICIAL: Option<&str> = Some("https://jogo.exemplo.test:8443\n");

    #[test]
    fn a_configuracao_local_vale_mais_que_a_compilacao() {
        let local = Destino::escolher(" http://127.0.0.1:9000 ", OFICIAL).unwrap();
        assert_eq!(local.endereco, "http://127.0.0.1:9000");
        assert!(local.de_teste);

        let oficial = Destino::escolher("", OFICIAL).unwrap();
        assert_eq!(oficial.endereco, "https://jogo.exemplo.test:8443");
        assert!(!oficial.de_teste);
    }

    #[test]
    fn sem_endereco_na_compilacao_e_a_propria_maquina() {
        // Secret que não existe chega vazio.
        for embutido in [None, Some("")] {
            let destino = Destino::escolher("", embutido).unwrap();
            assert_eq!(destino.endereco, DA_PROPRIA_MAQUINA);
            assert!(destino.de_teste);
        }
    }

    #[test]
    fn a_compilacao_nao_aceita_endereco_sem_tls() {
        let erro = Destino::escolher("", Some("http://jogo.exemplo.test")).unwrap_err();
        assert_eq!(erro.codigo(), "configuracao_invalida");
    }
}
