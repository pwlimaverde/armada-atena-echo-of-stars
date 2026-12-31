//! A Academia: as lições como o servidor as mandou, com as respostas fora de ordem.
//!
//! Quem diz se a resposta venceu, o que está aberto e o que foi pago é o servidor.

use contrato::v1;
use uuid::Uuid;

use crate::resumo::{NaveDaFrota, Textos, nome, premio_em_texto, separar, textos_da_frota};

/// Nunca vazia: sem lição, o servidor é anterior a ela.
#[derive(Debug, Clone, PartialEq)]
pub struct Academia {
    licoes: Vec<Licao>,
    /// Posição em `licoes`, sempre válida.
    escolhida: usize,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Licao {
    /// Do contrato, a partir de 1.
    pub numero: i32,
    pub titulo: String,
    pub situacao: String,
    /// Para depois da resposta certa.
    pub explicacao: String,
    /// O prêmio da primeira vitória.
    pub xp: i32,
    pub moedas: i32,
    pub aberta: bool,
    pub feita: bool,
    /// Na ordem da tela.
    pub opcoes: Vec<Opcao>,
    /// Sem a nave-mãe. Vazia enquanto a lição está fechada, como as naves do jogador.
    pub frota_do_rival: Vec<NaveDaFrota>,
    pub modulos_do_rival: Vec<String>,
    /// Códigos. As mesmas em toda resposta: mostrar não entrega a certa.
    pub naves_do_jogador: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Opcao {
    /// Do contrato. É ele que vai no pedido, e não a posição na tela.
    pub numero: i32,
    pub texto: String,
}

impl Academia {
    /// `None` se não veio nenhuma lição. Começa na primeira que falta vencer.
    pub fn nova(campanha: v1::Campanha) -> Option<Self> {
        let licoes: Vec<_> = campanha.licoes.into_iter().map(Licao::ler).collect();
        if licoes.is_empty() {
            return None;
        }
        let falta = |licao: &Licao| licao.aberta && !licao.feita;
        let escolhida = licoes.iter().position(falta).unwrap_or(0);
        Some(Self { licoes, escolhida })
    }

    /// Troca pelo que chegou agora, sem mudar a lição escolhida nem a ordem das respostas:
    /// quem errou não as encontra em outro lugar.
    pub fn atualizar(&mut self, mut nova: Self) {
        for licao in &mut nova.licoes {
            let Some(antiga) = self.licao(licao.numero) else {
                continue;
            };
            let lugar = |opcao: &Opcao| {
                let mut antigas = antiga.opcoes.iter();
                antigas.position(|antiga| antiga.numero == opcao.numero)
            };
            licao.opcoes.sort_by_key(lugar);
        }
        let numero = self.escolhida().numero;
        *self = nova;
        self.escolher(numero);
    }

    pub fn licoes(&self) -> &[Licao] {
        &self.licoes
    }

    pub fn licao(&self, numero: i32) -> Option<&Licao> {
        self.licoes.iter().find(|licao| licao.numero == numero)
    }

    pub fn escolhida(&self) -> &Licao {
        &self.licoes[self.escolhida]
    }

    /// Falso se a lição não existe ou está fechada.
    pub fn escolher(&mut self, numero: i32) -> bool {
        let achada = self
            .licoes
            .iter()
            .position(|licao| licao.numero == numero && licao.aberta);
        self.escolhida = achada.unwrap_or(self.escolhida);
        achada.is_some()
    }

    /// A lição seguinte, se já estiver aberta.
    pub fn depois_de(&self, numero: i32) -> Option<&Licao> {
        self.licao(numero + 1).filter(|licao| licao.aberta)
    }
}

impl Licao {
    fn ler(licao: v1::Licao) -> Self {
        let naves_do_jogador = licao.opcoes.first().map_or_else(Vec::new, |opcao| {
            let (naves, _) = separar(&opcao.frota);
            naves.into_iter().map(|nave| nave.peca).collect()
        });
        let (frota_do_rival, modulos_do_rival) = separar(&licao.rival);
        let mut opcoes: Vec<_> = licao
            .opcoes
            .into_iter()
            .map(|opcao| Opcao {
                numero: opcao.numero,
                texto: opcao.texto,
            })
            .collect();
        // A primeira é sempre a certa.
        opcoes.sort_by_cached_key(|_| Uuid::new_v4());
        let premio = licao.premio.unwrap_or_default();
        Self {
            numero: licao.numero,
            titulo: licao.titulo,
            situacao: licao.situacao,
            explicacao: licao.explicacao,
            xp: premio.xp,
            moedas: premio.moedas,
            aberta: licao.aberta,
            feita: licao.feita,
            opcoes,
            frota_do_rival,
            modulos_do_rival,
            naves_do_jogador,
        }
    }

    pub fn texto_do_premio(&self, texto: Textos) -> String {
        premio_em_texto(self.xp, self.moedas, texto)
    }

    /// Como em `Luta::textos_da_frota_do_rival`. Vazio enquanto a lição está fechada.
    pub fn textos_da_frota_do_rival(&self, texto: Textos) -> Vec<String> {
        if self.frota_do_rival.is_empty() {
            return Vec::new();
        }
        textos_da_frota(&self.frota_do_rival, &self.modulos_do_rival, texto)
    }

    pub fn texto_das_naves_do_jogador(&self, texto: Textos) -> String {
        let nomes = self.naves_do_jogador.iter().map(|peca| nome(peca, texto));
        nomes.collect::<Vec<_>>().join(", ")
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::resumo::testes::texto;

    fn peca(codigo: &str, atributos: &str) -> v1::PecaDaLuta {
        v1::PecaDaLuta {
            peca: codigo.to_owned(),
            setor: 1,
            espaco: 0,
            nivel: 1,
            atributos: atributos.to_owned(),
            defletor: 0,
        }
    }

    /// Três lições de três respostas. Vencer uma abre a seguinte.
    fn campanha(feitas: i32) -> v1::Campanha {
        let licao = |numero: i32| {
            let aberta = numero <= feitas + 1;
            let time = |arma: &str| {
                if aberta {
                    vec![peca("t", ""), peca("fc", arma), peca("br", "")]
                } else {
                    Vec::new()
                }
            };
            let opcao = |(numero, arma): (i32, &str)| v1::OpcaoDaLicao {
                numero,
                texto: format!("Resposta {numero}"),
                frota: time(arma),
            };
            v1::Licao {
                numero,
                premio: Some(v1::Ganho { xp: 10, moedas: 10 }),
                aberta,
                feita: numero <= feitas,
                opcoes: [(1, "B"), (2, "L"), (3, "M")].map(opcao).to_vec(),
                rival: time("L"),
                ..Default::default()
            }
        };
        v1::Campanha {
            licoes: (1..=3).map(licao).collect(),
            ..Default::default()
        }
    }

    fn academia(feitas: i32) -> Academia {
        Academia::nova(campanha(feitas)).unwrap()
    }

    #[test]
    fn a_certa_nao_vem_sempre_primeiro_e_cada_resposta_leva_o_seu_numero() {
        let primeiras: Vec<_> = (0..200)
            .map(|_| {
                let licao = academia(0).licoes()[0].clone();
                for opcao in &licao.opcoes {
                    assert_eq!(opcao.texto, format!("Resposta {}", opcao.numero));
                }
                licao.opcoes[0].numero
            })
            .collect();
        for numero in 1..=3 {
            assert!(
                primeiras.contains(&numero),
                "a {numero} nunca foi a primeira"
            );
        }
    }

    #[test]
    fn atualizar_guarda_a_ordem_das_respostas_e_a_licao_escolhida() {
        for _ in 0..20 {
            let mut academia = academia(1);
            assert!(academia.escolher(1));
            let antes: Vec<_> = academia.licoes().iter().map(|l| l.opcoes.clone()).collect();

            academia.atualizar(Academia::nova(campanha(2)).unwrap());

            let depois: Vec<_> = academia.licoes().iter().map(|l| l.opcoes.clone()).collect();
            assert_eq!(depois, antes);
            assert_eq!(academia.escolhida().numero, 1);
            assert!(academia.licoes()[1].feita);
        }
    }

    #[test]
    fn comeca_na_primeira_que_falta_e_so_abre_a_que_o_servidor_abriu() {
        assert_eq!(academia(0).escolhida().numero, 1);
        assert_eq!(academia(3).escolhida().numero, 1);
        let mut academia = academia(1);
        assert_eq!(academia.escolhida().numero, 2);
        assert!(!academia.escolher(3) && !academia.escolher(4));
        assert_eq!(academia.escolhida().numero, 2);
        assert_eq!(academia.depois_de(1).map(|licao| licao.numero), Some(2));
        assert_eq!(academia.depois_de(2), None);
        assert_eq!(academia.depois_de(3), None);
        assert!(Academia::nova(v1::Campanha::default()).is_none());
    }

    #[test]
    fn mostra_o_rival_e_as_naves_sem_entregar_a_resposta() {
        let academia = academia(0);
        let aberta = academia.escolhida();
        assert_eq!(
            aberta.textos_da_frota_do_rival(&texto),
            ["Cruzador Ferro em C1F, nível 1: Laser", "Módulos: Reator"]
        );
        assert_eq!(aberta.texto_das_naves_do_jogador(&texto), "Cruzador Ferro");
        assert_eq!(
            aberta.texto_do_premio(&texto),
            "+10 de experiência e +10 moedas"
        );
        let fechada = &academia.licoes()[1];
        assert!(fechada.textos_da_frota_do_rival(&texto).is_empty());
    }

    /// A abertura aparece antes da conta, e o servidor só conta a história a quem tem uma.
    #[test]
    fn historia_da_abertura_e_a_do_servidor() {
        let conteudo =
            include_str!("../../../../../server/crates/api/dados/campanha_e_academia.json");
        for frase in 1..=3 {
            let frase = texto(&format!("ABERTURA_HISTORIA_{frase}"));
            assert!(conteudo.contains(&frase), "{frase}");
        }
    }
}
