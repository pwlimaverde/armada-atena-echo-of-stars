//! Um teste para cada uma das 7 regras de montagem, e a entrada hostil.

use serde_json::Value;

use super::*;
use crate::{Mapa, simular};

fn constantes() -> Constantes {
    Constantes::ler(include_str!("../../constantes.json")).unwrap()
}

/// Naves em texto, como `"fc C1F, sa I3T d"`. O `d` é o defletor.
fn formacao(naves: &str, modulos: &[Modulo]) -> Formacao {
    let naves = naves
        .split(',')
        .filter(|x| !x.trim().is_empty())
        .map(|x| {
            let partes: Vec<&str> = x.split_whitespace().collect();
            NaveMontada {
                nave: serde_json::from_value(partes[0].into()).unwrap(),
                quadrante: Quadrante::try_from(partes[1]).unwrap(),
                defletor: partes.get(2) == Some(&"d"),
            }
        })
        .collect();
    Formacao {
        naves,
        modulos: modulos.to_vec(),
    }
}

fn modelo(nivel: u8, atributos: &str) -> ModeloDeNave {
    ModeloDeNave {
        nivel,
        atributos: atributos
            .chars()
            .map(|x| Atributo::ler(x).unwrap())
            .collect(),
    }
}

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

/// Jogador com as 18 peças no nível 1.
fn tudo_liberado() -> Modelos {
    Modelos {
        naves: NAVES.map(|x| (x, modelo(1, "L"))).into(),
        modulos: constantes().modulos.map(|x| (x, 1)).into(),
        defletor: Some(1),
    }
}

fn validar_no_nivel(nivel: u8, f: &Formacao) -> Result<(), ErroMontagem> {
    validar(&constantes(), nivel, f, &tudo_liberado())
}

#[test]
fn regra_1_nave_mae_e_colocada_pelo_servidor_em_c2t() {
    let k = constantes();
    let times = [
        (1, 1, "fc C1F, sa I3T"),
        (4, 2, "fc C1F, sa I3T, ni S2M"),
        (9, 3, "fc C1F, sa I3T, ni S2M, na I1F, si C2F"),
    ];
    for (nivel, nivel_da_mae, naves) in times {
        let pecas = montar(&k, nivel, &formacao(naves, &[]), &tudo_liberado()).unwrap();
        let maes: Vec<&Peca> = pecas
            .iter()
            .filter(|x| x.codigo == Codigo::NaveMae)
            .collect();
        assert_eq!(maes, [&pecas[0]], "nível {nivel}");
        let mae = maes[0];
        assert_eq!(
            (mae.setor, mae.espaco, mae.nivel),
            (1, 7, nivel_da_mae),
            "nível {nivel}"
        );
    }

    let enviada = r#"{"naves":[{"p":"t","q":"C2T","d":false}],"modulos":[]}"#;
    assert!(serde_json::from_str::<Formacao>(enviada).is_err());
}

#[test]
fn regra_2_naves_seguem_o_nivel_e_para_lutar_precisam_estar_todas() {
    let k = constantes();
    let todas = "fc C1F, sa I3T, ni S2M, na I1F, si C2F, nc C3F";
    for (nivel, exigidas) in [(1, 2), (3, 2), (4, 3), (6, 3), (7, 5), (9, 5)] {
        let mut f = formacao(todas, &[]);
        f.naves.truncate(exigidas + 1);
        let demais = ErroMontagem::NavesDemais {
            limite: exigidas,
            usadas: exigidas + 1,
        };
        assert_eq!(validar_no_nivel(nivel, &f), Err(demais), "nível {nivel}");

        f.naves.truncate(exigidas);
        assert_eq!(validar_no_nivel(nivel, &f), Ok(()), "nível {nivel}");
        assert!(montar(&k, nivel, &f, &tudo_liberado()).is_ok());

        f.naves.truncate(exigidas - 1);
        assert_eq!(validar_no_nivel(nivel, &f), Ok(()), "nível {nivel}");
        assert_eq!(
            montar(&k, nivel, &f, &tudo_liberado()),
            Err(ErroMontagem::NavesFaltando {
                exigidas,
                usadas: exigidas - 1
            }),
            "nível {nivel}"
        );
    }
}

#[test]
fn regra_3_uma_nave_de_cada_modelo_e_uma_por_quadrante() {
    let casos = [
        ("fc C1F, fc I3T", ErroMontagem::NaveRepetida(Nave::Fc)),
        ("fc C1F, sa C1F", ErroMontagem::QuadranteRepetido),
        ("fc C1F, sa C2T", ErroMontagem::QuadranteDaNaveMae),
    ];
    for (naves, erro) in casos {
        let f = formacao(naves, &[]);
        assert_eq!(validar_no_nivel(1, &f), Err(erro), "{naves}");
    }
    // Mesma coluna e linha em outro setor é outro quadrante.
    assert_eq!(
        validar_no_nivel(1, &formacao("fc S2T, sa I2T", &[])),
        Ok(())
    );
}

#[test]
fn regra_4_ate_2_modulos_de_cada_tipo_e_1_hangar() {
    for modulo in constantes().modulos {
        let limite = if modulo == Modulo::Hangar { 1 } else { 2 };
        let no_limite = formacao("", &vec![modulo; limite]);
        assert_eq!(validar_no_nivel(9, &no_limite), Ok(()), "{modulo:?}");
        let demais = formacao("", &vec![modulo; limite + 1]);
        assert_eq!(
            validar_no_nivel(9, &demais),
            Err(ErroMontagem::ModulosDemais {
                modulo,
                limite,
                usados: limite + 1
            })
        );
    }
}

#[test]
fn regra_5_modulos_mais_defletores_cabem_nos_encaixes() {
    use Modulo::{Gerador, Oficina, Reator};
    // O nível 3 tem 5 encaixes: 4 módulos e 1 defletor cabem, e mais 1 não.
    let modulos = [Reator, Reator, Oficina, Gerador];
    let cabe = formacao("fc C1F d, sa I3T", &modulos);
    assert_eq!(validar_no_nivel(3, &cabe), Ok(()));

    let erro = validar_no_nivel(3, &formacao("fc C1F d, sa I3T d", &modulos)).unwrap_err();
    assert_eq!(
        erro,
        ErroMontagem::EncaixesDemais {
            limite: 5,
            usados: 6
        }
    );
    assert_eq!(erro.codigo(), "encaixes_demais");
    // Frase de exemplo da especificação.
    assert_eq!(
        erro.to_string(),
        "Sua nave-mãe tem 5 encaixes, e a formação usa 6."
    );

    // Encaixe vazio é permitido.
    assert_eq!(
        validar_no_nivel(3, &formacao("fc C1F, sa I3T", &[])),
        Ok(())
    );
}

#[test]
fn regra_6_so_modelos_que_o_jogador_liberou() {
    let k = constantes();
    let f = formacao("fc C1F d, sa I3T", &[Modulo::Reator]);
    let sem = |tirar: fn(&mut Modelos)| {
        let mut m = tudo_liberado();
        tirar(&mut m);
        validar(&k, 1, &f, &m)
    };
    let recusa = Err(ErroMontagem::PecaNaoLiberada);
    assert_eq!(sem(|m| m.naves.clear()), recusa);
    assert_eq!(sem(|m| m.defletor = None), recusa);
    assert_eq!(sem(|m| m.modulos.clear()), recusa);
    // O que a formação não usa não precisa estar liberado.
    let sobra = sem(|m| {
        m.naves.remove(&Nave::Fi);
        m.modulos.remove(&Modulo::Hangar);
    });
    assert_eq!(sobra, Ok(()));
}

#[test]
fn regra_7_nave_com_todos_os_atributos_do_nivel() {
    let k = constantes();
    let f = formacao("fc C1F", &[]);
    let incompletos = Err(ErroMontagem::AtributosIncompletos(Nave::Fc));
    let casos = [
        (1, "L", Ok(())),
        (2, "Mb", Ok(())),
        (3, "Lmb", Ok(())),
        (3, "LMB", Ok(())),
        (1, "", incompletos),
        (2, "L", incompletos),
        (3, "Lm", incompletos),
        (1, "Lm", incompletos),
        (2, "LL", Err(ErroMontagem::AtributoRepetido(Nave::Fc))),
        (3, "Lmm", Err(ErroMontagem::AtributoRepetido(Nave::Fc))),
        (1, "l", Err(ErroMontagem::PrimeiroAtributoSemArma(Nave::Fc))),
        (
            2,
            "lM",
            Err(ErroMontagem::PrimeiroAtributoSemArma(Nave::Fc)),
        ),
    ];
    for (nivel, atributos, esperado) in casos {
        let mut m = tudo_liberado();
        m.naves.insert(Nave::Fc, modelo(nivel, atributos));
        assert_eq!(
            validar(&k, 1, &f, &m),
            esperado,
            "nível {nivel}, {atributos:?}"
        );
    }
}

#[test]
fn quadrante_vira_setor_e_espaco_do_motor() {
    for (setor, s) in ["S", "C", "I"].into_iter().zip(0..) {
        for (linha, l) in ["F", "M", "T"].into_iter().zip(0..) {
            for coluna in 1..=3 {
                let codigo = format!("{setor}{coluna}{linha}");
                let esperado = Quadrante {
                    setor: s,
                    espaco: l * 3 + coluna - 1,
                };
                assert_eq!(Quadrante::try_from(codigo.as_str()), Ok(esperado));
            }
        }
    }
    for errado in [
        "", "C", "C2", "C0F", "C4F", "X1F", "C1X", "c1f", "C1FF", " C1F", "Cé", "é1F", "€",
    ] {
        assert_eq!(Quadrante::try_from(errado), Err(ErroQuadrante), "{errado}");
    }
}

#[test]
fn formacao_e_lida_no_formato_salvo() {
    let salva = r#"{"naves":[{"p":"fc","q":"C1F","d":true},{"p":"sa","q":"I3T","d":false}],
                    "modulos":["al","br"]}"#;
    let esperada = formacao("fc C1F d, sa I3T", &[Modulo::CanhaoLaser, Modulo::Reator]);
    assert_eq!(serde_json::from_str::<Formacao>(salva).unwrap(), esperada);

    for errada in [
        r#"{"naves":[{"p":"zz","q":"C1F","d":true}],"modulos":[]}"#,
        r#"{"naves":[{"p":"fc","q":"C9F","d":true}],"modulos":[]}"#,
        r#"{"naves":[{"p":"fc","q":"C1F","d":true,"lv":3}],"modulos":[]}"#,
        r#"{"naves":[],"modulos":["m"]}"#,
    ] {
        assert!(
            serde_json::from_str::<Formacao>(errada).is_err(),
            "{errada}"
        );
    }
}

#[test]
fn entrada_absurda_devolve_erro_e_nao_panico() {
    let k = constantes();
    let mut enorme = formacao("fc C1F d", &vec![Modulo::Hangar; 100_000]);
    enorme.naves = vec![enorme.naves[0]; 100_000];
    let normal = formacao("fc C1F d, sa I3T", &[Modulo::Reator]);
    for nivel in 0..=u8::MAX {
        assert!(validar_no_nivel(nivel, &enorme).is_err(), "nível {nivel}");
        let esperado = match nivel {
            1..=9 => Ok(()),
            _ => Err(ErroMontagem::NivelDoJogadorInvalido),
        };
        assert_eq!(validar_no_nivel(nivel, &normal), esperado, "nível {nivel}");
    }

    let invalido = Err(ErroMontagem::NivelDaPecaInvalido);
    for nivel in [0, 4, u8::MAX] {
        let mut m = tudo_liberado();
        m.naves.insert(Nave::Fc, modelo(nivel, "L"));
        assert_eq!(validar(&k, 1, &normal, &m), invalido);
        let mut m = tudo_liberado();
        m.modulos.insert(Modulo::Reator, nivel);
        assert_eq!(validar(&k, 1, &normal, &m), invalido);
        let mut m = tudo_liberado();
        m.defletor = Some(nivel);
        assert_eq!(validar(&k, 1, &normal, &m), invalido);
    }
}

/// O simulador da referência só sorteia times válidos: todos precisam passar, e
/// as peças montadas precisam ser as mesmas que ele entregou ao motor.
#[test]
fn times_sorteados_pela_referencia_passam_e_saem_iguais() {
    let (k, mapa) = (constantes(), Mapa::novo());
    let mut conferidos = 0;
    for linha in include_str!("../../testes/batalhas.jsonl").lines() {
        let luta: Value = serde_json::from_str(linha).unwrap();
        // Antes do 6 e a partir do 200 são casos à mão, sem nível de jogador.
        let id = luta["id"].as_u64().unwrap();
        if !(6..200).contains(&id) {
            continue;
        }
        let nivel = u8::try_from(1 + id % 9).unwrap();
        for lado in ["a", "b"] {
            let mut pecas: Vec<Peca> = serde_json::from_value(luta[lado].clone()).unwrap();
            let (f, m) = desmontar(&mut pecas);
            let montadas = montar(&k, nivel, &f, &m);
            assert_eq!(montadas.as_ref(), Ok(&pecas), "luta {id}, lado {lado}");
            assert!(simular(&k, &mapa, &pecas, &pecas).is_ok());
            conferidos += 1;
        }
    }
    assert_eq!(conferidos, 388);
}

/// Volta da entrada do motor para a formação e os modelos. O simulador sorteia
/// um nível por módulo e por defletor, e o jogador tem um só por modelo: esses
/// níveis viram 1.
fn desmontar(pecas: &mut [Peca]) -> (Formacao, Modelos) {
    let (mut f, mut m) = (Formacao::default(), tudo_liberado());
    for x in pecas {
        match x.codigo {
            Codigo::NaveMae => {}
            Codigo::Modulo(modulo) => {
                x.nivel = 1;
                f.modulos.push(modulo);
            }
            Codigo::Nave(nave) => {
                x.defletor = x.defletor.min(1);
                f.naves.push(NaveMontada {
                    nave,
                    quadrante: Quadrante {
                        setor: x.setor,
                        espaco: x.espaco,
                    },
                    defletor: x.defletor > 0,
                });
                let principal = x.arma_principal.unwrap();
                let mut atributos = vec![Atributo::Arma(principal)];
                for arma in Arma::TODAS {
                    if arma != principal && x.atributos.ataque(arma) > 0.0 {
                        atributos.push(Atributo::Arma(arma));
                    }
                    if x.atributos.escudo(arma) > 0.0 {
                        atributos.push(Atributo::Escudo(arma));
                    }
                }
                let nivel = x.nivel;
                m.naves.insert(nave, ModeloDeNave { nivel, atributos });
            }
        }
    }
    (f, m)
}
