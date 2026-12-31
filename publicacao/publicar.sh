#!/usr/bin/env bash
# Publica o jogo e volta à versão anterior, só baixando imagens. Roteiro: docs/publicacao.md.
set -euo pipefail
# O cron não traz as pastas do root, onde fica o iptables.
export PATH=/usr/sbin:/usr/bin:/sbin:/bin
shopt -s inherit_errexit
umask 077
cd "$(dirname "$(readlink -f "$0")")"

REPOSITORIO=ghcr.io/pwlimaverde/armada-atena-servidor
COPIAS_GUARDADAS=10
DISCO_MINIMO_PADRAO=15

falhar() { echo "ERRO: $*" >&2; exit 1; }
ler() { [ ! -f "$1" ] || sed -n "s/^$2=//p" "$1" | tail -n 1; }

https_ligado() { [ "$(ler .env HTTPS_PUBLICO)" = sim ]; }

compor() {
  local arquivos=(-f compose.yaml)
  ! https_ligado || arquivos+=(-f compose.https.yaml)
  # O que estiver no terminal não pode trocar a imagem nem o projeto.
  env -u COMPOSE_FILE -u COMPOSE_PROFILES -u SENHA_BANCO -u SENHA_API -u PORTA_LOCAL \
    -u VERSAO_MINIMA -u DOMINIO -u ENDERECO_PUBLICO -u PORTA_PUBLICA \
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

# O disco é o mesmo dos outros sistemas da máquina: melhor ficar sem cópia do que enchê-lo.
disco_com_folga() {
  local minimo livre
  minimo=$(ler .env DISCO_MINIMO_GB)
  minimo=${minimo:-$DISCO_MINIMO_PADRAO}
  livre=$(df -BG --output=avail / . | tail -n +2 | tr -dc '0-9\n' | sort -n | head -n 1)
  [ "$livre" -lt "$minimo" ] || return 0
  echo "AVISO: só $livre GB livres no disco, e o mínimo é $minimo GB" >&2
  return 1
}

# Usuário do servidor sem superpoder. Converte também o banco criado antes de ele existir.
preparar_banco() {
  # Quem lê a pasta no contêiner não é o root, e um umask fechado a esconderia dele.
  chmod -R a+rX banco
  compor up --detach --wait banco || return 1
  compor exec -T banco bash /docker-entrypoint-initdb.d/10-usuario.sh
}

copiar() {
  disco_com_folga || falhar "libere espaço antes de copiar o banco"
  mkdir -p copias
  local arquivo
  arquivo=copias/$(date -u +%Y%m%dT%H%M%SZ)-$1.dump
  # O "|| return" vale mesmo onde o "set -e" não vale: cópia pela metade nunca ganha o nome final.
  compor exec -T banco pg_dump -U armada -Fc armada > "$arquivo.parte" || return 1
  compor exec -T banco pg_restore --list < "$arquivo.parte" > /dev/null || return 1
  mv "$arquivo.parte" "$arquivo"
  echo "$arquivo"
}

# As diárias contam à parte: um dia de muitas publicações não as empurra para fora.
limpar_copias() {
  local antiga
  mkdir -p copias
  find copias -name '*.dump.parte' -delete
  {
    find copias -name '*-diaria.dump' | sort -r | tail -n +$((COPIAS_GUARDADAS + 1))
    find copias -name '*.dump' ! -name '*-diaria.dump' | sort -r | tail -n +$((COPIAS_GUARDADAS + 1))
  } | while read -r antiga; do
    [ "$antiga" = "$COPIA" ] || rm -- "$antiga"
  done
}

# $1: cópia. $2: banco novo, ao lado do que está no ar; sobra de uma tentativa interrompida é apagada.
# Tudo nasce do usuário do servidor, mesmo em cópia de quando ele não existia.
restaurar_em() {
  compor exec -T banco dropdb -U armada --if-exists --force "$2"
  compor exec -T banco createdb -U armada -O armada_api "$2"
  compor exec -T banco pg_restore -U armada -d "$2" --no-owner --no-acl --role=armada_api --single-transaction --exit-on-error < "$1"
}

# Prova que a cópia serve, sem tocar no banco do jogo: restaura em outro, confere e apaga.
testar_copia() {
  local arquivo=${1:-} situacao
  [ -n "$arquivo" ] || arquivo=$(find copias -name '*.dump' | sort | tail -n 1)
  [ -s "$arquivo" ] || falhar "não há cópia para testar"
  disco_com_folga || falhar "libere espaço antes de restaurar"
  restaurar_em "$arquivo" armada_teste
  # Contas cujo saldo não bate com os movimentos: tem de ser zero. O caminho fixo impede que o
  # administrador chame algo que veio na cópia.
  situacao=$(compor exec -T banco psql -U armada -d armada_teste -qAtX -v ON_ERROR_STOP=1 -c "
    SET search_path = pg_catalog;
    SELECT format('%s migrações, %s jogadores, %s lutas, %s movimentos, %s saldos errados',
      (SELECT count(*) FROM public._sqlx_migrations WHERE success), (SELECT count(*) FROM public.jogador),
      (SELECT count(*) FROM public.batalha), (SELECT count(*) FROM public.movimento_moedas),
      (SELECT count(*) FROM public.jogador j WHERE moedas <>
        (SELECT COALESCE(sum(valor), 0) FROM public.movimento_moedas WHERE jogador_id = j.id)))")
  compor exec -T banco dropdb -U armada --force armada_teste
  echo "$arquivo: $situacao"
  [[ $situacao != "0 migrações"* && $situacao == *", 0 saldos errados" ]] || falhar "a cópia restaurada está errada"
  echo "RESTAURAÇÃO DE TESTE OK"
}

# Restaura ao lado e só então troca: uma cópia ruim não apaga o banco. Sempre existe
# um banco "armada" inteiro, e repetir depois de uma interrupção funciona.
restaurar() {
  local atual
  preparar_banco
  # Sobras de uma tentativa interrompida.
  compor exec -T banco dropdb -U armada --if-exists --force armada_velha
  restaurar_em "$1" armada_nova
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

# A entrada que acabou de iniciar demora um instante para aceitar o comando. Sem --force, o
# Caddy não relê o certificado: para ele, a configuração é a mesma.
recarregar_entrada() {
  local tentativa saida
  for tentativa in {1..15}; do
    if saida=$(compor exec -T entrada caddy reload --force --config /etc/caddy/Caddyfile 2>&1); then return 0; fi
    [ "$tentativa" = 15 ] || sleep 1
  done
  echo "a entrada não aceitou a configuração do Caddy: $saida" >&2
  return 1
}

digital() { openssl x509 -noout -fingerprint -sha256 2> /dev/null; }

# O certificado que a porta pública entrega, aceito como o app aceitaria.
certificado_no_ar() {
  local dominio destino no_ar
  dominio=$(ler .env DOMINIO)
  destino=$(ler .env ENDERECO_PUBLICO):$(ler .env PORTA_PUBLICA)
  no_ar=$(timeout 10 openssl s_client -connect "$destino" -servername "$dominio" -alpn h2 -CAfile ca/ca.pem \
    -verify_hostname "$dominio" -verify_return_error < /dev/null 2> /dev/null | digital) || return 1
  [ -n "$no_ar" ] && [ "$no_ar" = "$(digital < certificado/folha.pem)" ]
}

conferir_https() {
  local dominio endereco porta base codigo
  certificado_no_ar || { echo "a porta pública não entrega o certificado atual" >&2; return 1; }
  openssl x509 -in certificado/folha.pem -noout -checkend $((20 * 86400)) > /dev/null ||
    { echo "o certificado vence em menos de 20 dias" >&2; return 1; }
  dominio=$(ler .env DOMINIO) endereco=$(ler .env ENDERECO_PUBLICO) porta=$(ler .env PORTA_PUBLICA)
  base=https://$dominio:$porta
  pedir_ver_eu "$base" --cacert ca/ca.pem --resolve "$dominio:$porta:$endereco" || return 1
  codigo=$(curl --silent --max-time 10 --output /dev/null --write-out '%{http_code}' --cacert ca/ca.pem \
    --resolve "$dominio:$porta:$endereco" "$base/saude") || true
  [ "$codigo" = 404 ] || { echo "a porta pública respondeu $codigo em /saude; devia ser 404" >&2; return 1; }
  echo "HTTPS público: certificado atual, e só os métodos do jogo respondem"
}

# VerEu sem token, com a mensagem vazia: a recusa prova o gRPC de ponta a ponta sem gravar nada.
pedir_ver_eu() {
  local base=$1 resposta
  shift
  resposta=$(printf '\0\0\0\0\0' | curl --silent --max-time 10 "$@" \
    --output /dev/null --dump-header - --data-binary @- -H 'content-type: application/grpc' -H 'te: trailers' \
    -H 'x-versao: 999.0.0' "$base/armada.v1.Jogo/VerEu" | tr -d '\r') || { echo "gRPC não respondeu" >&2; return 1; }
  grep -qx 'grpc-status: 16' <<< "$resposta" || { echo "gRPC respondeu outra coisa: $resposta" >&2; return 1; }
}

conferir() {
  local porta base imagem saude
  porta=$(ler .env PORTA_LOCAL)
  base=http://127.0.0.1:${porta:-8480}
  saude=$(curl --silent --show-error --fail --max-time 5 --retry 40 --retry-delay 1 --retry-max-time 60 \
    --retry-all-errors "$base/saude" 2>/dev/null) || { echo "/saude não respondeu" >&2; return 1; }
  echo "/saude: $saude"
  pedir_ver_eu "$base" --http2-prior-knowledge || return 1
  echo "gRPC: VerEu sem token foi recusado, como deve ser"
  imagem=$(docker inspect --format '{{.Config.Image}}' "$(compor ps -q servidor)")
  [ "$imagem" = "$REPOSITORIO@$ATUAL" ] || { echo "no ar está outra imagem: $imagem" >&2; return 1; }
  echo "no ar: $imagem"
  ! https_ligado || conferir_https
}

subir() {
  if https_ligado; then
    # A porta não abre sem as regras que prendem a entrada nem sem certificado.
    ./firewall.sh conferir || return 1
    ./certificado.sh folha || return 1
  fi
  preparar_banco || return 1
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
  sed -e "s/^SENHA_BANCO=$/SENHA_BANCO=$(openssl rand -hex 32)/" \
    -e "s/^SENHA_API=$/SENHA_API=$(openssl rand -hex 32)/" ambiente.exemplo > .env
  echo "criado o .env, com senhas novas"
}

# O .env de antes do usuário sem superpoder não tem a senha dele.
completar_env() {
  [ -z "$(ler .env SENHA_API)" ] || return 0
  { sed '/^SENHA_API=$/d' .env; echo "SENHA_API=$(openssl rand -hex 32)"; } > .env.novo
  mv .env.novo .env
  echo "acrescentada ao .env a senha do usuário do servidor" >&2
}

conferir_env() {
  https_ligado || return 0
  # Só IPv4, e nunca 0.0.0.0: veja compose.https.yaml.
  [[ $(ler .env ENDERECO_PUBLICO) =~ ^[1-9][0-9]{0,2}(\.[0-9]{1,3}){3}$ ]] ||
    falhar "ENDERECO_PUBLICO precisa ser o IPv4 público da máquina"
  [[ $(ler .env PORTA_PUBLICA) =~ ^[0-9]+$ ]] || falhar "falta PORTA_PUBLICA no .env"
  [ -s ca/ca.key ] || falhar "falta a autoridade do certificado: rode './certificado.sh ca'"
}

# Roda a manutenção todo dia, por um arquivo só do jogo em /etc/cron.d.
agendar() {
  sed "s|@PASTA@|$PWD|g" armada-atena.cron > /etc/cron.d/armada-atena
  chmod 644 /etc/cron.d/armada-atena
  echo "manutenção diária agendada em /etc/cron.d/armada-atena"
}

# Para rodar todo dia: copia o banco, avisa do disco, renova o certificado e confere o jogo. Sai com erro se
# algo pedir atenção.
manutencao() {
  local problema=0
  # Entre parênteses: sem espaço, a cópia encerra só a si mesma, e o resto continua.
  (copiar diaria) || problema=1
  limpar_copias
  if https_ligado; then
    ./firewall.sh conferir || problema=1
    ./certificado.sh folha || problema=1
    certificado_no_ar || recarregar_entrada || problema=1
  fi
  conferir || problema=1
  return "$problema"
}

publicar() {
  local nova=$1 copia=""
  [[ $nova =~ ^sha256:[0-9a-f]{64}$ ]] || falhar "informe o digest, como sha256:..."
  disco_com_folga || falhar "libere espaço antes de publicar"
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
    disco_com_folga || falhar "libere espaço antes de restaurar o banco"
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
[ ! -f .env ] || { completar_env; conferir_env; }

case $comando in
  iniciar) iniciar ;;
  publicar) publicar "${2:-}" ;;
  voltar) voltar "${2:-}" ;;
  conferir) conferir ;;
  manutencao) manutencao ;;
  estado) [ ! -f versao.env ] || cat versao.env; compor ps; disco_com_folga || true ;;
  registros) compor logs --tail 100 ;;
  copiar) copiar manual; limpar_copias ;;
  testar-copia) testar_copia "${2:-}" ;;
  agendar) agendar ;;
  *) echo "uso: publicar.sh iniciar | publicar <digest> | voltar [--com-banco] | conferir | manutencao | estado | registros | copiar | testar-copia [arquivo] | agendar" ;;
esac
