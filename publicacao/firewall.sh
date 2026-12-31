#!/usr/bin/env bash
# Prende a entrada do jogo: ela só responde a quem chega e não abre conexão com ninguém, nem com
# a própria máquina, nem com os outros sistemas, nem com a internet. Roteiro: docs/publicacao.md.
# Toda regra cita a ponte "armada0", só do jogo (compose.yaml). Nenhuma outra é tocada.
set -euo pipefail
# O cron não traz as pastas do root, onde fica o iptables.
export PATH=/usr/sbin:/usr/bin:/sbin:/bin
cd "$(dirname "$(readlink -f "$0")")"

PONTE=armada0
CONEXOES_POR_ENDERECO=64
UNIDADE=/etc/systemd/system/armada-atena-firewall.service

falhar() { echo "ERRO: $*" >&2; exit 1; }

# Uma por linha: programa, cadeia e regra. DOCKER-USER vê o que passa pela máquina, inclusive as portas
# publicadas dos outros contêineres; INPUT, o que é para a própria máquina.
regras() {
  local marca="-m comment --comment armada-atena"
  echo "iptables DOCKER-USER -i $PONTE -m conntrack ! --ctstate ESTABLISHED,RELATED $marca -j DROP"
  echo "iptables INPUT -i $PONTE -m conntrack ! --ctstate ESTABLISHED,RELATED $marca -j DROP"
  # Redes de celular dividem um endereço entre muitos jogadores: o limite é folgado.
  echo "iptables DOCKER-USER -o $PONTE -p tcp --dport 8443 --syn -m connlimit --connlimit-above $CONEXOES_POR_ENDERECO --connlimit-mask 32 --connlimit-saddr $marca -j DROP"
  # A rede do jogo não tem IPv6. Se um dia tiver, nasce fechada.
  echo "ip6tables INPUT -i $PONTE $marca -j DROP"
}

# $1: C confere, I põe no começo da cadeia, D tira.
regra() {
  local acao=$1 programa=$2 cadeia=$3
  shift 3
  "$programa" -w 10 "-$acao" "$cadeia" "$@"
}

aplicar() {
  local linha
  while read -ra linha; do
    regra C "${linha[@]}" 2> /dev/null || regra I "${linha[@]}"
  done < <(regras)
  echo "regras da ponte $PONTE no lugar"
}

remover() {
  local linha
  while read -ra linha; do
    while regra C "${linha[@]}" 2> /dev/null; do regra D "${linha[@]}"; done
  done < <(regras)
  echo "regras da ponte $PONTE retiradas"
}

conferir() {
  local linha
  while read -ra linha; do
    regra C "${linha[@]}" 2> /dev/null || { echo "falta a regra: ${linha[*]}" >&2; return 1; }
  done < <(regras)
}

[ "$(id -u)" = 0 ] || falhar "precisa ser root"
case ${1:-ajuda} in
  aplicar) aplicar ;;
  remover) remover ;;
  conferir) conferir && echo "regras da ponte $PONTE no lugar" ;;
  # Repõe as regras quando a máquina ou o Docker reinicia.
  instalar)
    sed "s|@PASTA@|$PWD|" armada-atena-firewall.service > "$UNIDADE"
    chmod 644 "$UNIDADE"
    systemctl daemon-reload
    systemctl enable --quiet armada-atena-firewall.service
    systemctl restart armada-atena-firewall.service
    conferir && echo "instalado: as regras voltam sozinhas depois de um reinício"
    ;;
  desinstalar)
    systemctl disable --now --quiet armada-atena-firewall.service || true
    rm -f "$UNIDADE"
    systemctl daemon-reload
    remover
    ;;
  *) echo "uso: firewall.sh instalar | desinstalar | aplicar | remover | conferir" ;;
esac
