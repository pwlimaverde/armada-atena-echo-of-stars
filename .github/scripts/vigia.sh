#!/usr/bin/env bash
# Aviso de queda do servidor do jogo. Roda no GitHub Actions (vigia.yml).
# Nunca escreve o endereço, o nome nem o IP: o registro é público.
set -euo pipefail

TITULO="Servidor do jogo fora do ar"
ROBO="github-actions[bot]"

# Pede VerEu com um token que não existe. Para recusar, o servidor consulta o banco: o
# "não autenticado" prova entrada, certificado, servidor e banco, sem gravar nada.
perguntar() {
  local resposta codigo=0 estado
  resposta=$(printf '\0\0\0\0\0' | curl --silent --connect-timeout 10 --max-time 15 --cacert "$1" \
    --output /dev/null --dump-header - --data-binary @- -H 'content-type: application/grpc' -H 'te: trailers' \
    -H 'x-versao: 999.0.0' -H "authorization: Bearer $TOKEN_INEXISTENTE" \
    "${ENDERECO%/}/armada.v1.Jogo/VerEu" 2>/dev/null | tr -d '\r') || codigo=$?
  case $codigo in
    0) ;;
    6) MOTIVO="o nome não foi encontrado"; return 1 ;;
    7) MOTIVO="a conexão foi recusada"; return 1 ;;
    28) MOTIVO="o servidor não respondeu a tempo"; return 1 ;;
    60) MOTIVO="o certificado foi recusado"; return 1 ;;
    *) MOTIVO="a conexão falhou (curl $codigo)"; return 1 ;;
  esac
  estado=$(sed -n 's/^grpc-status: \([0-9]\{1,2\}\)$/\1/p' <<< "$resposta" | tail -n 1)
  [ "$estado" != 16 ] || return 0
  if [ -n "$estado" ]; then
    MOTIVO="o servidor respondeu com o erro gRPC $estado"
  else
    MOTIVO="a entrada respondeu, mas o servidor não"
  fi
  return 1
}

regiao() {
  local lida
  lida=$(curl --silent --max-time 3 --noproxy '*' -H 'Metadata: true' \
    'http://169.254.169.254/metadata/instance/compute/location?api-version=2021-02-01&format=text' 2>/dev/null) || true
  if [[ "$lida" =~ ^[a-z0-9]{3,30}$ ]]; then echo "$lida"; else echo desconhecida; fi
}

# Uma falha isolada não conta: só é queda se todas as tentativas falharem.
consultar() {
  local autoridade tentativa no_ar=nao MOTIVO="" lugar
  # O formato de um token de verdade, todo em zeros.
  TOKEN_INEXISTENTE=$(printf '0%.0s' {1..64})
  lugar=$(regiao)
  if [ -z "${ENDERECO:-}" ] || [ -z "${AUTORIDADE:-}" ]; then
    MOTIVO="o verificador está sem os secrets"
  else
    autoridade=$(mktemp)
    printf '%s\n' "$AUTORIDADE" > "$autoridade"
    for ((tentativa = 1; tentativa <= ${TENTATIVAS:-5}; tentativa++)); do
      [ "$tentativa" = 1 ] || sleep "${ESPERA:-15}"
      if perguntar "$autoridade"; then no_ar=sim; break; fi
      echo "tentativa $tentativa: $MOTIVO"
    done
    rm -f "$autoridade"
  fi
  if [ "$no_ar" = sim ]; then
    echo "no ar (região do executor: $lugar)"
  else
    echo "::warning::sem resposta: $MOTIVO (região do executor: $lugar)"
  fi
  {
    echo "no_ar=$no_ar"
    echo "motivo=$MOTIVO (executor em $lugar)"
  } >> "$GITHUB_OUTPUT"
}

# Só a issue aberta pelo robô conta: o repositório é público, e qualquer um copia o título.
issue_aberta() {
  gh api "repos/$GH_REPO/issues?state=open&per_page=100&creator=github-actions%5Bbot%5D" \
    | jq -r --arg titulo "$TITULO" --arg robo "$ROBO" \
      'map(select(.title == $titulo and .user.login == $robo)) | .[0].number // empty'
}

# Uma issue por queda: abre na primeira consulta sem resposta e fecha na volta.
avisar() {
  local aberta corpo
  aberta=$(issue_aberta)
  # shellcheck disable=SC2153  # vem do vigia.yml
  if [ "$NO_AR" = sim ]; then
    [ -n "$aberta" ] || { echo "no ar; nada a avisar"; return 0; }
    gh issue close "$aberta" --reason completed \
      --comment "O servidor voltou a responder. Conferido em $(date -u '+%d/%m/%Y %H:%M') UTC: $EXECUCAO"
    return 0
  fi
  [ -z "$aberta" ] || { echo "a queda já foi avisada na #$aberta"; return 0; }
  corpo=$(cat <<FIM
@$GITHUB_REPOSITORY_OWNER

## O que aconteceu

${ENSAIO:+**Isto é um ensaio. O servidor não caiu.**

}O servidor do jogo não respondeu às consultas de dois executores, em $(date -u '+%d/%m/%Y %H:%M') UTC.

- Primeiro: ${MOTIVO_1:-não chegou a consultar}
- Segundo: ${MOTIVO_2:-não chegou a consultar}

## Como repetir

Veja a execução: $EXECUCAO. Na máquina do jogo: \`./publicar.sh estado\` e \`./publicar.sh conferir\`.

## Versão ou commit

A que está no ar; \`./publicar.sh estado\` mostra.

## Pronta quando

- [ ] O servidor voltou a responder. Esta issue fecha sozinha quando isso acontecer
FIM
)
  gh issue create --title "$TITULO" --body "$corpo" --assignee "$GITHUB_REPOSITORY_OWNER" \
    --label "tipo: defeito" --label "área: devops" --label "prioridade: alta"
}

# A agenda do GitHub chega a atrasar horas. Por isso cada consulta chama a seguinte, e quem
# conta o tempo é a espera do ambiente, sem ocupar executor.
chamar_a_seguinte() {
  local espera na_fila
  espera=$(gh api "repos/$GH_REPO/environments/vigia" \
    --jq '[.protection_rules[] | select(.type == "wait_timer") | .wait_timer][0] // 0') || espera=0
  [ "$espera" -ge 4 ] 2>/dev/null \
    || { echo "::error::o ambiente vigia está sem a espera de 4 minutos; não chamo a seguinte"; return 1; }
  na_fila=$(gh api "repos/$GH_REPO/actions/workflows/vigia.yml/runs?status=pending&branch=$RAMO" --jq .total_count)
  [ "$na_fila" = 0 ] || { echo "já há uma consulta na fila"; return 0; }
  gh workflow run vigia.yml --ref "$RAMO"
}

case ${1:-} in
  consultar) consultar ;;
  avisar) avisar ;;
  chamar-a-seguinte) chamar_a_seguinte ;;
  *) echo "uso: vigia.sh consultar | avisar | chamar-a-seguinte" >&2; exit 2 ;;
esac
