//! Motor de batalha do Armada Atena: Eco das Estrelas.
//!
//! A especificação executável é `referencia/motor_de_batalha.js`, ao lado deste
//! código: se os dois discordam, o Rust está errado.

pub mod batalha;
pub mod caminho;
pub mod constantes;
pub mod formacao;
pub mod mapa;
pub mod montagem;

pub use batalha::{Resultado, simular};
pub use caminho::Lado;
pub use constantes::{Constantes, ErroConstantes};
pub use formacao::{ErroFormacao, Peca};
pub use mapa::Mapa;
pub use montagem::{ErroMontagem, Formacao, Modelos, conferir_atributos, montar, validar};
