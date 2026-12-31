---
name: tarefa-do-jogo
description: Conduz uma tarefa do roteiro do jogo pelo código (M1 a M6, P1 a P3, S1 a S7, G1 a G12, R1 a R7, L1 a L9), do critério de pronto à entrega. Use quando o pedido citar um desses códigos ou perguntar qual é a próxima tarefa.
argument-hint: "[código, ex.: M1]"
---

# Tarefa do jogo

Uma tarefa por conversa. A norma é `doc_dev/padrao_de_desenvolvimento.md`; a ordem de trabalho, a issue #101.

1. **Issue e critério.** Ache a issue com `gh issue list --search "[M1] in:title"` e leia com `gh issue view <número>`. Ela traz critério, dependências e o que mudou. Na fonte, a parte 19 de `doc_dev/planejamento_inicial/docs/4_especificacao_tecnica.md`, tem o "Pronta quando" original. Os códigos RF e RQ estão na parte 13. Em `docs/tarefas.md`, veja a ordem atual, o que mudou e os critérios das tarefas P, que só existem lá. Em pilha e comunicação, `docs/arquitetura.md` prevalece.
2. **Dependências.** As issues de "Depende de" precisam estar fechadas. Faltou uma, pare e avise.
3. **Dúvidas.** Regra ou número que falta: pergunte ao Paulo, com uma recomendação. Não preencha por conta própria. Se não for resolvida na conversa, abra uma issue de decisão.
4. **Branch.** `feature/<número da issue>-<código>-<assunto>`, a partir de `develop` atualizada. O passo a passo está em `CONTRIBUTING.md`.
5. **Execução.** Use o agente da área:

   | Tarefas | Agente |
   | --- | --- |
   | M1 a M6 | `motor-rust` |
   | P1 | `servidor-rust` no contrato e no servidor mínimo, depois `jogo-godot` |
   | P2 e P3 | `jogo-godot` |
   | S1 a S7 | `servidor-rust` |
   | G1 a G12 | `jogo-godot` |
   | R e L | O da pasta que muda; se mudar as duas, servidor primeiro |

6. **PR e CI.** Faça commit e push da branch e abra o PR em rascunho, com `Closes #<número>`. Acompanhe com `gh pr checks --watch` e corrija até ficar verde. Nada é compilado no PC nem na VPS.
7. **Conferência.** Siga "Antes de dizer que terminou", do `CLAUDE.md`, e prove o critério com um comando ou com algo que o Paulo possa ver.
8. **Revisão.** Chame o `revisor` antes do merge quando a mudança tocar motor, moeda, segredo da Arena, conta ou compra.
9. **Entrega.** Tire o PR do rascunho e diga o que ficou pronto, a prova, o que não foi testado e a próxima tarefa liberada. Atualize o documento que a tarefa mudou. Faça o merge quando o critério estiver provado, o CI verde e o revisor tiver aprovado onde é exigido. Tag, versão e publicação, só o Paulo.
