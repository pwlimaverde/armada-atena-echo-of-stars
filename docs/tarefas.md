# Tarefas

A ordem, os critérios de pronto e as dependências estão na parte 19 de `doc_dev/planejamento_inicial/docs/4_especificacao_tecnica.md`. Aqui fica só o que mudou com a pilha definida em [arquitetura](arquitetura.md) e com a ordem do Paulo.

**Cada tarefa é uma [issue](https://github.com/pwlimaverde/armada-atena-echo-of-stars/issues),** com o código no título, o critério copiado da fonte e as dependências ligadas. O andamento fica só lá. As [fases são os milestones](https://github.com/pwlimaverde/armada-atena-echo-of-stars/milestones). Como trabalhar: [CONTRIBUTING.md](../CONTRIBUTING.md).

## Ordem

A ordem de trabalho fica na [#101](https://github.com/pwlimaverde/armada-atena-echo-of-stars/issues/101). Definida pelo Paulo em 31/12/2026, são três testes:

| Teste | O quê | Issue |
| --- | --- | --- |
| 1 | Motor e servidor em uma página web, pelo celular | #95 |
| 2 | O jogo no celular, em APK | #96 |
| 3 | O jogo no Windows | #97 |

**O que a ordem nova muda:**

- **S e G não esperam mais a P3.** Se o gdext reprovar no Android, o plano B refaz a borda gRPC do servidor e a parte do cliente em Rust, já prontas. Com o APK antes do Windows, a prova no Android (P2) entra no teste 2 (DEC1).
- **R1 sai da fase 6** e vem logo depois do servidor, para servir o piloto.
- **G1, G3 e G9** pedem um celular no critério, conferido no teste 2 ou na A1.
- **W1:** o piloto é um instalador manual para Windows, sem Steam por agora.
- **P3:** a Steam (critério 7) deixa de ser conferida no piloto e fica para quando o jogo for para a Steam.

| Tarefas | Fase | Onde |
| --- | --- | --- |
| M1 a M6 | Motor | `server/crates/motor`; a M1 cria também `server/Cargo.toml` |
| P1 a P3 | Protótipo de validação | `server/` e `app/` |
| S1 a S7 | Servidor | `server/crates/api` e `contrato` |
| G1 a G12 | Jogo | `app/` |
| R1 a R7, L1 a L9 | Ranking, teste e lançamento | os dois |
| D1 a D8 | CI, imagem, publicação e medidas | `.github/`, `server/` e `app/` |
| W1, W2 e A1 | Piloto Windows, ajustes e conferência no Android | os dois |
| F1 a F3 | Teste de diversão | protótipo 12 |
| DEC, PRO, N e X | Decisões, providências, negócio e ideias futuras | issues |

O teste de diversão com 5 a 10 pessoas (fase 2) continua antes da fase 4. Ele usa o protótipo 12 e pode andar junto com M e P. São as issues F1 e F2.

## Protótipo de validação

Confirma o cliente com Rust dentro do Godot antes de o resto depender dele. Uma cena com 12 peças em formas simples anima uma luta de `casos_200.jsonl`, enviada por um servidor mínimo.

| Código | Tarefa | Pronta quando | Depende de |
| --- | --- | --- | --- |
| P1 | Contrato, servidor mínimo e luta animada no Windows | Critério 5, e a vida final desenhada é a do arquivo | M1 |
| P2 | O mesmo projeto em um Android real | Critérios 1 a 4 | P1 |
| P3 | Lojas e decisão | Critérios 6 e 7, e o resultado no Histórico da arquitetura | P2 |

| Nº | Critério |
| --- | --- |
| 1 | O pacote de release arm64 abre 20 vezes seguidas sem falha |
| 2 | A luta fica em 30 quadros por segundo ou mais (RQ01) |
| 3 | O app vai para segundo plano e volta 10 vezes, reconectando sem fechar |
| 4 | O instalador tem até 150 MB (RQ03) |
| 5 | Mudar um campo do contrato quebra a compilação do servidor e do app |
| 6 | O plugin de compras do Google carrega junto com o gdext e responde, mesmo sem produto |
| 7 | No Windows, a Steam inicia e a janela dela abre sobre o jogo. Uso do app de teste 480: a conferir |

**Se falhar:**

- **1, 3 ou 6 por causa do gdext,** sem solução em 3 dias de trabalho: [plano B](arquitetura.md#plano-b).
- **2:** simplifique o visual e meça de novo. Trocar de linguagem não resolve.
- **4:** reduza o pacote e meça de novo.
- **7:** teste o GodotSteam. Não muda a escolha do cliente.

**O que se aproveita:** contrato, `cliente_nucleo`, `cliente_godot` e projeto Godot continuam. O servidor mínimo é descartado: até lá, [como subir e usar](../server/crates/servidor_minimo/README.md).

## O que muda nas outras tarefas

| Tarefa | Mudança |
| --- | --- |
| M1 | O repositório e o CI já existem. Falta o workspace em `server/`, com o crate `motor`, até um teste vazio passar no GitHub |
| S1 | `/saude` continua em HTTP; o resto é gRPC. Nada é compilado no PC, então "sobe com um comando" depende da imagem feita no CI: combine como no início da tarefa |
| S2 a S7, R e L | Onde a parte 19 fala em API ou rota, é método gRPC. "Recebe 422" segue a tabela de erros da arquitetura |
| G1 | Já nasce na P1 e na P2. Resta organizar o projeto |
| G2 | O leitor de eventos fica em `cliente_nucleo`, em Rust; a cena só anima. Parte dele vem da P1 |

## Falta do Paulo

Cada item é uma issue com a label [`pendente de aprovação`](https://github.com/pwlimaverde/armada-atena-echo-of-stars/issues?q=is%3Aissue+is%3Aopen+label%3A%22pendente+de+aprova%C3%A7%C3%A3o%22). Também falta quem testa o piloto (DEC3).

- **RQ01:** o aparelho informado é um Galaxy S24 Ultra (DEC4). A meta pede um intermediário de 2022, ainda não definido.
- **Antes de conferir o critério 7 da P3:** ter a Steam instalada, com uma conta (PRO1). A W1 não precisa dela.
- **Antes da L2:** conta de desenvolvedor do Google Play (taxa única de US$ 25), exigida pelo teste fechado.
- **Antes da L6:** conta na Steam para publicar (US$ 100 por jogo, com 30 dias entre pagar e lançar). A L7, da página na Steam, também precisa dela. A PRO3, a L6 e a L7 ficam para depois do jogo totalmente desenvolvido.
- **Na L9:** ela só depende da R1. Se vier antes da L2 e da L6, pode antecipar as duas contas: a conferir.
