Closes #

## O que mudou

## Prova do critério

<!-- Para cada item de "Pronta quando" da issue: o teste, o job do CI ou o que dá para ver. -->

## Não testado

## Conferência

- [ ] O critério da issue foi cumprido, e o CI está verde
- [ ] Nenhuma regra nem número do jogo foi inventado; número vem de `constantes.json` gerado
- [ ] `docs/` foi atualizado, ou não precisava
- [ ] Sem segredo, dado pessoal nem detalhe da VPS

Se a mudança toca o assunto (apague o que não se aplica):

- [ ] **Motor:** `f64`, sem relógio, sorteio, seno ou potência; aceite de 5.000 casos verde
- [ ] **Arena:** nada do rival sai do servidor antes da luta decidida
- [ ] **Moedas:** toda mudança passa por `movimento_moedas`, na mesma transação
- [ ] **Compras:** só aparência
- [ ] **App:** não calcula resultado nem depende de `motor`; texto de tela em `app/godot/textos`
- [ ] **Motor, moeda, Arena, conta ou compra:** passou pelo `revisor`
