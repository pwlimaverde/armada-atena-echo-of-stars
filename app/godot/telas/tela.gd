class_name Tela
extends Control
## Base de toda tela. Ela pede a troca por sinal, e quem troca é `Principal`.

signal pediu_tela(nome: Nome)
signal pediu_voltar
## Como `pediu_tela`, mas voltar não passa mais por esta.
signal pediu_troca(nome: Nome)

## Tela nova entra aqui e em `Principal.CENAS`.
enum Nome { INICIO, BATALHA, FROTA, EVOLUCAO, DESAFIO, RESULTADO, ACADEMIA, LICAO, CODIGO, TREINO, PROVAS, CAMPANHA, MISSAO }

## 48 dp.
const LADO_MINIMO: float = 96.0


## Falso enquanto a tela espera uma resposta que não pode chegar em outra.
func pode_sair() -> bool:
	return true


## A frase do servidor ou, sem ela, a do app para o código.
func _texto_da_falha(codigo: String, mensagem: String) -> String:
	return mensagem if not mensagem.is_empty() else tr("ERRO_" + codigo.to_upper())


func _nome(peca: String) -> String:
	return tr("PECA_" + peca.to_upper())


func _novo_botao(pai: Node, minimo: Vector2, ao_apertar: Callable) -> Button:
	var botao: Button = Button.new()
	botao.auto_translate_mode = Node.AUTO_TRANSLATE_MODE_DISABLED
	botao.custom_minimum_size = minimo
	botao.pressed.connect(ao_apertar)
	pai.add_child(botao)
	return botao


## Sem isto, arrastar o dedo por cima de um botão não rola a tela.
func _deixar_rolar(no: Control) -> void:
	for filho: Node in no.get_children():
		if filho is Control:
			var controle: Control = filho
			controle.mouse_filter = Control.MOUSE_FILTER_PASS
			_deixar_rolar(controle)
