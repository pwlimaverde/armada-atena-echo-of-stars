# syntax=docker/dockerfile:1
# Imagem do servidor. Só o workflow "Imagem do servidor" a constrói: ele gera antes
# a pasta .sqlx, com um PostgreSQL temporário, para o query! compilar sem banco.

# A mesma versão do rust-toolchain.toml: o workflow confere.
FROM rust:1.96.0-slim-bookworm@sha256:4732ca96fd086cb9be682050c3f0176288eebaac2b80aa2bcefccfaf198e1950 AS compilacao
WORKDIR /servidor
COPY . .
ENV SQLX_OFFLINE=true
RUN cargo build --release --locked -p api

# Só a glibc e o necessário para o programa rodar: sem shell e sem gerenciador de pacotes.
FROM gcr.io/distroless/cc-debian12:nonroot@sha256:9dac0a79194e45a7da0158a9c6da57b217585af0786db3845d1f0ec1a0dd182f
COPY --from=compilacao /servidor/target/release/api /servidor
# O usuário "nonroot" da imagem, em número, para o Docker poder conferir que não é root.
USER 65532:65532
# Dentro do contêiner, o padrão 127.0.0.1 não receberia ninguém. A DATABASE_URL vem de fora.
ENV ENDERECO=0.0.0.0:8080
EXPOSE 8080
ENTRYPOINT ["/servidor"]
