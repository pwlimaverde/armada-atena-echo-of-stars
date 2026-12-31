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
| `docs/` | Documentação de desenvolvimento |
| `doc_dev/` | Especificações iniciais, **somente referência: não editar e não pôr código** |

Ainda não há código em Rust nem projeto Godot. A primeira tarefa é a M1; depois, a P1 (`docs/tarefas.md`).

**Em conflito:** sobre pilha, comunicação e estrutura, vale `docs/arquitetura.md`; sobre regras e números do jogo, vale `doc_dev/`. Onde `doc_dev/` diz `motor/` ou `servidor/`, entenda `server/`; onde diz `jogo/`, entenda `app/godot/`; onde traz rota REST `/v1`, entenda o método gRPC equivalente.

## Regras
- Responda em português do Brasil, direto. Nomes e textos do projeto em português; textos de tela ficam em `app/godot/textos`.
- Faça uma tarefa por conversa, pelo código (M1, P1, S3, G2). Leia o critério antes de começar.
- Não invente regra nem número do jogo. Faltou algo, pergunte ao Paulo.
- Só Paulo transforma proposta em decisão. Decisão nova ganha uma linha no Histórico de `docs/arquitetura.md`.
- Números do jogo ficam em `constantes.json`, gerado da referência. Nunca à mão no código.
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
node doc_dev/planejamento_inicial/referencia/gerar_casos_de_teste.js constantes      # números do motor
node doc_dev/planejamento_inicial/referencia/gerar_casos_de_teste.js 5000 > casos.jsonl   # aceite; não versionar
node doc_dev/planejamento_inicial/referencia/simulador_de_equilibrio.js 2000         # equilíbrio
```

## Rust (dentro de `server/` a partir da M1 e de `app/rust/` a partir da P1)

```sh
cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test
cargo test <nome_do_teste>                                  # um teste só
```

Mudou o contrato: rode nos dois workspaces.

## Git Flow
`main` (versões com tag) e `develop` (integração). Trabalho em `feature/*` a partir de `develop`; `release/*` vai para `main` e `develop`; `hotfix/*` sai de `main`.

## Sessão principal
- A sessão principal só coordena: decide, confere e responde. Toda execução vai para um subagente, novo ou já aberto, com o `model` indicado pelo roteador.
- Se não estiver claro que a sessão é de coordenação, pergunte ao Paulo.

## PC e VPS
`.claude/` é versionada e compartilhada; ficam fora os arquivos `.env` e os registros do roteador (tarefas, decisões, sessões, execuções e relatórios), que são de cada máquina. O repositório é público: não escreva segredo nem dado de outro projeto em mensagem ou relatório. Rotina de sincronização: `docs/vps.md`.

## Agentes e skills
Quem faz cada tarefa e com qual roteiro: `docs/agentes.md`. Para começar, `/tarefa-do-jogo M1`.

## Antes de dizer que terminou
- Os comandos de Rust passam.
- Mudou o motor: rode os 5.000 casos.
- Mudou um número: rode o simulador com 2000 e compare com a parte 09.
- Diga o que não foi testado.
