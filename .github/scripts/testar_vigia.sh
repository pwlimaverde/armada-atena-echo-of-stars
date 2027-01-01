#!/usr/bin/env bash
# Prova o vigia.sh sem o servidor nem o GitHub: as consultas e o aviso recebem respostas falsas.
set -euo pipefail
cd "$(dirname "$0")"
pasta=$(mktemp -d)
trap 'rm -rf "$pasta"' EXIT
mkdir "$pasta/bin"
export PATH="$pasta/bin:$PATH" PASTA=$pasta GITHUB_OUTPUT=$pasta/saida TENTATIVAS=3 ESPERA=0
export GH_REPO=dono/jogo GITHUB_REPOSITORY_OWNER=dono EXECUCAO=https://exemplo.test/1 RAMO=develop

cat > "$pasta/bin/curl" <<'FIM'
#!/usr/bin/env bash
case "$*" in *169.254*) echo regiaodeteste; exit 0 ;; esac
cat > /dev/null
echo x >> "$PASTA/pedidos"
n=$(wc -l < "$PASTA/pedidos")
resposta=$(sed -n "${n}p" "$PASTA/roteiro")
case $resposta in
  curl*) exit "${resposta#curl}" ;;
  http*) printf 'HTTP/2 %s\r\n\r\n' "${resposta#http}" ;;
  *) printf 'HTTP/2 200\r\ngrpc-status: %s\r\n\r\n' "$resposta" ;;
esac
FIM
cat > "$pasta/bin/gh" <<'FIM'
#!/usr/bin/env bash
case "$*" in
  *issues\?*) cat "$PASTA/issues" ;;
  *environments*) cat "$PASTA/espera" ;;
  *status=pending*) cat "$PASTA/fila" ;;
  *) printf '%s\n' "$*" >> "$PASTA/feito" ;;
esac
FIM
chmod +x "$pasta/bin/"*

erro() { echo "FALHOU: $1" >&2; cat "$pasta/registro" >&2; exit 1; }

# conferir_consulta <nome> <no_ar> <pedidos> <motivo> <respostas...>
conferir_consulta() {
  local nome=$1 no_ar=$2 pedidos=$3 motivo=$4
  shift 4
  printf '%s\n' "$@" > "$pasta/roteiro"
  : > "$pasta/pedidos"; : > "$GITHUB_OUTPUT"
  ENDERECO=https://segredo.test:8443 AUTORIDADE=pem ./vigia.sh consultar > "$pasta/registro" 2>&1 || erro "$nome: saiu com erro"
  grep -qx "no_ar=$no_ar" "$GITHUB_OUTPUT" || erro "$nome: no_ar"
  grep -q "motivo=.*$motivo.*regiaodeteste" "$GITHUB_OUTPUT" || erro "$nome: motivo"
  [ "$(wc -l < "$pasta/pedidos")" = "$pedidos" ] || erro "$nome: pedidos"
  ! grep -q segredo "$pasta/registro" "$GITHUB_OUTPUT" || erro "$nome: mostrou o endereço"
  echo "ok: $nome"
}
conferir_consulta "servidor no ar" sim 1 "" 16
conferir_consulta "duas falhas isoladas não são queda" sim 3 "" curl28 curl7 16
conferir_consulta "máquina parada" nao 3 "a tempo" curl28 curl28 curl28
conferir_consulta "certificado vencido" nao 3 "certificado" curl60 curl60 curl60
conferir_consulta "banco fora" nao 3 "erro gRPC 14" 14 14 14
conferir_consulta "só a entrada responde" nao 3 "a entrada respondeu" http502 http502 http502

: > "$GITHUB_OUTPUT"
ENDERECO="" AUTORIDADE="" ./vigia.sh consultar > "$pasta/registro" 2>&1
grep -q "sem os secrets" "$GITHUB_OUTPUT" || erro "sem os secrets"
echo "ok: sem os secrets é avisado"

# conferir_aviso <nome> <no_ar> <issues> <o que o gh recebe, ou nada>
conferir_aviso() {
  printf '%s' "$3" > "$pasta/issues"; : > "$pasta/feito"
  NO_AR=$2 MOTIVO_1=um MOTIVO_2=dois ./vigia.sh avisar > "$pasta/registro" 2>&1 || erro "$1: saiu com erro"
  if [ -n "$4" ]; then grep -q "$4" "$pasta/feito" || erro "$1"; else [ ! -s "$pasta/feito" ] || erro "$1"; fi
  echo "ok: $1"
}
aberta='[{"number":7,"title":"Servidor do jogo fora do ar","user":{"login":"github-actions[bot]"}}]'
de_outro='[{"number":8,"title":"Servidor do jogo fora do ar","user":{"login":"alguem"}}]'
conferir_aviso "a queda abre a issue" nao '[]' "^issue create .*fora do ar"
conferir_aviso "a queda é avisada uma vez só" nao "$aberta" ""
conferir_aviso "issue de outra pessoa não cala o aviso" nao "$de_outro" "^issue create"
conferir_aviso "a volta fecha a issue" sim "$aberta" "^issue close 7 "
conferir_aviso "no ar, nada a fazer" sim '[]' ""
conferir_aviso "a volta não mexe em issue de outra pessoa" sim "$de_outro" ""

# conferir_seguinte <nome> <espera> <fila> <chama?>
conferir_seguinte() {
  echo "$2" > "$pasta/espera"; echo "$3" > "$pasta/fila"; : > "$pasta/feito"
  ./vigia.sh chamar-a-seguinte > "$pasta/registro" 2>&1 || [ "$4" = nao ] || erro "$1: saiu com erro"
  if [ "$4" = sim ]; then grep -q "^workflow run vigia.yml --ref develop" "$pasta/feito" || erro "$1"; else [ ! -s "$pasta/feito" ] || erro "$1"; fi
  echo "ok: $1"
}
conferir_seguinte "chama a seguinte" 4 0 sim
conferir_seguinte "com uma na fila, não chama outra" 4 1 nao
conferir_seguinte "sem a espera, não entra em laço" 0 0 nao
