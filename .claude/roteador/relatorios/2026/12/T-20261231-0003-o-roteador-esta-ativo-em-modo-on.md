---
tarefa: T-20261231-0003
titulo: "o roteador está ativo em modo on?"
tipo: pesquisa
situacao: concluida
inicio: 2026-12-31T01:16:09Z
fim: 2026-12-31T01:34:40Z
branch: feature/organizar-documentacao
commits: [e6c2566, 05ee3b2, eb077df, 63a2873, f5e7189, 7d244d3]
---

# o roteador está ativo em modo on?

## Objetivo
Saber como delegar pelo roteador e se o usuário pode continuar.

## O que foi descoberto
- Por padrão a sessão principal faz o que cabe em ~10 chamadas e só delega o grande ou isolável (README.md:108-110; roteador.rs:39-53). Não delegar não é falha do roteador.
- Não há opção "só coordenar". `direto off` só tira a resposta direta a perguntas simples (economia.rs:446-464).
- Para delegar: Agent com o especialista e o `model` do bloco (roteador.rs:1093); no modo auto o modelo não é fixado sozinho (despacho.rs:118).
- Delegação funciona: este subagente foi registrado, em Sonnet (`roteador subagentes`; meta.json).
- Sessão principal está em Sonnet; o recomendado é Opus 5.6 (config.json:59).

## Resultado
Pode continuar. 0001 e 0002 fechadas. Nada de configuração ou projeto alterado.
Para ter só coordenação:
1. Acrescentar em `.claude/roteador/regras.md`: "A sessão principal só coordena: delegue toda execução a subagente com o `model` indicado, mesmo pequena." (regra em texto, sem trava técnica)
2. `roteador.exe modo direto off`
3. `/model claude-opus-5-6` (opcional)

## Pendências
- Usuário decidir sobre os passos 1-3 (mais subagentes, mais custo: a conferir).
- config.json:12 descreve pastas antigas (motor/, servidor/, jogo/).
- Detalhes: C:/Users/pwlim/AppData/Local/Temp/claude/s/665023039026/scratchpad/delegacao-roteador.md
