# Armada Atena: Eco das Estrelas

Tudo o que foi definido no planejamento, na estrutura da parte 14, pronto para o Claude Code.

## Como começar

1. Extraia o zip e abra um terminal dentro da pasta `armada-atena`.
2. Rode `git init` e faça o primeiro commit.
3. Abra o Claude Code nessa pasta. Ele lê o `CLAUDE.md` sozinho.
4. Peça: "Faça a tarefa M1 da parte 19 de docs/4_especificacao_tecnica.md."

Depois, uma tarefa por conversa, na ordem da parte 19: M1 a M6, S1 a S7, G1 a G12.

## O que instalar

| Ferramenta | Quando |
| --- | --- |
| Git e Node.js | Agora, para a referência em JavaScript |
| Rust | Agora, para o motor |
| PostgreSQL 16 | Na fase 4, o servidor |
| Godot 4 | Na fase 5, o jogo |

## O que tem em cada pasta

| Pasta | Conteúdo |
| --- | --- |
| `docs/` | Os 5 documentos, partes 01 a 24 |
| `referencia/` | Motor oficial, simulador, gerador de casos e protótipo 12 |
| `motor/` | Números do jogo e 200 batalhas de teste. O código em Rust entra aqui |
| `servidor/` | Banco de dados e conteúdo da campanha. A API entra aqui |
| `jogo/` | Vazia. O projeto Godot entra aqui |

Para jogar o protótipo, abra `referencia/prototipo_12.html` no navegador. Ele precisa de internet para o 3D.

## Antes da fase 4

O motor (fase 3) pode começar já. Antes do servidor, teste o protótipo com 5 a 10 pessoas: o roteiro está na parte 11.
