# Retomada do desenvolvimento (31/12/2026)

Nota de passagem entre máquinas. Apague quando a W1 for entregue.

## Estado

- Na `develop`: M1 a M6 (motor), S1 a S7 (servidor) e DEC5, e a D2 (imagem). A S1 (#10) segue aberta: falta o Paulo subir no PC dele ([como](publicacao.md#no-pc-para-testar)).
- Em andamento: **D3 (#47)**, na branch `feature/47-d3-publicacao-com-compose`. O jogo está no ar na VPS, só em `127.0.0.1`, pelo [roteiro](publicacao.md). Falta a revisão independente antes do merge.
- **Espera o Paulo:** autorizar a porta 8443 e criar o nome no DuckDNS (DEC2, #60). Sem isso, o app não alcança o servidor de fora.

## Pedido do Paulo em vigor

- Desenvolver de ponta a ponta até a W1: um agente especialista por etapa, outro revisando antes do merge, correção antes de seguir. Merge autorizado, com CI verde e revisão aprovada.
- Decisão que faltar: um agente especialista pesquisa (inclusive na web), adota a melhor solução e registra no Histórico de `docs/arquitetura.md` como tomada por delegação.
- Nada que exija gasto fixo.
- Ao terminar a W1, avisar o Paulo para testar na prática.

## Ordem que falta

D3 → D4, D7, R1 → P1, G1 a G12, D5 → W1.

O teste de diversão (F1, F2) foi adiado por essa ordem. Para testar a W1, o PC precisa da Steam instalada, com uma conta (PRO1).

## Como retomar

```sh
git fetch origin
git switch feature/47-d3-publicacao-com-compose
gh pr checks
```
