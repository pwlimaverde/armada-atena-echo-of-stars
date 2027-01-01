class_name Principal
extends Control
## Cena inicial do jogo. Mostra uma tela por vez e sabe voltar à anterior.

const CENAS: Dictionary[Tela.Nome, PackedScene] = {
	Tela.Nome.INICIO: preload("res://telas/inicio.tscn"),
	Tela.Nome.BATALHA: preload("res://telas/batalha.tscn"),
	Tela.Nome.FROTA: preload("res://telas/frota.tscn"),
	Tela.Nome.EVOLUCAO: preload("res://telas/evolucao.tscn"),
	Tela.Nome.DESAFIO: preload("res://telas/desafio.tscn"),
	Tela.Nome.RESULTADO: preload("res://telas/resultado.tscn"),
	Tela.Nome.ACADEMIA: preload("res://telas/academia.tscn"),
	Tela.Nome.LICAO: preload("res://telas/licao.tscn"),
	Tela.Nome.CODIGO: preload("res://telas/codigo.tscn"),
	Tela.Nome.TREINO: preload("res://telas/treino.tscn"),
	Tela.Nome.PROVAS: preload("res://telas/provas.tscn"),
	Tela.Nome.CAMPANHA: preload("res://telas/campanha.tscn"),
	Tela.Nome.MISSAO: preload("res://telas/missao.tscn"),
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


## A tela nova fica no lugar da atual no caminho de volta.
func trocar(nome: Tela.Nome) -> void:
	_caminho[-1] = nome
	_mostrar(nome)


## Falso na primeira tela, que não tem para onde voltar.
func voltar() -> bool:
	if _caminho.size() < 2:
		return false
	if not _tela.pode_sair():
		return true
	_caminho.pop_back()
	_mostrar(_caminho[-1])
	return true


func tela() -> Tela:
	return _tela


func _mostrar(nome: Tela.Nome) -> void:
	if _tela != null:
		# Escondida já não recebe toque; só sai da memória no fim do quadro, porque o pedido pode ter vindo dela.
		_tela.hide()
		_desligar_do_servidor(_tela)
		_tela.queue_free()
	_tela = CENAS[nome].instantiate()
	_tela.pediu_tela.connect(abrir)
	_tela.pediu_voltar.connect(voltar)
	_tela.pediu_troca.connect(trocar)
	add_child(_tela)


## A resposta que chega no quadro da troca faria a tela antiga tomar o foco da nova, e ele
## se perderia quando ela saísse da memória.
func _desligar_do_servidor(tela_antiga: Tela) -> void:
	for ligacao: Dictionary in tela_antiga.get_incoming_connections():
		var sinal: Signal = ligacao["signal"]
		if sinal.get_object() == Servidor:
			sinal.disconnect(ligacao["callable"])
