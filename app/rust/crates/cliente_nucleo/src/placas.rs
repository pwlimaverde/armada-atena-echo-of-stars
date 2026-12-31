//! Lugar do nome e da vida de cada peça na tela, sem um cobrir o outro.

/// Folga entre duas placas, em pixels.
const ESPACO: f32 = 4.0;
/// Encosto menor que este não conta: evita tremer por fração de pixel.
const TOLERANCIA: f32 = 0.5;
const VOLTAS: usize = 100;
/// Nas primeiras voltas, a placa também sai de cima das naves. As outras são só entre placas.
const VOLTAS_COM_NAVES: usize = 20;
/// Quanto da invasão da nave a placa desfaz por volta. Pouco: na falta de espaço, vale mais ler a placa.
const RECUO_DA_NAVE: f32 = 0.1;

/// Um retângulo na tela, em pixels.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Placa {
    pub centro: [f32; 2],
    pub tamanho: [f32; 2],
}

/// O círculo que a nave ocupa na tela, em pixels.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Corpo {
    pub centro: [f32; 2],
    pub raio: f32,
}

/// Onde as placas podem ficar, em pixels.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Area {
    pub inicio: [f32; 2],
    pub fim: [f32; 2],
}

impl Placa {
    /// Quanto entra no outro retângulo em cada eixo. Só há encontro com os dois acima de zero.
    fn invasao(&self, centro: [f32; 2], tamanho: [f32; 2]) -> [f32; 2] {
        [0, 1].map(|eixo| {
            f32::midpoint(self.tamanho[eixo], tamanho[eixo])
                - (self.centro[eixo] - centro[eixo]).abs()
        })
    }

    fn prender(&mut self, area: &Area) {
        for eixo in [0, 1] {
            let metade = self.tamanho[eixo] / 2.0;
            // Sem `clamp`, que não aceita área menor que a placa.
            self.centro[eixo] = self.centro[eixo]
                .min(area.fim[eixo] - metade)
                .max(area.inicio[eixo] + metade);
        }
    }
}

/// Afasta as placas umas das outras, das naves e das bordas, movendo o mínimo.
///
/// A placa entra no lugar em que gostaria de ficar, e a nave dela, na mesma posição da
/// lista em `corpos`. Com espaço de sobra, nenhuma cobre outra.
pub fn arrumar(placas: &mut [Placa], corpos: &[Corpo], area: &Area) {
    for placa in &mut *placas {
        placa.prender(area);
    }
    for volta in 0..VOLTAS {
        let mut mexeu = false;
        if volta < VOLTAS_COM_NAVES {
            for (numero, placa) in placas.iter_mut().enumerate() {
                mexeu |= sair_das_outras_naves(placa, numero, corpos, area);
            }
        }
        for segunda in 1..placas.len() {
            let (antes, depois) = placas.split_at_mut(segunda);
            for primeira in antes {
                mexeu |= separar(primeira, &mut depois[0], area);
            }
        }
        if !mexeu {
            break;
        }
    }
}

/// A nave da própria placa não conta: ela prenderia a placa do lado errado.
fn sair_das_outras_naves(placa: &mut Placa, dona: usize, corpos: &[Corpo], area: &Area) -> bool {
    let mut mexeu = false;
    for (numero, corpo) in corpos.iter().enumerate() {
        if numero == dona {
            continue;
        }
        let invasao = placa.invasao(corpo.centro, [corpo.raio * 2.0; 2]);
        if invasao.iter().all(|&eixo| eixo > TOLERANCIA) {
            let eixo = menor(invasao);
            let lado = lado(placa.centro[eixo], corpo.centro[eixo]);
            placa.centro[eixo] += lado * invasao[eixo] * RECUO_DA_NAVE;
            placa.prender(area);
            mexeu = true;
        }
    }
    mexeu
}

fn separar(uma: &mut Placa, outra: &mut Placa, area: &Area) -> bool {
    let invasao = uma
        .invasao(outra.centro, outra.tamanho)
        .map(|eixo| eixo + ESPACO);
    if invasao.iter().any(|&eixo| eixo <= TOLERANCIA) {
        return false;
    }
    let eixo = menor(invasao);
    let passo = lado(uma.centro[eixo], outra.centro[eixo]) * invasao[eixo] / 2.0;
    uma.centro[eixo] += passo;
    outra.centro[eixo] -= passo;
    uma.prender(area);
    outra.prender(area);
    true
}

/// O eixo em que sair custa menos. No empate, o vertical.
fn menor(invasao: [f32; 2]) -> usize {
    usize::from(invasao[1] <= invasao[0])
}

/// Para onde a primeira sai. No mesmo lugar, ela sobe.
fn lado(uma: f32, outra: f32) -> f32 {
    if uma <= outra { -1.0 } else { 1.0 }
}

#[cfg(test)]
mod testes {
    use super::*;

    const AREA: Area = Area {
        inicio: [24.0, 118.0],
        fim: [696.0, 1078.0],
    };

    fn placa(x: f32, y: f32) -> Placa {
        Placa {
            centro: [x, y],
            tamanho: [200.0, 48.0],
        }
    }

    fn conferir(placas: &[Placa]) {
        for (numero, uma) in placas.iter().enumerate() {
            for eixo in [0, 1] {
                let metade = uma.tamanho[eixo] / 2.0;
                assert!(uma.centro[eixo] - metade >= AREA.inicio[eixo] - 0.01);
                assert!(uma.centro[eixo] + metade <= AREA.fim[eixo] + 0.01);
            }
            for outra in &placas[numero + 1..] {
                let invasao = uma.invasao(outra.centro, outra.tamanho);
                assert!(
                    invasao.iter().any(|&eixo| eixo <= 0.0),
                    "{uma:?} cobre {outra:?}"
                );
            }
        }
    }

    #[test]
    fn placa_com_espaco_fica_onde_estava() {
        let mut placas = [placa(200.0, 300.0), placa(200.0, 400.0)];
        let antes = placas;

        arrumar(&mut placas, &[], &AREA);

        assert_eq!(placas, antes);
    }

    #[test]
    fn doze_placas_juntas_ficam_todas_legiveis() {
        let mut placas: Vec<Placa> = [300.0, 340.0, 380.0]
            .into_iter()
            .flat_map(|x| [500.0, 520.0, 540.0, 560.0].map(|y| placa(x, y)))
            .collect();

        arrumar(&mut placas, &[], &AREA);

        conferir(&placas);
    }

    #[test]
    fn duas_no_mesmo_lugar_se_separam_mesmo_no_canto() {
        let mut placas = [placa(0.0, 0.0), placa(0.0, 0.0)];

        arrumar(&mut placas, &[], &AREA);

        conferir(&placas);
    }

    #[test]
    fn placa_sai_de_cima_da_nave_dos_outros_e_nao_da_dela() {
        let nave = |y| Corpo {
            centro: [300.0, y],
            raio: 30.0,
        };
        let mut placas = [placa(300.0, 470.0)];

        arrumar(&mut placas, &[nave(500.0)], &AREA);
        assert_eq!(placas, [placa(300.0, 470.0)]);

        arrumar(&mut placas, &[nave(700.0), nave(500.0)], &AREA);
        assert!(placas[0].centro[1] < 460.0, "{placas:?}");
    }
}
