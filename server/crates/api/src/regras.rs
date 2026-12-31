//! Números do jogo que o motor não usa, lidos de `regras.json`, e os do motor.
//!
//! Fontes, em `doc_dev/planejamento_inicial/`: lutas por dia, custos e modelos iniciais,
//! em `docs/1_jogo_e_regras.md`; arma inicial de cada nave e primeira formação,
//! que os textos não dizem, no `DEF` de `referencia/prototipo_12.html`. As 40
//! moedas são o padrão da coluna `jogador.moedas`. Arena e treino vêm das partes
//! 04 e 16, e as posições do treino, de `sparring`, no protótipo, de onde vêm
//! também os nomes dos rivais das lições e missões; o CI compara tudo isso com
//! o protótipo, por `testes/conferir_regras.js`.

use motor::constantes::{Constantes, ErroConstantes};
use serde::Deserialize;
use serde_json::Value;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Regras {
    pub lutas_com_premio_por_dia: i32,
    pub custos: Custos,
    pub arena: Arena,
    pub treino: Treino,
    pub rivais_do_conteudo: RivaisDoConteudo,
    pub conta_nova: ContaNova,
}

/// Como o rival da Academia e da campanha aparece na luta. Vem do protótipo:
/// `dados/campanha_e_academia.json` não traz.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RivaisDoConteudo {
    pub primeira_licao: String,
    pub licao: String,
    pub tema_da_licao: String,
    /// Primeira missão do Farol.
    pub patrulha: String,
    /// Segunda missão, que acende o Farol.
    pub guardiao: String,
    /// Última missão.
    pub eco: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Arena {
    pub vitoria: Premio,
    pub derrota_ou_empate: Premio,
    /// Quanto o nível médio do time do computador pode diferir do jogador.
    pub diferenca_de_nivel_medio: f64,
    pub dias_sem_repetir_rival: i32,
    pub pontuacao: Pontuacao,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Premio {
    pub xp: i16,
    pub moedas: i16,
}

/// Pontuação oculta, que escolhe o rival.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Pontuacao {
    /// Volta a este valor a cada nível.
    pub inicial: i32,
    /// Níveis 1 a 8: soma na vitória e desconta na derrota.
    pub por_luta: i32,
    pub peso_no_nivel_9: f64,
    pub escala_no_nivel_9: f64,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Treino {
    pub facil: ForcaDoTreino,
    pub parecido: ForcaDoTreino,
    pub dificil: ForcaDoTreino,
    pub rodizio: Rodizio,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ForcaDoTreino {
    /// Na lista do nível, da menor para a maior pontuação, a partir de 0.
    pub posicao: i64,
    pub diferenca_de_nivel_medio: f64,
}

/// Varia o time em volta da posição a cada treino:
/// `treinos * salto % posicoes - recuo`.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Rodizio {
    pub salto: i64,
    pub posicoes: i64,
    pub recuo: i64,
}

/// Em moedas ganhas jogando.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Custos {
    pub liberar: i32,
    pub subir_ao_nivel_2: i32,
    pub subir_ao_nivel_3: i32,
}

impl Custos {
    /// Do nível 1, que é liberar, ao último.
    pub fn por_nivel(&self) -> [i32; 3] {
        [self.liberar, self.subir_ao_nivel_2, self.subir_ao_nivel_3]
    }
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

/// O texto dos números que o motor usa, embutido no programa.
pub const CONSTANTES: &str = include_str!("../../motor/constantes.json");

pub fn constantes() -> Result<Constantes, ErroConstantes> {
    Constantes::ler(CONSTANTES)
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
