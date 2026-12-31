#!/usr/bin/env bash
# Cria o quadro do projeto no GitHub, com os campos Fase e Status, e põe nele todas as issues abertas.
# Pode rodar de novo: não duplica quadro, campo nem item.
# Antes: gh auth refresh -h github.com -s project
set -euo pipefail
dono=pwlimaverde
repo="$dono/armada-atena-echo-of-stars"
titulo="Armada Atena"

gh auth status 2>&1 | grep -q "'project'" || {
  echo "Falta a permissão. Rode: gh auth refresh -h github.com -s project" >&2
  exit 1
}

numero=$(gh project list --owner "$dono" --limit 100 --format json --jq ".projects[] | select(.title == \"$titulo\") | .number")
if [ -z "$numero" ]; then
  numero=$(gh project create --owner "$dono" --title "$titulo" --format json --jq .number)
fi
gh project link "$numero" --owner "$dono" --repo "$repo" || true

# O campo Status já vem com o quadro (Todo, In Progress, Done).
campos() { gh project field-list "$numero" --owner "$dono" --limit 50 --format json; }
if [ -z "$(campos | node -pe 'JSON.parse(require("fs").readFileSync(0)).fields.filter(c => c.name === "Fase").map(c => c.id).join()')" ]; then
  fases=$(gh api "repos/$repo/milestones?per_page=100" --jq '[.[].title] | join(",")')
  gh project field-create "$numero" --owner "$dono" --name Fase --data-type SINGLE_SELECT --single-select-options "$fases" >/dev/null
fi
id_projeto=$(gh project view "$numero" --owner "$dono" --format json --jq .id)
json_campos=$(campos)
export json_campos
opcao() { # campo, opção -> "id_do_campo id_da_opção"
  node -e '
    const [campo, opcao] = process.argv.slice(1);
    const c = JSON.parse(process.env.json_campos).fields.find(c => c.name === campo);
    const o = c?.options?.find(o => o.name === opcao);
    if (o) console.log(c.id, o.id);' "$1" "$2"
}

ja=$(gh project item-list "$numero" --owner "$dono" --limit 1000 --format json --jq '.items[].content.url')
gh issue list -R "$repo" --state open --limit 1000 --json url,milestone --jq '.[] | [.url, .milestone.title // ""] | @tsv' |
while IFS=$'\t' read -r url fase; do
  grep -qxF "$url" <<<"$ja" && continue
  item=$(gh project item-add "$numero" --owner "$dono" --url "$url" --format json --jq .id </dev/null)
  for par in "Fase|$fase" "Status|Todo"; do
    ids=$(opcao "${par%%|*}" "${par#*|}")
    [ -n "$ids" ] || continue
    gh project item-edit --id "$item" --project-id "$id_projeto" --field-id "${ids% *}" --single-select-option-id "${ids#* }" >/dev/null </dev/null
  done
  echo "$url"
done
echo "Quadro: https://github.com/users/$dono/projects/$numero"
