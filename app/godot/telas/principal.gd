class_name Principal
extends Control
## Cena inicial do jogo. Mostra uma tela por vez e sabe voltar à anterior.

const CENAS: Dictionary[Tela.Nome, PackedScene] = {
	Tela.Nome.INICIO: preload("res://telas/inicio.tscn"),
	Tela.Nome.BATALHA: preload("res://telas/batalha.tscn"),
	Tela.Nome.FROTA: preload("res://telas/frota.tscn"),
	Tela.Nome.EVOLUCAO: preload("res://telas/evolucao.tscn"),
}

var _caminho: Array[Tela.Nome] = []
var _tela: Tela


func _ready() -> void:
	abrir(Tela.Nome.INICIO)


func _unhandled_input(evento: InputEvent) -> void:
	if evento.is_action_pressed(&"ui_cancel") and voltar():
		get_viewport().set_input_as_handled()


func _notification(aviso: int) -> void:
	# O botão de voltar do Android. Na primeira tela, ele fecha o jogo.
	if aviso == NOTIFICATION_WM_GO_BACK_REQUEST and not voltar():
		get_tree().quit()


func abrir(nome: Tela.Nome) -> void:
	_caminho.append(nome)
	_mostrar(nome)


## Falso na primeira tela, que não tem para onde voltar.
func voltar() -> bool:
	if _caminho.size() < 2:
		return false
	_caminho.pop_back()
	_mostrar(_caminho[-1])
	return true


func tela() -> Tela:
	return _tela


func _mostrar(nome: Tela.Nome) -> void:
	if _tela != null:
		# Escondida já não recebe toque; só sai da memória no fim do quadro, porque o pedido pode ter vindo dela.
		_tela.hide()
		_tela.queue_free()
	_tela = CENAS[nome].instantiate()
	_tela.pediu_tela.connect(abrir)
	_tela.pediu_voltar.connect(voltar)
	add_child(_tela)
