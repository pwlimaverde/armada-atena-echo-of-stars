# Retomada do desenvolvimento (31/12/2026)

Nota de passagem entre máquinas. Apague quando a W1 for entregue.

## Estado

- Na `develop`: M1 a M6 (motor), S1 a S7 (servidor), DEC5, D2 (imagem) e D3 (publicação). O jogo está no ar na VPS, só em `127.0.0.1`, pelo [roteiro](publicacao.md). A S1 (#10) segue aberta: falta o Paulo subir no PC dele ([como](publicacao.md#no-pc-para-testar)).
- **P1 (#7):** mesclada (PR #94). A issue segue aberta só até alguém ver a luta em um PC com Windows ([como](../app/README.md)).
- **R1 (#29):** servidor endurecido e HTTPS com certificado próprio prontos ([roteiro](publicacao.md#https-público-desligado)). A 8443 está ligada, e os secrets `ENDERECO_DO_SERVIDOR` e `CERTIFICADO_DA_AUTORIDADE` existem.
- **G1 (#17):** mesclada (PR #98). O Android fica para a A1.
- **G2 (#18):** mesclada (PR #102). Os 8 tipos de evento têm desenho próprio, conferido pelo CI. Falta medir a RQ01 em um celular real (P2 e A1).
- **G3 (#19):** mesclada (PR #105). Câmera que enquadra as naves vivas, nomes sem sobreposição, pausa, velocidade e pular. O critério, acompanhar uma luta de Ouro, é o Paulo quem confere.
- Em andamento: **G13 (#100)**, na branch `feature/100-g13-servidor-real`: conta pela tela, token no aparelho, e endereço e autoridade embutidos ao compilar ([como](../app/README.md#servidor-e-conta)). A D5 precisa compilar com os dois secrets e conferir que entraram. Conta nova só treina depois da lição 1, que entra no app na G7.

## Pedido do Paulo em vigor

- Desenvolver de ponta a ponta até a W1: um agente especialista por etapa, outro revisando antes do merge, correção antes de seguir. Merge autorizado, com CI verde e revisão aprovada.
- Decisão que faltar: um agente especialista pesquisa (inclusive na web), adota a melhor solução e registra no Histórico de `docs/arquitetura.md` como tomada por delegação.
- Nada que exija gasto fixo.
- Ao terminar a W1, avisar o Paulo para testar na prática.

## Ordem que falta

D4, D7, R1 → G4 a G12, D5 → W1. A R1 e a D4 dependem do que o Paulo precisa liberar.

O teste de diversão (F1, F2) foi adiado por essa ordem. A W1 é um instalador manual, sem Steam.

## Como retomar

```sh
git fetch origin
git switch feature/100-g13-servidor-real
gh pr checks
```
