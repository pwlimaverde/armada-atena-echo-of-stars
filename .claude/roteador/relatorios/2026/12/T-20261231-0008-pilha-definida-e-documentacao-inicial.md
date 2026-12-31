---
tarefa: T-20261231-0008
titulo: Pilha definida e documentação inicial
tipo: funcionalidade
situacao: concluida
inicio: 2026-12-31T01:49:38Z
fim: 2026-12-31T02:17:16Z
branch: develop
commits: [27a7ded, 7823dc8]
---

# Pilha definida e documentação inicial

## Objetivo
Arbitrar a pilha delegada por Paulo, escrever a documentação inicial e sincronizar com o Git.

## O que foi feito
- Pilha: servidor único em Rust (tokio, axum, tonic, sqlx, PostgreSQL 16); cliente Godot 4.7.2 com lógica em Rust (gdext 0.5.6); gRPC com contrato Protobuf compartilhado. WebSocket fora.
- Plano B: Godot só com GDScript e ConnectRPC. Protótipo P1 a P3 antes das tarefas S e G.
- Escritos CLAUDE.md, README.md, docs/, agentes, rules e skills.
- Correções da revisão independente aplicadas; `.claude/roteador/` saiu do Git.
- Commit 7823dc8, merge 27a7ded em develop e push para origin. Branch feature apagada.

## Resultado
- develop igual a origin/develop; main, stash e doc_dev intactos; nenhum segredo encontrado.
- Teste descartável: gRPC entre os dois workspaces passou; 50 pedidos em 7 ms (mesmo PC); renomear campo quebrou a compilação dos dois lados; biblioteca Android arm64 compilou.

## Pendências
- gdext não rodou no Godot nem em Android; TLS, Caddy, ARM, lojas e carga sem teste.
- NDK 27 gerou biblioteca de 4 KB; o Google Play exige 16 KB. Usar NDK 28 ou opções de linker.
- A conferir: limites do renderizador em godot-visual e contas de loja na L9.
- Paulo: Android para a P2, Steam para a P3, conta Google Play antes da L2 e conta de publicação na Steam antes da L6.
