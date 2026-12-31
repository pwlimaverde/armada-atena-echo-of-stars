fn main() {
    // As migrações são embutidas na compilação. Sem isto, um arquivo novo não recompila o crate.
    println!("cargo:rerun-if-changed=migracoes");
}
