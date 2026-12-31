//! Quadrantes de voo: distâncias e vizinhos.
//!
//! Célula = setor * 35 + linha * 5 + coluna. A ordem dos vizinhos é a do
//! JavaScript, porque desempata o caminho.

/// Dimensões do mapa, iguais a `W`, `H`, `N`, `Z` e `T` da referência. São a
/// estrutura do mapa, e por isso não estão em `constantes.json`.
pub const COLUNAS: usize = 5;
pub const LINHAS: usize = 7;
pub const POR_SETOR: usize = COLUNAS * LINHAS;
pub const SETORES: usize = 5;
pub const QUADRANTES: usize = POR_SETOR * SETORES;

/// Número do quadrante, de 0 a `QUADRANTES - 1`.
pub type Celula = usize;

/// Um vizinho e o quadrante seguinte na mesma direção, se couber no mapa.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Reta {
    pub vizinho: Celula,
    pub seguinte: Option<Celula>,
}

/// Tabelas do mapa, calculadas uma vez. São iguais em todas as lutas.
#[derive(Debug, Clone)]
pub struct Mapa {
    distancias: Vec<Vec<u8>>,
    vizinhos: Vec<Vec<Celula>>,
    a_dois: Vec<Vec<Celula>>,
    retas: Vec<Vec<Reta>>,
}

impl Mapa {
    pub fn novo() -> Self {
        let distancias: Vec<Vec<u8>> = (0..QUADRANTES)
            .map(|a| (0..QUADRANTES).map(|b| calcular_distancia(a, b)).collect())
            .collect();
        let vizinhos = a_distancia(&distancias, 1);
        let a_dois = a_distancia(&distancias, 2);
        let retas = vizinhos
            .iter()
            .enumerate()
            .map(|(a, lista)| {
                lista
                    .iter()
                    .map(|&vizinho| Reta {
                        vizinho,
                        seguinte: seguinte_na_reta(a, vizinho),
                    })
                    .collect()
            })
            .collect();
        Self {
            distancias,
            vizinhos,
            a_dois,
            retas,
        }
    }

    /// Diferença de colunas, mais a de linhas, mais a de setores.
    pub fn distancia(&self, a: Celula, b: Celula) -> u8 {
        self.distancias[a][b]
    }

    /// Quadrantes a distância 1, em ordem de célula.
    pub fn vizinhos(&self, c: Celula) -> &[Celula] {
        &self.vizinhos[c]
    }

    /// Quadrantes a distância 2, em ordem de célula.
    pub fn a_dois(&self, c: Celula) -> &[Celula] {
        &self.a_dois[c]
    }

    /// Uma reta por vizinho, na ordem de `vizinhos`.
    pub fn retas(&self, c: Celula) -> &[Reta] {
        &self.retas[c]
    }
}

impl Default for Mapa {
    fn default() -> Self {
        Self::novo()
    }
}

/// Coluna, linha e setor do quadrante.
pub fn posicao(c: Celula) -> [usize; 3] {
    [c % COLUNAS, (c % POR_SETOR) / COLUNAS, c / POR_SETOR]
}

fn calcular_distancia(a: Celula, b: Celula) -> u8 {
    let (p, q) = (posicao(a), posicao(b));
    let soma: usize = p.iter().zip(q).map(|(&x, y)| x.abs_diff(y)).sum();
    // A maior distância do mapa é 14.
    soma as u8
}

fn a_distancia(distancias: &[Vec<u8>], alvo: u8) -> Vec<Vec<Celula>> {
    distancias
        .iter()
        .map(|linha| (0..QUADRANTES).filter(|&b| linha[b] == alvo).collect())
        .collect()
}

fn seguinte_na_reta(origem: Celula, vizinho: Celula) -> Option<Celula> {
    let (p, q) = (posicao(origem), posicao(vizinho));
    // 2 * q - p, que é None quando sai do mapa pelo lado do zero.
    let avancar = |i: usize, limite: usize| (2 * q[i]).checked_sub(p[i]).filter(|&v| v < limite);
    let coluna = avancar(0, COLUNAS)?;
    let linha = avancar(1, LINHAS)?;
    let setor = avancar(2, SETORES)?;
    Some(setor * POR_SETOR + linha * COLUNAS + coluna)
}

#[cfg(test)]
mod testes {
    use super::*;

    /// Saída do motor em JavaScript, feita por `testes/gerar_mapa.js`.
    #[derive(serde::Deserialize)]
    struct Referencia {
        distancias: Vec<Vec<u8>>,
        vizinhos: Vec<Vec<Celula>>,
        a_dois: Vec<Vec<Celula>>,
        retas: Vec<Vec<Celula>>,
    }

    fn referencia() -> Referencia {
        serde_json::from_str(include_str!("../testes/mapa.json")).unwrap()
    }

    #[test]
    fn distancias_entre_os_175_quadrantes_sao_iguais_as_do_javascript() {
        let (mapa, js) = (Mapa::novo(), referencia());
        assert_eq!(js.distancias.len(), 175);
        assert_eq!(QUADRANTES, 175);
        for (a, linha) in js.distancias.iter().enumerate() {
            assert_eq!(linha.len(), 175, "linha {a} da referência");
            for (b, &esperada) in linha.iter().enumerate() {
                assert_eq!(mapa.distancia(a, b), esperada, "de {a} para {b}");
            }
        }
    }

    #[test]
    fn vizinhos_tem_os_mesmos_quadrantes_e_a_mesma_ordem_do_javascript() {
        let (mapa, js) = (Mapa::novo(), referencia());
        assert_eq!(js.vizinhos.len(), QUADRANTES);
        assert_eq!(js.a_dois.len(), QUADRANTES);
        for c in 0..QUADRANTES {
            assert_eq!(mapa.vizinhos(c), js.vizinhos[c], "vizinhos de {c}");
            assert_eq!(mapa.a_dois(c), js.a_dois[c], "a distância 2 de {c}");
        }
    }

    #[test]
    fn retas_param_na_borda_como_no_javascript() {
        let (mapa, js) = (Mapa::novo(), referencia());
        assert_eq!(js.retas.len(), QUADRANTES);
        for c in 0..QUADRANTES {
            let em_ordem: Vec<Celula> = mapa
                .retas(c)
                .iter()
                .flat_map(|r| r.seguinte.into_iter().chain([r.vizinho]))
                .collect();
            assert_eq!(em_ordem, js.retas[c], "retas de {c}");
        }
    }
}
