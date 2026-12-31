//! O time como entra no motor: códigos das peças, nível médio e o formato
//! gravado em `batalha`, que é o da referência.

use motor::Peca;
use motor::constantes::{Arma, Modulo, Nave};
use motor::formacao::Codigo;
use serde_json::{Map, Value, json};

pub fn codigo(codigo: Codigo) -> &'static str {
    match codigo {
        Codigo::NaveMae => "t",
        Codigo::Nave(nave) => match nave {
            Nave::Fi => "fi",
            Nave::Si => "si",
            Nave::Ni => "ni",
            Nave::Fc => "fc",
            Nave::Sc => "sc",
            Nave::Nc => "nc",
            Nave::Fa => "fa",
            Nave::Sa => "sa",
            Nave::Na => "na",
        },
        Codigo::Modulo(modulo) => match modulo {
            Modulo::Reator => "br",
            Modulo::Oficina => "bo",
            Modulo::Gerador => "bg",
            Modulo::CanhaoLaser => "al",
            Modulo::LancaMisseis => "am",
            Modulo::LancaBombas => "ab",
            Modulo::Superdefletor => "be",
            Modulo::Hangar => "ha",
        },
    }
}

/// Uma letra por atributo, com a arma principal na frente. O motor não guarda a
/// ordem das outras: saem na da referência.
pub fn atributos(peca: &Peca) -> String {
    let principal = peca.arma_principal.map(letra);
    let outros = pontos(peca)
        .into_iter()
        .filter(|&(letra, pontos)| pontos > 0.0 && Some(letra) != principal)
        .map(|(letra, _)| letra);
    principal.into_iter().chain(outros).collect()
}

/// Média dos modelos usados, sem a nave-mãe. Cada modelo conta uma vez, mesmo
/// com dois módulos iguais ou vários defletores.
pub fn nivel_medio(time: &[Peca]) -> f64 {
    let mut modelos: Vec<(&str, u8)> = Vec::new();
    for peca in time.iter().filter(|x| x.codigo != Codigo::NaveMae) {
        modelos.push((codigo(peca.codigo), peca.nivel));
        if peca.defletor > 0 {
            modelos.push(("m", peca.defletor));
        }
    }
    modelos.sort_unstable();
    modelos.dedup();
    if modelos.is_empty() {
        return 1.0;
    }
    let soma: f64 = modelos.iter().map(|&(_, nivel)| f64::from(nivel)).sum();
    soma / modelos.len() as f64
}

/// `serde` lê de volta com [`Peca`].
pub fn para_json(time: &[Peca]) -> Value {
    time.iter().map(peca_para_json).collect()
}

fn peca_para_json(peca: &Peca) -> Value {
    let mut valor = json!({
        "z": peca.setor,
        "s": peca.espaco,
        "p": codigo(peca.codigo),
        "lv": peca.nivel,
    });
    if let Codigo::Nave(_) = peca.codigo {
        let atributos: Map<String, Value> = pontos(peca)
            .into_iter()
            .filter(|&(_, pontos)| pontos > 0.0)
            .map(|(letra, pontos)| (letra.to_string(), json!(pontos)))
            .collect();
        valor["a"] = Value::Object(atributos);
        valor["d"] = json!(peca.defletor);
        if let Some(arma) = peca.arma_principal {
            valor["w"] = json!(letra(arma).to_string());
        }
    }
    valor
}

fn letra(arma: Arma) -> char {
    match arma {
        Arma::Laser => 'L',
        Arma::Missil => 'M',
        Arma::Bomba => 'B',
    }
}

/// Maiúscula é arma, e minúscula, escudo.
fn pontos(peca: &Peca) -> [(char, f64); 6] {
    let a = &peca.atributos;
    [
        ('L', a.laser),
        ('M', a.missil),
        ('B', a.bomba),
        ('l', a.antilaser),
        ('m', a.antimissil),
        ('b', a.antibomba),
    ]
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::computador::montar_time;
    use crate::regras::constantes;

    /// O replay depende disto: o time lido do banco é a entrada exata do motor.
    #[test]
    fn time_gravado_volta_igual_e_com_o_mesmo_nivel_medio() {
        let k = constantes().unwrap();
        for nivel in 1..=9 {
            for semente in 0..200 {
                let time = montar_time(&k, nivel, semente, 2.0).unwrap();

                let texto = para_json(&time.pecas).to_string();
                let lido: Vec<Peca> = serde_json::from_str(&texto).unwrap();

                assert_eq!(lido, time.pecas);
                assert!((nivel_medio(&lido) - time.nivel_medio).abs() < 1e-9);
            }
        }
    }

    #[test]
    fn atributos_comecam_pela_arma_principal() {
        let peca = json!({"z": 1, "s": 0, "p": "fc", "lv": 3, "w": "B",
                          "a": {"L": 5, "B": 5, "m": 5}});
        let peca: Peca = serde_json::from_value(peca).unwrap();

        assert_eq!(atributos(&peca), "BLm");
    }
}
