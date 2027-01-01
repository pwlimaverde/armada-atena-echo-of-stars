//! A campanha: capítulos, Faróis e missões, como o servidor os mandou.
//!
//! Quem diz o que está aberto, a melhor marca e o que foi pago é o servidor.

use contrato::v1;

use crate::resumo::{NaveDaFrota, Textos, premio_em_texto, separar, textos_da_frota};

/// Toda missão tem o seu capítulo e o seu Farol.
#[derive(Debug, Clone, PartialEq)]
pub struct Campanha {
    farois: Vec<String>,
    capitulos: Vec<Capitulo>,
    /// Nunca vazia, na ordem.
    missoes: Vec<Missao>,
    /// Posição em `missoes`, sempre válida.
    escolhida: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Capitulo {
    pub nome: String,
    /// Da formação que as missões usam: 0 Bronze, 1 Prata, 2 Ouro.
    pub rank: i32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Missao {
    /// Do contrato, a partir de 1.
    pub numero: i32,
    /// A partir de 1.
    pub farol: i32,
    pub nivel_minimo: i32,
    /// Do capítulo.
    pub rank: i32,
    pub titulo: String,
    pub historia: String,
    pub dica: String,
    /// O prêmio da primeira vitória.
    pub xp: i32,
    pub moedas: i32,
    pub aberta: bool,
    /// A melhor marca, de 1 a 3. Zero é missão ainda não vencida.
    pub estrelas: i32,
    /// Sem a nave-mãe. Vazia enquanto a missão está fechada e, na do Eco, até haver o que copiar.
    pub frota_do_rival: Vec<NaveDaFrota>,
    pub modulos_do_rival: Vec<String>,
}

impl Campanha {
    /// `None` se não veio nenhuma missão, ou se alguma está fora dos capítulos e Faróis.
    pub fn nova(campanha: v1::Campanha) -> Option<Self> {
        let capitulos: Vec<_> = campanha
            .capitulos
            .into_iter()
            .map(|capitulo| Capitulo {
                nome: capitulo.nome,
                rank: capitulo.rank,
            })
            .collect();
        let missoes: Vec<_> = campanha.missoes.into_iter().map(Missao::ler).collect();
        let farois = campanha.farois;
        let no_lugar = |missao: &Missao| {
            nome_do_farol(&farois, missao.farol).is_some()
                && capitulos.iter().any(|x| x.rank == missao.rank)
        };
        if missoes.is_empty() || !missoes.iter().all(no_lugar) {
            return None;
        }
        Some(Self {
            farois,
            capitulos,
            missoes,
            escolhida: 0,
        })
    }

    /// Troca pelo que chegou agora, sem mudar a missão escolhida.
    pub fn atualizar(&mut self, nova: Self) {
        let numero = self.escolhida().numero;
        *self = nova;
        self.escolher(numero);
    }

    pub fn capitulos(&self) -> &[Capitulo] {
        &self.capitulos
    }

    pub fn farois(&self) -> &[String] {
        &self.farois
    }

    pub fn missoes(&self) -> &[Missao] {
        &self.missoes
    }

    pub fn missao(&self, numero: i32) -> Option<&Missao> {
        self.missoes.iter().find(|missao| missao.numero == numero)
    }

    pub fn escolhida(&self) -> &Missao {
        &self.missoes[self.escolhida]
    }

    /// Falso se a missão não existe ou está fechada.
    pub fn escolher(&mut self, numero: i32) -> bool {
        let achada = self
            .missoes
            .iter()
            .position(|missao| missao.numero == numero && missao.aberta);
        self.escolhida = achada.unwrap_or(self.escolhida);
        achada.is_some()
    }

    /// A primeira aberta que falta vencer.
    pub fn da_vez(&self) -> Option<&Missao> {
        self.missoes
            .iter()
            .find(|missao| missao.aberta && !missao.vencida())
    }

    /// A última missão do Farol, a do guardião, o acende.
    pub fn farol_aceso(&self, farol: i32) -> bool {
        self.guardiao(farol).is_some_and(Missao::vencida)
    }

    /// Verdadeiro se é a missão do guardião do Farol dela.
    pub fn acende_o_farol(&self, numero: i32) -> bool {
        self.missao(numero)
            .and_then(|missao| self.guardiao(missao.farol))
            .is_some_and(|guardiao| guardiao.numero == numero)
    }

    fn guardiao(&self, farol: i32) -> Option<&Missao> {
        let mut missoes = self.missoes.iter().rev();
        missoes.find(|missao| missao.farol == farol)
    }

    /// Quantos Faróis estão acesos e quantas estrelas o jogador tem.
    pub fn texto_do_resumo(&self, texto: Textos) -> String {
        let acesos = (1..).zip(&self.farois);
        let acesos = acesos.filter(|(farol, _)| self.farol_aceso(*farol)).count();
        let estrelas: i32 = self.missoes.iter().map(|missao| missao.estrelas).sum();
        texto("CAMPANHA_RESUMO")
            .replace("{acesos}", &acesos.to_string())
            .replace("{farois}", &self.farois.len().to_string())
            .replace("{estrelas}", &estrelas.to_string())
            .replace("{todas}", &(self.missoes.len() * 3).to_string())
    }

    pub fn texto_do_farol(&self, farol: i32, texto: Textos) -> String {
        let situacao = if self.farol_aceso(farol) {
            "CAMPANHA_FAROL_ACESO"
        } else {
            "CAMPANHA_FAROL_APAGADO"
        };
        self.com_o_farol(farol, situacao, texto)
    }

    /// Para o resultado da primeira vitória. Vazio se a missão não acende Farol.
    pub fn texto_do_farol_que_acendeu(&self, numero: i32, texto: Textos) -> String {
        match self.missao(numero) {
            Some(missao) if self.acende_o_farol(numero) => {
                self.com_o_farol(missao.farol, "MISSAO_FAROL_ACENDEU", texto)
            }
            _ => String::new(),
        }
    }

    fn com_o_farol(&self, farol: i32, chave: &str, texto: Textos) -> String {
        texto(chave)
            .replace("{farol}", &farol.to_string())
            .replace("{nome}", nome_do_farol(&self.farois, farol).unwrap_or(""))
    }

    /// Número, título e a melhor marca ou, fechada, o que falta para abrir.
    pub fn texto_da_missao(&self, missao: &Missao, texto: Textos) -> String {
        let anterior = self.missao(missao.numero - 1);
        let chave = if missao.vencida() {
            "CAMPANHA_MISSAO_VENCIDA"
        } else if missao.aberta {
            "CAMPANHA_MISSAO_ABERTA"
        } else {
            match anterior {
                Some(anterior) if !anterior.vencida() => {
                    // O nível é o do Farol: a missão anterior dele já o pedia.
                    if anterior.farol == missao.farol {
                        "CAMPANHA_MISSAO_DEPOIS"
                    } else {
                        "CAMPANHA_MISSAO_NIVEL_E_DEPOIS"
                    }
                }
                _ => "CAMPANHA_MISSAO_NIVEL",
            }
        };
        texto(chave)
            .replace("{numero}", &missao.numero.to_string())
            .replace("{titulo}", &missao.titulo)
            .replace("{estrelas}", &missao.estrelas.to_string())
            .replace("{nivel}", &missao.nivel_minimo.to_string())
            .replace("{anterior}", &(missao.numero - 1).to_string())
    }
}

fn nome_do_farol(farois: &[String], farol: i32) -> Option<&str> {
    let posicao = usize::try_from(farol).ok()?.checked_sub(1)?;
    farois.get(posicao).map(String::as_str)
}

impl Missao {
    fn ler(missao: v1::Missao) -> Self {
        let (frota_do_rival, modulos_do_rival) = separar(&missao.frota);
        let premio = missao.premio.unwrap_or_default();
        Self {
            numero: missao.numero,
            farol: missao.farol,
            nivel_minimo: missao.nivel_minimo,
            rank: missao.rank,
            titulo: missao.titulo,
            historia: missao.historia,
            dica: missao.dica,
            xp: premio.xp,
            moedas: premio.moedas,
            aberta: missao.aberta,
            estrelas: missao.estrelas,
            frota_do_rival,
            modulos_do_rival,
        }
    }

    pub fn vencida(&self) -> bool {
        self.estrelas > 0
    }

    /// Aberta e sem frota inimiga: o Eco ainda não tem uma formação do jogador para copiar.
    pub fn espera_a_copia(&self) -> bool {
        self.aberta && self.frota_do_rival.is_empty()
    }

    pub fn texto_do_premio(&self, texto: Textos) -> String {
        premio_em_texto(self.xp, self.moedas, texto)
    }

    /// Como em `Luta::textos_da_frota_do_rival`. Vazio se a frota não veio.
    pub fn textos_da_frota_do_rival(&self, texto: Textos) -> Vec<String> {
        if self.frota_do_rival.is_empty() {
            return Vec::new();
        }
        textos_da_frota(&self.frota_do_rival, &self.modulos_do_rival, texto)
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::resumo::testes::texto;

    /// Três Faróis de duas missões, um por capítulo, nos níveis 1 a 3.
    fn recebida(nivel: i32, estrelas: &[i32]) -> v1::Campanha {
        let marca = |numero: i32| {
            let posicao = usize::try_from(numero - 1).ok();
            posicao.and_then(|x| estrelas.get(x)).copied()
        };
        let missao = |numero: i32| {
            let farol = (numero + 1) / 2;
            let aberta = nivel >= farol && (numero == 1 || marca(numero - 1).is_some());
            let nave = v1::PecaDaLuta {
                peca: "fc".to_owned(),
                setor: 1,
                nivel: 1,
                atributos: "L".to_owned(),
                ..Default::default()
            };
            v1::Missao {
                numero,
                farol,
                nivel_minimo: farol,
                rank: farol - 1,
                titulo: format!("Título {numero}"),
                premio: Some(v1::Ganho { xp: 10, moedas: 20 }),
                aberta,
                estrelas: marca(numero).unwrap_or(0),
                // Na última, a do Eco, ainda não há cópia.
                frota: if aberta && numero < 6 {
                    vec![nave]
                } else {
                    Vec::new()
                },
                ..Default::default()
            }
        };
        v1::Campanha {
            farois: ["Partida", "Cinzas", "Estaleiro"].map(String::from).into(),
            capitulos: (0..3)
                .map(|rank| v1::Capitulo {
                    nome: format!("Capítulo {rank}"),
                    rank,
                    ..Default::default()
                })
                .collect(),
            missoes: (1..=6).map(missao).collect(),
            ..Default::default()
        }
    }

    fn campanha(nivel: i32, estrelas: &[i32]) -> Campanha {
        Campanha::nova(recebida(nivel, estrelas)).unwrap()
    }

    fn textos(campanha: &Campanha) -> Vec<String> {
        let missoes = campanha.missoes().iter();
        missoes
            .map(|missao| campanha.texto_da_missao(missao, &texto))
            .collect()
    }

    #[test]
    fn missao_fechada_diz_se_falta_nivel_missao_ou_os_dois() {
        assert_eq!(
            textos(&campanha(1, &[]))[..4],
            [
                "1. Título 1: lutar",
                "2. Título 2: abre depois da missão 1",
                "3. Título 3: abre no nível 2, depois da missão 2",
                "4. Título 4: abre depois da missão 3",
            ]
        );
        assert_eq!(
            textos(&campanha(1, &[3, 1]))[..3],
            [
                "1. Título 1: 3 de 3 estrelas",
                "2. Título 2: 1 de 3 estrelas",
                "3. Título 3: abre no nível 2",
            ]
        );
    }

    #[test]
    fn a_missao_do_guardiao_acende_o_farol() {
        let campanha = campanha(9, &[2, 1, 3]);
        assert!(campanha.farol_aceso(1) && !campanha.farol_aceso(2));
        assert_eq!(
            campanha.texto_do_resumo(&texto),
            "Faróis acesos: 1 de 3. Estrelas: 6 de 18."
        );
        assert_eq!(
            campanha.texto_do_farol(1, &texto),
            "Farol 1, Partida: aceso"
        );
        assert_eq!(
            campanha.texto_do_farol(2, &texto),
            "Farol 2, Cinzas: apagado"
        );
        assert_eq!(campanha.texto_do_farol_que_acendeu(3, &texto), "");
        assert_eq!(
            campanha.texto_do_farol_que_acendeu(4, &texto),
            "Você acendeu o Farol 2, Cinzas."
        );
    }

    #[test]
    fn so_escolhe_missao_aberta_e_atualizar_guarda_a_escolha() {
        let mut campanha = campanha(9, &[1]);
        assert_eq!(campanha.da_vez().map(|missao| missao.numero), Some(2));
        assert!(!campanha.escolher(3) && !campanha.escolher(7));
        assert!(campanha.escolher(2));

        campanha.atualizar(Campanha::nova(recebida(9, &[1, 3])).unwrap());

        assert_eq!(campanha.escolhida().numero, 2);
        assert_eq!(campanha.escolhida().estrelas, 3);
        assert_eq!(campanha.da_vez().map(|missao| missao.numero), Some(3));
    }

    #[test]
    fn so_a_missao_do_eco_espera_a_copia() {
        let campanha = campanha(9, &[1; 5]);
        let esperam: Vec<_> = campanha
            .missoes()
            .iter()
            .filter(|missao| missao.espera_a_copia())
            .map(|missao| missao.numero)
            .collect();
        assert_eq!(esperam, [6]);
        assert!(!self::campanha(1, &[]).missoes()[5].espera_a_copia());
        assert!(
            campanha.missoes()[5]
                .textos_da_frota_do_rival(&texto)
                .is_empty()
        );
        assert_eq!(
            campanha.missoes()[0].textos_da_frota_do_rival(&texto),
            ["Cruzador Ferro em C1F, nível 1: Laser", "Módulos: nenhum"]
        );
    }

    #[test]
    fn resposta_sem_missao_ou_com_missao_solta_nao_vira_campanha() {
        assert_eq!(Campanha::nova(v1::Campanha::default()), None);
        let mut solta = recebida(1, &[]);
        solta.missoes[5].farol = 4;
        assert_eq!(Campanha::nova(solta), None);
        let mut solta = recebida(1, &[]);
        solta.capitulos.pop();
        assert_eq!(Campanha::nova(solta), None);
    }
}
