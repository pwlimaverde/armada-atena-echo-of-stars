#!/usr/bin/env bash
# Publica o jogo e volta à versão anterior, só baixando imagens. Roteiro: docs/publicacao.md.
set -euo pipefail
shopt -s inherit_errexit
umask 077
cd "$(dirname "$(readlink -f "$0")")"

REPOSITORIO=ghcr.io/pwlimaverde/armada-atena-servidor
COPIAS_GUARDADAS=10

falhar() { echo "ERRO: $*" >&2; exit 1; }
ler() { [ ! -f "$1" ] || sed -n "s/^$2=//p" "$1" | tail -n 1; }

compor() {
  local arquivos=(-f compose.yaml)
  [ -z "$(ler .env DOMINIO)" ] || arquivos+=(-f compose.https.yaml)
  # O que estiver no terminal não pode trocar a imagem nem o projeto.
  env -u COMPOSE_FILE -u COMPOSE_PROFILES -u SENHA_BANCO -u PORTA_LOCAL -u VERSAO_MINIMA \
    -u DOMINIO -u DUCKDNS_TOKEN -u ENDERECO_PUBLICO -u PORTA_PUBLICA -u IMAGEM_ENTRADA \
    IMAGEM_SERVIDOR="$REPOSITORIO@${ATUAL:-sha256:nenhuma}" \
    docker compose -p armada-atena --env-file .env "${arquivos[@]}" "$@"
}

# versao.env guarda o que está no ar e para onde voltar.
carregar() {
  ATUAL=$(ler versao.env ATUAL)
  CONFERIDA=$(ler versao.env CONFERIDA)
  ANTERIOR=$(ler versao.env ANTERIOR)
  COPIA=$(ler versao.env COPIA)
}
guardar() {
  printf 'ATUAL=%s\nCONFERIDA=%s\nANTERIOR=%s\nCOPIA=%s\n' "$ATUAL" "$CONFERIDA" "$ANTERIOR" "$COPIA" > versao.env.novo
  mv versao.env.novo versao.env
}

banco_no_ar() { compor exec -T banco pg_isready -q -h 127.0.0.1 -U armada -d armada 2>/dev/null; }

copiar() {
  mkdir -p copias
  local arquivo
  arquivo=copias/$(date -u +%Y%m%dT%H%M%SZ)-$1.dump
  compor exec -T banco pg_dump -U armada -Fc armada > "$arquivo.parte"
  compor exec -T banco pg_restore --list < "$arquivo.parte" > /dev/null
  mv "$arquivo.parte" "$arquivo"
  echo "$arquivo"
}

limpar_copias() {
  local antiga
  find copias -name '*.dump' | sort -r | tail -n +$((COPIAS_GUARDADAS + 1)) | while read -r antiga; do
    [ "$antiga" = "$COPIA" ] || rm -- "$antiga"
  done
}

# Restaura ao lado e só então troca: uma cópia ruim não apaga o banco. Sempre existe
# um banco "armada" inteiro, e repetir depois de uma interrupção funciona.
restaurar() {
  local atual
  # Sobras de uma tentativa interrompida.
  compor exec -T banco dropdb -U armada --if-exists --force armada_nova
  compor exec -T banco dropdb -U armada --if-exists --force armada_velha
  compor exec -T banco createdb -U armada armada_nova
  compor exec -T banco pg_restore -U armada -d armada_nova --single-transaction --exit-on-error < "$1"
  compor stop servidor
  atual=$(copiar antes-de-voltar)
  echo "cópia do estado atual: $atual"
  # Conexão aberta impede a troca de nome. As duas trocas valem juntas ou nenhuma vale.
  compor exec -T banco psql -U armada -d postgres -qAt -v ON_ERROR_STOP=1 -o /dev/null \
    -c "SELECT pg_terminate_backend(pid) FROM pg_stat_activity WHERE datname IN ('armada', 'armada_nova')"
  compor exec -T banco psql -U armada -d postgres -q -v ON_ERROR_STOP=1 --single-transaction \
    -c 'ALTER DATABASE armada RENAME TO armada_velha' -c 'ALTER DATABASE armada_nova RENAME TO armada'
  compor exec -T banco dropdb -U armada --force armada_velha
}

# A entrada que acabou de iniciar demora um instante para aceitar o comando.
recarregar_entrada() {
  local tentativa saida
  for tentativa in {1..15}; do
    if saida=$(compor exec -T entrada caddy reload --config /etc/caddy/Caddyfile 2>&1); then return 0; fi
    [ "$tentativa" = 15 ] || sleep 1
  done
  echo "a entrada não aceitou a configuração do Caddy: $saida" >&2
  return 1
}

conferir() {
  local porta base imagem saude resposta
  porta=$(ler .env PORTA_LOCAL)
  base=http://127.0.0.1:${porta:-8480}
  saude=$(curl --silent --show-error --fail --max-time 5 --retry 40 --retry-delay 1 --retry-max-time 60 \
    --retry-all-errors "$base/saude" 2>/dev/null) || { echo "/saude não respondeu" >&2; return 1; }
  echo "/saude: $saude"
  # VerEu sem token, com a mensagem vazia: a recusa prova o gRPC de ponta a ponta sem gravar nada.
  resposta=$(printf '\0\0\0\0\0' | curl --silent --show-error --max-time 10 --http2-prior-knowledge \
    --output /dev/null --dump-header - --data-binary @- -H 'content-type: application/grpc' -H 'te: trailers' \
    -H 'x-versao: 999.0.0' "$base/armada.v1.Jogo/VerEu" | tr -d '\r') || { echo "gRPC não respondeu" >&2; return 1; }
  grep -qx 'grpc-status: 16' <<< "$resposta" || { echo "gRPC respondeu outra coisa: $resposta" >&2; return 1; }
  echo "gRPC: VerEu sem token foi recusado, como deve ser"
  imagem=$(docker inspect --format '{{.Config.Image}}' "$(compor ps -q servidor)")
  [ "$imagem" = "$REPOSITORIO@$ATUAL" ] || { echo "no ar está outra imagem: $imagem" >&2; return 1; }
  echo "no ar: $imagem"
}

subir() {
  compor up --detach || return 1
  recarregar_entrada || return 1
  conferir
}

registrar() { echo "$(date -u +%FT%TZ) $*" >> publicacoes.log; }

iniciar() {
  [ ! -e .env ] || falhar "o .env já existe; não mudei nada"
  # A senha vale desde a criação do volume. Outra senha não abriria o banco antigo.
  [ -z "$(docker volume ls -q --filter name='^armada-atena_banco$')" ] ||
    falhar "o banco já existe, mas o .env sumiu: recupere o .env antigo"
  sed "s/^SENHA_BANCO=$/SENHA_BANCO=$(openssl rand -hex 32)/" ambiente.exemplo > .env
  echo "criado o .env, com uma senha nova"
}

publicar() {
  local nova=$1 copia=""
  [[ $nova =~ ^sha256:[0-9a-f]{64}$ ]] || falhar "informe o digest, como sha256:..."
  docker pull --quiet "$REPOSITORIO@$nova"
  compor pull --quiet --policy missing banco entrada
  if [ -n "$ATUAL" ]; then
    banco_no_ar || falhar "o banco está fora do ar: sem cópia, não publico"
    copia=$(copiar antes-de-publicar)
    echo "cópia: $copia"
  fi
  # Versão que não passou na conferência nunca vira a "anterior".
  if [ "$nova" != "$ATUAL" ]; then
    if [ "$CONFERIDA" = sim ]; then ANTERIOR=$ATUAL COPIA=$copia; fi
    ATUAL=$nova CONFERIDA=nao
    guardar
  fi
  registrar "publicar $nova"
  subir || falhar "a versão nova não passou. Veja './publicar.sh registros' e volte com './publicar.sh voltar'"
  CONFERIDA=sim
  guardar
  [ ! -d copias ] || limpar_copias
  echo "PUBLICADO"
}

voltar() {
  [ -n "$ANTERIOR" ] || falhar "não há versão anterior registrada"
  # Baixa e copia antes de mexer em qualquer coisa.
  docker pull --quiet "$REPOSITORIO@$ANTERIOR"
  if [ "${1:-}" = --com-banco ]; then
    [ -s "$COPIA" ] || falhar "a cópia do banco não existe: $COPIA"
    banco_no_ar || falhar "o banco está fora do ar"
    restaurar "$COPIA"
    echo "banco restaurado de $COPIA"
  elif [ -n "${1:-}" ]; then
    falhar "opção desconhecida: $1"
  fi
  registrar "voltar $ANTERIOR ${1:-}"
  # ANTERIOR fica até passar, para poder repetir com --com-banco.
  ATUAL=$ANTERIOR CONFERIDA=nao
  guardar
  subir || falhar "a versão anterior não passou. Se a versão nova mudou as tabelas, use './publicar.sh voltar --com-banco'"
  ANTERIOR="" COPIA="" CONFERIDA=sim
  guardar
  echo "VOLTOU"
}

command -v flock > /dev/null || falhar "falta o flock"
exec 9> .trava
flock -n 9 || falhar "outra publicação está em andamento"
carregar
comando=${1:-ajuda}
[ "$comando" = iniciar ] || [ "$comando" = ajuda ] || [ -f .env ] || falhar "falta o .env: rode './publicar.sh iniciar'"

case $comando in
  iniciar) iniciar ;;
  publicar) publicar "${2:-}" ;;
  voltar) voltar "${2:-}" ;;
  conferir) conferir ;;
  estado) [ ! -f versao.env ] || cat versao.env; compor ps ;;
  registros) compor logs --tail 100 ;;
  copiar) copiar manual ;;
  *) echo "uso: publicar.sh iniciar | publicar <digest> | voltar [--com-banco] | conferir | estado | registros | copiar" ;;
esac
