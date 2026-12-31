extends Node
## Vai da primeira tela à luta e volta, como o jogador. No caminho, assiste a lutas
## gravadas, confere o desenho de cada evento e informa a vida desenhada no fim.
##
## Uso, com o servidor mínimo no ar:
## godot --headless --path app/godot res://testes/conferir_luta.tscn -- --casos=42,7
## Opções: --capturas=<pasta>, que exige janela, e --pular, que aperta o botão de pular.
## No servidor do jogo, as três etapas da conta, uma por vez, cada uma abrindo o jogo de novo:
## --criar-conta=<apelido> cria a conta pela tela e sai;
## --sem-rede=<arquivo> começa sem servidor, espera o arquivo aparecer e tenta de novo;
## --treinar=<apelido> assiste a um treino novo da conta que ficou no aparelho.
## A saída vai para testes/conferir_vidas.js, que compara vidas e eventos com o arquivo.

const PREFIXO_DA_CHAVE: String = "00000000-0000-4000-8000-"
const PRAZO_POR_LUTA: int = 300_000
## Na luta 42: defletor que estilhaça (3,4), queda (5,2), volta (8,2), destruição (10,7)
## e nave-mãe exposta, a do jogador (30,5) e a rival (34,8).
const SEGUNDOS_CAPTURADOS: Array[float] = [0.5, 3.5, 5.4, 8.0, 8.4, 10.9, 16.0, 24.0, 30.8, 35.0]
## Quanto dura o último avanço de uma nave, com folga.
const SEGUNDOS_DO_REPOUSO: float = 1.0

var _capturas: String = ""
var _pular: bool = false
var _criar_conta: String = ""
var _sem_rede: String = ""
var _treinar: String = ""
var _chave_que_falhou: String = ""
var _acabou: bool = false
var _tela: TelaDaBatalha
var _observada: LeitorDaLuta
## Quantos eventos de cada tipo chegaram e foram desenhados.
var _desenhados: Dictionary[String, int] = {}
## Aonde cada peça foi mandada por último, em quadrantes.
var _lugares: Dictionary[int, Vector3] = {}
var _erro: String = ""
## Quadros da luta vistos, e os que tinham uma placa cobrindo outra ou fora da área.
var _quadros: int = 0
var _quadros_ruins: int = 0
var _conferiu_controles: bool = false
var _entrou: bool = false

@onready var _principal: Principal = $Principal


func _ready() -> void:
	var casos: PackedStringArray = ["42"]
	for argumento: String in OS.get_cmdline_user_args():
		if argumento.begins_with("--casos="):
			casos = argumento.trim_prefix("--casos=").split(",")
		elif argumento.begins_with("--capturas="):
			_capturas = argumento.trim_prefix("--capturas=")
		elif argumento.begins_with("--criar-conta="):
			_criar_conta = argumento.trim_prefix("--criar-conta=")
		elif argumento.begins_with("--sem-rede="):
			_sem_rede = argumento.trim_prefix("--sem-rede=")
		elif argumento.begins_with("--treinar="):
			_treinar = argumento.trim_prefix("--treinar=")
		elif argumento == "--pular":
			_pular = true
	_conferir(casos)


## Os filhos ainda não andaram: confere o quadro que acabou de ser mostrado.
func _process(_delta: float) -> void:
	if not is_instance_valid(_tela) or _tela.leitor() != _observada or _observada == null:
		return
	var campo: Campo = _tela.campo()
	if not campo.is_processing():
		return
	_quadros += 1
	var placas: Array[Rect2] = []
	for peca: Peca in campo.pecas():
		if peca.em_campo():
			var tamanho: Vector2 = peca.tamanho_da_placa()
			var centro: Vector2 = _na_camera(peca.centro_da_placa())
			# Um pixel de folga, para a conta de ida e volta.
			placas.append(Rect2(centro - tamanho / 2.0, tamanho).grow(-1.0))
	for numero: int in placas.size():
		var cobre: Callable = func(outra: Rect2) -> bool: return placas[numero].intersects(outra)
		if not campo.area.encloses(placas[numero]) or placas.slice(numero + 1).any(cobre):
			_quadros_ruins += 1
			return


func _na_camera(lugar: Vector3) -> Vector2:
	return (_tela.campo().get_node("Camera") as Camera3D).unproject_position(lugar)


func _conferir(casos: PackedStringArray) -> void:
	if tr("BATALHA_VOCE") == "BATALHA_VOCE":
		_falhar("os textos não carregaram")
		return
	var no_servidor_do_jogo: bool = not (_criar_conta + _sem_rede + _treinar).is_empty()
	if no_servidor_do_jogo:
		if await _conferir_no_servidor_do_jogo():
			print("FIM DA CONFERENCIA")
			get_tree().quit()
		return
	if not Servidor.tem_conta() and not await _criar_pela_tela("Luta gravada"):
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


func _conferir_no_servidor_do_jogo() -> bool:
	if not _criar_conta.is_empty():
		# O servidor recusa, a tela mostra a frase dele, e dá para corrigir.
		return await _apelido_recusado("!") and await _criar_pela_tela(_criar_conta)
	if not Servidor.tem_conta():
		_falhar("a conta não ficou no aparelho")
		return false
	if not _sem_rede.is_empty():
		return await _tentar_de_novo()
	if not await _saudou(_treinar) or not await _entrar_na_luta():
		return false
	return await _assistir_ao_treino()


func _assistir_ao_treino() -> bool:
	_tela.luta_terminou.connect(func() -> void: _acabou = true)
	if not await _esperar(func() -> bool: return _tela.leitor() != null, "a luta do servidor do jogo"):
		return false
	return await _assistir("servidor") and await _sair_da_luta()


## Sem servidor, as duas telas avisam. Quando ele volta, o botão busca a luta da mesma chave.
func _tentar_de_novo() -> bool:
	var inicio: TelaDeInicio = _principal.tela()
	var tentar: Button = inicio.get_node("Margem/Coluna/Tentar")
	if not await _esperar(tentar.is_visible_in_tree, "o aviso na primeira tela"):
		return false
	if inicio.aviso() != tr("ERRO_SEM_CONEXAO"):
		_falhar("sem servidor, a primeira tela mostra: %s" % inicio.aviso())
		return false
	Servidor.luta_falhou.connect(func(chave: String, _codigo: String, _frase: String) -> void: _chave_que_falhou = chave)
	if not await _entrar_na_luta():
		return false
	var lutar: Button = _tela.get_node("Margem/Coluna/Botoes/Lutar")
	if not await _esperar(lutar.is_visible_in_tree, "o botão de tentar de novo"):
		return false
	if _tela.aviso() != tr("ERRO_SEM_CONEXAO") or lutar.text != tr("BATALHA_TENTAR_DE_NOVO") or _chave_que_falhou.is_empty():
		_falhar("sem servidor, a luta mostra: %s" % _tela.aviso())
		return false
	print("SEM REDE")
	if not await _esperar(func() -> bool: return FileAccess.file_exists(_sem_rede), "o servidor voltar"):
		return false
	_apertar_botao(lutar)
	if not await _assistir_ao_treino():
		return false
	if _observada.chave() != _chave_que_falhou:
		_falhar("tentar de novo pediu outra luta")
		return false
	print("MESMA CHAVE")
	return true


## Cria a conta como o jogador: escreve o nome e confirma no campo.
func _criar_pela_tela(apelido: String) -> bool:
	await get_tree().process_frame
	var inicio: TelaDeInicio = _principal.tela()
	var lutar: Button = inicio.get_node("Margem/Coluna/Botoes/Lutar")
	if lutar.visible:
		_falhar("sem conta, a primeira tela já deixa lutar")
		return false
	if not _capturas.is_empty():
		await _capturar("conta")
	_escrever(apelido)
	if not await _esperar(lutar.is_visible_in_tree, "a conta nova"):
		return false
	return await _saudou(apelido)


func _apelido_recusado(apelido: String) -> bool:
	await get_tree().process_frame
	var inicio: TelaDeInicio = _principal.tela()
	var criar: Button = inicio.get_node("Margem/Coluna/Conta/Criar")
	_escrever(apelido)
	if not criar.disabled:
		_falhar("dá para pedir duas contas ao mesmo tempo")
		return false
	if not await _esperar(func() -> bool: return not criar.disabled, "a recusa do nome"):
		return false
	print("RECUSA %s" % inicio.aviso())
	if Servidor.tem_conta() or not inicio.aviso().begins_with("Use de 3 a 16"):
		_falhar("o nome recusado mostra: %s" % inicio.aviso())
		return false
	return true


func _escrever(apelido: String) -> void:
	var campo: LineEdit = _principal.tela().get_node("Margem/Coluna/Conta/Apelido")
	campo.text = apelido
	campo.text_submitted.emit(apelido)


## O nome vem do servidor, que reconheceu o token guardado.
func _saudou(apelido: String) -> bool:
	var inicio: TelaDeInicio = _principal.tela()
	var nome: String = tr("INICIO_COMANDANTE") % apelido
	return await _esperar(func() -> bool: return inicio.comandante() == nome, "o nome %s na tela" % apelido)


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
	var lutar: Button = _principal.tela().get_node("Margem/Coluna/Botoes/Lutar")
	# Em uma janela do Windows, a marca do foco já faltou nas capturas, sem causa conhecida.
	print("FOCO em %s, no botão: %s, com marca: %s" % [get_viewport().gui_get_focus_owner(), lutar.has_focus(), lutar.has_focus(true)])
	if _capturas.is_empty() and not lutar.has_focus(true):
		_falhar("o botão de lutar abriu sem foco")
		return false
	if _entrou:
		# Na segunda vez, sem foco nenhum: confirmar tem de abrir a luta assim mesmo.
		get_viewport().gui_release_focus()
	_entrou = true
	_apertar(&"ui_accept")
	if not await _esperar(func() -> bool: return _principal.tela() is TelaDaBatalha, "a tela da batalha"):
		return false
	_tela = _principal.tela()
	# Depois da tela, que já se ligou: o desenho é conferido com o campo pronto.
	_tela.luta_comecou.connect(_observar)
	return true


func _sair_da_luta() -> bool:
	await get_tree().process_frame
	var esperando: bool = _tela.leitor() == null
	if esperando:
		# A resposta pode já ter chegado. De novo à espera, a tela aceita a falha logo abaixo.
		_tela.pedir_luta()
	_apertar(&"ui_cancel")
	if esperando:
		# No quadro da troca, a tela antiga ainda existe: a resposta não pode levar o foco da nova.
		Servidor.luta_falhou.emit("", "sem_conexao", "")
	return await _esperar(func() -> bool: return _principal.tela() is TelaDeInicio, "a volta à primeira tela")


func _apertar(acao: StringName) -> void:
	for apertada: bool in [true, false]:
		var evento: InputEventAction = InputEventAction.new()
		evento.action = acao
		evento.pressed = apertada
		get_viewport().push_input(evento)


## Os botões, apertados como o jogador faz. A primeira luta segue em 2x; as outras, em 1x.
func _conferir_controles() -> bool:
	var velocidade: Button = _botao("Velocidade")
	if _conferiu_controles:
		while velocidade.text != tr("VELOCIDADE_NORMAL"):
			_apertar_botao(velocidade)
		return true
	_conferiu_controles = true
	var pausar: Button = _botao("Pausar")
	_apertar_botao(pausar)
	if not await _anda_a(0.0) or pausar.text != tr("BATALHA_RETOMAR"):
		_falhar("a luta não pausou")
		return false
	_apertar_botao(pausar)
	if not await _anda_a(1.0):
		_falhar("a luta não saiu da pausa")
		return false
	for esperada: float in [2.0, 0.5, 1.0, 2.0]:
		_apertar_botao(velocidade)
		if not await _anda_a(esperada):
			_falhar("a luta não anda em %sx" % esperada)
			return false
	return true


## Na pausa, o aviso fica, e a câmera não sai do lugar.
func _conferir_aviso_na_pausa() -> bool:
	if not await _esperar(func() -> bool: return _acabou or not _tela.aviso().is_empty(), "o aviso"):
		return false
	# Dois quadros para o aviso tomar o lugar dele na tela.
	for quadro: int in 2:
		await get_tree().process_frame
	var pausar: Button = _botao("Pausar")
	_apertar_botao(pausar)
	var aviso: String = _tela.aviso()
	var camera: Camera3D = _tela.campo().get_node("Camera")
	var lugar: Transform3D = camera.global_transform
	await get_tree().create_timer(TelaDaBatalha.SEGUNDOS_DO_AVISO + 1.0).timeout
	if _acabou or _tela.aviso() != aviso or camera.global_transform != lugar:
		_falhar("a pausa não segurou o aviso e a câmera")
		return false
	_apertar_botao(pausar)
	return true


## Compara o tempo da luta com o do jogo por 20 quadros.
func _anda_a(velocidade: float) -> bool:
	await get_tree().process_frame
	var antes: float = _tela.campo().segundos()
	var passou: float = 0.0
	for quadro: int in 20:
		await get_tree().process_frame
		passou += get_process_delta_time()
	return absf(_tela.campo().segundos() - antes - passou * velocidade) < 0.05


func _botao(nome: String) -> Button:
	return _tela.get_node("Margem/Coluna/Botoes/Controles/" + nome)


func _apertar_botao(botao: Button) -> void:
	botao.grab_focus()
	_apertar(&"ui_accept")


func _assistir(caso: String) -> bool:
	if _pular:
		# Pular também tira da pausa.
		_apertar_botao(_botao("Pausar"))
	elif _capturas.is_empty():
		if not await _conferir_controles():
			return false
		if caso == "42" and not await _conferir_aviso_na_pausa():
			return false
	for segundos: float in SEGUNDOS_CAPTURADOS:
		if _capturas.is_empty():
			break
		await _esperar(func() -> bool: return _acabou or _tela.campo().segundos() >= segundos, "%s s" % segundos)
		if not _acabou:
			await _capturar("%s_%04.1fs" % [caso, segundos])
	if _pular:
		_apertar_botao(_botao("Pular"))
	if not await _esperar(func() -> bool: return _acabou, "o fim da luta %s" % caso):
		return false
	await get_tree().create_timer(SEGUNDOS_DO_REPOUSO).timeout
	if not _capturas.is_empty():
		await _capturar("%s_fim" % caso)
	if not _erro.is_empty():
		_falhar(_erro)
		return false

	var vidas: PackedFloat64Array = []
	for peca: Peca in _tela.campo().pecas():
		vidas.append(peca.vida_desenhada())
	for numero: int in vidas.size():
		if not _na_tela(numero, vidas[numero]):
			return false
	print("PLACAS %s %d quadros, %d com placa coberta ou fora da área" % [caso, _quadros, _quadros_ruins])
	if _quadros_ruins * 100 > _quadros:
		_falhar("as placas se cobriram em %d de %d quadros" % [_quadros_ruins, _quadros])
		return false
	print("EVENTOS %s %s" % [caso, JSON.stringify(_desenhados)])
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
	var leitor: LeitorDaLuta = _tela.leitor()
	if leitor.e_nave_mae(numero):
		var no_painel: float = _tela.vida_no_painel(leitor.e_do_rival(numero))
		# A barra do painel anda de 0,001 em 0,001.
		if absf(no_painel - esperada) > 0.001:
			_falhar("nave-mãe %d com %s da vida, e %s no painel" % [numero, esperada, no_painel])
			return false
	if peca.em_campo() and not _tela.campo().area.has_point(_na_camera(peca.position)):
		_falhar("peça %d ficou fora da câmera" % numero)
		return false
	var lugar: Vector3 = _lugares.get(numero, leitor.lugar_da_peca(numero))
	if peca.em_campo() and not peca.position.is_equal_approx(lugar * Campo.ESPACO):
		_falhar("peça %d parou em %s, e o lugar dela é %s" % [numero, peca.position, lugar])
		return false
	return true


## Confere o desenho logo depois de o campo receber cada evento.
func _observar(leitor: LeitorDaLuta) -> void:
	_observada = leitor
	_desenhados.clear()
	_quadros = 0
	_quadros_ruins = 0
	_lugares.clear()
	leitor.avancou.connect(_conferir_avanco)
	leitor.atirou.connect(_conferir_tiro)
	leitor.sofreu_dano.connect(_conferir_vida.bind("d", Color.WHITE))
	leitor.foi_consertada.connect(_conferir_vida.bind("h", Color("50ff90")))
	leitor.defletor_mudou.connect(_conferir_defletor)
	leitor.caiu.connect(_conferir_queda)
	leitor.voltou.connect(_conferir_volta)
	leitor.destruida.connect(_conferir_destruicao)
	leitor.exposta.connect(_conferir_exposta)


func _conferir_avanco(numero: int, lugar: Vector3) -> void:
	_lugares[numero] = lugar
	_anotar("m", _peca(numero).em_campo())


func _conferir_tiro(numero: int, alvo: int, disparo: StringName) -> void:
	var de: Vector3 = _peca(numero).position
	var desenhado: bool = false
	for tiro: Tiro in _tela.campo().get_node("Disparos").get_children():
		var com_rastro: bool = (tiro.get_child(0) as MeshInstance3D).visible
		var certo: bool = false
		match disparo:
			&"laser":
				de = (_peca(numero).position + _peca(alvo).position) / 2.0
				certo = tiro.mesh is BoxMesh
			&"missil":
				certo = tiro.mesh is SphereMesh and com_rastro
			&"bomba":
				certo = tiro.mesh is SphereMesh and not com_rastro
			&"pulso":
				certo = tiro.mesh is TorusMesh
		if tiro.visible and certo and tiro.position.is_equal_approx(de):
			desenhado = true
			break
	# Ao pular, os tiros não são desenhados.
	_anotar("s_" + disparo, desenhado or _tela.campo().pulando())


func _conferir_vida(numero: int, vida: float, tipo: String, clarao: Color) -> void:
	var material: StandardMaterial3D = _mostra(numero, ^"Corpo").material_override
	var piscou: bool = material.emission == clarao and material.emission_energy_multiplier > 0.0
	var numero_na_tela: String = _peca(numero).barra_e_numero()["numero"]
	_anotar(tipo, piscou and numero_na_tela == str(ceili(vida)))


func _conferir_defletor(numero: int, carga: float) -> void:
	var bolha: bool = _mostra(numero, ^"Bolha").visible
	if carga > 0.0:
		_anotar("e", bolha)
	else:
		_anotar("e_quebrado", not bolha and _solta(numero, ^"Estilhacos"))


func _conferir_queda(numero: int) -> void:
	_anotar("q", _explodiu(numero) and _hangar_aceso(numero) and not _solta(numero, ^"Destrocos"))


func _conferir_volta(numero: int, vida: float, lugar: Vector3) -> void:
	_lugares[numero] = lugar
	var peca: Peca = _peca(numero)
	var saiu: bool = peca.position == _nave_mae_de(numero).position and not _hangar_aceso(numero)
	var bolha: bool = _mostra(numero, ^"BolhaDoHangar").visible
	_anotar("r", saiu and bolha and peca.em_campo() and peca.vida_desenhada() == vida)


func _conferir_destruicao(numero: int) -> void:
	_anotar("x", _explodiu(numero) and _solta(numero, ^"Destrocos"))


func _conferir_exposta(numero: int) -> void:
	var nome: Label3D = _peca(numero).get_node("Placa/Nome")
	var material: StandardMaterial3D = _mostra(numero, ^"Corpo").material_override
	var aviso: String = tr("BATALHA_RIVAL_EXPOSTA" if _tela.leitor().e_do_rival(numero) else "BATALHA_VOCE_EXPOSTA")
	var pintada: bool = material.albedo_color == Peca.COR_EXPOSTA
	_anotar("exposta", pintada and nome.text == tr("PECA_T_EXPOSTA") and _tela.aviso() == aviso)


func _anotar(tipo: String, desenhado: bool) -> void:
	_desenhados[tipo] = _desenhados.get(tipo, 0) + 1
	if not desenhado and _erro.is_empty():
		_erro = "o evento %s, aos %s s, não foi desenhado" % [tipo, _tela.campo().segundos()]


func _peca(numero: int) -> Peca:
	return _tela.campo().pecas()[numero]


func _nave_mae_de(numero: int) -> Peca:
	var leitor: LeitorDaLuta = _tela.leitor()
	for outra: int in leitor.quantidade_de_pecas():
		if leitor.e_nave_mae(outra) and leitor.e_do_rival(outra) == leitor.e_do_rival(numero):
			return _peca(outra)
	return null


func _mostra(numero: int, parte: NodePath) -> MeshInstance3D:
	return _peca(numero).get_node(parte)


func _solta(numero: int, particulas: NodePath) -> bool:
	return (_peca(numero).get_node(particulas) as CPUParticles3D).emitting


func _explodiu(numero: int) -> bool:
	return not _peca(numero).em_campo() and _mostra(numero, ^"Explosao").visible


func _hangar_aceso(numero: int) -> bool:
	return (_nave_mae_de(numero).get_node("AnelDoHangar") as MeshInstance3D).visible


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
