#!/usr/bin/env bash
# Prova do critério 5 da P1: mudar um campo do contrato quebra a compilação.
# Uso: contrato_quebra.sh <workspace> <pacote>. Só no CI: altera o .proto e o devolve no fim.
set -euo pipefail

raiz=$(git rev-parse --show-toplevel)
proto="$raiz/server/crates/contrato/proto/armada/v1/jogo.proto"
saida=$(mktemp)
trap 'git -C "$raiz" checkout --quiet -- "$proto"; rm -f "$saida"' EXIT

cd "$raiz/$1"
cargo check --locked -p "$2"

sed -i 's/repeated double vidas = 14;/repeated double vidas_cheias = 14;/' "$proto"
if git -C "$raiz" diff --quiet -- "$proto"; then
  echo "o campo vidas não está mais no contrato: atualize este roteiro"
  exit 1
fi
if cargo check --color never --locked -p "$2" 2>&1 | tee "$saida"; then
  echo "$2 compilou com o campo renomeado"
  exit 1
fi
# A falha tem de ser do campo que sumiu, no próprio pacote.
grep -Eq '^error\[E0(560|609)\].*`vidas`' "$saida"
grep -q "could not compile \`$2\`" "$saida"
echo "$2 não compila com o campo renomeado, como esperado"
