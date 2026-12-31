//! Motor de batalha do Armada Atena: Eco das Estrelas.
//!
//! A especificação executável é
//! `doc_dev/planejamento_inicial/referencia/motor_de_batalha.js`: se os dois
//! discordam, o Rust está errado.

pub mod caminho;
pub mod constantes;
pub mod mapa;

pub use caminho::{Lado, NumerosDoCaminho};
pub use constantes::{Constantes, ErroConstantes};
pub use mapa::Mapa;
