# Agentes e skills

Como o Claude Code está configurado neste projeto. As regras do jogo e do código continuam no [`CLAUDE.md`](../CLAUDE.md), e o fluxo de issues e PRs, no [`CONTRIBUTING.md`](../CONTRIBUTING.md).

## Quem guarda o quê

Cada informação mora em um lugar só:

| Onde | O que guarda | Quando entra |
| --- | --- | --- |
| `CLAUDE.md` | Regras que valem sempre | Toda sessão |
| `CONTRIBUTING.md` | Issue, branch, PR e CI | Ao começar uma tarefa |
| Issues do GitHub | Critério, dependências e andamento de cada tarefa | `gh issue view <número>` |
| `.claude/rules/` | Padrão de código de cada pasta | `rust.md` ao abrir arquivo de `server/` ou `app/rust/`; `godot.md`, de `app/`. Os agentes também leem no início |
| `.claude/agents/` | Quem faz: área, limites e entrega | Quando a tarefa é delegada |
| `.claude/skills/` | Como fazer: passo a passo | Quando o assunto aparece ou por `/nome` |
| `.claude/roteador/` | Plugin roteador. Vão para o Git só `config.json` e `regras.md`; tarefas, decisões e relatórios são de cada máquina ([PC e VPS](vps.md)) | Pelo próprio plugin |

## Agentes

| Agente | Tarefas | Pasta | Modelo |
| --- | --- | --- | --- |
| [`motor-rust`](../.claude/agents/motor-rust.md) | M1 a M6 | `server/crates/motor`; na M1, também `server/Cargo.toml` | Sonnet |
| [`servidor-rust`](../.claude/agents/servidor-rust.md) | S1 a S7, e o servidor em P, R e L | `server/` | Sonnet |
| [`jogo-godot`](../.claude/agents/jogo-godot.md) | P1 a P3, G1 a G12, e o app em R e L | `app/` | Sonnet |
| [`revisor`](../.claude/agents/revisor.md) | Antes do merge do que é arriscado | os dois, só leitura | Opus |

O modelo da tabela vale quando o agente é chamado sem modelo. Pelo roteador, vale o do nível da tarefa.

## Skills

| Skill | Para quê |
| --- | --- |
| [`tarefa-do-jogo`](../.claude/skills/tarefa-do-jogo/SKILL.md) | Conduzir uma tarefa pelo código. Exemplo: `/tarefa-do-jogo M1` |
| [`motor-aceite`](../.claude/skills/motor-aceite/SKILL.md) | Comparar o Rust com o JavaScript e achar a divergência |
| [`mudar-numero`](../.claude/skills/mudar-numero/SKILL.md) | Medir o equilíbrio antes de mudar um número |
| [`teste-rust`](../.claude/skills/teste-rust/SKILL.md) | Padrão de testes em Rust, no servidor e no cliente |
| [`servidor-metodo`](../.claude/skills/servidor-metodo/SKILL.md) | Criar método gRPC com transação, moedas e segredo da Arena |
| [`godot-testar`](../.claude/skills/godot-testar/SKILL.md) | Verificar o app por comando, na tela e no aparelho |
| [`godot-visual`](../.claude/skills/godot-visual/SKILL.md) | Shaders, partículas e desempenho no celular |

## Fluxo de uma tarefa

1. `/tarefa-do-jogo <código>` lê a issue, o critério e as dependências, e cria a branch com o número dela.
2. O agente da área implementa, com as skills dela, e abre o PR em rascunho. O CI compila e testa.
3. O `revisor` confere o que toca motor, moeda, segredo da Arena, conta ou compra.
4. O agente faz o merge com o critério provado, o CI verde e o revisor aprovando onde é exigido. Proposta, tag, versão e publicação são do Paulo. O merge fecha a issue. A norma completa está em [`doc_dev/`](../doc_dev/padrao_de_desenvolvimento.md).

## Quando mudar

- **Agente novo:** só se uma área ficar sem dono. Assunto novo costuma ser skill. São poucos de propósito: cada descrição ocupa contexto em toda sessão.
- **Texto de terceiro:** confira a licença e registre em [licenças de terceiros](licencas-de-terceiros.md).

## De onde veio

| Fonte | Aproveitado | Fora |
| --- | --- | --- |
| `roteador-claude` | Agente por etapa, "não pode" explícito, regras comuns em arquivo único, revisor que prova por comando, padrão de testes | Publicador e planejador, corpus, regras de VPS |
| `smart-agent-config` | Uma fonte só para cada skill e lista de conferência por área | `.context/` do dotcontext, fluxo PREVC, Python, Flutter, vários inquilinos |
| [Claude Code Game Studios](https://github.com/Donchitos/Claude-Code-Game-Studios) (MIT) | Trechos sobre GDScript, shader, cena e tela | O pacote: 49 agentes, 75 skills, hooks e modelos de documento |

O pacote inteiro consta como recusado na parte 10 de `doc_dev/planejamento_inicial/docs/3_desenvolvimento_e_decisoes.md`, com revisão prevista "se faltar um agente específico". Por isso só entraram trechos.

## Propostas, ainda não ativas

Dependem do Paulo, na issue DEC6:

1. **Bloquear edição em `doc_dev/`** com uma regra de permissão em `.claude/settings.json`. Hoje a proteção é só o texto do `CLAUDE.md`.
2. **Formatar o Rust ao salvar** com um hook que roda `cargo fmt`, que não compila, depois da M1.
3. **Biblioteca de testes do Godot**, na G1. O [GUT](https://github.com/bitwes/Gut) é MIT; em 30/12/2026, a tabela dele ia até o Godot 4.7, que é a versão escolhida. Com a lógica em Rust, `cargo test`, no CI, cobre a maior parte.
