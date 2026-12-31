//! Contrato entre o app e o servidor, gerado de `proto/`.
//!
//! O recurso `servidor` gera o lado do servidor, e o `cliente`, o do app.

pub mod v1 {
    // Código gerado: enquanto o serviço não tem método, o `match` dele só tem o caso padrão.
    #![allow(clippy::match_single_binding)]

    tonic::include_proto!("armada.v1");
}
