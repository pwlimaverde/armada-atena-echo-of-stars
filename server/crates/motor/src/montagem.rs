//! Regras de montagem da formação salva pelo jogador.
//!
//! São as 7 regras de "Validar a formação", na parte 16 da especificação
//! técnica. A entrada vem do jogador: nada aqui pode entrar em pânico.

use std::collections::HashMap;
use std::fmt;

use serde::Deserialize;

use crate::constantes::{Arma, Constantes, Modulo, Nave, Nivel};
use crate::formacao::{Atributos, Codigo, Peca};

/// Formação como o jogo a envia. Não tem nave-mãe, níveis nem atributos: a
/// nave-mãe é do servidor, e o resto pertence aos [`Modelos`] do jogador.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Formacao {
    pub naves: Vec<NaveMontada>,
    pub modulos: Vec<Modulo>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NaveMontada {
    #[serde(rename = "p")]
    pub nave: Nave,
    #[serde(rename = "q")]
    pub quadrante: Quadrante,
    #[serde(rename = "d")]
    pub defletor: bool,
}

/// Um dos 27 quadrantes do cubo. Só nasce de um código válido, como `C1F`:
/// setor (S, C, I), coluna (1 a 3) e linha (F, M, T).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(try_from = "String")]
pub struct Quadrante {
    setor: i8,
    espaco: u8,
}

impl Quadrante {
    /// C2T, sempre.
    pub const DA_NAVE_MAE: Self = Self {
        setor: 1,
        espaco: 7,
    };
}

impl TryFrom<&str> for Quadrante {
    type Error = ErroQuadrante;

    fn try_from(codigo: &str) -> Result<Self, ErroQuadrante> {
        let &[setor, coluna, linha] = codigo.as_bytes() else {
            return Err(ErroQuadrante);
        };
        let setor = match setor {
            b'S' => 0,
            b'C' => 1,
            b'I' => 2,
            _ => return Err(ErroQuadrante),
        };
        let coluna = match coluna {
            b'1' => 0,
            b'2' => 1,
            b'3' => 2,
            _ => return Err(ErroQuadrante),
        };
        let linha = match linha {
            b'F' => 0,
            b'M' => 1,
            b'T' => 2,
            _ => return Err(ErroQuadrante),
        };
        Ok(Self {
            setor,
            espaco: linha * 3 + coluna,
        })
    }
}

impl TryFrom<String> for Quadrante {
    type Error = ErroQuadrante;

    fn try_from(codigo: String) -> Result<Self, ErroQuadrante> {
        Self::try_from(codigo.as_str())
    }
}

/// O texto não é um dos 27 quadrantes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ErroQuadrante;

impl fmt::Display for ErroQuadrante {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("quadrante inexistente")
    }
}

impl std::error::Error for ErroQuadrante {}

/// Peças que o jogador liberou. O que não está aqui não foi liberado.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Modelos {
    pub naves: HashMap<Nave, ModeloDeNave>,
    /// Nível de cada módulo.
    pub modulos: HashMap<Modulo, u8>,
    /// Nível do defletor.
    pub defletor: Option<u8>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModeloDeNave {
    pub nivel: u8,
    /// Um por nível. O primeiro é a arma principal.
    pub atributos: Vec<Atributo>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Atributo {
    Arma(Arma),
    /// Protege contra a arma indicada.
    Escudo(Arma),
}

impl Atributo {
    /// Lê a letra da referência: maiúscula é arma, e minúscula, escudo.
    pub fn ler(letra: char) -> Option<Self> {
        Some(match letra {
            'L' => Self::Arma(Arma::Laser),
            'M' => Self::Arma(Arma::Missil),
            'B' => Self::Arma(Arma::Bomba),
            'l' => Self::Escudo(Arma::Laser),
            'm' => Self::Escudo(Arma::Missil),
            'b' => Self::Escudo(Arma::Bomba),
            _ => return None,
        })
    }
}

/// Regra de montagem quebrada. O texto é a frase para o jogador.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ErroMontagem {
    /// O nível do jogador não está na tabela.
    NivelDoJogadorInvalido,
    NavesDemais {
        limite: usize,
        usadas: usize,
    },
    /// Dá para salvar assim, mas não para lutar.
    NavesFaltando {
        exigidas: usize,
        usadas: usize,
    },
    NaveRepetida(Nave),
    QuadranteDaNaveMae,
    QuadranteRepetido,
    ModulosDemais {
        modulo: Modulo,
        limite: usize,
        usados: usize,
    },
    EncaixesDemais {
        limite: usize,
        usados: usize,
    },
    /// Nave, módulo ou defletor que o jogador não liberou.
    PecaNaoLiberada,
    /// Nível de modelo que não existe.
    NivelDaPecaInvalido,
    /// Faltam ou sobram atributos para o nível da nave.
    AtributosIncompletos(Nave),
    AtributoRepetido(Nave),
    PrimeiroAtributoSemArma(Nave),
}

impl ErroMontagem {
    /// Identificação estável, para o metadado `erro` da resposta.
    pub fn codigo(&self) -> &'static str {
        match self {
            Self::NivelDoJogadorInvalido => "nivel_do_jogador_invalido",
            Self::NavesDemais { .. } => "naves_demais",
            Self::NavesFaltando { .. } => "naves_faltando",
            Self::NaveRepetida(_) => "nave_repetida",
            Self::QuadranteDaNaveMae => "quadrante_da_nave_mae",
            Self::QuadranteRepetido => "quadrante_repetido",
            Self::ModulosDemais { .. } => "modulos_demais",
            Self::EncaixesDemais { .. } => "encaixes_demais",
            Self::PecaNaoLiberada => "peca_nao_liberada",
            Self::NivelDaPecaInvalido => "nivel_da_peca_invalido",
            Self::AtributosIncompletos(_) => "atributos_incompletos",
            Self::AtributoRepetido(_) => "atributo_repetido",
            Self::PrimeiroAtributoSemArma(_) => "primeiro_atributo_sem_arma",
        }
    }
}

impl fmt::Display for ErroMontagem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NivelDoJogadorInvalido => f.write_str("O nível do jogador não existe."),
            Self::NavesDemais { limite, usadas } => write!(
                f,
                "Seu nível permite {limite} naves, e a formação usa {usadas}."
            ),
            Self::NavesFaltando { exigidas, usadas } => write!(
                f,
                "Para lutar, a formação precisa de {exigidas} naves, e tem {usadas}."
            ),
            Self::NaveRepetida(_) => f.write_str("A formação só aceita uma nave de cada modelo."),
            Self::QuadranteDaNaveMae => f.write_str("O quadrante C2T é da nave-mãe."),
            Self::QuadranteRepetido => f.write_str("Cada quadrante só aceita uma nave."),
            Self::ModulosDemais { limite, usados, .. } => write!(
                f,
                "O limite deste módulo é {limite}, e a formação usa {usados}."
            ),
            Self::EncaixesDemais { limite, usados } => write!(
                f,
                "Sua nave-mãe tem {limite} encaixes, e a formação usa {usados}."
            ),
            Self::PecaNaoLiberada => {
                f.write_str("A formação usa uma peça que você ainda não liberou.")
            }
            Self::NivelDaPecaInvalido => f.write_str("A formação usa uma peça de nível inválido."),
            Self::AtributosIncompletos(_) => {
                f.write_str("Escolha um atributo para cada nível da nave.")
            }
            Self::AtributoRepetido(_) => f.write_str("A nave não pode repetir atributo."),
            Self::PrimeiroAtributoSemArma(_) => {
                f.write_str("O primeiro atributo da nave precisa ser uma arma.")
            }
        }
    }
}

impl std::error::Error for ErroMontagem {}

/// Confere se a formação pode ser salva. Pode faltar nave e sobrar encaixe:
/// para lutar, use [`montar`].
///
/// `nivel` é o do jogador, de 1 a 9. Devolve a primeira regra quebrada, na
/// ordem da especificação.
pub fn validar(k: &Constantes, nivel: u8, f: &Formacao, m: &Modelos) -> Result<(), ErroMontagem> {
    let limites = limites(k, nivel)?;
    conferir_naves(limites, &f.naves)?;
    conferir_modulos(k, limites, f)?;
    conferir_modelos(f, m)
}

/// Valida a formação, exige todas as naves do nível e devolve a entrada do
/// motor: nave-mãe em C2T, naves na ordem salva e módulos na ordem salva.
pub fn montar(
    k: &Constantes,
    nivel: u8,
    f: &Formacao,
    m: &Modelos,
) -> Result<Vec<Peca>, ErroMontagem> {
    validar(k, nivel, f, m)?;
    let limites = limites(k, nivel)?;
    let exigidas = usize::from(limites.naves);
    if f.naves.len() < exigidas {
        return Err(ErroMontagem::NavesFaltando {
            exigidas,
            usadas: f.naves.len(),
        });
    }

    let mut pecas = vec![Peca {
        setor: Quadrante::DA_NAVE_MAE.setor,
        espaco: Quadrante::DA_NAVE_MAE.espaco,
        codigo: Codigo::NaveMae,
        nivel: limites.rank + 1,
        atributos: Atributos::default(),
        arma_principal: None,
        defletor: 0,
    }];
    for x in &f.naves {
        let modelo = modelo_da_nave(m, x.nave)?;
        pecas.push(Peca {
            setor: x.quadrante.setor,
            espaco: x.quadrante.espaco,
            codigo: Codigo::Nave(x.nave),
            nivel: modelo.nivel,
            atributos: pontos(k, &modelo.atributos),
            arma_principal: arma_principal(modelo),
            defletor: if x.defletor { nivel_do_defletor(m)? } else { 0 },
        });
    }
    for &modulo in &f.modulos {
        pecas.push(Peca {
            setor: -1,
            espaco: 0,
            codigo: Codigo::Modulo(modulo),
            nivel: nivel_do_modulo(m, modulo)?,
            atributos: Atributos::default(),
            arma_principal: None,
            defletor: 0,
        });
    }
    Ok(pecas)
}

fn limites(k: &Constantes, nivel: u8) -> Result<&Nivel, ErroMontagem> {
    usize::from(nivel)
        .checked_sub(1)
        .and_then(|i| k.niveis.get(i))
        .ok_or(ErroMontagem::NivelDoJogadorInvalido)
}

/// Regras 2 e 3. A quantidade vem antes: limita o trabalho com lista enorme.
fn conferir_naves(limites: &Nivel, naves: &[NaveMontada]) -> Result<(), ErroMontagem> {
    let limite = usize::from(limites.naves);
    if naves.len() > limite {
        return Err(ErroMontagem::NavesDemais {
            limite,
            usadas: naves.len(),
        });
    }
    for (i, x) in naves.iter().enumerate() {
        let anteriores = &naves[..i];
        if anteriores.iter().any(|y| y.nave == x.nave) {
            return Err(ErroMontagem::NaveRepetida(x.nave));
        }
        if x.quadrante == Quadrante::DA_NAVE_MAE {
            return Err(ErroMontagem::QuadranteDaNaveMae);
        }
        if anteriores.iter().any(|y| y.quadrante == x.quadrante) {
            return Err(ErroMontagem::QuadranteRepetido);
        }
    }
    Ok(())
}

/// Regras 4 e 5.
fn conferir_modulos(k: &Constantes, limites: &Nivel, f: &Formacao) -> Result<(), ErroMontagem> {
    for modulo in k.modulos {
        let limite = usize::from(match modulo {
            Modulo::Hangar => k.batalha.limite_de_modulos.hangar,
            _ => k.batalha.limite_de_modulos.demais,
        });
        let usados = f.modulos.iter().filter(|&&x| x == modulo).count();
        if usados > limite {
            return Err(ErroMontagem::ModulosDemais {
                modulo,
                limite,
                usados,
            });
        }
    }
    let limite = usize::from(limites.encaixes);
    let usados = f.modulos.len() + f.naves.iter().filter(|x| x.defletor).count();
    if usados > limite {
        return Err(ErroMontagem::EncaixesDemais { limite, usados });
    }
    Ok(())
}

/// Regras 6 e 7.
fn conferir_modelos(f: &Formacao, m: &Modelos) -> Result<(), ErroMontagem> {
    for x in &f.naves {
        modelo_da_nave(m, x.nave)?;
        if x.defletor {
            nivel_do_defletor(m)?;
        }
    }
    for &modulo in &f.modulos {
        nivel_do_modulo(m, modulo)?;
    }
    for x in &f.naves {
        conferir_atributos(x.nave, modelo_da_nave(m, x.nave)?)?;
    }
    Ok(())
}

/// Regra 7, para uma nave só: um atributo por nível, sem repetir, e o primeiro
/// é arma.
pub fn conferir_atributos(nave: Nave, modelo: &ModeloDeNave) -> Result<(), ErroMontagem> {
    let atributos = &modelo.atributos;
    if atributos.len() != usize::from(modelo.nivel) {
        return Err(ErroMontagem::AtributosIncompletos(nave));
    }
    if arma_principal(modelo).is_none() {
        return Err(ErroMontagem::PrimeiroAtributoSemArma(nave));
    }
    if (1..atributos.len()).any(|i| atributos[..i].contains(&atributos[i])) {
        return Err(ErroMontagem::AtributoRepetido(nave));
    }
    Ok(())
}

fn modelo_da_nave(m: &Modelos, nave: Nave) -> Result<&ModeloDeNave, ErroMontagem> {
    let modelo = m.naves.get(&nave).ok_or(ErroMontagem::PecaNaoLiberada)?;
    nivel_existente(modelo.nivel)?;
    Ok(modelo)
}

fn nivel_do_modulo(m: &Modelos, modulo: Modulo) -> Result<u8, ErroMontagem> {
    let nivel = m.modulos.get(&modulo);
    nivel_existente(*nivel.ok_or(ErroMontagem::PecaNaoLiberada)?)
}

fn nivel_do_defletor(m: &Modelos) -> Result<u8, ErroMontagem> {
    nivel_existente(m.defletor.ok_or(ErroMontagem::PecaNaoLiberada)?)
}

fn nivel_existente(nivel: u8) -> Result<u8, ErroMontagem> {
    if (1..=3).contains(&nivel) {
        Ok(nivel)
    } else {
        Err(ErroMontagem::NivelDaPecaInvalido)
    }
}

fn arma_principal(modelo: &ModeloDeNave) -> Option<Arma> {
    match modelo.atributos.first() {
        Some(&Atributo::Arma(arma)) => Some(arma),
        _ => None,
    }
}

fn pontos(k: &Constantes, atributos: &[Atributo]) -> Atributos {
    let mut a = Atributos::default();
    for atributo in atributos {
        let campo = match atributo {
            Atributo::Arma(Arma::Laser) => &mut a.laser,
            Atributo::Arma(Arma::Missil) => &mut a.missil,
            Atributo::Arma(Arma::Bomba) => &mut a.bomba,
            Atributo::Escudo(Arma::Laser) => &mut a.antilaser,
            Atributo::Escudo(Arma::Missil) => &mut a.antimissil,
            Atributo::Escudo(Arma::Bomba) => &mut a.antibomba,
        };
        *campo = k.batalha.pontos_por_atributo;
    }
    a
}

#[cfg(test)]
mod testes;
