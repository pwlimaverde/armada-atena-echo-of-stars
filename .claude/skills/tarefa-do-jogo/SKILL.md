---
name: tarefa-do-jogo
description: Conduz uma tarefa do roteiro do jogo pelo código (M1 a M6, P1 a P3, S1 a S7, G1 a G12, R1 a R7, L1 a L9), do critério de pronto à entrega. Use quando o pedido citar um desses códigos ou perguntar qual é a próxima tarefa.
argument-hint: "[código, ex.: M1]"
---

# Tarefa do jogo

Uma tarefa por conversa.

1. **Critério.** Na parte 19 de `doc_dev/planejamento_inicial/docs/4_especificacao_tecnica.md`, leia "Pronta quando" e "Depende de". Os códigos RF e RQ estão na parte 13. Em `docs/tarefas.md`, veja a ordem atual, o que mudou e os critérios das tarefas P, que só existem lá. Em pilha e comunicação, `docs/arquitetura.md` prevalece.
2. **Dependências.** Confira no código e no histórico se estão prontas. Faltou uma, pare e avise. As tarefas S e G esperam a decisão da P3.
3. **Dúvidas.** Regra ou número que falta: pergunte ao Paulo, com uma recomendação. Não preencha por conta própria.
4. **Branch.** `feature/<codigo>-<assunto>`, a partir de `develop`.
5. **Execução.** Use o agente da área:

   | Tarefas | Agente |
   | --- | --- |
   | M1 a M6 | `motor-rust` |
   | P1 | `servidor-rust` no contrato e no servidor mínimo, depois `jogo-godot` |
   | P2 e P3 | `jogo-godot` |
   | S1 a S7 | `servidor-rust` |
   | G1 a G12 | `jogo-godot` |
   | R e L | O da pasta que muda; se mudar as duas, servidor primeiro |

6. **Conferência.** Rode "Antes de dizer que terminou", do `CLAUDE.md`, e prove o critério com um comando ou com algo que o Paulo possa ver.
7. **Revisão.** Chame o `revisor` antes do merge quando a mudança tocar motor, moeda, segredo da Arena, conta ou compra.
8. **Entrega.** Diga o que ficou pronto, a prova, o que não foi testado e a próxima tarefa liberada. Atualize o documento que a tarefa mudou. Commit, push e merge só com pedido do Paulo.
