class_name Tela
extends Control
## Base de toda tela. Ela pede a troca por sinal, e quem troca é `Principal`.

signal pediu_tela(nome: Nome)
signal pediu_voltar

## Tela nova entra aqui e em `Principal.CENAS`.
enum Nome { INICIO, BATALHA }
