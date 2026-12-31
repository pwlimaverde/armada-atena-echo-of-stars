---
name: motor-aceite
description: Compara o motor em Rust com o JavaScript de referência, evento por evento, e localiza a primeira divergência. Use nas tarefas M2 a M5, sempre que o motor mudar ou quando uma batalha der resultado diferente.
---

# Aceite do motor

## Rodar

Na raiz do repositório, com Bash (o `>` do Windows PowerShell 5 grava em UTF-16):

```sh
node doc_dev/planejamento_inicial/referencia/gerar_casos_de_teste.js 5000 > casos.jsonl
cd server && cargo test --release -p motor motor_igual_ao_javascript
```

O teste `motor_igual_ao_javascript` nasce na M4/M5. `casos.jsonl` tem cerca de 70 MB e já está no `.gitignore`. A cada mudança rodam os 200 casos; antes de cada versão e depois de mudar o motor, os 5.000.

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

3. Imprima o estado dos dois motores nesse passo. Para isso, copie o JavaScript para uma pasta temporária: `doc_dev/` não se edita.
4. Corrija o Rust. Nunca o caso, nunca com tolerância.

## Conferir os arquivos copiados

Os JSON da referência podem estar com fim de linha CRLF no Windows, e o gerador escreve LF. Compare sem o CR:

```sh
tr -d '\r' < arquivo.json | cmp - gerado.json
```
