//! Servidor do jogo: gRPC e `/saude` na mesma porta, e o banco.
//!
//! O código gRPC só converte e chama a regra. Regra e SQL não conhecem Protobuf.

pub mod banco;
pub mod computador;
pub mod configuracao;
pub mod conta;
pub mod erro;
pub mod eu;
pub mod formacoes;
mod grpc;
mod limites;
mod moedas;
pub mod pecas;
mod registro;
pub mod regras;
pub mod servidor;
pub mod versao;
