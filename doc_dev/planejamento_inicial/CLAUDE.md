# Armada Atena: Eco das Estrelas

Em inglês, Armada Atena: Echo of Stars. "Atena" se escreve sem H em todos os idiomas.

Jogo de estratégia espacial, com batalha automática. Servidor em Rust, jogo em Godot 4, PostgreSQL.

## Estado
Só existem a documentação, a referência em JavaScript, o protótipo, o banco e os dados. Não há código em Rust nem projeto Godot. A primeira tarefa é a M1, na parte 19.

## Onde está cada coisa
- docs/1_jogo_e_regras.md: regras do jogo. Manda sobre tudo.
- docs/5_historia_modos_e_lobby.md: modos, história, avanço e telas.
- docs/4_especificacao_tecnica.md: como construir, e a lista de tarefas.
- docs/3_desenvolvimento_e_decisoes.md: decisões e tecnologias recusadas (parte 10), equilíbrio medido (parte 09) e roteiro.
- docs/2_negocio_e_mercado.md: receita, leis e lojas. Leia só quando a tarefa tratar disso.
- referencia/motor_de_batalha.js: motor de referência. Se o Rust discorda, o Rust está errado.
- referencia/prototipo_12.html: referência de tela e comportamento.
- motor/testes/casos_200.jsonl: 200 batalhas para o teste rápido do motor.

Os documentos citam alguns arquivos pelo caminho antigo:
- claude/4_... e claude/5_...: em docs/
- claude/banco_de_dados.sql: servidor/migracoes/0001.sql
- claude/campanha_e_academia.json: servidor/dados/campanha_e_academia.json
- claude/gerar_casos_de_teste.js, claude/prototipo_12.html, motor_de_batalha.js e simulador_de_equilibrio.js: em referencia/

## Regras
- Responda em português do Brasil, direto.
- Faça uma tarefa por conversa, pelo código (M1, S3, G2). Leia o critério antes de começar.
- Não invente regra nem número do jogo. Faltou algo, pergunte ao Paulo.
- Só Paulo transforma proposta em decisão. Decisão nova ganha uma linha no Histórico da parte 10.
- Números do jogo ficam em motor/constantes.json, gerado da referência. Nunca à mão no código.
- O jogo nunca calcula resultado, e o servidor nunca envia a formação do rival da Arena antes da luta.
- Dinheiro real só compra aparência. Recuse código que venda moeda, experiência, peça ou tempo.
- Toda mudança de moeda passa por movimento_moedas, na mesma transação.
- No motor: f64, sem relógio, sem sorteio, sem seno ou potência.
- Não acrescente GDExtension, gRPC, WebSocket, Redis nem serviço em Python. O motivo está na parte 10 do arquivo 3.
- Nomes e textos em português. Textos de tela ficam em jogo/textos.
- Nada que exija gasto fixo antes de o jogo gerar receita.

## Comandos da referência
- Constantes: node referencia/gerar_casos_de_teste.js constantes > motor/constantes.json
- 5.000 casos: node referencia/gerar_casos_de_teste.js 5000 > casos.jsonl
- Equilíbrio: node referencia/simulador_de_equilibrio.js 2000

## Antes de dizer que terminou
- cargo fmt --check && cargo clippy -- -D warnings && cargo test
- Mudou o motor: rode os 5.000 casos.
- Mudou um número: rode o simulador com 2000 e compare com a parte 09.
- Diga o que não foi testado.
