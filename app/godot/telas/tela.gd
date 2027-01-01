class_name Tela
extends Control
## Base de toda tela. Ela pede a troca por sinal, e quem troca é `Principal`.

signal pediu_tela(nome: Nome)
signal pediu_voltar
## Como `pediu_tela`, mas voltar não passa mais por esta.
signal pediu_troca(nome: Nome)
## Como tocar na aba: o caminho de volta recomeça.
signal pediu_aba(nome: Nome)
## A resposta de `com_barra` mudou.
signal mudou_a_barra

## Tela nova entra aqui e em `Principal.CENAS`.
enum Nome { INICIO, BATALHA, FROTA, EVOLUCAO, DESAFIO, RESULTADO, ACADEMIA, LICAO, CODIGO, TREINO, PROVAS, CAMPANHA, MISSAO, PERFIL }

## 48 dp.
const LADO_MINIMO: float = 96.0


## Falso enquanto a tela espera uma resposta que não pode chegar em outra.
func pode_sair() -> bool:
	return true


## Falso na luta e enquanto não há conta: o topo e as abas somem.
func com_barra() -> bool:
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


## No celular, quem abre o teclado é o toque: com o foco já no campo, o toque não o abriria.
func _focar_campo(campo: LineEdit) -> void:
	if not DisplayServer.has_feature(DisplayServer.FEATURE_VIRTUAL_KEYBOARD):
		campo.grab_focus()


## Sem isto, arrastar o dedo por cima de um botão não rola a tela.
func _deixar_rolar(no: Control) -> void:
	for filho: Node in no.get_children():
		if filho is Control:
			var controle: Control = filho
			controle.mouse_filter = Control.MOUSE_FILTER_PASS
			_deixar_rolar(controle)
