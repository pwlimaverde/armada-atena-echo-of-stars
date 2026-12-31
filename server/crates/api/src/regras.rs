//! Números do jogo que o motor não usa, lidos de `regras.json`, e os do motor.
//!
//! Fontes, em `doc_dev/planejamento_inicial/`: lutas por dia, custos e modelos iniciais,
//! em `docs/1_jogo_e_regras.md`; arma inicial de cada nave e primeira formação,
//! que os textos não dizem, no `DEF` de `referencia/prototipo_12.html`. As 40
//! moedas são o padrão da coluna `jogador.moedas`.

use motor::constantes::{Constantes, ErroConstantes};
use serde::Deserialize;
use serde_json::Value;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Regras {
    pub lutas_com_premio_por_dia: i32,
    pub custos: Custos,
    pub conta_nova: ContaNova,
}

/// Em moedas ganhas jogando.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Custos {
    pub liberar: i32,
    pub subir_ao_nivel_2: i32,
    pub subir_ao_nivel_3: i32,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ContaNova {
    /// Todos no nível 1.
    pub modelos: Vec<ModeloInicial>,
    pub formacao: FormacaoInicial,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ModeloInicial {
    pub peca: String,
    pub atributos: String,
}

/// Formação ativa do Bronze, na vaga 1, no formato da tabela `formacao`.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FormacaoInicial {
    pub naves: Value,
    pub modulos: Value,
}

/// Os números que o motor usa, embutidos no programa.
pub fn constantes() -> Result<Constantes, ErroConstantes> {
    Constantes::ler(include_str!("../../motor/constantes.json"))
}

impl Regras {
    pub fn embutidas() -> Result<Self, serde_json::Error> {
        serde_json::from_str(include_str!("../regras.json"))
    }
}

#[cfg(test)]
mod testes {
    use motor::montagem::{Atributo, ModeloDeNave, Modelos};
    use serde_json::json;

    use super::*;

    /// A conta nova grava `completa = true`: a formação inicial precisa mesmo poder lutar.
    #[test]
    fn formacao_inicial_passa_nas_regras_de_montagem() {
        let k = constantes().unwrap();
        let nova = Regras::embutidas().unwrap().conta_nova;
        let mut modelos = Modelos::default();
        for modelo in &nova.modelos {
            let codigo = json!(modelo.peca);
            if modelo.peca == "m" {
                modelos.defletor = Some(1);
            } else if modelo.atributos.is_empty() {
                let modulo = serde_json::from_value(codigo).unwrap();
                modelos.modulos.insert(modulo, 1);
            } else {
                let atributos = modelo.atributos.chars().map(Atributo::ler);
                let nave = ModeloDeNave {
                    nivel: 1,
                    atributos: atributos.collect::<Option<_>>().unwrap(),
                };
                modelos
                    .naves
                    .insert(serde_json::from_value(codigo).unwrap(), nave);
            }
        }
        let formacao = serde_json::from_value(json!({
            "naves": nova.formacao.naves,
            "modulos": nova.formacao.modulos,
        }))
        .unwrap();

        let time = motor::montar(&k, 1, &formacao, &modelos).unwrap();

        assert_eq!(time.len(), 5, "nave-mãe, 2 naves e 2 módulos");
    }
}
