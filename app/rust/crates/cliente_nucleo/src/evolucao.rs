//! A evolução das peças: liberar, subir de nível e trocar atributos. Os custos e os
//! níveis são os do servidor, e é ele quem cobra. Conferir aqui é ajuda para a tela.

use contrato::v1;

use crate::frota::{Jogador, quantidade};

/// Uma peça que existe, liberada ou não.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PecaDoJogo {
    pub peca: String,
    /// Moedas para chegar a cada nível. O primeiro custo é o de liberar.
    pub custos: Vec<i32>,
    /// Uma letra por atributo possível: maiúscula é arma, minúscula é escudo. Só
    /// naves têm.
    pub atributos: String,
}

/// Uma peça liberada.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Modelo {
    pub peca: String,
    pub nivel: usize,
    /// Um por nível. O primeiro é a arma principal.
    pub atributos: String,
}

/// O pedido que vai ao servidor. Repetido, dá no mesmo e não cobra de novo.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Mudanca {
    Liberar {
        peca: String,
    },
    Subir {
        peca: String,
        /// Aonde a peça chega.
        nivel: i32,
        /// Vazio se a peça não é nave.
        atributo: String,
    },
    Trocar {
        peca: String,
        /// Todos, um por nível.
        atributos: String,
    },
}

/// Por que a mudança não vale. Os códigos são os do servidor, menos `nivel_maximo`:
/// a tela nem pede um nível que não existe.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum ErroDeEvolucao {
    #[error("custa {custo} moedas, e há {moedas}")]
    MoedasInsuficientes { custo: i32, moedas: i32 },
    #[error("falta escolher o atributo")]
    AtributosIncompletos,
    #[error("atributo repetido")]
    AtributoRepetido,
    #[error("o primeiro atributo não é arma")]
    PrimeiroAtributoSemArma,
    #[error("peça não liberada")]
    PecaNaoLiberada,
    #[error("a peça já está no último nível")]
    NivelMaximo,
}

impl ErroDeEvolucao {
    pub fn codigo(self) -> &'static str {
        match self {
            Self::MoedasInsuficientes { .. } => "moedas_insuficientes",
            Self::AtributosIncompletos => "atributos_incompletos",
            Self::AtributoRepetido => "atributo_repetido",
            Self::PrimeiroAtributoSemArma => "primeiro_atributo_sem_arma",
            Self::PecaNaoLiberada => "peca_nao_liberada",
            Self::NivelMaximo => "nivel_maximo",
        }
    }

    /// Os números da frase: o custo e o saldo.
    pub fn numeros(self) -> Option<(i32, i32)> {
        match self {
            Self::MoedasInsuficientes { custo, moedas } => Some((custo, moedas)),
            _ => None,
        }
    }
}

/// O estado da tela de evolução.
#[derive(Debug, Clone)]
pub struct Evolucao {
    jogador: Jogador,
    escolhida: PecaDoJogo,
    /// Para o próximo nível da nave escolhida.
    novo: Option<char>,
}

impl Evolucao {
    /// Sem a lista de peças do servidor, não há o que mostrar.
    pub fn nova(jogador: Jogador) -> Option<Self> {
        let escolhida = jogador.pecas.first()?.clone();
        Some(Self {
            jogador,
            escolhida,
            novo: None,
        })
    }

    /// Troca o que veio do servidor. O atributo escolhido só fica se ainda serve.
    pub fn atualizar(&mut self, jogador: Jogador) {
        let nivel = self.nivel();
        let Some(escolhida) = achar(&jogador, &self.escolhida.peca) else {
            return;
        };
        self.escolhida = escolhida.clone();
        self.jogador = jogador;
        let atributos = self.atributos();
        if self.nivel() != nivel || self.novo.is_some_and(|novo| atributos.contains(novo)) {
            self.novo = None;
        }
    }

    pub fn jogador(&self) -> &Jogador {
        &self.jogador
    }

    pub fn escolhida(&self) -> &PecaDoJogo {
        &self.escolhida
    }

    /// Falso se a peça não existe.
    pub fn escolher(&mut self, peca: &str) -> bool {
        let Some(escolhida) = achar(&self.jogador, peca) else {
            return false;
        };
        self.escolhida = escolhida.clone();
        self.novo = None;
        true
    }

    /// Zero se a peça não foi liberada.
    pub fn nivel_de(&self, peca: &str) -> usize {
        self.modelo(peca).map_or(0, |modelo| modelo.nivel)
    }

    /// Para liberar, ou para o próximo nível. `None` no último.
    pub fn custo_de(&self, peca: &str) -> Option<i32> {
        let custos = &achar(&self.jogador, peca)?.custos;
        custos.get(self.nivel_de(peca)).copied()
    }

    /// O da peça escolhida.
    pub fn nivel(&self) -> usize {
        self.nivel_de(&self.escolhida.peca)
    }

    /// Os da peça escolhida, um por nível.
    pub fn atributos(&self) -> &str {
        self.modelo(&self.escolhida.peca)
            .map_or("", |modelo| &modelo.atributos)
    }

    pub fn novo(&self) -> Option<char> {
        self.novo
    }

    /// Os lugares de atributo que a tela mostra: os que a nave tem e, se ela ainda
    /// sobe, o do próximo nível.
    pub fn lugares(&self) -> usize {
        let nivel = self.nivel();
        if self.escolhida.atributos.is_empty() || nivel == 0 {
            0
        } else {
            self.escolhida.custos.len().min(nivel + 1)
        }
    }

    /// As letras que cabem no lugar: no primeiro, só armas.
    pub fn opcoes(&self, lugar: usize) -> impl Iterator<Item = char> {
        let existe = lugar < self.lugares();
        let letras = self.escolhida.atributos.chars();
        letras.filter(move |letra| existe && (lugar > 0 || letra.is_ascii_uppercase()))
    }

    /// Falso se a letra repetiria um atributo ou deixaria a nave sem arma principal.
    pub fn pode(&self, lugar: usize, letra: &str) -> bool {
        if lugar < self.nivel() {
            self.troca(lugar, letra).is_ok()
        } else {
            lugar < self.lugares() && !self.atributos().contains(letra)
        }
    }

    /// O atributo do próximo nível. Escolher de novo o mesmo desfaz a escolha.
    pub fn escolher_atributo(&mut self, letra: &str) -> Result<(), ErroDeEvolucao> {
        let letra = self.ler(letra)?;
        if self.atributos().contains(letra) {
            return Err(ErroDeEvolucao::AtributoRepetido);
        }
        self.novo = (self.novo != Some(letra)).then_some(letra);
        Ok(())
    }

    /// O que o toque no botão pede: liberar a peça ou subir um nível. As conferências
    /// seguem a ordem do servidor.
    pub fn compra(&self) -> Result<Mudanca, ErroDeEvolucao> {
        let peca = self.escolhida.peca.clone();
        let custo = self.custo_de(&peca).ok_or(ErroDeEvolucao::NivelMaximo)?;
        let nivel = self.nivel() + 1;
        let mudanca = if nivel == 1 {
            Mudanca::Liberar { peca }
        } else {
            let atributo = self.novo.map_or_else(String::new, String::from);
            if !self.escolhida.atributos.is_empty() {
                conferir(&format!("{}{atributo}", self.atributos()), nivel)?;
            }
            Mudanca::Subir {
                peca,
                nivel: i32::try_from(nivel).map_err(|_| ErroDeEvolucao::NivelMaximo)?,
                atributo,
            }
        };
        let moedas = self.jogador.moedas;
        if moedas < custo {
            return Err(ErroDeEvolucao::MoedasInsuficientes { custo, moedas });
        }
        Ok(mudanca)
    }

    /// Põe a letra no lugar, de graça. Se outro lugar já a usa, os dois trocam entre
    /// si, para não repetir. `None` se nada muda.
    pub fn troca(&self, lugar: usize, letra: &str) -> Result<Option<Mudanca>, ErroDeEvolucao> {
        let letra = self.ler(letra)?;
        let mut atributos: Vec<char> = self.atributos().chars().collect();
        let Some(&antiga) = atributos.get(lugar) else {
            return Err(ErroDeEvolucao::PecaNaoLiberada);
        };
        if antiga == letra {
            return Ok(None);
        }
        if let Some(outro) = atributos.iter().position(|x| *x == letra) {
            atributos[outro] = antiga;
        }
        atributos[lugar] = letra;
        let atributos = String::from_iter(atributos);
        conferir(&atributos, self.nivel())?;
        Ok(Some(Mudanca::Trocar {
            peca: self.escolhida.peca.clone(),
            atributos,
        }))
    }

    /// A tela só oferece as letras do servidor.
    fn ler(&self, letra: &str) -> Result<char, ErroDeEvolucao> {
        let mut possiveis = self.escolhida.atributos.chars();
        possiveis
            .find(|x| letra.chars().eq([*x]))
            .ok_or(ErroDeEvolucao::AtributosIncompletos)
    }

    fn modelo(&self, peca: &str) -> Option<&Modelo> {
        self.jogador.modelos.iter().find(|x| x.peca == peca)
    }
}

fn achar<'a>(jogador: &'a Jogador, peca: &str) -> Option<&'a PecaDoJogo> {
    jogador.pecas.iter().find(|x| x.peca == peca)
}

fn conferir(atributos: &str, nivel: usize) -> Result<(), ErroDeEvolucao> {
    if atributos.chars().count() != nivel {
        return Err(ErroDeEvolucao::AtributosIncompletos);
    }
    if !atributos.starts_with(|letra: char| letra.is_ascii_uppercase()) {
        return Err(ErroDeEvolucao::PrimeiroAtributoSemArma);
    }
    let mut lidos = atributos.char_indices();
    if lidos.any(|(lugar, letra)| atributos[..lugar].contains(letra)) {
        return Err(ErroDeEvolucao::AtributoRepetido);
    }
    Ok(())
}

impl From<v1::PecaDoJogo> for PecaDoJogo {
    fn from(peca: v1::PecaDoJogo) -> Self {
        Self {
            peca: peca.peca,
            custos: peca.custos,
            atributos: peca.atributos,
        }
    }
}

impl From<v1::Modelo> for Modelo {
    fn from(modelo: v1::Modelo) -> Self {
        Self {
            peca: modelo.peca,
            nivel: quantidade(modelo.nivel),
            atributos: modelo.atributos,
        }
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    const TEXTOS: &str = include_str!("../../../../godot/textos/pt_BR.csv");

    /// Custos que não são os do jogo: o app precisa usar os que recebe.
    fn eu(moedas: i32, modelos: &[(&str, i32, &str)]) -> Jogador {
        let peca = |peca: &str, atributos: &str| v1::PecaDoJogo {
            peca: peca.to_owned(),
            custos: vec![7, 11, 13],
            atributos: atributos.to_owned(),
        };
        let modelos = modelos.iter().map(|&(peca, nivel, atributos)| v1::Modelo {
            peca: peca.to_owned(),
            nivel,
            atributos: atributos.to_owned(),
        });
        v1::Eu {
            moedas,
            modelos: modelos.collect(),
            pecas: vec![peca("fi", "LMBlmb"), peca("br", "")],
            ..v1::Eu::default()
        }
        .into()
    }

    fn evolucao(moedas: i32, modelos: &[(&str, i32, &str)]) -> Evolucao {
        Evolucao::nova(eu(moedas, modelos)).unwrap()
    }

    fn trocar(atributos: &str) -> Result<Option<Mudanca>, ErroDeEvolucao> {
        Ok(Some(Mudanca::Trocar {
            peca: "fi".to_owned(),
            atributos: atributos.to_owned(),
        }))
    }

    #[test]
    fn servidor_sem_a_lista_de_pecas_nao_abre_a_evolucao() {
        assert!(Evolucao::nova(v1::Eu::default().into()).is_none());
    }

    #[test]
    fn liberar_e_subir_usam_o_custo_do_servidor() {
        let mut nave = evolucao(6, &[]);
        assert_eq!((nave.nivel(), nave.custo_de("fi")), (0, Some(7)));
        assert_eq!(nave.lugares(), 0);
        let pouco = ErroDeEvolucao::MoedasInsuficientes {
            custo: 7,
            moedas: 6,
        };
        assert_eq!(nave.compra(), Err(pouco));
        nave.atualizar(eu(7, &[]));
        let peca = "fi".to_owned();
        assert_eq!(nave.compra(), Ok(Mudanca::Liberar { peca }));

        let mut reator = evolucao(11, &[("br", 1, "")]);
        assert!(reator.escolher("br"));
        assert_eq!(reator.lugares(), 0);
        let subir = Mudanca::Subir {
            peca: "br".to_owned(),
            nivel: 2,
            atributo: String::new(),
        };
        assert_eq!(reator.compra(), Ok(subir));
        reator.atualizar(eu(99, &[("br", 3, "")]));
        assert_eq!(reator.custo_de("br"), None);
        assert_eq!(reator.compra(), Err(ErroDeEvolucao::NivelMaximo));
        assert!(!reator.escolher("zz"));
    }

    #[test]
    fn a_nave_so_sobe_com_um_atributo_que_nao_tem() {
        let mut nave = evolucao(99, &[("fi", 1, "L")]);
        assert_eq!(nave.lugares(), 2);
        assert_eq!(nave.compra(), Err(ErroDeEvolucao::AtributosIncompletos));
        assert!(!nave.pode(1, "L"));
        assert!(nave.pode(1, "l"));
        let repetido = nave.escolher_atributo("L");
        assert_eq!(repetido, Err(ErroDeEvolucao::AtributoRepetido));

        nave.escolher_atributo("m").unwrap();
        let subir = Mudanca::Subir {
            peca: "fi".to_owned(),
            nivel: 2,
            atributo: "m".to_owned(),
        };
        assert_eq!(nave.compra(), Ok(subir));

        // Saldo novo não desfaz a escolha; nível novo, sim.
        nave.atualizar(eu(98, &[("fi", 1, "L")]));
        assert_eq!(nave.novo(), Some('m'));
        nave.atualizar(eu(87, &[("fi", 2, "Lm")]));
        assert_eq!(nave.novo(), None);
        nave.escolher_atributo("b").unwrap();
        nave.escolher_atributo("b").unwrap();
        assert_eq!(nave.novo(), None);
    }

    #[test]
    fn trocar_nao_olha_o_saldo_nao_repete_e_mantem_arma_no_nivel_1() {
        let nave = evolucao(0, &[("fi", 3, "LMb")]);

        assert_eq!(nave.troca(0, "B"), trocar("BMb"));
        assert_eq!(nave.troca(2, "l"), trocar("LMl"));
        assert_eq!(nave.troca(0, "L"), Ok(None));
        // A letra já usada troca de lugar com a outra.
        assert_eq!(nave.troca(0, "M"), trocar("MLb"));
        let sem_arma = Err(ErroDeEvolucao::PrimeiroAtributoSemArma);
        assert_eq!(nave.troca(0, "b"), sem_arma);
        assert_eq!(nave.troca(2, "L"), sem_arma);
        assert!(!nave.pode(2, "L"));
        assert!(nave.troca(3, "l").is_err());
        assert!(nave.troca(0, "x").is_err());

        assert_eq!(nave.lugares(), 3);
        assert_eq!(String::from_iter(nave.opcoes(0)), "LMB");
        assert_eq!(String::from_iter(nave.opcoes(1)), "LMBlmb");
        assert_eq!(nave.opcoes(3).count(), 0);
    }

    #[test]
    fn toda_recusa_tem_frase_nos_textos() {
        let erros = [
            ErroDeEvolucao::MoedasInsuficientes {
                custo: 0,
                moedas: 0,
            },
            ErroDeEvolucao::AtributosIncompletos,
            ErroDeEvolucao::AtributoRepetido,
            ErroDeEvolucao::PrimeiroAtributoSemArma,
            ErroDeEvolucao::PecaNaoLiberada,
            ErroDeEvolucao::NivelMaximo,
        ];
        for erro in erros {
            let chave = format!("RECUSA_{},", erro.codigo().to_uppercase());
            let frase = TEXTOS.lines().find(|linha| linha.starts_with(&chave));
            let frase = frase.unwrap_or_else(|| panic!("falta {chave}"));
            let com_numeros = frase.contains("{custo}") && frase.contains("{moedas}");
            assert_eq!(com_numeros, erro.numeros().is_some(), "{frase}");
        }
    }
}
