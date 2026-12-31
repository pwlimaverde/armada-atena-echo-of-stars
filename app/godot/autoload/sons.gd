extends Node
## Todo som do jogo. Os arquivos saem de `app/ferramentas/gerar_sons.js`.

const PASTA: String = "res://sons/%s.wav"
const FUNDO: StringName = &"fundo"
## Em decibéis. O que toca mais vezes na luta fica mais baixo.
const VOLUMES: Dictionary[StringName, float] = {
	&"laser": -16.0,
	&"missil": -14.0,
	&"bomba": -11.0,
	&"pulso": -14.0,
	&"dano": -18.0,
	&"conserto": -16.0,
	&"escudo": -17.0,
	&"escudo_quebrado": -11.0,
	&"queda": -8.0,
	&"destruicao": -5.0,
	&"volta": -10.0,
	&"exposta": -8.0,
	&"toque": -14.0,
	&"vitoria": -5.0,
	&"derrota": -5.0,
	&"empate": -6.0,
	FUNDO: -20.0,
}
## Tiros do mesmo instante viram um som só, em vez de um estouro.
const MILISSEGUNDOS_ENTRE_IGUAIS: int = 50
const VOZES: int = 4

var _tocadores: Dictionary[StringName, AudioStreamPlayer] = {}
var _ultimos: Dictionary[StringName, int] = {}


func _ready() -> void:
	# Muitos sons juntos não passam do limite.
	AudioServer.add_bus_effect(0, AudioEffectHardLimiter.new())
	for nome: StringName in VOLUMES:
		var tocador: AudioStreamPlayer = AudioStreamPlayer.new()
		tocador.stream = load(PASTA % nome)
		tocador.volume_db = VOLUMES[nome]
		tocador.max_polyphony = 1 if nome == FUNDO else VOZES
		add_child(tocador)
		_tocadores[nome] = tocador
	get_tree().node_added.connect(_ao_entrar_no)
	tocar(FUNDO)


func tocar(nome: StringName) -> void:
	var agora: int = Time.get_ticks_msec()
	if agora - _ultimos.get(nome, -MILISSEGUNDOS_ENTRE_IGUAIS) < MILISSEGUNDOS_ENTRE_IGUAIS:
		return
	_ultimos[nome] = agora
	_tocadores[nome].play()


func tocando(nome: StringName) -> bool:
	return _tocadores[nome].playing


## Todo botão do jogo tem o mesmo toque, sem cada tela precisar pedir.
func _ao_entrar_no(no: Node) -> void:
	if no is BaseButton:
		var botao: BaseButton = no
		var ao_apertar: Callable = tocar.bind(&"toque")
		if not botao.pressed.is_connected(ao_apertar):
			botao.pressed.connect(ao_apertar)


## O Godot só solta um som depois de a linha do áudio passar por ele. Sem a espera, fechar o
## jogo com o fundo tocando deixa erro no registro.
func _exit_tree() -> void:
	for tocador: AudioStreamPlayer in _tocadores.values():
		tocador.stop()
	OS.delay_msec(100)
