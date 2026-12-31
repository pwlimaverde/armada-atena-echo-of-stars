#!/usr/bin/env bash
# Certificados do HTTPS público, de uma autoridade (CA) própria. Roteiro: docs/publicacao.md.
#
#   ca/ca.key              chave da autoridade. Nunca sai daqui: nem contêiner, nem GitHub
#   ca/ca.pem              certificado da autoridade, que o app embute. Não é segredo, mas traz o domínio
#   certificado/folha.pem  certificado do endereço e a chave dele. É só isto que a entrada lê
set -euo pipefail
# O cron não traz as pastas do root, onde fica o iptables.
export PATH=/usr/sbin:/usr/bin:/sbin:/bin
shopt -s inherit_errexit
umask 077
cd "$(dirname "$(readlink -f "$0")")"

DIAS_DA_CA=3650
DIAS_DA_FOLHA=90
RENOVAR_FALTANDO=30

falhar() { echo "ERRO: $*" >&2; exit 1; }
ler() { [ ! -f "$1" ] || sed -n "s/^$2=//p" "$1" | tail -n 1; }

case ${1:-ajuda} in
  ca | folha) ;;
  *) echo "uso: certificado.sh ca | folha [--forcar]"; exit 0 ;;
esac

# As mensagens não repetem o domínio: a saída pode ir parar em um registro.
DOMINIO=$(ler .env DOMINIO)
[[ $DOMINIO =~ ^([a-z0-9]([a-z0-9-]*[a-z0-9])?\.)+[a-z]{2,}$ ]] ||
  falhar "preencha DOMINIO no .env, em minúsculas e sem porta"

TEMPORARIA=$(mktemp -d)
trap 'rm -rf "$TEMPORARIA"' EXIT

# A restrição de nome é o que segura o estrago se a chave vazar: ela não serve para
# nenhum outro nome do domínio, nem para endereço IP.
criar_ca() {
  [ ! -e ca/ca.key ] || falhar "a autoridade já existe; não mudei nada. Trocá-la deixa de fora todo app já instalado"
  install -d -m 700 ca
  cat > "$TEMPORARIA/ca.cnf" <<FIM
[req]
prompt = no
distinguished_name = nome
x509_extensions = extensoes
[nome]
CN = Armada Atena
[extensoes]
basicConstraints = critical, CA:TRUE, pathlen:0
keyUsage = critical, keyCertSign
subjectKeyIdentifier = hash
nameConstraints = critical, @nomes
[nomes]
permitted;DNS.0 = $DOMINIO
excluded;IP.0 = 0.0.0.0/0.0.0.0
excluded;IP.1 = 0:0:0:0:0:0:0:0/0:0:0:0:0:0:0:0
FIM
  openssl req -x509 -new -newkey ec -pkeyopt ec_paramgen_curve:P-256 -nodes -sha256 -days "$DIAS_DA_CA" \
    -config "$TEMPORARIA/ca.cnf" -keyout ca/ca.key.novo -out ca/ca.pem 2> /dev/null ||
    falhar "o openssl não criou a autoridade"
  mv ca/ca.key.novo ca/ca.key
  echo "autoridade criada em ca/"
}

folha_serve() {
  local texto
  [ -s certificado/folha.pem ] || return 1
  openssl x509 -in certificado/folha.pem -noout -checkend $((RENOVAR_FALTANDO * 86400)) > /dev/null || return 1
  openssl verify -x509_strict -CAfile ca/ca.pem -verify_hostname "$DOMINIO" certificado/folha.pem > /dev/null 2>&1 || return 1
  texto=$(openssl x509 -in certificado/folha.pem -noout -pubkey)
  [ "$texto" = "$(openssl pkey -in certificado/folha.pem -pubout 2> /dev/null)" ]
}

emitir_folha() {
  [ -s ca/ca.key ] || falhar "falta a autoridade: rode './certificado.sh ca'"
  if [ "${1:-}" != --forcar ] && folha_serve; then
    echo "o certificado ainda serve"
    return 0
  fi
  install -d -m 700 certificado "$TEMPORARIA/emitidos"
  : > "$TEMPORARIA/indice"
  cat > "$TEMPORARIA/folha.cnf" <<FIM
[ca]
default_ca = autoridade
[autoridade]
database = $TEMPORARIA/indice
new_certs_dir = $TEMPORARIA/emitidos
certificate = ca/ca.pem
private_key = ca/ca.key
default_md = sha256
rand_serial = yes
policy = politica
x509_extensions = extensoes
[politica]
commonName = supplied
[extensoes]
basicConstraints = critical, CA:FALSE
keyUsage = critical, digitalSignature
extendedKeyUsage = serverAuth
subjectKeyIdentifier = hash
authorityKeyIdentifier = keyid
subjectAltName = DNS:$DOMINIO
FIM
  openssl req -new -newkey ec -pkeyopt ec_paramgen_curve:P-256 -nodes -subj "/CN=Servidor do jogo" \
    -keyout "$TEMPORARIA/folha.key" -out "$TEMPORARIA/folha.csr" 2> /dev/null || falhar "o openssl não criou a chave"
  # Vale desde ontem: celular com o relógio atrasado também aceita.
  openssl ca -batch -config "$TEMPORARIA/folha.cnf" -notext \
    -startdate "$(date -u -d '1 day ago' +%Y%m%d%H%M%SZ)" \
    -enddate "$(date -u -d "$((DIAS_DA_FOLHA - 1)) days" +%Y%m%d%H%M%SZ)" \
    -in "$TEMPORARIA/folha.csr" -out "$TEMPORARIA/folha.pem" 2> "$TEMPORARIA/erro" ||
    falhar "o openssl recusou: $(sed "s/$DOMINIO/<domínio>/g" "$TEMPORARIA/erro")"
  cat "$TEMPORARIA/folha.pem" "$TEMPORARIA/folha.key" > "$TEMPORARIA/nova.pem"
  openssl verify -x509_strict -CAfile ca/ca.pem -verify_hostname "$DOMINIO" "$TEMPORARIA/nova.pem" > /dev/null 2>&1 ||
    falhar "o certificado novo não passou na conferência; o antigo continua. DOMINIO mudou depois de criar a autoridade?"
  # Em duas etapas: a pasta temporária pode estar em outro disco, e só a segunda é instantânea.
  cp "$TEMPORARIA/nova.pem" certificado/folha.pem.novo
  mv certificado/folha.pem.novo certificado/folha.pem
  echo "certificado novo, por $DIAS_DA_FOLHA dias"
}

case $1 in
  ca) criar_ca ;;
  folha) emitir_folha "${2:-}" ;;
esac
