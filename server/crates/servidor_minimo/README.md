# Servidor mínimo da P1

Entrega por gRPC uma luta de `casos_200.jsonl`, para provar o cliente antes do jogo. Tem uma conta de mentira, igual para todos, e não tem banco, prêmio nem motor. Será descartado depois do [protótipo de validação](../../../docs/tarefas.md#protótipo-de-validação).

**Fora da produção:** a imagem publicada compila só o crate `api`, que não depende deste. Este programa escuta apenas em `127.0.0.1`, e o endereço não é configurável. As formações são as do arquivo de teste: nenhuma é de jogador.

## Subir

| Onde | Como |
| --- | --- |
| Teste do cliente, no CI | `servidor_minimo::servir(ouvinte)` no próprio teste, com porta 0. Em `app/rust`, só como `[dev-dependencies]`, por `path` |
| CI, como programa | `cargo run --locked -p servidor_minimo`, em `server/`. A porta é 50051, ou a do primeiro argumento |
| Windows, sem compilar | `gh run download <id> -n servidor-minimo-windows`, do workflow `Biblioteca do cliente no Windows`, e abra `servidor_minimo.exe`. Com o jogo: [passo a passo](../../../app/README.md) |

## Usar

- **Endereço:** `http://127.0.0.1:50051`, em HTTP/2 sem TLS.
- **Métodos:** `Lutar`, `CriarConta` e `VerEu`, os mesmos do jogo. `CriarConta` aceita qualquer apelido e entrega sempre o mesmo token. Os outros respondem `UNIMPLEMENTED`.
- **Metadados:** só `VerEu` exige o token, em `authorization`. O cliente pode enviar `x-versao` e `authorization`, como no servidor do jogo.
- **Escolher a luta:** `chave` igual a `00000000-0000-4000-8000-` mais o número do caso com 12 dígitos, de 0 a 199. Outro UUID traz o caso 42, com 12 peças em campo e os 8 tipos de evento.
- **Recusas:** `chave_invalida` e `caso_invalido`, em `INVALID_ARGUMENT`, com o código no metadado `erro`.

A resposta é uma `Luta`, com o formato explicado no [contrato](../contrato/proto/armada/v1/jogo.proto):

- **`id`:** diferente da `chave` do pedido, como no servidor do jogo. A mesma `chave` traz o mesmo `id`.
- **`eventos`:** em colunas. O evento `i` é o item `i` de cada lista.
- **Numeração das peças:** nave-mãe e naves de `time_a`, depois as de `time_b`, sem os módulos.
- **`vidas`:** a vida cheia de cada peça, nessa numeração.
- **`numeros_a`, `numeros_b`, `momento` e `criterio_do_tempo`:** os números e a frase do resultado, de [`testes/resumos.jsonl`](testes/resumos.jsonl). A função `montar` de `testes/gerar_resumos.js` é o modelo de como o app faz a frase.

## Vida final esperada

Está em [`testes/vidas.jsonl`](testes/vidas.jsonl), uma linha por caso: `{ "id", "cheias", "finais" }`, na mesma numeração. No caso 42, a única peça viva no fim é a 6, a nave-mãe rival, com `643.4399999999999`.

O app não calcula: a vida desenhada começa em `vidas` e passa a ser o `valor` de cada `DANO`, `CONSERTO` ou `VOLTA`. Compare com `finais` sem margem.

O arquivo é gerado por `testes/gerar_vidas.js`, que confere a nave-mãe e as naves vivas com o motor de referência. O CI falha se ele estiver velho.
