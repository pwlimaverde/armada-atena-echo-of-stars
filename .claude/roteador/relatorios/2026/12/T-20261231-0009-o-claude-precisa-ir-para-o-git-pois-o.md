---
tarefa: T-20261231-0009
titulo: "O .claude precisa ir para o git, pois o desenvolvimento é feito no PC e na vps,…"
tipo: operacao
situacao: concluida
inicio: 2026-12-31T02:36:02Z
fim: 2026-12-31T02:39:48Z
branch: develop
commits: [a85cfff, a7a04ff]
---

# O .claude precisa ir para o git, pois o desenvolvimento é feito no PC e na vps,…

## Objetivo
Versionar `.claude/` para o PC e a VPS compartilharem os dados, sem a chave do roteador, e preparar o início na VPS.

## O que foi feito
- `.claude/` inteira no Git: agentes, regras, skills, configuração, tarefas, decisões, sessões e relatórios.
- Fora: `.env`, travas, temporários e cache da máquina (`catalogo_sessao/`, `classificador.json`, `retencao.json`, `status.txt`).
- `.gitattributes`: LF em `.claude/` e união automática dos `.jsonl` e do `INDICE.md`.
- `CLAUDE.md`: a sessão principal só coordena; seção PC e VPS.
- `docs/vps.md` criado e ligado no README; `docs/agentes.md` atualizado.

## Resultado
- Merge a85cfff em develop, enviado. Clone novo do GitHub: 56 arquivos em `.claude`, nenhum `.env`, JSON válidos e 31 links certos.
- Varredura: nenhuma credencial nem e-mail. Há caminhos do PC com o nome de usuário e nomes de outros projetos.

## Pendências
- Nada foi testado em uma VPS; o roteador só tem pacote Linux para x86_64.
- O repositório é público: os registros também. Paulo decide se o torna privado.
- Se a VPS tiver outro sistema em produção, avaliar antes de compilar Rust nela.
- Uma máquina por vez: sem sincronizar, o roteador repete códigos de tarefa.
- Registros gravados após o último envio ficam para o próximo commit.
