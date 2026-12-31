extends Node
## Assiste a lutas gravadas na tela de verdade e informa a vida desenhada no fim.
##
## Uso, com o servidor mínimo no ar:
## godot --headless --path app/godot res://testes/conferir_luta.tscn -- --casos=42,7
## Opções: --capturas=<pasta>, que exige janela, e --pular, que vai direto ao fim.
## A saída vai para testes/conferir_vidas.js, que compara com o arquivo.

const PREFIXO_DA_CHAVE: String = "00000000-0000-4000-8000-"
const PRAZO_POR_LUTA: int = 300_000
const SEGUNDOS_CAPTURADOS: Array[float] = [0.5, 8.0, 16.0, 24.0, 32.0]

var _capturas: String = ""
var _pular: bool = false
var _acabou: bool = false

@onready var _tela: TelaDaBatalha = $Batalha


func _ready() -> void:
	var casos: PackedStringArray = ["42"]
	for argumento: String in OS.get_cmdline_user_args():
		if argumento.begins_with("--casos="):
			casos = argumento.trim_prefix("--casos=").split(",")
		elif argumento.begins_with("--capturas="):
			_capturas = argumento.trim_prefix("--capturas=")
		elif argumento == "--pular":
			_pular = true
	_tela.luta_terminou.connect(func() -> void: _acabou = true)
	_conferir(casos)


func _conferir(casos: PackedStringArray) -> void:
	if tr("BATALHA_VOCE") == "BATALHA_VOCE":
		_falhar("os textos não carregaram")
		return
	# A tela pede uma luta ao abrir: a primeira resposta é dela.
	if not await _esperar(func() -> bool: return _tela.leitor() != null, "a primeira luta"):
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
	print("FIM DA CONFERENCIA")
	get_tree().quit()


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
