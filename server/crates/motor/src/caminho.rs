//! Movimento das peças e o primeiro passo do caminho até um alvo.
//!
//! Tradução de `moves` e `path` da referência. O desempate depende da ordem
//! da fila e dos vizinhos: não troque a busca por `BinaryHeap`.

use crate::constantes::Movimento;
use crate::mapa::{COLUNAS, Celula, LINHAS, Mapa, POR_SETOR, QUADRANTES, posicao};

/// Lado da batalha. O B decide com o mapa espelhado, para os dois lados
/// desempatarem do mesmo jeito.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lado {
    A,
    B,
}

/// Números que a referência escreve dentro de `path` e não põe em
/// `constantes.json`. Entram por parâmetro: aqui não há valor padrão.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct NumerosDoCaminho {
    /// Custo a mais, no Flanco, por coluna de distância até a borda.
    pub peso_do_flanco: f64,
    /// Quanto um caminho precisa ser mais curto para substituir o anterior.
    pub folga: f64,
}

/// Quadrantes a que a peça chega em um avanço, na ordem da referência.
pub fn movimentos(
    mapa: &Mapa,
    c: Celula,
    movimento: Movimento,
    livre: &impl Fn(Celula) -> bool,
) -> Vec<Celula> {
    let mut destinos = Vec::new();
    match movimento {
        Movimento::Salto => {
            destinos.extend(mapa.a_dois(c).iter().copied().filter(|&j| livre(j)));
            let setores = [c.checked_sub(POR_SETOR), Some(c + POR_SETOR)];
            destinos.extend(
                setores
                    .into_iter()
                    .flatten()
                    .filter(|&j| j < QUADRANTES && livre(j)),
            );
        }
        Movimento::Reta => {
            for reta in mapa.retas(c) {
                if livre(reta.vizinho) {
                    destinos.extend(reta.seguinte.filter(|&e| livre(e)));
                    destinos.push(reta.vizinho);
                }
            }
        }
        Movimento::Passo | Movimento::Flanco => {
            destinos.extend(mapa.vizinhos(c).iter().copied().filter(|&j| livre(j)));
        }
    }
    destinos
}

/// Primeiro avanço do caminho mais barato até um quadrante de `alvos`, ou
/// `None` se não há caminho. O quadrante de partida não conta como alvo.
pub fn primeiro_passo(
    mapa: &Mapa,
    numeros: &NumerosDoCaminho,
    partida: Celula,
    movimento: Movimento,
    lado: Lado,
    livre: &impl Fn(Celula) -> bool,
    alvos: &[bool; QUADRANTES],
) -> Option<Celula> {
    let mut custo = [f64::INFINITY; QUADRANTES];
    let mut anterior: [Celula; QUADRANTES] = [0; QUADRANTES];
    let mut visitado = [false; QUADRANTES];
    custo[partida] = 0.0;
    let mut fila = vec![partida];
    while !fila.is_empty() {
        // O primeiro de menor custo, com comparação estrita.
        let mut menor = 0;
        for i in 1..fila.len() {
            if custo[fila[i]] < custo[fila[menor]] {
                menor = i;
            }
        }
        let x = fila.remove(menor);
        if visitado[x] {
            continue;
        }
        visitado[x] = true;
        if x != partida && alvos[x] {
            let mut y = x;
            while anterior[y] != partida {
                y = anterior[y];
            }
            return Some(y);
        }
        let mut destinos = movimentos(mapa, x, movimento, livre);
        destinos.sort_by_key(|&v| ordem_do_lado(lado, v));
        for n in destinos {
            let extra = match movimento {
                Movimento::Flanco => ate_a_borda(n) as f64 * numeros.peso_do_flanco,
                _ => 0.0,
            };
            let novo = custo[x] + 1.0 + extra;
            if novo < custo[n] - numeros.folga {
                custo[n] = novo;
                anterior[n] = x;
                fila.push(n);
            }
        }
    }
    None
}

/// Colunas entre o quadrante e a borda mais próxima.
fn ate_a_borda(c: Celula) -> usize {
    let coluna = c % COLUNAS;
    coluna.min(COLUNAS - 1 - coluna)
}

/// Posição do quadrante no desempate: no lado B, as linhas são espelhadas.
fn ordem_do_lado(lado: Lado, c: Celula) -> usize {
    match lado {
        Lado::A => c,
        Lado::B => {
            let [coluna, linha, setor] = posicao(c);
            (LINHAS - 1 - linha) * COLUNAS + coluna + setor * POR_SETOR
        }
    }
}

#[cfg(test)]
mod testes {
    use serde::Deserialize;

    use super::*;

    /// Saída do motor em JavaScript, feita por `testes/gerar_caminhos.js`.
    #[derive(Deserialize)]
    struct Referencia {
        numeros: Numeros,
        situacoes: Vec<Situacao>,
    }

    #[derive(Deserialize)]
    struct Numeros {
        peso_do_flanco: f64,
        folga: f64,
    }

    /// No arquivo é uma lista: a ordem dos campos importa.
    #[derive(Debug, Deserialize)]
    struct Situacao {
        celula: Celula,
        movimento: Movimento,
        lado: u8,
        alcance: u8,
        rivais: Vec<Celula>,
        outras: Vec<Celula>,
        passo: i32,
        movimentos: Vec<Celula>,
    }

    impl Situacao {
        fn livre(&self) -> impl Fn(Celula) -> bool {
            let mut ocupada = [false; QUADRANTES];
            for &c in self.rivais.iter().chain(&self.outras) {
                ocupada[c] = true;
            }
            ocupada[self.celula] = true;
            move |c| !ocupada[c]
        }

        fn lado(&self) -> Lado {
            match self.lado {
                0 => Lado::A,
                1 => Lado::B,
                outro => panic!("lado {outro} na referência"),
            }
        }
    }

    fn referencia() -> Referencia {
        serde_json::from_str(include_str!("../testes/caminhos.json")).unwrap()
    }

    #[test]
    fn primeiro_passo_e_igual_ao_do_javascript_em_10_mil_situacoes() {
        let (mapa, js) = (Mapa::novo(), referencia());
        let numeros = NumerosDoCaminho {
            peso_do_flanco: js.numeros.peso_do_flanco,
            folga: js.numeros.folga,
        };
        assert_eq!(js.situacoes.len(), 10_000);

        let diferentes: Vec<String> = js
            .situacoes
            .iter()
            .enumerate()
            .filter_map(|(i, s)| {
                let alvos = std::array::from_fn(|c| {
                    s.rivais.iter().any(|&r| mapa.distancia(c, r) <= s.alcance)
                });
                let passo = primeiro_passo(
                    &mapa,
                    &numeros,
                    s.celula,
                    s.movimento,
                    s.lado(),
                    &s.livre(),
                    &alvos,
                );
                let esperado = usize::try_from(s.passo).ok();
                (passo != esperado).then(|| format!("{i}: Rust {passo:?}, {s:?}"))
            })
            .collect();

        assert!(
            diferentes.is_empty(),
            "{} situações diferentes. As primeiras:\n{}",
            diferentes.len(),
            diferentes[..diferentes.len().min(5)].join("\n")
        );
    }

    #[test]
    fn movimentos_tem_a_mesma_ordem_do_javascript() {
        let (mapa, js) = (Mapa::novo(), referencia());
        for (i, s) in js.situacoes.iter().take(1_000).enumerate() {
            let destinos = movimentos(&mapa, s.celula, s.movimento, &s.livre());
            assert_eq!(destinos, s.movimentos, "situação {i}: {s:?}");
        }
    }
}
