//! Aceite: a batalha em Rust é igual à do JavaScript, evento por evento.
//!
//! Fica dentro do módulo para mostrar, na falha, o estado do motor no passo da
//! primeira diferença: o log do CI é tudo o que há para o diagnóstico.

use std::fmt::Write;

use serde::Deserialize;

use super::*;

/// 204 lutas com estatísticas, feitas por `testes/gerar_batalhas.js`. Trazem os
/// eventos as 6 primeiras, escritas à mão, e as 4 últimas, de ramos raros.
const BATALHAS: &str = include_str!("../../testes/batalhas.jsonl");

/// Arquivo do gerador da referência. O job de aceite do CI o entrega.
const VARIAVEL: &str = "CASOS_DO_MOTOR";
/// Lutas do gerador da referência. Depois delas vêm os ramos raros.
const DO_GERADOR: usize = 200;
const CASOS_DO_ACEITE: usize = 5_000;

#[derive(Deserialize)]
struct Caso {
    id: usize,
    a: Vec<Peca>,
    b: Vec<Peca>,
    win: u8,
    how: String,
    t: i32,
    n: usize,
    ev: Option<Vec<Vec<Item>>>,
    estatisticas: Option<Estatisticas>,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(untagged)]
enum Item {
    Numero(f64),
    Texto(String),
}

#[derive(Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
struct Estatisticas {
    ab: [f64; 2],
    dl: [DanoNoJavaScript; 2],
    held: [f64; 2],
    fix: [f64; 2],
    kd: [f64; 2],
    sd: [f64; 2],
    al: [usize; 2],
    kf: [f64; 2],
    tw: f64,
}

#[derive(Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
struct DanoNoJavaScript {
    #[serde(rename = "L")]
    laser: f64,
    #[serde(rename = "M")]
    missil: f64,
    #[serde(rename = "B")]
    bomba: f64,
    #[serde(rename = "T")]
    pulso: f64,
}

/// O evento na lista em que o JavaScript o escreve.
fn como_no_javascript(e: &Evento) -> Vec<Item> {
    let numero = Item::Numero;
    let celula = |c: Celula| numero(c as f64);
    let (tipo, resto) = match e.tipo {
        TipoDeEvento::Avanco { celula: c } => ("m", vec![celula(c)]),
        TipoDeEvento::Tiro { alvo, disparo } => {
            let letra = match disparo {
                Disparo::Arma(Arma::Laser) => "L",
                Disparo::Arma(Arma::Missil) => "M",
                Disparo::Arma(Arma::Bomba) => "B",
                Disparo::Pulso => "T",
            };
            ("s", vec![numero(alvo as f64), Item::Texto(letra.into())])
        }
        TipoDeEvento::Dano { vida } => ("d", vec![numero(vida)]),
        TipoDeEvento::Conserto { vida } => ("h", vec![numero(vida)]),
        TipoDeEvento::Defletor { carga } => ("e", vec![numero(carga)]),
        TipoDeEvento::Queda => ("q", vec![]),
        TipoDeEvento::Volta { vida, celula: c } => ("r", vec![numero(vida), celula(c)]),
        TipoDeEvento::Destruicao => ("x", vec![]),
    };
    let mut itens = vec![
        numero(f64::from(e.passo)),
        Item::Texto(tipo.into()),
        numero(e.peca as f64),
    ];
    itens.extend(resto);
    itens
}

fn estatisticas(r: &Resultado) -> Estatisticas {
    Estatisticas {
        ab: r.segurado_por_defletor,
        dl: r.dano_por_disparo.clone().map(|d| DanoNoJavaScript {
            laser: d.laser,
            missil: d.missil,
            bomba: d.bomba,
            pulso: d.pulso,
        }),
        held: r.segurado_por_escudo,
        fix: r.consertado,
        kd: r.dano_na_nave_mae,
        sd: r.dano_nas_naves,
        al: r.naves_vivas,
        kf: r.vida_da_nave_mae,
        tw: r.parte_do_pulso,
    }
}

fn constantes() -> Constantes {
    Constantes::ler(include_str!("../../constantes.json")).unwrap()
}

fn ler_casos(texto: &str) -> Vec<Caso> {
    texto
        .lines()
        .enumerate()
        .map(|(i, linha)| {
            serde_json::from_str(linha).unwrap_or_else(|e| panic!("linha {}: {e}", i + 1))
        })
        .collect()
}

/// Peças no começo do passo e no fim dele.
fn estado_no_passo(k: &Constantes, mapa: &Mapa, caso: &Caso, passo: i32) -> String {
    let mut batalha = Batalha::nova(k, mapa, &caso.a, &caso.b).unwrap();
    while batalha.passo < passo - 1 && batalha.avancar_um_passo().is_none() {}
    let mut texto = String::new();
    for momento in ["antes", "depois"] {
        writeln!(texto, "  {momento} do passo {passo}:").unwrap();
        for (i, u) in batalha.unidades.iter().enumerate() {
            writeln!(texto, "    {i}: {u:?}").unwrap();
        }
        if momento == "antes" {
            batalha.avancar_um_passo();
        }
    }
    texto
}

/// `None` se a luta é igual; senão, o que o diagnóstico precisa.
fn diferenca(k: &Constantes, mapa: &Mapa, caso: &Caso) -> Option<String> {
    let r = simular(k, mapa, &caso.a, &caso.b).unwrap();
    if let Some(esperados) = &caso.ev {
        let obtidos: Vec<Vec<Item>> = r.eventos.iter().map(como_no_javascript).collect();
        let total = esperados.len().max(obtidos.len());
        if let Some(i) = (0..total).find(|&i| esperados.get(i) != obtidos.get(i)) {
            let passo_de = |lista: &[Vec<Item>]| match lista.get(i).and_then(|e| e.first()) {
                Some(Item::Numero(passo)) => *passo as i32,
                _ => i32::MAX,
            };
            let passo = passo_de(esperados).min(passo_de(&obtidos));
            return Some(format!(
                "caso {}, passo {passo}, evento {i}\n  JavaScript: {:?}\n  Rust:       {:?}\n{}",
                caso.id,
                esperados.get(i),
                obtidos.get(i),
                estado_no_passo(k, mapa, caso, passo)
            ));
        }
    }
    let win = match r.vencedor {
        Vencedor::A => 0,
        Vencedor::B => 1,
        Vencedor::Empate => 2,
    };
    let how = match r.fim {
        Fim::NaveMaeDestruida => "n",
        Fim::Tempo => "t",
    };
    let obtido = (win, how, r.passos, r.eventos.len());
    let esperado = (caso.win, caso.how.as_str(), caso.t, caso.n);
    (obtido != esperado).then(|| {
        format!(
            "caso {}, fim (win, how, t, n)\n  JavaScript: {esperado:?}\n  Rust:       {obtido:?}\n",
            caso.id
        )
    })
}

fn conferir_casos(casos: &[Caso]) {
    let (k, mapa) = (constantes(), Mapa::novo());
    let diferentes: Vec<String> = casos
        .iter()
        .filter_map(|caso| diferenca(&k, &mapa, caso))
        .collect();
    assert!(
        diferentes.is_empty(),
        "{} de {} lutas diferentes. As primeiras:\n{}",
        diferentes.len(),
        casos.len(),
        diferentes[..diferentes.len().min(3)].join("\n")
    );
}

#[test]
fn os_6_casos_escritos_a_mao_sao_iguais_ao_javascript() {
    let mut casos = ler_casos(BATALHAS);
    casos.truncate(6);
    assert_eq!(casos.len(), 6);
    assert!(casos.iter().all(|caso| caso.ev.is_some()));
    conferir_casos(&casos);
}

/// Ramos que os 5.000 casos não exercitam. O que cada um cobre está no gerador,
/// que falha se o caso deixar de passar pelo ramo.
#[test]
fn os_4_ramos_raros_sao_iguais_ao_javascript() {
    let casos = ler_casos(BATALHAS).split_off(DO_GERADOR);
    assert_eq!(casos.len(), 4);
    assert!(casos.iter().all(|caso| caso.ev.is_some()));
    conferir_casos(&casos);
}

/// Com `CASOS_DO_MOTOR`, compara todos os eventos dos 5.000 casos. Sem ela,
/// só as 204 lutas versionadas, para o teste não passar sem comparar nada.
#[test]
fn motor_igual_ao_javascript() {
    let Ok(arquivo) = std::env::var(VARIAVEL) else {
        println!("sem {VARIAVEL}: conferidas só as lutas versionadas");
        return conferir_casos(&ler_casos(BATALHAS));
    };
    let texto = std::fs::read_to_string(&arquivo).unwrap_or_else(|e| panic!("{arquivo}: {e}"));
    let casos = ler_casos(&texto);
    assert_eq!(casos.len(), CASOS_DO_ACEITE, "casos em {arquivo}");
    assert!(
        casos.iter().all(|caso| caso.ev.is_some()),
        "caso sem eventos"
    );
    conferir_casos(&casos);
    let eventos: usize = casos.iter().map(|caso| caso.n).sum();
    println!("{} lutas e {eventos} eventos iguais", casos.len());
}

#[test]
fn estatisticas_de_204_lutas_sao_iguais_as_do_javascript() {
    let (k, mapa) = (constantes(), Mapa::novo());
    let casos = ler_casos(BATALHAS);
    assert_eq!(casos.len(), DO_GERADOR + 4);
    for caso in &casos {
        let r = simular(&k, &mapa, &caso.a, &caso.b).unwrap();
        assert_eq!(
            Some(estatisticas(&r)),
            caso.estatisticas,
            "caso {}",
            caso.id
        );
    }
}

#[test]
fn formacao_sem_nave_mae_devolve_erro() {
    let (k, mapa) = (constantes(), Mapa::novo());
    let casos = ler_casos(BATALHAS);
    let erro = simular(&k, &mapa, &casos[0].a, &[]).unwrap_err();
    assert_eq!(erro, ErroFormacao::SemNaveMae { lado: Lado::B });
}
