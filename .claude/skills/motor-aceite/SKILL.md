---
name: motor-aceite
description: Compara o motor em Rust com o JavaScript de referência, evento por evento, e localiza a primeira divergência. Use nas tarefas M2 a M5, sempre que o motor mudar ou quando uma batalha der resultado diferente.
---

# Aceite do motor

## Rodar

Não compile no PC nem na VPS. O job `aceite do motor (5.000 casos)` do CI gera `casos.jsonl` na raiz e roda, a cada PR:

```sh
cd server && cargo test --release --locked -p motor motor_igual_ao_javascript
```

O teste `motor_igual_ao_javascript` nasce na M4/M5, e o job só existe a partir dele: confira se rodou, e não se foi pulado. Leia a falha com `gh run view <id> --log-failed`.

Como cada volta leva minutos, o teste precisa mostrar no log tudo o que o diagnóstico pede: caso, passo, primeiro evento diferente e estado do motor nesse passo.

Para olhar um caso no JavaScript, gere os casos localmente com Bash (o `>` do Windows PowerShell 5 grava em UTF-16). `casos.jsonl` tem cerca de 70 MB e já está no `.gitignore`:

```sh
node server/crates/motor/referencia/gerar_casos_de_teste.js 5000 > casos.jsonl
```

Compare `win`, `how`, `t` e cada item de `ev`, como número e sem margem. Os casos 0 a 5 são escritos à mão e cobrem as regras raras: comece por eles.

## Quando falhar

1. Mostre o caso, o passo e o **primeiro** evento diferente. O resto é consequência.
2. Classifique:

   | Sinal | Olhe primeiro |
   | --- | --- |
   | Última casa decimal | Ordem das multiplicações, `f32`, `mul_add` |
   | Célula diferente em `m` | Fila do caminho, ordem dos vizinhos, mapa espelhado do lado B |
   | Alvo diferente em `s` | Desempate estrito e ordem de leitura, que inverte conforme `(t >> 1) % 2` |
   | Tiro fora do passo | Intervalo quebrado da Névoa: a sobra passa para o próximo tiro |
   | Dano fora de ordem | Tiros simultâneos e vizinhos da bomba |
   | Defesa ou módulo | Módulo repetido vale metade, do maior para o menor nível |

3. Compare o estado dos dois motores nesse passo: o do Rust sai no log do CI, e o do JavaScript roda local. Para isso, copie o JavaScript para uma pasta temporária: não mexa na referência versionada só para depurar.
4. Corrija o Rust. Nunca o caso, nunca com tolerância.

## Conferir os arquivos copiados

Os JSON da referência podem estar com fim de linha CRLF no Windows, e o gerador escreve LF. Compare sem o CR:

```sh
tr -d '\r' < arquivo.json | cmp - gerado.json
```
