//! Leitura das lutas gravadas e conversão para o contrato.

use std::collections::HashMap;

use contrato::v1;
use serde::Deserialize;
use serde_json::Value;

const CASOS: &str =
    include_str!("../../../../doc_dev/planejamento_inicial/motor/testes/casos_200.jsonl");
/// Feito por `testes/gerar_vidas.js`.
const VIDAS: &str = include_str!("../testes/vidas.jsonl");
/// Feito por `testes/gerar_resumos.js`.
const RESUMOS: &str = include_str!("../testes/resumos.jsonl");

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

#[derive(Deserialize)]
struct Resumo {
    id: usize,
    numeros: [Numeros; 2],
    criterio: Option<String>,
    momento: Momento,
}

#[derive(Deserialize)]
struct Numeros {
    vida_da_nave_mae: f64,
    naves_vivas: i32,
    laser: f64,
    missil: f64,
    bomba: f64,
    defletor: f64,
    escudo: f64,
    conserto: f64,
}

/// Fora da queda, só vem o tipo.
#[derive(Deserialize)]
struct Momento {
    tipo: String,
    #[serde(default)]
    passo: i32,
    #[serde(default)]
    peca: u32,
    #[serde(default)]
    distancia: i32,
    defletor: Option<String>,
    #[serde(default)]
    hangar: bool,
    arma: Option<String>,
    classe: Option<String>,
}

/// Todas as lutas do arquivo. A posição na lista é o número do caso.
pub fn ler() -> Result<Vec<v1::Luta>, ErroDeLeitura> {
    CASOS
        .lines()
        .zip(VIDAS.lines().zip(RESUMOS.lines()))
        .enumerate()
        .map(|(posicao, (caso, (vidas, resumo)))| {
            let caso: Caso = serde_json::from_str(caso)?;
            let vidas: Vidas = serde_json::from_str(vidas)?;
            let resumo: Resumo = serde_json::from_str(resumo)?;
            let numero = caso.id;
            if [numero, vidas.id, resumo.id] != [posicao; 3] {
                return Err(ErroDeLeitura::Caso {
                    caso: numero,
                    motivo: format!("fora de ordem, na posição {posicao}"),
                });
            }
            luta(caso, vidas.cheias, resumo).map_err(|motivo| ErroDeLeitura::Caso {
                caso: numero,
                motivo,
            })
        })
        .collect()
}

fn luta(caso: Caso, vidas: Vec<f64>, resumo: Resumo) -> Result<v1::Luta, String> {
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
    let criterio = match resumo.criterio.as_deref() {
        None => v1::CriterioDoTempo::NaoInformado,
        Some("nave_mae") => v1::CriterioDoTempo::NaveMae,
        Some("naves") => v1::CriterioDoTempo::Naves,
        Some(outro) => return Err(format!("critério {outro}")),
    };
    let [numeros_a, numeros_b] = resumo.numeros.map(numeros);
    Ok(v1::Luta {
        // Quem responde põe o id.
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
        numeros_a: Some(numeros_a),
        numeros_b: Some(numeros_b),
        momento: Some(momento(&resumo.momento)?),
        criterio_do_tempo: criterio.into(),
    })
}

fn numeros(lado: Numeros) -> v1::NumerosDoLado {
    v1::NumerosDoLado {
        vida_da_nave_mae: lado.vida_da_nave_mae,
        naves_vivas: lado.naves_vivas,
        laser: lado.laser,
        missil: lado.missil,
        bomba: lado.bomba,
        segurado_por_defletor: lado.defletor,
        segurado_por_escudo: lado.escudo,
        consertado: lado.conserto,
    }
}

fn momento(gravado: &Momento) -> Result<v1::MomentoDecisivo, String> {
    let tipo = match gravado.tipo.as_str() {
        "parelho" => v1::TipoDeMomento::Parelho,
        "virada" => v1::TipoDeMomento::Virada,
        "queda" => v1::TipoDeMomento::Queda,
        outro => return Err(format!("momento {outro}")),
    };
    let defletor = match gravado.defletor.as_deref() {
        None => v1::DefletorNaQueda::NaoInformado,
        Some("sem") => v1::DefletorNaQueda::Sem,
        Some("gasto") => v1::DefletorNaQueda::Gasto,
        Some("carregado") => v1::DefletorNaQueda::Carregado,
        Some("atravessado") => v1::DefletorNaQueda::Atravessado,
        Some(outro) => return Err(format!("defletor {outro}")),
    };
    let arma = match gravado.arma.as_deref() {
        None => v1::Disparo::NaoInformado,
        Some("laser") => v1::Disparo::Laser,
        Some("missil") => v1::Disparo::Missil,
        Some("bomba") => v1::Disparo::Bomba,
        Some(outro) => return Err(format!("arma {outro}")),
    };
    let classe = match gravado.classe.as_deref() {
        None => v1::ClasseDaNave::NaoInformada,
        Some("interceptador") => v1::ClasseDaNave::Interceptador,
        Some("cruzador") => v1::ClasseDaNave::Cruzador,
        Some("artilheiro") => v1::ClasseDaNave::Artilheiro,
        Some(outro) => return Err(format!("classe {outro}")),
    };
    Ok(v1::MomentoDecisivo {
        tipo: tipo.into(),
        passo: gravado.passo,
        peca: gravado.peca,
        distancia: gravado.distancia,
        defletor: defletor.into(),
        hangar: gravado.hangar,
        arma: arma.into(),
        classe: classe.into(),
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
