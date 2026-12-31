//! Times do computador, os rivais de quando falta jogador e os do treino.
//!
//! A tabela `time_computador` guarda a semente e a pontuação medida. A frota é
//! montada na hora, igual à função `frota` do protótipo 12: a ordem dos sorteios
//! faz parte da regra.

use motor::constantes::{Arma, Constantes, Modulo, Nave};
use motor::montagem::{Atributo, ModeloDeNave, Modelos, NaveMontada, Quadrante};
use motor::{ErroMontagem, Formacao, Peca};

use crate::formacoes::limites;
use crate::pecas::Tipo;

/// Na ordem da referência.
const NAVES: [Nave; 9] = [
    Nave::Fi,
    Nave::Si,
    Nave::Ni,
    Nave::Fc,
    Nave::Sc,
    Nave::Nc,
    Nave::Fa,
    Nave::Sa,
    Nave::Na,
];

/// Na ordem da referência.
const ATRIBUTOS: [Atributo; 6] = [
    Atributo::Arma(Arma::Laser),
    Atributo::Arma(Arma::Missil),
    Atributo::Arma(Arma::Bomba),
    Atributo::Escudo(Arma::Laser),
    Atributo::Escudo(Arma::Missil),
    Atributo::Escudo(Arma::Bomba),
];

const CHANCE_DE_DEFLETOR: f64 = 0.32;
const TENTATIVAS_DE_ENCAIXE: usize = 90;
const MAIOR_NIVEL_DA_PECA: f64 = 3.0;

#[derive(Debug, Clone, PartialEq)]
pub struct TimeDoComputador {
    /// Entrada do motor.
    pub pecas: Vec<Peca>,
    /// O que saiu, e não o pedido: com poucos modelos, o arredondamento pode
    /// passar de 0,1. Quem escolhe o rival da Arena confere.
    pub nivel_medio: f64,
}

/// Monta a frota da semente para o nível do jogador, com as peças perto do
/// nível médio pedido. A mesma entrada dá sempre a mesma frota, que passa pela
/// mesma validação da formação de um jogador.
pub fn montar_time(
    k: &Constantes,
    nivel: u8,
    semente: u32,
    medio: f64,
) -> Result<TimeDoComputador, ErroMontagem> {
    let limites = limites(k, nivel)?;
    let mut sorteio = Sorteio::novo(semente);
    let (mut naves, atributos) = sortear_naves(&mut sorteio, limites.naves);
    let modulos = sortear_encaixes(&mut sorteio, k, limites.encaixes, &mut naves);
    let formacao = Formacao { naves, modulos };
    let (modelos, nivel_medio) = distribuir_niveis(&mut sorteio, &formacao, &atributos, medio);
    Ok(TimeDoComputador {
        pecas: motor::montar(k, nivel, &formacao, &modelos)?,
        nivel_medio,
    })
}

/// Os três atributos de cada nave, na ordem delas: o nível diz quantos valem.
type AtributosSorteados = Vec<[Atributo; 3]>;

fn sortear_naves(sorteio: &mut Sorteio, quantas: u8) -> (Vec<NaveMontada>, AtributosSorteados) {
    let quadrantes = quadrantes();
    let mut disponiveis = NAVES.to_vec();
    let mut naves: Vec<NaveMontada> = Vec::new();
    let mut atributos = Vec::new();
    for _ in 0..quantas {
        let quadrante = loop {
            let q = sorteio.escolher(&quadrantes);
            if q != Quadrante::DA_NAVE_MAE && naves.iter().all(|x| x.quadrante != q) {
                break q;
            }
        };
        let arma = sorteio.escolher(&ATRIBUTOS[..Arma::TODAS.len()]);
        let mut outros = ATRIBUTOS.to_vec();
        outros.retain(|&x| x != arma);
        let segundo = outros.remove(sorteio.indice(outros.len()));
        let nave = disponiveis.remove(sorteio.indice(disponiveis.len()));
        atributos.push([arma, segundo, sorteio.escolher(&outros)]);
        naves.push(NaveMontada {
            nave,
            quadrante,
            defletor: false,
        });
    }
    (naves, atributos)
}

/// Os 27, na ordem das células do motor: setor, linha e coluna.
fn quadrantes() -> Vec<Quadrante> {
    let mut todos = Vec::new();
    for setor in ["S", "C", "I"] {
        for linha in ["F", "M", "T"] {
            for coluna in ["1", "2", "3"] {
                todos.extend(Quadrante::try_from(format!("{setor}{coluna}{linha}")));
            }
        }
    }
    todos
}

/// Enche os encaixes com defletores, postos nas naves, e módulos, devolvidos.
fn sortear_encaixes(
    sorteio: &mut Sorteio,
    k: &Constantes,
    mut livres: u8,
    naves: &mut [NaveMontada],
) -> Vec<Modulo> {
    let mut modulos = Vec::new();
    for _ in 0..TENTATIVAS_DE_ENCAIXE {
        if livres == 0 {
            break;
        }
        if sorteio.fracao() < CHANCE_DE_DEFLETOR {
            let mut sem_defletor: Vec<_> = naves.iter_mut().filter(|x| !x.defletor).collect();
            if !sem_defletor.is_empty() {
                let escolhida = sorteio.indice(sem_defletor.len());
                sem_defletor[escolhida].defletor = true;
                livres -= 1;
            }
        } else {
            let modulo = sorteio.escolher(&k.modulos);
            let limite = match modulo {
                Modulo::Hangar => k.batalha.limite_de_modulos.hangar,
                _ => k.batalha.limite_de_modulos.demais,
            };
            if modulos.iter().filter(|&&x| x == modulo).count() < usize::from(limite) {
                modulos.push(modulo);
                livres -= 1;
            }
        }
    }
    modulos
}

/// Um nível por modelo, como no jogador: dois módulos iguais têm o mesmo nível,
/// e os defletores também. Devolve ainda a média.
fn distribuir_niveis(
    sorteio: &mut Sorteio,
    formacao: &Formacao,
    atributos: &[[Atributo; 3]],
    medio: f64,
) -> (Modelos, f64) {
    let mut tipos: Vec<Tipo> = formacao.naves.iter().map(|x| Tipo::Nave(x.nave)).collect();
    for &modulo in &formacao.modulos {
        if !tipos.contains(&Tipo::Modulo(modulo)) {
            tipos.push(Tipo::Modulo(modulo));
        }
    }
    if formacao.naves.iter().any(|x| x.defletor) {
        tipos.push(Tipo::Defletor);
    }
    let mut ordem: Vec<(f64, Tipo)> = tipos.iter().map(|&x| (sorteio.fracao(), x)).collect();
    ordem.sort_by(|a, b| a.0.total_cmp(&b.0));

    let quantos = ordem.len() as f64;
    let total = (medio * quantos)
        .round()
        .clamp(quantos, MAIOR_NIVEL_DA_PECA * quantos);
    let base = (total / quantos).floor();
    let com_um_a_mais = (total % quantos) as usize;

    let mut modelos = Modelos::default();
    for (i, &(_, tipo)) in ordem.iter().enumerate() {
        let nivel = base as u8 + u8::from(i < com_um_a_mais);
        match tipo {
            Tipo::Nave(nave) => {
                let dela = formacao.naves.iter().zip(atributos);
                let atributos = dela
                    .filter(|(x, _)| x.nave == nave)
                    .flat_map(|(_, sorteados)| sorteados.iter().copied().take(usize::from(nivel)))
                    .collect();
                modelos
                    .naves
                    .insert(nave, ModeloDeNave { nivel, atributos });
            }
            Tipo::Modulo(modulo) => {
                modelos.modulos.insert(modulo, nivel);
            }
            Tipo::Defletor => modelos.defletor = Some(nivel),
        }
    }
    (modelos, total / quantos)
}

/// O gerador do protótipo, com 32 bits. Não serve para segredo: a semente
/// repete a frota de propósito.
struct Sorteio(u32);

impl Sorteio {
    fn novo(semente: u32) -> Self {
        let mut sorteio = Self(semente.wrapping_add(1).wrapping_mul(2_654_435_761));
        for _ in 0..5 {
            sorteio.fracao();
        }
        sorteio
    }

    /// De 0, inclusive, a 1, exclusive.
    fn fracao(&mut self) -> f64 {
        self.0 = self.0.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        f64::from(self.0) / (f64::from(u32::MAX) + 1.0)
    }

    fn indice(&mut self, tamanho: usize) -> usize {
        (self.fracao() * tamanho as f64) as usize
    }

    fn escolher<T: Copy>(&mut self, lista: &[T]) -> T {
        lista[self.indice(lista.len())]
    }
}
