---
name: teste-rust
description: Padrão de testes em Rust do servidor, do motor e do núcleo do cliente, com unitários, integração com PostgreSQL temporário, concorrência e nomes em português. Use ao escrever ou revisar testes em server/ ou app/rust/.
---

# Testes em Rust

Um teste bom é determinístico, independente, rápido e legível. Ele roda no CI do PR, nunca no PC nem na VPS: a mensagem de falha precisa bastar para entender o erro pelo log.

| Tipo | Onde | Para quê |
| --- | --- | --- |
| Unitário | No próprio arquivo, em `#[cfg(test)] mod testes` | Regra pura, conversão, validação, leitor de eventos |
| Integração | `tests/`, um arquivo por assunto | Método gRPC, banco e fluxo completo |
| Aceite do motor | Skill `motor-aceite` | Rust igual ao JavaScript |

## Escrever

- Nome em português que diz o comportamento: `decima_primeira_luta_do_dia_nao_paga`.
- Preparar, agir, conferir. Uma ação por teste, salvo quando o objeto é o fluxo.
- `assert_eq!` em vez de `assert!(a == b)`. No erro, confira o status gRPC **e** o metadado `erro`.
- Confira também o que **não** aconteceu: saldo igual, linha não criada, formação ausente da resposta.
- Defeito corrigido ganha um teste que falha sem a correção.
- `unwrap` e `expect` são livres só em teste.

## Isolar

- O Cargo roda testes em paralelo: cada um com seu banco ou esquema, sem depender de ordem.
- Banco real e temporário, com as migrações aplicadas. Não simule o PostgreSQL: as restrições dele são parte da regra.
- Nada de `sleep` para esperar estado, nem de rede externa. Loja é trocada por uma resposta falsa.
- Data e hora entram por parâmetro. O dia vira à meia-noite de Brasília: teste os dois lados.

## Concorrência

Moeda, prêmio e compra pedem um teste com pedidos simultâneos de verdade. Confira que só um foi pago e que a soma de `movimento_moedas` bate com o saldo.

## O que precisa existir

A tabela "Testes" da parte 18 de `doc_dev/planejamento_inicial/docs/4_especificacao_tecnica.md` lista os casos por camada.
