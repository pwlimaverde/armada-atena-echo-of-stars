# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

# Armada Atena: Eco das Estrelas

Em inglês, Armada Atena: Echo of Stars. "Atena" se escreve sem H em todos os idiomas. Jogo de estratégia espacial com batalha automática, para Windows (Steam) e Android (Google Play), com um único servidor em Rust.

## Estrutura

Monólito em um repositório, com duas pastas de código:

| Pasta | Conteúdo |
| --- | --- |
| `server/` | Workspace Rust: `motor`, `contrato` (Protobuf, usado também pelo app) e `api` |
| `app/rust/` | Workspace Rust do cliente: `cliente_nucleo` (sem Godot) e `cliente_godot` (gdext) |
| `app/godot/` | Projeto Godot: cenas, shaders, sons e GDScript de apresentação |
| `docs/` | Documentação do que foi implementado |
| `doc_dev/` | Padrões e planejamento de desenvolvimento, sem código. `doc_dev/planejamento_inicial/` são as especificações iniciais: **somente referência, não editar** |

**Norma de trabalho:** [`doc_dev/padrao_de_desenvolvimento.md`](doc_dev/padrao_de_desenvolvimento.md). Leia antes de criar issue (inclusive por linha de comando), branch ou PR.

Existem os workspaces de `server/` e `app/rust/` e o projeto Godot, com a luta em formas simples ([como abrir](app/README.md)). As tarefas são as [issues](https://github.com/pwlimaverde/armada-atena-echo-of-stars/issues) do GitHub; a ordem está na issue #101, e o que mudou nas tarefas, em `docs/tarefas.md`.

**Em conflito:** sobre pilha, comunicação e estrutura, vale `docs/arquitetura.md`; sobre regras do jogo, vale `doc_dev/planejamento_inicial/`; sobre os números da batalha, a referência em `server/crates/motor/referencia/`. Onde `doc_dev/` diz `motor/` ou `servidor/`, entenda `server/`; onde diz `jogo/`, entenda `app/godot/`; onde traz rota REST `/v1`, entenda o método gRPC equivalente.

## Regras
- Responda em português do Brasil, direto. Nomes e textos do projeto em português; textos de tela ficam em `app/godot/textos`.
- Faça uma tarefa por conversa, pelo código (M1, P1, S3, G2). Leia o critério na issue antes de começar.
- **Tarefa é issue, entrega é PR.** O passo a passo está em `CONTRIBUTING.md`, igual no PC e na VPS.
- **Não compile Rust no PC nem na VPS:** nada de `cargo build`, `check`, `clippy`, `test` ou `run`. Quem verifica é o CI.
- Não invente regra nem número do jogo. Faltou algo, pergunte ao Paulo.
- Só Paulo transforma proposta em decisão. Decisão nova ganha uma linha no Histórico de `docs/arquitetura.md`.
- Números do jogo ficam em `constantes.json`, gerado da referência. Nunca à mão no código. Regras de conta que não saem do motor ficam em `server/crates/api/regras.json`.
- O app nunca calcula resultado e nunca depende do crate `motor`. O servidor nunca envia a formação do rival da Arena antes da luta.
- Dinheiro real só compra aparência. Recuse código que venda moeda, experiência, peça ou tempo.
- Toda mudança de moeda passa por `movimento_moedas`, na mesma transação.
- No motor: `f64`, sem relógio, sem sorteio, sem seno ou potência, sem rede nem banco.
- No cliente, lógica em Rust; GDScript só para animação, telas e o plugin de compras do Google.
- App e servidor falam gRPC, pelo contrato em `server/crates/contrato`. Não crie API REST nem WebSocket.
- Não acrescente Redis nem serviço em Python.
- Nada que exija gasto fixo antes de o jogo gerar receita.

## Referência (Node.js, na raiz)

```sh
node server/crates/motor/referencia/gerar_casos_de_teste.js constantes      # números do motor
node server/crates/motor/referencia/gerar_casos_de_teste.js 5000 > casos.jsonl   # aceite; não versionar
node server/crates/motor/referencia/simulador_de_equilibrio.js 2000         # equilíbrio
```

## Rust (dentro de `server/` a partir da M1 e de `app/rust/` a partir da P1)

```sh
# Local: não compilam
cargo fmt
cargo generate-lockfile          # cria o Cargo.lock; o CI falha sem ele

# Verificação, com o PR aberto (rascunho serve)
gh pr checks --watch
gh run view <id> --log-failed
```

O CI roda formatação, clippy e testes dos dois workspaces, sempre.

## Git Flow
`main` (versões com tag) e `develop` (integração). `develop` é a padrão, e as duas só recebem PR com o CI verde. Trabalho em `feature/<número da issue>-<código>-<assunto>` a partir de `develop`; `release/*` e `hotfix/*` só quando houver versão pública. O agente faz o merge com critério provado, CI verde e revisor onde exigido; tag, versão e publicação, só o Paulo.

## Sessão principal
- A sessão principal só coordena: decide, confere e responde. Toda execução vai para um subagente, novo ou já aberto, com o `model` indicado pelo roteador.
- Se não estiver claro que a sessão é de coordenação, pergunte ao Paulo.

## PC e VPS
`.claude/` é versionada e compartilhada; ficam fora os arquivos `.env` e os registros do roteador (tarefas, decisões, sessões, execuções e relatórios), que são de cada máquina. O repositório é público: não escreva segredo, dado pessoal, detalhe da VPS nem dado de outro projeto em issue, PR, commit, mensagem ou relatório. Rotina de sincronização: `docs/vps.md`.

## Agentes e skills
Quem faz cada tarefa e com qual roteiro: `docs/agentes.md`. Para começar, `/tarefa-do-jogo M1`.

## Antes de dizer que terminou
- O CI do PR está verde no último commit (`gh pr checks`).
- Mudou o motor: o job `aceite do motor` rodou os 5.000 casos.
- Mudou um número: rode o simulador com 2000 e compare com a parte 09.
- Diga o que não foi testado.
