# Regras do projeto Armada Atena: Echo of Stars

As regras completas estão em `CLAUDE.md` (raiz) e `docs/`. Resumo do que vale em toda sessão:

- Responder em português do Brasil, de forma direta.
- Fazer uma tarefa por conversa, pelo código (M1, P1, S3, G2), lendo o critério antes de começar.
- Não inventar regra nem número do jogo. Na dúvida, perguntar ao Paulo.
- Números do jogo ficam em `constantes.json`, gerados da referência; nunca à mão no código.
- O app nunca calcula resultado nem depende do crate `motor`, e o servidor nunca envia a formação do rival da Arena antes da luta.
- Dinheiro real só compra aparência; recusar código que venda moeda, experiência, peça ou tempo.
- Toda mudança de moeda passa por `movimento_moedas`, na mesma transação.
- No motor: f64, sem relógio, sem sorteio, sem seno ou potência.
- Pilha em `docs/arquitetura.md`, que prevalece sobre `doc_dev/`: servidor único em Rust, cliente Godot com lógica em Rust (gdext, dependente do protótipo P1 a P3) e gRPC entre os dois.
- Não acrescentar API REST, WebSocket, Redis nem serviço em Python.
- Nomes e textos em português; textos de tela ficam em `app/godot/textos`.
