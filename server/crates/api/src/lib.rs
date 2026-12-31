//! Servidor do jogo: gRPC e `/saude` na mesma porta, e o banco.
//!
//! O código gRPC só converte e chama a regra. Regra e SQL não conhecem Protobuf.

pub mod arena;
pub mod banco;
pub mod campanha;
pub mod computador;
pub mod configuracao;
pub mod conta;
pub mod conteudo;
pub mod erro;
pub mod eu;
pub mod formacoes;
mod grpc;
mod limites;
pub mod luta;
mod moedas;
pub mod motor_ativo;
pub mod pecas;
mod progresso;
pub mod provas;
mod registro;
pub mod regras;
pub mod resumo;
pub mod servidor;
pub mod time;
pub mod versao;
pub mod vinculo;
