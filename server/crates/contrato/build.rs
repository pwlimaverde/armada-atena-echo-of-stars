use std::env;
use std::error::Error;

fn main() -> Result<(), Box<dyn Error>> {
    println!("cargo:rerun-if-changed=proto");

    // O protox lê o .proto em Rust puro: ninguém precisa instalar o protoc.
    let arquivos = protox::compile(["proto/armada/v1/jogo.proto"], ["proto"])?;
    tonic_prost_build::configure()
        .build_server(env::var_os("CARGO_FEATURE_SERVIDOR").is_some())
        .build_client(env::var_os("CARGO_FEATURE_CLIENTE").is_some())
        .compile_fds(arquivos)?;
    Ok(())
}
