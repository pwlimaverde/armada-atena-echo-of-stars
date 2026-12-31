---
tarefa: T-20261231-0011
titulo: "Faça melhor, se conect via ssh no servidor e deixe tudo configurado e sincroniz…"
tipo: operacao
situacao: concluida
inicio: 2026-12-31T02:45:15Z
fim: 2026-12-31T02:47:28Z
branch: feature/vps-configurada
commits: []
---

# Faça melhor, se conect via ssh no servidor e deixe tudo configurado e sincroniz…

## Objetivo
Deixar a VPS do projeto do roteador pronta para desenvolver o jogo e sincronizada com o PC.

## O que foi feito
- Inspeção só de leitura. O clone já existia, limpo e atrasado; Git, gh, Claude Code e chave do roteador já estavam configurados na máquina.
- Clone atualizado na develop por fast-forward.
- Rust 1.96.0 com rustfmt e clippy, só na pasta do projeto; o padrão da máquina não mudou.
- Plugin do roteador 0.11.0 ligado no projeto, escopo local. A chave da máquina foi mantida; nenhuma foi transferida.
- docs/vps.md corrigido com o que a prática mostrou.
- Nenhum serviço, contêiner, pacote do sistema ou firewall foi alterado.

## Resultado
- roteador validar: ok. roteador modo: on, chave presente.
- Referência em JavaScript: mesmas constantes e mesmos 100 casos no PC e na VPS.
- git pull funciona; push conferido com --dry-run.
- Nenhum .env versionado. Contêineres no ar, nenhum em estado unhealthy.

## Pendências
- Abrir uma sessão nova na VPS para o plugin carregar.
- Paulo decidir se o jogo pode ser compilado na VPS: a documentação do roteador proíbe compilar nela.
- Não testado: sessão real do Claude Code com o roteador na VPS, push real a partir dela, compilação de projeto e os passos de montagem de uma VPS nova.
