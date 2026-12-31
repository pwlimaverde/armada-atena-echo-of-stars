//! Os 540 times do computador que a migração grava, montados e validados.

use std::collections::BTreeSet;

use api::computador::montar_time;
use api::regras::constantes;
use motor::{ErroMontagem, Peca};
use serde::Deserialize;
use sqlx::PgPool;

/// Frota que o protótipo 12 montou, por `testes/gerar_times_do_computador.js`.
#[derive(Deserialize)]
struct FrotaDoPrototipo {
    nivel: u8,
    semente: u32,
    medio: f64,
    time: Vec<Peca>,
}

fn frotas_do_prototipo() -> Vec<FrotaDoPrototipo> {
    include_str!("../testes/frotas_do_computador.jsonl")
        .lines()
        .map(|linha| serde_json::from_str(linha).unwrap())
        .collect()
}

/// Nível e semente de cada time gravado.
async fn times_gravados(banco: &PgPool) -> BTreeSet<(u8, u32)> {
    sqlx::query!("SELECT nivel, semente FROM time_computador")
        .fetch_all(banco)
        .await
        .unwrap()
        .into_iter()
        .map(|x| (x.nivel.try_into().unwrap(), x.semente.try_into().unwrap()))
        .collect()
}

#[sqlx::test(migrator = "api::banco::MIGRADOR")]
async fn cada_nivel_tem_60_times_e_todos_passam_na_validacao(banco: PgPool) {
    let k = constantes().unwrap();
    let times = times_gravados(&banco).await;
    for nivel in 1..=9 {
        let do_nivel = times.iter().filter(|x| x.0 == nivel).count();
        assert_eq!(do_nivel, 60, "nível {nivel}");
    }

    let mut validados = 0;
    for &(nivel, semente) in &times {
        // Todo nível médio que um jogador pode ter, de 1 a 3.
        for centesimos in 100..=300 {
            let medio = f64::from(centesimos) / 100.0;
            let time = montar_time(&k, nivel, semente, medio)
                .unwrap_or_else(|erro| panic!("nível {nivel}, semente {semente}, {medio}: {erro}"));
            let encaixes = time.pecas.iter().filter(|x| x.setor == -1).count()
                + time.pecas.iter().filter(|x| x.defletor > 0).count();
            let limites = &k.niveis[usize::from(nivel) - 1];
            assert_eq!(encaixes, usize::from(limites.encaixes), "{semente}");
            validados += 1;
        }
    }
    println!("{} times, {validados} frotas validadas", times.len());
}

#[sqlx::test(migrator = "api::banco::MIGRADOR")]
async fn frota_e_igual_a_do_prototipo(banco: PgPool) {
    let k = constantes().unwrap();
    let frotas = frotas_do_prototipo();
    let conferidas: BTreeSet<_> = frotas.iter().map(|x| (x.nivel, x.semente)).collect();
    assert_eq!(conferidas, times_gravados(&banco).await);

    for x in frotas {
        let time = montar_time(&k, x.nivel, x.semente, x.medio).unwrap();
        assert_eq!(time.pecas, x.time, "nível {}, {}", x.nivel, x.semente);
    }
}

/// A Arena aceita até 0,1 de diferença. Nos níveis 1 e 2, com poucas peças, nem
/// todo time serve para toda média, mas sempre sobra algum.
#[sqlx::test(migrator = "api::banco::MIGRADOR")]
async fn sempre_ha_30_times_com_nivel_medio_a_ate_um_decimo(banco: PgPool) {
    let k = constantes().unwrap();
    let times = times_gravados(&banco).await;
    for nivel in 1..=9 {
        for centesimos in 100..=300 {
            let medio = f64::from(centesimos) / 100.0;
            let servem = times
                .iter()
                .filter(|x| x.0 == nivel)
                .map(|x| montar_time(&k, nivel, x.1, medio).unwrap())
                .filter(|x| (x.nivel_medio - medio).abs() <= 0.1 + 1e-9)
                .count();
            // 30 é o máximo de lutas com prêmio nos 3 dias sem repetir rival.
            assert!(servem >= 30, "nível {nivel}, {medio}: {servem}");
        }
    }
}

#[test]
fn nivel_ou_media_absurda_nao_derruba_o_servidor() {
    let k = constantes().unwrap();
    for nivel in [0, 10] {
        let erro = montar_time(&k, nivel, 301, 1.0).unwrap_err();
        assert_eq!(erro, ErroMontagem::NivelDoJogadorInvalido);
    }
    assert!(montar_time(&k, 1, 301, f64::NAN).is_err());
    for (medio, esperado) in [(-5.0, 1.0), (f64::INFINITY, 3.0)] {
        let time = montar_time(&k, 1, u32::MAX, medio).unwrap();
        assert_eq!(time.nivel_medio, esperado);
    }
}
