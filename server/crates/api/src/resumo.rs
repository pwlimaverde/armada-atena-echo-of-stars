//! O que o resultado da luta explica: o momento decisivo e por que o tempo
//! esgotado deu a vitória. O app monta o texto; daqui só saem dados.
//!
//! O momento é a tradução de `frase` do protótipo 12, na mesma ordem de contas.

use motor::batalha::{Disparo, Evento, Fim, Resultado, TipoDeEvento, Vencedor, celula_inicial};
use motor::constantes::{Arma, Classe, Nave};
use motor::formacao::Codigo;
use motor::mapa::Celula;
use motor::{Constantes, Lado, Mapa, Peca};

/// Diferença de força, em parte do total, para um lado contar como à frente. É
/// da frase do protótipo, e não número do jogo: não muda luta nenhuma.
const VANTAGEM_VISIVEL: f64 = 0.03;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Resumo {
    pub momento: Momento,
    /// `None` se a luta não acabou por tempo, ou se empatou.
    pub criterio_do_tempo: Option<CriterioDoTempo>,
}

/// O que decidiu a luta que acabou por tempo.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CriterioDoTempo {
    /// Quem feriu mais a nave-mãe rival.
    NaveMae,
    /// Quem causou mais dano às naves rivais.
    Naves,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Momento {
    /// Empate.
    Parelho,
    /// O vencedor só passou à frente na nave-mãe exposta.
    Virada,
    /// A queda que pôs o vencedor na frente até o fim.
    Queda(Queda),
}

/// Queda de uma nave do perdedor.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Queda {
    pub passo: i32,
    /// Na numeração dos eventos.
    pub peca: usize,
    /// Quadrantes até a própria nave-mãe.
    pub distancia: u8,
    pub defletor: Defletor,
    /// Gastou o Hangar: a nave ainda volta.
    pub hangar: bool,
    /// A que mais pesou nos tiros recebidos, só se for forte contra a classe.
    pub arma: Option<Arma>,
    pub classe: Classe,
}

/// O defletor da nave na hora da queda.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Defletor {
    Sem,
    Gasto,
    Carregado,
    /// Ainda carregado, em nave que levou bomba, que passa direto por ele.
    Atravessado,
}

/// `k` é da versão do motor que calculou a luta, e `vidas`, a vida cheia de cada peça.
pub fn resumir(
    k: &Constantes,
    mapa: &Mapa,
    a: &[Peca],
    b: &[Peca],
    vidas: &[f64],
    resultado: &Resultado,
) -> Resumo {
    Resumo {
        momento: momento(k, mapa, a, b, vidas, resultado),
        criterio_do_tempo: criterio_do_tempo(k, resultado),
    }
}

fn criterio_do_tempo(k: &Constantes, resultado: &Resultado) -> Option<CriterioDoTempo> {
    if resultado.fim != Fim::Tempo || resultado.vencedor == Vencedor::Empate {
        return None;
    }
    // A mesma conta do motor: por perda, e não por vida, para arredondar igual.
    let [perda_a, perda_b] = resultado.vida_da_nave_mae.map(|vida| 1.0 - vida);
    if (perda_b - perda_a).abs() > k.batalha.desempate_por_vida {
        Some(CriterioDoTempo::NaveMae)
    } else {
        Some(CriterioDoTempo::Naves)
    }
}

/// Uma peça em campo, acompanhada pelos eventos.
struct Acompanhada {
    lado: Lado,
    /// `None` na nave-mãe.
    nave: Option<Nave>,
    com_defletor: bool,
    carga: f64,
    vida: f64,
    celula: Celula,
    /// Dano cheio dos tiros recebidos, na ordem em que cada arma apareceu.
    recebido: Vec<(Arma, f64)>,
}

impl Acompanhada {
    fn receber(&mut self, arma: Arma, dano: f64) {
        match self.recebido.iter_mut().find(|(outra, _)| *outra == arma) {
            Some((_, total)) => *total += dano,
            None => self.recebido.push((arma, dano)),
        }
    }

    /// No empate, a que apareceu primeiro.
    fn arma_que_pesou(&self) -> Option<Arma> {
        let mut maior: Option<(Arma, f64)> = None;
        for &(arma, dano) in &self.recebido {
            if maior.is_none_or(|(_, total)| dano > total) {
                maior = Some((arma, dano));
            }
        }
        maior.map(|(arma, _)| arma)
    }

    fn defletor(&self) -> Defletor {
        if !self.com_defletor {
            Defletor::Sem
        } else if self.carga <= 0.0 {
            Defletor::Gasto
        } else if self.recebido.iter().any(|(arma, _)| *arma == Arma::Bomba) {
            Defletor::Atravessado
        } else {
            Defletor::Carregado
        }
    }
}

fn em_campo(k: &Constantes, a: &[Peca], b: &[Peca], vidas: &[f64]) -> Vec<Acompanhada> {
    let do_lado = |lado, time: &[Peca]| -> Vec<Acompanhada> {
        time.iter()
            .filter_map(|peca| {
                let nave = match peca.codigo {
                    Codigo::Nave(nave) => Some(nave),
                    Codigo::NaveMae => None,
                    Codigo::Modulo(_) => return None,
                };
                // O Superdefletor da nave-mãe não conta na força nem na frase.
                let carga = usize::from(peca.defletor)
                    .checked_sub(1)
                    .and_then(|nivel| k.batalha.defletor.get(nivel).copied())
                    .unwrap_or(0.0);
                Some(Acompanhada {
                    lado,
                    nave,
                    com_defletor: carga > 0.0,
                    carga,
                    vida: 0.0,
                    celula: celula_inicial(lado, peca),
                    recebido: Vec::new(),
                })
            })
            .collect()
    };
    let mut pecas = do_lado(Lado::A, a);
    pecas.extend(do_lado(Lado::B, b));
    for (peca, vida) in pecas.iter_mut().zip(vidas) {
        peca.vida = *vida;
    }
    pecas
}

/// Vida e carga somadas das naves de um lado.
fn forca(pecas: &[Acompanhada], lado: Lado) -> f64 {
    pecas
        .iter()
        .filter(|peca| peca.nave.is_some() && peca.lado == lado)
        .fold(0.0, |soma, peca| soma + (peca.vida.max(0.0) + peca.carga))
}

fn momento(
    k: &Constantes,
    mapa: &Mapa,
    a: &[Peca],
    b: &[Peca],
    vidas: &[f64],
    resultado: &Resultado,
) -> Momento {
    let (vencedor, perdedor) = match resultado.vencedor {
        Vencedor::A => (Lado::A, Lado::B),
        Vencedor::B => (Lado::B, Lado::A),
        Vencedor::Empate => return Momento::Parelho,
    };
    let mut pecas = em_campo(k, a, b, vidas);
    let cheia = [Lado::A, Lado::B].map(|lado| forca(&pecas, lado));
    let (mut na_frente, mut desde) = (None, 0);
    let mut quedas = Vec::new();
    for evento in &resultado.eventos {
        if let Some(queda) = queda(k, mapa, &pecas, evento)
            && pecas[evento.peca].lado == perdedor
        {
            quedas.push(queda);
        }
        aplicar(k, &mut pecas, evento);
        let diferenca = forca(&pecas, Lado::A) / cheia[0] - forca(&pecas, Lado::B) / cheia[1];
        if diferenca.abs() > VANTAGEM_VISIVEL {
            let lado = if diferenca > 0.0 { Lado::A } else { Lado::B };
            if na_frente != Some(lado) {
                (na_frente, desde) = (Some(lado), evento.passo);
            }
        }
    }
    if na_frente != Some(vencedor) {
        return Momento::Virada;
    }
    let decisiva = quedas
        .iter()
        .position(|queda| queda.passo >= desde)
        .or(quedas.len().checked_sub(1));
    match decisiva {
        Some(i) => Momento::Queda(quedas.swap_remove(i)),
        None => Momento::Virada,
    }
}

/// `None` se o evento não é a queda de uma nave.
fn queda(k: &Constantes, mapa: &Mapa, pecas: &[Acompanhada], evento: &Evento) -> Option<Queda> {
    let hangar = match evento.tipo {
        TipoDeEvento::Queda => true,
        TipoDeEvento::Destruicao => false,
        _ => return None,
    };
    let peca = &pecas[evento.peca];
    let classe = *k.classes.da(peca.nave?);
    let mae = pecas
        .iter()
        .find(|outra| outra.nave.is_none() && outra.lado == peca.lado)?;
    Some(Queda {
        passo: evento.passo,
        peca: evento.peca,
        distancia: mapa.distancia(peca.celula, mae.celula),
        defletor: peca.defletor(),
        hangar,
        arma: peca
            .arma_que_pesou()
            .filter(|&arma| *k.forte.da(arma) == classe),
        classe,
    })
}

fn aplicar(k: &Constantes, pecas: &mut [Acompanhada], evento: &Evento) {
    let peca = &mut pecas[evento.peca];
    match evento.tipo {
        TipoDeEvento::Avanco { celula } => peca.celula = celula,
        TipoDeEvento::Tiro {
            alvo,
            disparo: Disparo::Arma(arma),
        } => pecas[alvo].receber(arma, *k.batalha.dano_cheio.da(arma)),
        TipoDeEvento::Tiro {
            disparo: Disparo::Pulso,
            ..
        } => {}
        TipoDeEvento::Dano { vida } | TipoDeEvento::Conserto { vida } => peca.vida = vida,
        TipoDeEvento::Defletor { carga } => peca.carga = carga,
        // A nave que volta pelo Hangar traz a carga que tinha.
        TipoDeEvento::Queda => peca.vida = 0.0,
        TipoDeEvento::Volta { vida, celula } => {
            peca.vida = vida;
            peca.celula = celula;
        }
        TipoDeEvento::Destruicao => {
            peca.vida = 0.0;
            peca.carga = 0.0;
        }
    }
}
