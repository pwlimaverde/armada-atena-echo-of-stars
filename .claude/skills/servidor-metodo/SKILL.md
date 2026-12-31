---
name: servidor-metodo
description: Roteiro para criar ou alterar método gRPC do servidor em tonic e sqlx, com contrato Protobuf, validação, transação, moedas, repetição segura e segredo da Arena. Use em tarefas P, S, R ou L que mexam no contrato, na API ou em SQL.
---

# Método do servidor

1. **Contrato.** Parta da rota equivalente na parte 16 de `doc_dev/planejamento_inicial/docs/4_especificacao_tecnica.md` e converta pelas regras de "Comunicação" em `docs/arquitetura.md`. Escreva em `server/crates/contrato/proto/armada/v1/`. Campo ou método que não está na parte 16 é proposta para o Paulo.
2. **Compatibilidade.** Só acrescente campos. Número de campo não muda nem é reaproveitado; campo retirado vira `reserved`. O CI do PR compila `server/` e `app/rust/`.
3. **Entrada.** Confira os metadados `authorization` e `x-versao`. Campo ausente chega com valor padrão em Protobuf (0 ou vazio): valide, não suponha que veio. Os status de erro estão na tabela da arquitetura, com o código curto no metadado `erro`.
4. **Método fino.** Converta a mensagem para tipos do domínio, chame a regra e converta de volta. Regra e SQL não usam tipo gerado do Protobuf.
5. **Transação.** Se paga ou gasta, uma só:
   1. trave a linha do jogador com `SELECT ... FOR UPDATE`;
   2. se a `chave` já existe, devolva o resultado guardado;
   3. confira limite e saldo;
   4. calcule;
   5. grave o resultado, o saldo e o `movimento_moedas`.
6. **Restrição no banco.** Quando a regra couber em chave única ou `CHECK`, deixe o PostgreSQL garantir. Trate a violação como erro esperado, não como `INTERNAL`.
7. **Segredo.** Na Arena, nenhuma resposta, erro ou log anterior à luta traz nave, posição, arma ou módulo do rival. Na campanha, a frota inimiga pode aparecer.
8. **Testes** (skill `teste-rust`): caminho feliz, cada erro, sem token, recurso de outro jogador, pedido repetido e pedidos simultâneos, com um cliente tonic de verdade.

Compra: só libera o tema depois de o servidor confirmar na loja. Só existe venda de aparência.
