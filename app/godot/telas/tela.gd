class_name Tela
extends Control
## Base de toda tela. Ela pede a troca por sinal, e quem troca é `Principal`.

signal pediu_tela(nome: Nome)
signal pediu_voltar

## Tela nova entra aqui e em `Principal.CENAS`.
enum Nome { INICIO, BATALHA, FROTA }


## A frase do servidor ou, sem ela, a do app para o código.
func _texto_da_falha(codigo: String, mensagem: String) -> String:
	return mensagem if not mensagem.is_empty() else tr("ERRO_" + codigo.to_upper())
