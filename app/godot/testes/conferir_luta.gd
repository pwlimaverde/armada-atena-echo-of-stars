extends Node
## Vai da primeira tela à luta e volta, como o jogador. No caminho, assiste a lutas
## gravadas e informa a vida desenhada no fim.
##
## Uso, com o servidor mínimo no ar:
## godot --headless --path app/godot res://testes/conferir_luta.tscn -- --casos=42,7
## Opções: --capturas=<pasta>, que exige janela, e --pular, que vai direto ao fim.
## Com --token=<token>, no servidor do jogo, assiste só a um treino novo dessa conta.
## A saída vai para testes/conferir_vidas.js, que compara com o arquivo.

const PREFIXO_DA_CHAVE: String = "00000000-0000-4000-8000-"
const PRAZO_POR_LUTA: int = 300_000
const SEGUNDOS_CAPTURADOS: Array[float] = [0.5, 8.0, 16.0, 24.0, 32.0]

var _capturas: String = ""
var _pular: bool = false
var _token: String = ""
var _acabou: bool = false
var _tela: TelaDaBatalha

@onready var _principal: Principal = $Principal


func _ready() -> void:
	var casos: PackedStringArray = ["42"]
	for argumento: String in OS.get_cmdline_user_args():
		if argumento.begins_with("--casos="):
			casos = argumento.trim_prefix("--casos=").split(",")
		elif argumento.begins_with("--capturas="):
			_capturas = argumento.trim_prefix("--capturas=")
		elif argumento.begins_with("--token="):
			_token = argumento.trim_prefix("--token=")
		elif argumento == "--pular":
			_pular = true
	_conferir(casos)


func _conferir(casos: PackedStringArray) -> void:
	if tr("BATALHA_VOCE") == "BATALHA_VOCE":
		_falhar("os textos não carregaram")
		return
	if not _token.is_empty():
		await _conferir_no_servidor_do_jogo()
		return
	# Volta antes de a luta chegar e entra de novo: a resposta atrasada não pode atrapalhar.
	if not await _entrar_na_luta() or not await _sair_da_luta() or not await _entrar_na_luta():
		return
	_tela.luta_terminou.connect(func() -> void: _acabou = true)
	# A tela pede uma luta ao abrir: a primeira resposta é dela.
	if not await _esperar(func() -> bool: return _tela.leitor() != null, "a primeira luta"):
		return
	if not await _ignorar_atrasada():
		return
	for caso: String in casos:
		var chave: String = PREFIXO_DA_CHAVE + caso.lpad(12, "0")
		_acabou = false
		_tela.repetir_luta(chave)
		var chegou: Callable = func() -> bool: return _tela.leitor().chave() == chave
		if not await _esperar(chegou, "a luta %s" % caso):
			return
		if not await _assistir(caso):
			return
	if not await _sair_da_luta():
		return
	if _principal.voltar():
		_falhar("a primeira tela não tem para onde voltar")
		return
	print("FIM DA CONFERENCIA")
	get_tree().quit()


func _conferir_no_servidor_do_jogo() -> void:
	Servidor.entrar(_token)
	if not await _entrar_na_luta():
		return
	_tela.luta_terminou.connect(func() -> void: _acabou = true)
	if not await _esperar(func() -> bool: return _tela.leitor() != null, "a luta do servidor do jogo"):
		return
	if not await _assistir("servidor") or not await _sair_da_luta():
		return
	print("FIM DA CONFERENCIA")
	get_tree().quit()


## Repete a resposta e a falha da luta anterior enquanto a tela espera a nova.
func _ignorar_atrasada() -> bool:
	var antiga: LeitorDaLuta = _tela.leitor()
	_tela.pedir_luta()
	Servidor.luta_recebida.emit(antiga)
	Servidor.luta_falhou.emit(antiga.chave(), "sem_conexao", "")
	if _tela.leitor() != antiga or _tela.aviso() != tr("BATALHA_PROCURANDO"):
		_falhar("a resposta atrasada mudou a tela, que mostra: %s" % _tela.aviso())
		return false
	var chegou: Callable = func() -> bool: return _tela.leitor().chave() != antiga.chave()
	return await _esperar(chegou, "a luta nova, depois da resposta atrasada")


func _entrar_na_luta() -> bool:
	if not _principal.tela() is TelaDeInicio:
		_falhar("o jogo não abriu na primeira tela")
		return false
	await get_tree().process_frame
	if not _capturas.is_empty():
		await _capturar("inicio")
	_apertar(&"ui_accept")
	if not await _esperar(func() -> bool: return _principal.tela() is TelaDaBatalha, "a tela da batalha"):
		return false
	_tela = _principal.tela()
	return true


func _sair_da_luta() -> bool:
	await get_tree().process_frame
	_apertar(&"ui_cancel")
	return await _esperar(func() -> bool: return _principal.tela() is TelaDeInicio, "a volta à primeira tela")


func _apertar(acao: StringName) -> void:
	for apertada: bool in [true, false]:
		var evento: InputEventAction = InputEventAction.new()
		evento.action = acao
		evento.pressed = apertada
		get_viewport().push_input(evento)


func _assistir(caso: String) -> bool:
	for segundos: float in SEGUNDOS_CAPTURADOS:
		if _capturas.is_empty():
			break
		await _esperar(func() -> bool: return _acabou or _tela.campo().segundos() >= segundos, "%s s" % segundos)
		if not _acabou:
			await _capturar("%s_%04.1fs" % [caso, segundos])
	if _pular:
		_tela.leitor().pular()
	if not await _esperar(func() -> bool: return _acabou, "o fim da luta %s" % caso):
		return false
	if not _capturas.is_empty():
		await get_tree().create_timer(1.0).timeout
		await _capturar("%s_fim" % caso)

	var vidas: PackedFloat64Array = []
	for peca: Peca in _tela.campo().pecas():
		vidas.append(peca.vida_desenhada())
	for numero: int in vidas.size():
		if not _na_tela(numero, vidas[numero]):
			return false
	# Em bytes: o texto poderia arredondar a última casa.
	print("CASO %s %s" % [caso, vidas.to_byte_array().hex_encode()])
	return true


## A barra e o número da peça mostram a mesma vida que ela guardou.
func _na_tela(numero: int, vida: float) -> bool:
	var peca: Peca = _tela.campo().pecas()[numero]
	var desenho: Dictionary[String, Variant] = peca.barra_e_numero()
	var fracao: float = desenho["fracao"]
	var esperada: float = vida / _tela.leitor().vida_cheia(numero)
	var certo: bool = absf(fracao - esperada) < 0.0001 and desenho["numero"] == str(ceili(vida))
	if not certo or peca.em_campo() != (vida > 0.0):
		_falhar("peça %d com vida %s, desenhada como %s" % [numero, vida, desenho])
		return false
	return true


func _esperar(pronto: Callable, o_que: String) -> bool:
	var limite: int = Time.get_ticks_msec() + PRAZO_POR_LUTA
	while not pronto.call():
		if Time.get_ticks_msec() > limite:
			_falhar("não chegou: %s" % o_que)
			return false
		await get_tree().process_frame
	return true


func _capturar(nome: String) -> void:
	await RenderingServer.frame_post_draw
	var erro: Error = get_viewport().get_texture().get_image().save_png(_capturas.path_join(nome + ".png"))
	if erro != OK:
		_falhar("captura %s: %s" % [nome, error_string(erro)])


func _falhar(motivo: String) -> void:
	push_error("conferência falhou: " + motivo)
	get_tree().quit(1)
