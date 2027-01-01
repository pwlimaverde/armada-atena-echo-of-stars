//! O próximo passo que a Base mostra, na ordem da parte 23 da especificação.
//!
//! O que está aberto, feito e vencido é o servidor quem diz.

use crate::academia::{Academia, Licao};
use crate::campanha::Campanha;
use crate::resumo::Textos;

/// As lições que vêm antes do primeiro Farol.
const PRIMEIRAS_LICOES: i32 = 3;

/// Um só por vez. Os números são os do contrato.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Passo {
    Licao(i32),
    Missao(i32),
    /// Falta nível para a próxima missão.
    Nivel,
    /// Todas as missões estão vencidas.
    Arena,
    /// As lutas com prêmio de hoje acabaram.
    Treino,
}

impl Passo {
    /// `arena_aberta` é falso se não resta luta com prêmio hoje.
    pub fn proximo(academia: &Academia, campanha: &Campanha, arena_aberta: bool) -> Self {
        let licao = |ate: i32| {
            let mut licoes = academia.licoes().iter();
            licoes
                .find(|x| x.aberta && !x.feita && x.numero <= ate)
                .map(|x| Self::Licao(x.numero))
        };
        let missao = campanha.da_vez();
        let do_primeiro_farol = missao.filter(|x| x.farol == 1);
        licao(PRIMEIRAS_LICOES)
            .or(do_primeiro_farol.map(|x| Self::Missao(x.numero)))
            .or_else(|| licao(i32::MAX))
            .or(missao.map(|x| Self::Missao(x.numero)))
            .unwrap_or_else(|| {
                if !arena_aberta {
                    Self::Treino
                } else if campanha.missoes().iter().all(|x| x.vencida()) {
                    Self::Arena
                } else {
                    Self::Nivel
                }
            })
    }

    /// Para aonde o botão leva.
    pub fn codigo(self) -> &'static str {
        match self {
            Self::Licao(_) => "licao",
            Self::Missao(_) => "missao",
            Self::Nivel | Self::Arena => "arena",
            Self::Treino => "treino",
        }
    }

    /// Da lição ou da missão. Zero nos outros.
    pub fn numero(self) -> i32 {
        match self {
            Self::Licao(numero) | Self::Missao(numero) => numero,
            Self::Nivel | Self::Arena | Self::Treino => 0,
        }
    }

    pub fn frase(self, academia: &Academia, campanha: &Campanha, texto: Textos) -> String {
        let (chave, titulo) = match self {
            Self::Licao(x) => ("PASSO_LICAO", academia.licao(x).map(titulo_da_licao)),
            Self::Missao(x) => (
                "PASSO_MISSAO",
                campanha.missao(x).map(|missao| missao.titulo.as_str()),
            ),
            Self::Nivel => ("PASSO_NIVEL", None),
            Self::Arena => ("PASSO_ARENA", None),
            Self::Treino => ("PASSO_TREINO", None),
        };
        texto(chave)
            .replace("{numero}", &self.numero().to_string())
            .replace("{titulo}", titulo.unwrap_or_default())
    }
}

fn titulo_da_licao(licao: &Licao) -> &str {
    &licao.titulo
}

#[cfg(test)]
mod testes {
    use contrato::v1;

    use super::*;
    use crate::resumo::testes::texto;

    /// Seis lições e seis missões, duas por Farol, nos níveis 1 a 3. Vencer uma abre a seguinte.
    fn progresso(licoes: i32, missoes: i32, nivel: i32) -> (Academia, Campanha) {
        let licao = |numero: i32| v1::Licao {
            numero,
            titulo: format!("Aula {numero}"),
            aberta: numero <= licoes + 1,
            feita: numero <= licoes,
            ..Default::default()
        };
        let missao = |numero: i32| {
            let farol = (numero + 1) / 2;
            v1::Missao {
                numero,
                farol,
                nivel_minimo: farol,
                titulo: format!("Rota {numero}"),
                aberta: numero <= missoes + 1 && nivel >= farol,
                estrelas: i32::from(numero <= missoes),
                ..Default::default()
            }
        };
        let recebida = v1::Campanha {
            farois: vec!["Farol".to_owned(); 3],
            licoes: (1..=6).map(licao).collect(),
            capitulos: vec![v1::Capitulo::default()],
            missoes: (1..=6).map(missao).collect(),
            ..Default::default()
        };
        let academia = Academia::nova(recebida.clone()).unwrap();
        (academia, Campanha::nova(recebida).unwrap())
    }

    fn passo(licoes: i32, missoes: i32, nivel: i32, arena_aberta: bool) -> Passo {
        let (academia, campanha) = progresso(licoes, missoes, nivel);
        Passo::proximo(&academia, &campanha, arena_aberta)
    }

    #[test]
    fn segue_a_ordem_da_parte_23() {
        // 1. Lições 1 a 3, mesmo com missão aberta.
        assert_eq!(passo(0, 0, 1, true), Passo::Licao(1));
        assert_eq!(passo(2, 1, 1, true), Passo::Licao(3));
        // 2. Missões 1 e 2, antes do resto da Academia.
        assert_eq!(passo(3, 0, 1, true), Passo::Missao(1));
        assert_eq!(passo(3, 1, 9, true), Passo::Missao(2));
        // 3. O resto da Academia, mesmo com a missão 3 aberta.
        assert_eq!(passo(3, 2, 9, true), Passo::Licao(4));
        assert_eq!(passo(5, 2, 9, true), Passo::Licao(6));
        // 4. A próxima missão que o nível permite, mesmo sem luta com prêmio.
        assert_eq!(passo(6, 2, 2, false), Passo::Missao(3));
        assert_eq!(passo(6, 5, 3, true), Passo::Missao(6));
        // 5. A Arena, se falta nível.
        assert_eq!(passo(6, 2, 1, true), Passo::Nivel);
        // 6. O treino, se as lutas do dia acabaram.
        assert_eq!(passo(6, 2, 1, false), Passo::Treino);
    }

    #[test]
    fn com_tudo_vencido_sobram_a_arena_e_o_treino() {
        assert_eq!(passo(6, 6, 3, true), Passo::Arena);
        assert_eq!(passo(6, 6, 3, false), Passo::Treino);
    }

    #[test]
    fn a_frase_diz_qual_licao_ou_missao() {
        let (academia, campanha) = progresso(3, 1, 1);
        let frase = |passo: Passo| passo.frase(&academia, &campanha, &texto);
        assert_eq!(frase(Passo::Licao(4)), "Lição 4 da Academia: Aula 4");
        assert_eq!(frase(Passo::Missao(2)), "Missão 2 da campanha: Rota 2");
        for passo in [Passo::Nivel, Passo::Arena, Passo::Treino] {
            let frase = frase(passo);
            assert!(!frase.is_empty() && !frase.contains('{'), "{frase}");
        }
        assert_eq!(
            (Passo::Missao(2).codigo(), Passo::Missao(2).numero()),
            ("missao", 2)
        );
        assert_eq!((Passo::Nivel.codigo(), Passo::Nivel.numero()), ("arena", 0));
    }
}
