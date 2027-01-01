# Retomada do desenvolvimento (01/01/2027)

Nota de passagem entre máquinas. Apague quando a W1 for entregue.

## Estado

- Na `develop`: M1 a M6 (motor), S1 a S7 (servidor), DEC5, D2 (imagem) e D3 (publicação). O jogo está no ar na VPS, pelo [roteiro](publicacao.md). A S1 (#10) segue aberta: falta o Paulo subir no PC dele ([como](publicacao.md#no-pc-para-testar)).
- **P1 (#7):** mesclada (PR #94). A issue segue aberta só até alguém ver a luta em um PC com Windows ([como](../app/README.md)).
- **R1 (#29):** no ar na VPS com HTTPS na 8443, certificado próprio, firewall do jogo e manutenção diária ([roteiro](publicacao.md#https-público)). Falta conferir de outra rede e levar a cópia diária para fora da máquina.
- **G1 (#17):** mesclada (PR #98). O Android fica para a A1.
- **G2 (#18):** mesclada (PR #102). Os 8 tipos de evento têm desenho próprio, conferido pelo CI. Falta medir a RQ01 em um celular real (P2 e A1).
- **G3 (#19):** mesclada (PR #105). Câmera que enquadra as naves vivas, nomes sem sobreposição, pausa, velocidade e pular. O critério, acompanhar uma luta de Ouro, é o Paulo quem confere.
- **G13 (#100):** mesclada (PR #108): conta pela tela, token no aparelho, e endereço e autoridade embutidos ao compilar ([como](../app/README.md#servidor-e-conta)). Falta provar a troca do endereço no celular (D6).
- **G4 (#20):** mesclada (PR #110): tela Frota ([como](../app/README.md#montagem-da-frota)). `Eu` ganhou `limites` e `limites_dos_modulos`.
- **G5 (#21):** mesclada (PR #111): tela Evolução ([como](../app/README.md#evolução-das-peças)). `Eu` ganhou `pecas`, com os custos.
- **G6 (#22):** mesclada (PR #112): Arena, apresentação do rival e resultado com a frase ([como](../app/README.md#arena-e-resultado)). `Luta` ganhou os números, o momento decisivo e o critério do tempo. **Publique o servidor antes do app novo**, ou o resultado abre sem a frase e os números. Todo rival ainda é do computador: jogador real e o prazo de 7 dias são da R2.
- **G7 (#23):** mesclada (PR #113): abertura com a história, luta guiada e Academia ([como](../app/README.md#abertura-e-academia)). Não muda o servidor.
- **G8 (#24):** mesclada (PR #114): tema Nebulosa, sons e os botões de som e clarões ([como](../app/README.md#tema-nebulosa-e-sons)). O critério é o Paulo aprovar o visual. Ninguém ouviu os sons ainda.
- **G9 (#25):** mesclada (PR #115): código de uso único para levar a conta a outro aparelho ([como](../app/README.md#outro-aparelho)). **Publique o servidor antes do app novo.** Falta conferir entre dois PCs reais; o celular fica para a A1.
- **G10 (#26):** mesclada (PR #118): treino nas três forças e campo de provas ([como](../app/README.md)).
- **G11 (#27):** mesclada (PR #119): tela da campanha, missões, estrelas e o Eco ([como](../app/README.md#campanha)). **Publique o servidor antes do app novo:** `so_academia` evita a cópia antecipada do Eco. Falta alguém ver em um PC com Windows.
- **G12 (#28):** mesclada (PR #120): Base com um só próximo passo, topo, abas e Perfil ([como](../app/README.md#base-e-abas)). **Publique o servidor antes do app novo:** sem `sem_copiar`, abrir a Base copia a frota para o Eco. Falta alguém ver em um PC com Windows.
- **D5 (#49):** instalador para Windows, gerado e cifrado pelo CI ([como baixar, abrir e instalar](instalador-windows.md)). Falta alguém instalar em um PC real.

## Pedido do Paulo em vigor

- Desenvolver de ponta a ponta até a W1: um agente especialista por etapa, outro revisando antes do merge, correção antes de seguir. Merge pela [norma](../doc_dev/padrao_de_desenvolvimento.md#merge-versão-e-decisões): critério provado, CI verde e revisor onde exigido.
- Decisão que faltar: um agente especialista pesquisa (inclusive na web), adota a melhor solução e registra no Histórico de `docs/arquitetura.md` como tomada por delegação.
- Nada que exija gasto fixo.
- Ao terminar a W1, avisar o Paulo para testar na prática.

## Ordem que falta

Os três testes seguem a [#101](https://github.com/pwlimaverde/armada-atena-echo-of-stars/issues/101): teste 1 em página web (#95), teste 2 em APK (#96) e teste 3 no Windows (#97).

D4, D7, R1 → W1. A R1 e a D4 dependem do que o Paulo precisa liberar.

O teste de diversão (F1, F2) foi adiado por essa ordem. A W1 é um instalador manual, sem Steam.

## Como retomar

```sh
git fetch origin
git switch develop
git pull --ff-only
gh pr list
```
