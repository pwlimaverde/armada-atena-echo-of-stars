//! Textos, frotas e prêmios da Academia e da campanha, de
//! `dados/campanha_e_academia.json`. O arquivo é a cópia do de `doc_dev/`, e o
//! CI compara os dois. Mudar texto ou frota não mexe no código.

use motor::Peca;
use serde::Deserialize;

use crate::regras::{Premio, RivaisDoConteudo};

/// O banco só aceita estes números, em `licao_feita` e `missao_feita`.
const LICOES: usize = 6;
const MISSOES: usize = 18;

const CAPITULOS: usize = 3;
const MISSOES_POR_CAPITULO: i16 = 6;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Conteudo {
    /// Nota para quem edita o arquivo.
    pub sobre: String,
    pub farois: Vec<String>,
    pub prologo: Vec<String>,
    pub capitulos: Vec<Capitulo>,
    pub licoes: Vec<Licao>,
    pub missoes: Vec<Missao>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Capitulo {
    pub nome: String,
    /// Da formação que as missões usam.
    pub rank: u8,
    pub tema: String,
    /// Prêmio de cada missão.
    pub xp: i16,
    pub moedas: i16,
}

impl Capitulo {
    pub fn premio(&self) -> Premio {
        Premio {
            xp: self.xp,
            moedas: self.moedas,
        }
    }
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Licao {
    #[serde(rename = "n")]
    pub numero: i16,
    pub titulo: String,
    pub situacao: String,
    pub explicacao: String,
    pub xp: i16,
    pub moedas: i16,
    /// A primeira é a certa: é a única que vence no motor.
    pub opcoes: Vec<Opcao>,
    pub rival: Vec<Peca>,
}

impl Licao {
    pub fn premio(&self) -> Premio {
        Premio {
            xp: self.xp,
            moedas: self.moedas,
        }
    }
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Opcao {
    pub texto: String,
    pub frota: Vec<Peca>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Missao {
    #[serde(rename = "n")]
    pub numero: i16,
    /// De 1 a 9.
    pub farol: u8,
    pub nivel_minimo: u8,
    pub titulo: String,
    pub historia: String,
    pub dica: String,
    /// `None` na última, que copia a do jogador.
    pub frota: Option<Vec<Peca>>,
}

#[derive(Debug, thiserror::Error)]
pub enum ErroDeConteudo {
    #[error("campanha_e_academia.json não pôde ser lido: {0}")]
    Formato(#[from] serde_json::Error),
    #[error("campanha_e_academia.json: {0}")]
    Regra(&'static str),
}

impl Conteudo {
    pub fn embutido() -> Result<Self, ErroDeConteudo> {
        let conteudo: Self =
            serde_json::from_str(include_str!("../dados/campanha_e_academia.json"))?;
        conteudo.conferir()?;
        Ok(conteudo)
    }

    /// O que o resto do servidor supõe do arquivo.
    fn conferir(&self) -> Result<(), ErroDeConteudo> {
        let licoes = self.licoes.iter().map(|x| x.numero);
        let missoes = self.missoes.iter().map(|x| x.numero);
        if !licoes.eq((1..).take(LICOES)) || !missoes.eq((1..).take(MISSOES)) {
            return Err(ErroDeConteudo::Regra(
                "são 6 lições e 18 missões, numeradas em ordem",
            ));
        }
        if self.capitulos.len() != CAPITULOS {
            return Err(ErroDeConteudo::Regra("são 3 capítulos"));
        }
        let mut frotas = self.missoes.iter().map(|x| x.frota.is_some());
        if frotas.next_back() != Some(false) || !frotas.all(|tem| tem) {
            return Err(ErroDeConteudo::Regra("só a última missão não tem frota"));
        }
        Ok(())
    }

    /// `None` se a lição não existe.
    pub fn licao(&self, numero: i32) -> Option<&Licao> {
        self.licoes.iter().find(|x| i32::from(x.numero) == numero)
    }

    /// A missão e o capítulo dela. `None` se não existe.
    pub fn missao(&self, numero: i32) -> Option<(&Missao, &Capitulo)> {
        self.missoes_e_capitulos()
            .find(|(missao, _)| i32::from(missao.numero) == numero)
    }

    /// Na ordem em que abrem.
    pub fn missoes_e_capitulos(&self) -> impl Iterator<Item = (&Missao, &Capitulo)> {
        self.missoes.iter().filter_map(|missao| {
            let capitulo = usize::try_from((missao.numero - 1) / MISSOES_POR_CAPITULO).ok()?;
            Some((missao, self.capitulos.get(capitulo)?))
        })
    }

    /// Nome e tema do rival.
    pub(crate) fn rival_da_licao(
        &self,
        nomes: &RivaisDoConteudo,
        numero: i16,
    ) -> Option<(String, String)> {
        let licao = self.licao(numero.into())?;
        let nome = if licao.numero == 1 {
            &nomes.primeira_licao
        } else {
            &nomes.licao
        };
        Some((nome.clone(), nomes.tema_da_licao.clone()))
    }

    /// Nome e tema do rival.
    pub(crate) fn rival_da_missao(
        &self,
        nomes: &RivaisDoConteudo,
        numero: i16,
    ) -> Option<(String, String)> {
        let (missao, capitulo) = self.missao(numero.into())?;
        let nome = if missao.frota.is_none() {
            &nomes.eco
        } else if missao.numero % 2 == 0 {
            &nomes.guardiao
        } else {
            &nomes.patrulha
        };
        Some((nome.clone(), capitulo.tema.clone()))
    }
}

#[cfg(test)]
mod testes {
    use std::collections::HashMap;

    use motor::batalha::Vencedor;
    use motor::formacao::Codigo;
    use motor::montagem::{ModeloDeNave, Modelos, NaveMontada, Quadrante};
    use motor::{Constantes, Formacao, Mapa};

    use super::*;
    use crate::pecas::ler_atributos;
    use crate::regras::constantes;
    use crate::time;

    #[test]
    fn em_cada_licao_so_a_primeira_opcao_vence() {
        let (k, mapa) = (constantes().unwrap(), Mapa::novo());
        for licao in Conteudo::embutido().unwrap().licoes {
            for (i, opcao) in licao.opcoes.iter().enumerate() {
                let luta = motor::simular(&k, &mapa, &opcao.frota, &licao.rival).unwrap();

                let venceu = luta.vencedor == Vencedor::A;
                assert_eq!(venceu, i == 0, "lição {}, {}", licao.numero, opcao.texto);
            }
        }
    }

    /// Remonta a frota com as regras do jogador e confere que sai igual.
    fn remontar(k: &Constantes, nivel: u8, frota: &[Peca]) -> Vec<Peca> {
        let mut formacao = Formacao::default();
        let mut modelos = Modelos::default();
        let mut niveis = HashMap::new();
        for peca in frota {
            let anterior = niveis.insert(time::codigo(peca.codigo), peca.nivel);
            assert!(anterior.is_none_or(|nivel| nivel == peca.nivel));
            match peca.codigo {
                Codigo::NaveMae => {}
                Codigo::Nave(nave) => {
                    let setor = ["S", "C", "I"][usize::try_from(peca.setor).unwrap()];
                    let linha = ["F", "M", "T"][usize::from(peca.espaco / 3)];
                    let codigo = format!("{setor}{}{linha}", peca.espaco % 3 + 1);
                    formacao.naves.push(NaveMontada {
                        nave,
                        quadrante: Quadrante::try_from(codigo).unwrap(),
                        defletor: peca.defletor > 0,
                    });
                    if peca.defletor > 0 {
                        modelos.defletor = Some(peca.defletor);
                    }
                    let modelo = ModeloDeNave {
                        nivel: peca.nivel,
                        atributos: ler_atributos(&time::atributos(peca)).unwrap(),
                    };
                    modelos.naves.insert(nave, modelo);
                }
                Codigo::Modulo(modulo) => {
                    formacao.modulos.push(modulo);
                    modelos.modulos.insert(modulo, peca.nivel);
                }
            }
        }
        motor::montar(k, nivel, &formacao, &modelos).unwrap()
    }

    #[test]
    fn as_17_frotas_fixas_passam_nas_regras_de_montagem() {
        let k = constantes().unwrap();
        let conteudo = Conteudo::embutido().unwrap();
        let mut frotas = 0;
        for missao in &conteudo.missoes {
            let Some(frota) = &missao.frota else { continue };

            let remontada = remontar(&k, missao.nivel_minimo, frota);

            assert_eq!(&remontada, frota, "missão {}", missao.numero);
            frotas += 1;
        }
        assert_eq!(frotas, 17);
    }

    #[test]
    fn cada_farol_abre_no_nivel_do_mesmo_numero_e_no_rank_do_capitulo() {
        let k = constantes().unwrap();
        let conteudo = Conteudo::embutido().unwrap();
        for (missao, capitulo) in conteudo.missoes_e_capitulos() {
            assert_eq!(missao.nivel_minimo, missao.farol);
            assert_eq!(i32::from(missao.farol), (i32::from(missao.numero) + 1) / 2);
            let nivel = &k.niveis[usize::from(missao.nivel_minimo) - 1];
            assert_eq!(nivel.rank, capitulo.rank, "missão {}", missao.numero);
        }
        assert_eq!(conteudo.missoes_e_capitulos().count(), 18);
        assert_eq!(conteudo.farois.len(), 9);
    }
}
