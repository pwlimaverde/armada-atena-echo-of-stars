//! Leitura das lutas gravadas e conversão para o contrato.

use std::collections::HashMap;

use contrato::v1;
use serde::Deserialize;
use serde_json::Value;

const CASOS: &str =
    include_str!("../../../../doc_dev/planejamento_inicial/motor/testes/casos_200.jsonl");
/// Feito por `testes/gerar_vidas.js`.
const VIDAS: &str = include_str!("../testes/vidas.jsonl");

#[derive(Debug, thiserror::Error)]
pub enum ErroDeLeitura {
    #[error("arquivo de lutas inválido: {0}")]
    Json(#[from] serde_json::Error),
    #[error("caso {caso}: {motivo}")]
    Caso { caso: usize, motivo: String },
}

#[derive(Deserialize)]
struct Caso {
    id: usize,
    nivel: i32,
    a: Vec<Peca>,
    b: Vec<Peca>,
    win: u8,
    how: String,
    t: i32,
    ev: Vec<Vec<Value>>,
}

#[derive(Deserialize)]
struct Peca {
    z: i32,
    s: i32,
    p: String,
    lv: i32,
    #[serde(default)]
    a: HashMap<String, f64>,
    #[serde(default)]
    w: String,
    #[serde(default)]
    d: i32,
}

#[derive(Deserialize)]
struct Vidas {
    id: usize,
    cheias: Vec<f64>,
}

/// Todas as lutas do arquivo. A posição na lista é o número do caso.
pub fn ler() -> Result<Vec<v1::Luta>, ErroDeLeitura> {
    CASOS
        .lines()
        .zip(VIDAS.lines())
        .enumerate()
        .map(|(posicao, (caso, vidas))| {
            let caso: Caso = serde_json::from_str(caso)?;
            let vidas: Vidas = serde_json::from_str(vidas)?;
            let numero = caso.id;
            if (numero, vidas.id) != (posicao, posicao) {
                return Err(ErroDeLeitura::Caso {
                    caso: numero,
                    motivo: format!("fora de ordem, na posição {posicao}"),
                });
            }
            luta(caso, vidas.cheias).map_err(|motivo| ErroDeLeitura::Caso {
                caso: numero,
                motivo,
            })
        })
        .collect()
}

fn luta(caso: Caso, vidas: Vec<f64>) -> Result<v1::Luta, String> {
    let resultado = match caso.win {
        0 => v1::ResultadoDaLuta::Vitoria,
        1 => v1::ResultadoDaLuta::Derrota,
        2 => v1::ResultadoDaLuta::Empate,
        outro => return Err(format!("resultado {outro}")),
    };
    let como = match caso.how.as_str() {
        "n" => v1::FimDaLuta::NaveMaeDestruida,
        "t" => v1::FimDaLuta::Tempo,
        outro => return Err(format!("fim {outro}")),
    };
    Ok(v1::Luta {
        // Quem responde põe a chave do pedido.
        id: String::new(),
        motor: 1,
        tipo: v1::TipoDeLuta::Treino.into(),
        rival: Some(v1::Rival {
            apelido: format!("Luta gravada {}", caso.id),
            nivel: caso.nivel,
            nivel_medio: 1.0,
            computador: true,
            motivo: v1::MotivoDoRival::Computador.into(),
            tema: "cin".to_owned(),
        }),
        time_a: caso.a.iter().map(peca).collect(),
        time_b: caso.b.iter().map(peca).collect(),
        resultado: resultado.into(),
        como: como.into(),
        passos: caso.t,
        eventos: Some(eventos(&caso.ev)?),
        ganhou: Some(v1::Ganho::default()),
        eu: Some(v1::Placar {
            nivel: caso.nivel,
            ..Default::default()
        }),
        estrelas: 0,
        vidas,
    })
}

fn peca(peca: &Peca) -> v1::PecaDaLuta {
    let outros = ["L", "M", "B", "l", "m", "b"]
        .into_iter()
        .filter(|&letra| letra != peca.w && peca.a.get(letra).is_some_and(|&pontos| pontos > 0.0));
    v1::PecaDaLuta {
        peca: peca.p.clone(),
        // -1 é módulo, que não ocupa lugar.
        setor: peca.z.max(0),
        espaco: peca.s,
        nivel: peca.lv,
        atributos: std::iter::once(peca.w.as_str()).chain(outros).collect(),
        defletor: peca.d,
    }
}

fn eventos(lista: &[Vec<Value>]) -> Result<v1::EventosDaLuta, String> {
    let mut colunas = v1::EventosDaLuta::default();
    for itens in lista {
        acrescentar(&mut colunas, itens).ok_or_else(|| format!("evento {itens:?}"))?;
    }
    Ok(colunas)
}

/// Cada evento é `[passo, letra, peça, ...]`. `None` se não estiver nesse formato.
fn acrescentar(colunas: &mut v1::EventosDaLuta, itens: &[Value]) -> Option<()> {
    use v1::TipoDeEvento as Tipo;

    let [passo, letra, peca, resto @ ..] = itens else {
        return None;
    };
    let (mut alvo, mut celula, mut disparo, mut valor) = (0, 0, v1::Disparo::NaoInformado, 0.0);
    let tipo = match (letra.as_str()?, resto) {
        ("m", [destino]) => {
            celula = inteiro(destino)?;
            Tipo::Avanco
        }
        ("s", [atingida, arma]) => {
            alvo = inteiro(atingida)?;
            disparo = match arma.as_str()? {
                "L" => v1::Disparo::Laser,
                "M" => v1::Disparo::Missil,
                "B" => v1::Disparo::Bomba,
                "T" => v1::Disparo::Pulso,
                _ => return None,
            };
            Tipo::Tiro
        }
        ("d", [vida]) => {
            valor = vida.as_f64()?;
            Tipo::Dano
        }
        ("h", [vida]) => {
            valor = vida.as_f64()?;
            Tipo::Conserto
        }
        ("e", [carga]) => {
            valor = carga.as_f64()?;
            Tipo::Defletor
        }
        ("q", []) => Tipo::Queda,
        ("r", [vida, destino]) => {
            valor = vida.as_f64()?;
            celula = inteiro(destino)?;
            Tipo::Volta
        }
        ("x", []) => Tipo::Destruicao,
        _ => return None,
    };
    colunas.passos.push(i32::try_from(passo.as_i64()?).ok()?);
    colunas.tipos.push(tipo.into());
    colunas.pecas.push(inteiro(peca)?);
    colunas.alvos.push(alvo);
    colunas.celulas.push(celula);
    colunas.disparos.push(disparo.into());
    colunas.valores.push(valor);
    Some(())
}

fn inteiro(valor: &Value) -> Option<u32> {
    u32::try_from(valor.as_u64()?).ok()
}
