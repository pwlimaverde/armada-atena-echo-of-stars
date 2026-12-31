//! Entrada do motor: as peças de cada lado, como na referência.

use std::fmt;

use serde::Deserialize;

use crate::caminho::Lado;
use crate::constantes::{Arma, Modulo, Nave};

/// Uma peça da formação. A ordem delas na lista faz parte da entrada: nave-mãe,
/// naves na ordem salva e módulos na ordem salva.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Peca {
    /// Setor do cubo, de 0 a 2. No módulo não conta, e a referência usa -1.
    #[serde(rename = "z")]
    pub setor: i8,
    /// Espaço no setor, de 0 a 8, da frente para trás, 3 por linha.
    #[serde(rename = "s")]
    pub espaco: u8,
    #[serde(rename = "p")]
    pub codigo: Codigo,
    /// De 1 a 3. Na nave-mãe, conforme o rank.
    #[serde(rename = "lv")]
    pub nivel: u8,
    /// Só nas naves.
    #[serde(rename = "a", default)]
    pub atributos: Atributos,
    /// Arma escolhida no nível 1, só nas naves. Sem ela, a principal é a de
    /// mais pontos e, no empate, a primeira na ordem laser, míssil e bomba.
    #[serde(rename = "w", default)]
    pub arma_principal: Option<Arma>,
    /// Nível do defletor acoplado, só nas naves. 0 é sem defletor.
    #[serde(rename = "d", default)]
    pub defletor: u8,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub enum Codigo {
    #[serde(rename = "t")]
    NaveMae,
    #[serde(untagged)]
    Nave(Nave),
    #[serde(untagged)]
    Modulo(Modulo),
}

/// Pontos de cada atributo da nave.
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct Atributos {
    #[serde(rename = "L")]
    pub laser: f64,
    #[serde(rename = "M")]
    pub missil: f64,
    #[serde(rename = "B")]
    pub bomba: f64,
    #[serde(rename = "l")]
    pub antilaser: f64,
    #[serde(rename = "m")]
    pub antimissil: f64,
    #[serde(rename = "b")]
    pub antibomba: f64,
}

impl Atributos {
    pub fn ataque(&self, arma: Arma) -> f64 {
        match arma {
            Arma::Laser => self.laser,
            Arma::Missil => self.missil,
            Arma::Bomba => self.bomba,
        }
    }

    pub fn escudo(&self, arma: Arma) -> f64 {
        match arma {
            Arma::Laser => self.antilaser,
            Arma::Missil => self.antimissil,
            Arma::Bomba => self.antibomba,
        }
    }
}

/// Formação que o motor não tem como calcular. Os limites de montagem são
/// conferidos por quem chama, e não aqui.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ErroFormacao {
    SemNaveMae {
        lado: Lado,
    },
    /// Setor ou espaço fora do cubo. `peca` é a posição na lista.
    ForaDoCubo {
        lado: Lado,
        peca: usize,
    },
    /// Nível da peça ou do defletor que não existe.
    NivelInvalido {
        lado: Lado,
        peca: usize,
    },
}

impl fmt::Display for ErroFormacao {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::SemNaveMae { lado } => write!(f, "formação {lado:?} sem nave-mãe"),
            Self::ForaDoCubo { lado, peca } => {
                write!(f, "peça {peca} da formação {lado:?} fora do cubo")
            }
            Self::NivelInvalido { lado, peca } => {
                write!(f, "peça {peca} da formação {lado:?} com nível inválido")
            }
        }
    }
}

impl std::error::Error for ErroFormacao {}

/// Recusa só o que a referência não sabe calcular.
pub(crate) fn conferir(lado: Lado, pecas: &[Peca]) -> Result<(), ErroFormacao> {
    for (peca, x) in pecas.iter().enumerate() {
        if !(1..=3).contains(&x.nivel) || x.defletor > 3 {
            return Err(ErroFormacao::NivelInvalido { lado, peca });
        }
        let no_cubo = (0..=2).contains(&x.setor) && x.espaco <= 8;
        if !no_cubo && !matches!(x.codigo, Codigo::Modulo(_)) {
            return Err(ErroFormacao::ForaDoCubo { lado, peca });
        }
    }
    if !pecas.iter().any(|x| x.codigo == Codigo::NaveMae) {
        return Err(ErroFormacao::SemNaveMae { lado });
    }
    Ok(())
}

#[cfg(test)]
mod testes {
    use super::*;

    fn pecas(json: &str) -> Vec<Peca> {
        serde_json::from_str(json).unwrap()
    }

    #[test]
    fn peca_e_lida_no_formato_da_referencia() {
        let lidas = pecas(
            r#"[{"z":1,"s":7,"p":"t","lv":2},
                {"z":0,"s":3,"p":"nc","lv":1,"a":{"M":5,"b":5},"w":"M","d":3},
                {"z":-1,"s":0,"p":"be","lv":1}]"#,
        );
        let codigos: Vec<Codigo> = lidas.iter().map(|x| x.codigo).collect();
        assert_eq!(
            codigos,
            [
                Codigo::NaveMae,
                Codigo::Nave(Nave::Nc),
                Codigo::Modulo(Modulo::Superdefletor)
            ]
        );
        let nave = &lidas[1];
        assert_eq!(nave.arma_principal, Some(Arma::Missil));
        assert_eq!(nave.defletor, 3);
        assert_eq!(nave.atributos.ataque(Arma::Missil), 5.0);
        assert_eq!(nave.atributos.escudo(Arma::Bomba), 5.0);
        assert_eq!(nave.atributos.escudo(Arma::Missil), 0.0);
        assert_eq!(conferir(Lado::A, &lidas), Ok(()));
    }

    #[test]
    fn formacao_que_nao_da_para_calcular_e_recusada() {
        let lado = Lado::B;
        let casos = [
            ("[]", ErroFormacao::SemNaveMae { lado }),
            (
                r#"[{"z":1,"s":9,"p":"t","lv":1}]"#,
                ErroFormacao::ForaDoCubo { lado, peca: 0 },
            ),
            (
                r#"[{"z":1,"s":7,"p":"t","lv":1},{"z":-1,"s":0,"p":"fi","lv":1}]"#,
                ErroFormacao::ForaDoCubo { lado, peca: 1 },
            ),
            (
                r#"[{"z":1,"s":7,"p":"t","lv":0}]"#,
                ErroFormacao::NivelInvalido { lado, peca: 0 },
            ),
            (
                r#"[{"z":1,"s":7,"p":"t","lv":1},{"z":1,"s":0,"p":"fi","lv":1,"d":4}]"#,
                ErroFormacao::NivelInvalido { lado, peca: 1 },
            ),
        ];
        for (json, erro) in casos {
            assert_eq!(conferir(lado, &pecas(json)), Err(erro), "{json}");
        }
    }
}
