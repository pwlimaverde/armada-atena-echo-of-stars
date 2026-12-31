extends Node
## O comum das conferências que apertam os botões do jogo: etapas, espera e capturas.
## Opções: --criar-conta=<apelido> cria a conta antes, e --capturas=<pasta>, que exige janela.

const PRAZO: int = 60_000

var _capturas: String = ""
var _apelido: String = ""
var _falhou: bool = false

@onready var _principal: Principal = $Principal


func _ready() -> void:
	for argumento: String in OS.get_cmdline_user_args():
		if argumento.begins_with("--criar-conta="):
			_apelido = argumento.trim_prefix("--criar-conta=")
		elif argumento.begins_with("--capturas="):
			_capturas = argumento.trim_prefix("--capturas=")
	await get_tree().process_frame
	if not _apelido.is_empty():
		var campo: LineEdit = _principal.tela().get_node("Margem/Coluna/Conta/Apelido")
		campo.text = _apelido
		campo.text_submitted.emit(_apelido)
	for etapa: Callable in _etapas():
		await etapa.call()
		if _falhou:
			return
		print("ETAPA %s" % etapa.get_method())
	print("FIM DA CONFERENCIA")
	get_tree().quit()


## Cada conferência diz as suas, na ordem.
func _etapas() -> Array[Callable]:
	return []


func _apertar(botao: Button) -> void:
	if not botao.is_visible_in_tree() or botao.disabled:
		_falhar("o botão %s não dá para apertar" % botao.name)
		return
	botao.grab_focus()
	for apertada: bool in [true, false]:
		var evento: InputEventAction = InputEventAction.new()
		evento.action = &"ui_accept"
		evento.pressed = apertada
		get_viewport().push_input(evento)


func _exigir(certo: bool, senao: String) -> void:
	if not certo:
		_falhar(senao)


func _esperar(pronto: Callable, o_que: String) -> void:
	var limite: int = Time.get_ticks_msec() + PRAZO
	while not _falhou and not pronto.call():
		if Time.get_ticks_msec() > limite:
			var tela: Tela = _principal.tela()
			var mostra: String = tela.call("aviso") if tela.has_method("aviso") else ""
			_falhar("não chegou: %s. A tela mostra \"%s\"" % [o_que, mostra])
			return
		await get_tree().process_frame


func _capturar(nome: String) -> void:
	if _capturas.is_empty() or _falhou:
		return
	# O foco rola a tela, e os textos novos mudam as medidas.
	for quadro: int in 3:
		await RenderingServer.frame_post_draw
	var erro: Error = get_viewport().get_texture().get_image().save_png(_capturas.path_join("%s.png" % nome))
	_exigir(erro == OK, "captura %s: %s" % [nome, error_string(erro)])


func _falhar(motivo: String) -> void:
	# Só a primeira falha interessa.
	if _falhou:
		return
	_falhou = true
	push_error("conferência falhou: " + motivo)
	get_tree().quit(1)
