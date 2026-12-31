//! Contrato entre o app e o servidor, gerado de `proto/`.
//!
//! O recurso `servidor` gera o lado do servidor, e o `cliente`, o do app.

pub mod v1 {
    tonic::include_proto!("armada.v1");
}
