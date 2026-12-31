//! Motor de batalha do Armada Atena: Eco das Estrelas.
//!
//! A especificação executável é `referencia/motor_de_batalha.js`, ao lado deste
//! código: se os dois discordam, o Rust está errado.

pub mod caminho;
pub mod constantes;
pub mod mapa;

pub use caminho::Lado;
pub use constantes::{Constantes, ErroConstantes};
pub use mapa::Mapa;
