//! Servidor do jogo: gRPC e `/saude` na mesma porta, e o banco.
//!
//! O código gRPC só converte e chama a regra. Regra e SQL não conhecem Protobuf.

pub mod banco;
pub mod configuracao;
pub mod erro;
mod registro;
pub mod servidor;
