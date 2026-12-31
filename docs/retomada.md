# Retomada do desenvolvimento (31/12/2026)

Nota de passagem entre máquinas. Apague quando a W1 for entregue.

## Estado

- Na `develop`: M1 a M6 (motor), S1 a S5 (servidor) e DEC5. A S1 (#10) segue aberta: o "sobe com um comando" depende da D2 e da D3.
- Em andamento: **S6 (#15)**, na branch `feature/15-s6-lutar-e-pagar`, salva no meio do trabalho. Ainda não passou por revisão, e o critério da issue não foi conferido.

## Pedido do Paulo em vigor

- Desenvolver de ponta a ponta até a W1: um agente especialista por etapa, outro revisando antes do merge, correção antes de seguir. Merge autorizado, com CI verde e revisão aprovada.
- Decisão que faltar: um agente especialista pesquisa (inclusive na web), adota a melhor solução e registra no Histórico de `docs/arquitetura.md` como tomada por delegação.
- Nada que exija gasto fixo.
- Ao terminar a W1, avisar o Paulo para testar na prática.

## Ordem que falta

S6 → S7 → D2, D3, D4, D7, R1 → P1, G1 a G12, D5 → W1.

O teste de diversão (F1, F2) foi adiado por essa ordem. Para testar a W1, o PC precisa da Steam instalada, com uma conta (PRO1).

## Como retomar

```sh
git fetch origin
git switch feature/15-s6-lutar-e-pagar
gh pr checks
```
