---
tarefa: T-20261231-0007
titulo: "preciso fazer a configuração do projeto em relação as skills e agentes relacion…"
tipo: funcionalidade
situacao: concluida
inicio: 2026-12-31T01:37:40Z
fim: 2026-12-31T01:43:01Z
branch: feature/organizar-documentacao
commits: []
---

# preciso fazer a configuração do projeto em relação as skills e agentes relacion…

## Objetivo
Configurar agentes, skills e regras do Claude Code para o jogo, aproveitando roteador-claude, smart-agent-config e Claude Code Game Studios (CCGS).

## O que foi feito
- 4 agentes em `.claude/agents`: motor-rust, servidor-rust, jogo-godot, revisor.
- 2 regras por pasta em `.claude/rules`: rust, godot.
- 7 skills em `.claude/skills`: tarefa-do-jogo, motor-aceite, mudar-numero, teste-rust, servidor-rota, godot-testar, godot-visual.
- `docs/agentes.md` e `docs/licencas-de-terceiros.md` (MIT do CCGS).
- `CLAUDE.md` e `README.md` apontam para os agentes; `.gitignore` versiona só agents, rules e skills de `.claude/`.
- `.claude/roteador/config.json`: descrição corrigida para server/, app/ e doc_dev/planejamento_inicial.

## Resultado
Frontmatter e links válidos; `doc_dev/` e o stash intactos; sem commit. CCGS não instalado: só trechos adaptados. Conflitos: GDExtension e o pacote já constam como recusados (arquivo 3 de doc_dev, parte 10); combate por turnos contraria a batalha automática.

## Pendências
- Paulo decide: bloqueio de edição em `doc_dev/`; hook de `cargo fmt`; biblioteca de testes do Godot; onde mora a referência alterada após mudança de número.
- Não testado: carga dos agentes e skills em sessão nova; comandos de Rust e Godot (ainda não há código).
- Commit aguarda pedido.
