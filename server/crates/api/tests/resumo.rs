//! O resumo da luta é o da frase do protótipo, em 200 lutas gravadas.

use api::motor_ativo::{Calculo, calcular};
use api::resumo::{CriterioDoTempo, Defletor, Momento, Queda, Resumo, resumir};
use motor::batalha::{Disparo, Evento, Fim, TipoDeEvento, Vencedor};
use motor::constantes::{Arma, Classe};
use motor::{Constantes, Mapa, Peca, Resultado};
use serde::Deserialize;
use serde_json::{Value, json};

const CONSTANTES: &str = include_str!("../../motor/constantes.json");
const CASOS: &str =
    include_str!("../../../../doc_dev/planejamento_inicial/motor/testes/casos_200.jsonl");
/// Feito em JavaScript, conferido com a função do protótipo.
const RESUMOS: &str = include_str!("../../servidor_minimo/testes/resumos.jsonl");

#[derive(Deserialize)]
struct Caso {
    id: usize,
    a: Vec<Peca>,
    b: Vec<Peca>,
}

fn no_formato_do_arquivo(id: usize, calculo: &Calculo) -> Value {
    let criterio = calculo.resumo.criterio_do_tempo.map(|c| match c {
        CriterioDoTempo::NaveMae => "nave_mae",
        CriterioDoTempo::Naves => "naves",
    });
    let momento = match &calculo.resumo.momento {
        Momento::Parelho => json!({ "tipo": "parelho" }),
        Momento::Virada => json!({ "tipo": "virada" }),
        Momento::Queda(queda) => json!({
            "tipo": "queda",
            "passo": queda.passo,
            "peca": queda.peca,
            "distancia": queda.distancia,
            "defletor": match queda.defletor {
                Defletor::Sem => "sem",
                Defletor::Gasto => "gasto",
                Defletor::Carregado => "carregado",
                Defletor::Atravessado => "atravessado",
            },
            "hangar": queda.hangar,
            "arma": queda.arma.map(|arma| match arma {
                Arma::Laser => "laser",
                Arma::Missil => "missil",
                Arma::Bomba => "bomba",
            }),
            "classe": match queda.classe {
                Classe::Interceptador => "interceptador",
                Classe::Cruzador => "cruzador",
                Classe::Artilheiro => "artilheiro",
            },
        }),
    };
    json!({ "id": id, "criterio": criterio, "momento": momento })
}

#[test]
fn momento_e_criterio_das_200_lutas_sao_os_do_prototipo() {
    let (k, mapa) = (Constantes::ler(CONSTANTES).unwrap(), Mapa::novo());
    assert_eq!(CASOS.lines().count(), 200);
    assert_eq!(RESUMOS.lines().count(), 200);

    for (caso, esperado) in CASOS.lines().zip(RESUMOS.lines()) {
        let caso: Caso = serde_json::from_str(caso).unwrap();
        let mut esperado: Value = serde_json::from_str(esperado).unwrap();
        // Os números vêm do motor, e o aceite dele já os confere.
        esperado.as_object_mut().unwrap().remove("numeros");

        let calculo = calcular(&k, &mapa, &caso.a, &caso.b).unwrap();

        assert_eq!(no_formato_do_arquivo(caso.id, &calculo), esperado);
    }
}

/// Uma nave de cada lado. A do lado A tem defletor.
fn times() -> [Vec<Peca>; 2] {
    let ler = |texto| serde_json::from_str(texto).unwrap();
    [
        ler(r#"[{"z":1,"s":7,"p":"t","lv":1},
                {"z":1,"s":1,"p":"fc","lv":1,"a":{"L":5},"w":"L","d":1}]"#),
        ler(r#"[{"z":1,"s":7,"p":"t","lv":1},
                {"z":1,"s":1,"p":"sa","lv":1,"a":{"B":5},"w":"B"}]"#),
    ]
}

fn resumo_de(vencedor: Vencedor, fim: Fim, vida: [f64; 2], eventos: Vec<Evento>) -> Resumo {
    let (k, mapa) = (Constantes::ler(CONSTANTES).unwrap(), Mapa::novo());
    let [a, b] = times();
    let Calculo {
        resultado, vidas, ..
    } = calcular(&k, &mapa, &a, &b).unwrap();
    let resultado = Resultado {
        vencedor,
        fim,
        vida_da_nave_mae: vida,
        eventos,
        ..resultado
    };
    resumir(&k, &mapa, &a, &b, &vidas, &resultado)
}

/// Nenhuma das lutas gravadas passa por aqui: a nave cai só com o pulso.
#[test]
fn nave_que_cai_so_com_o_pulso_ainda_tem_o_defletor_carregado() {
    let eventos = [
        TipoDeEvento::Tiro {
            alvo: 1,
            disparo: Disparo::Pulso,
        },
        TipoDeEvento::Dano { vida: 0.0 },
        TipoDeEvento::Destruicao,
    ];
    let eventos = eventos.map(|tipo| Evento {
        passo: 10,
        peca: if matches!(tipo, TipoDeEvento::Tiro { .. }) {
            2
        } else {
            1
        },
        tipo,
    });

    let resumo = resumo_de(
        Vencedor::B,
        Fim::NaveMaeDestruida,
        [0.0, 1.0],
        eventos.to_vec(),
    );

    assert_eq!(
        resumo.momento,
        Momento::Queda(Queda {
            passo: 10,
            peca: 1,
            distancia: 2,
            defletor: Defletor::Carregado,
            hangar: false,
            arma: None,
            classe: Classe::Cruzador,
        })
    );
}

#[test]
fn criterio_do_tempo_so_existe_quando_alguem_vence_por_tempo() {
    use CriterioDoTempo::{NaveMae, Naves};

    let casos = [
        (Vencedor::B, Fim::Tempo, [0.9, 1.0], Some(NaveMae)),
        (Vencedor::A, Fim::Tempo, [1.0, 1.0], Some(Naves)),
        (Vencedor::Empate, Fim::Tempo, [1.0, 1.0], None),
        (Vencedor::A, Fim::NaveMaeDestruida, [1.0, 0.0], None),
    ];
    for (vencedor, fim, vida, esperado) in casos {
        let resumo = resumo_de(vencedor, fim, vida, Vec::new());
        assert_eq!(resumo.criterio_do_tempo, esperado, "{vencedor:?} {fim:?}");
    }
}
