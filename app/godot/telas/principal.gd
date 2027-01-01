class_name Principal
extends Control
## Cena inicial do jogo. Mostra uma tela por vez, com o topo e as abas, e sabe voltar à anterior.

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
	Tela.Nome.PERFIL: preload("res://telas/perfil.tscn"),
}
## De onde cada uma sai. Voltar passa por ela, mesmo se o próximo passo da Base a pulou.
const LISTAS: Dictionary[Tela.Nome, Tela.Nome] = {
	Tela.Nome.MISSAO: Tela.Nome.CAMPANHA,
	Tela.Nome.LICAO: Tela.Nome.ACADEMIA,
	Tela.Nome.ACADEMIA: Tela.Nome.TREINO,
}

const FOLGA_DO_TECLADO: float = 24.0

var _caminho: Array[Tela.Nome] = []
var _tela: Tela

@onready var _moldura: BoxContainer = $Moldura
@onready var _topo: Topo = $Moldura/Corpo/Topo
@onready var _telas: Control = $Moldura/Corpo/Telas
@onready var _barra: BarraDeNavegacao = $Moldura/Barra


func _ready() -> void:
	_barra.tocou.connect(abrir_aba)
	resized.connect(_ajustar_a_tela)
	_ajustar_a_tela()
	set_process(DisplayServer.has_feature(DisplayServer.FEATURE_VIRTUAL_KEYBOARD))
	abrir(Tela.Nome.INICIO)


func _process(_delta: float) -> void:
	_moldura.position.y = -_coberto_pelo_teclado()


func _unhandled_input(evento: InputEvent) -> void:
	if evento.is_action_pressed(&"ui_cancel") and voltar():
		get_viewport().set_input_as_handled()


func _notification(aviso: int) -> void:
	# O botão de voltar do Android. Na primeira tela, ele fecha o jogo.
	if aviso == NOTIFICATION_WM_GO_BACK_REQUEST and not voltar():
		get_tree().quit()


func abrir(nome: Tela.Nome) -> void:
	_por_no_caminho(nome)
	_mostrar(nome)


## Voltar de uma aba leva à Base.
func abrir_aba(nome: Tela.Nome) -> void:
	var caminho: Array[Tela.Nome] = [Tela.Nome.INICIO]
	if nome != Tela.Nome.INICIO:
		caminho.append(nome)
	if _caminho == caminho or not _tela.pode_sair():
		return
	_caminho = caminho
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


func topo() -> Topo:
	return _topo


## O botão da aba.
func aba(nome: Tela.Nome) -> Button:
	return _barra.aba(nome)


func _por_no_caminho(nome: Tela.Nome) -> void:
	if nome in LISTAS and LISTAS[nome] not in _caminho:
		_por_no_caminho(LISTAS[nome])
	_caminho.append(nome)


func _ajustar_a_tela() -> void:
	var deitada: bool = size.x > size.y
	_moldura.vertical = not deitada
	_moldura.move_child(_barra, 0 if deitada else -1)
	_barra.deitar(deitada)


## No celular, o teclado cobre a parte de baixo: a tela sobe até o campo em que se escreve aparecer.
func _coberto_pelo_teclado() -> float:
	var campo: LineEdit = get_viewport().gui_get_focus_owner() as LineEdit
	if campo == null:
		return 0.0
	var teclado: float = DisplayServer.virtual_keyboard_get_height() * size.y / get_window().size.y
	var fim_do_campo: float = campo.get_global_rect().end.y - _moldura.position.y
	return maxf(0.0, fim_do_campo + FOLGA_DO_TECLADO - (size.y - teclado)) if teclado > 0.0 else 0.0


func _ajustar_a_barra() -> void:
	_topo.visible = _tela.com_barra()
	_barra.visible = _tela.com_barra()
	var aberta: Tela.Nome = _caminho[1] if _caminho.size() > 1 else Tela.Nome.INICIO
	_barra.marcar(aberta if aberta in BarraDeNavegacao.TEXTOS else Tela.Nome.INICIO)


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
	_tela.pediu_aba.connect(abrir_aba)
	_tela.mudou_a_barra.connect(_ajustar_a_barra)
	_telas.add_child(_tela)
	_ajustar_a_barra()


## A resposta que chega no quadro da troca faria a tela antiga tomar o foco da nova, e ele
## se perderia quando ela saísse da memória.
func _desligar_do_servidor(tela_antiga: Tela) -> void:
	for ligacao: Dictionary in tela_antiga.get_incoming_connections():
		var sinal: Signal = ligacao["signal"]
		if sinal.get_object() == Servidor:
			sinal.disconnect(ligacao["callable"])
