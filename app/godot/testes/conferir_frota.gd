extends Node
## Monta a frota pela tela, apertando os botões, contra o servidor do jogo.
##
## Precisa de uma conta com a formação inicial: Cruzador Ferro com defletor em C1T,
## Artilheiro Solar em I3T, um Canhão laser e um Reator, com 2 naves e 3 encaixes.
## godot --headless --path app/godot res://testes/conferir_frota.tscn
## Opções: --criar-conta=<apelido> cria a conta antes, e --capturas=<pasta>, que exige janela.
## No fim, a frota 2 está salva e em uso, e o CI a confere no servidor.

const PRAZO: int = 60_000

var _capturas: String = ""
var _apelido: String = ""
var _falhou: bool = false
var _tela: TelaDaFrota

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
	for etapa: Callable in [_abrir_a_tela, _recusar_o_que_nao_cabe, _tirar_e_colocar, _passar_pelos_quadrantes, _trocar_encaixes, _salvar_a_primeira, _montar_a_segunda, _voltar_e_abrir]:
		await etapa.call()
		if _falhou:
			return
		print("ETAPA %s" % etapa.get_method())
	print("FIM DA CONFERENCIA")
	get_tree().quit()


func _abrir_a_tela() -> void:
	var abrir: Button = _principal.tela().get_node("Margem/Coluna/Frota")
	await _esperar(abrir.is_visible_in_tree, "o botão da frota")
	if _falhou:
		return
	_apertar(abrir)
	await _esperar(func() -> bool: return _principal.tela() is TelaDaFrota, "a tela da frota")
	if _falhou:
		return
	_tela = _principal.tela()
	await _esperar(func() -> bool: return _botao("Barra/Salvar").is_visible_in_tree(), "a frota do servidor")
	_contar(2, 3)
	_no_lugar("fc", "C1T")
	_no_lugar("sa", "I3T")
	await _capturar("1_inicial")


func _recusar_o_que_nao_cabe() -> void:
	_apertar(_tela.nave("si"))
	_tocar("S1F")
	_recusou("MONTAGEM_NAVES_DEMAIS", 2, 3)
	await _capturar("2_naves_demais")
	_apertar(_tela.nave("fc"))
	_tocar("C2T")
	_recusou("MONTAGEM_QUADRANTE_DA_NAVE_MAE")
	_tocar("I3T")
	_recusou("MONTAGEM_QUADRANTE_REPETIDO")
	# Escolher de novo desfaz a escolha.
	_apertar(_tela.nave("fc"))
	_apertar(_modulo("Acoplar_br"))
	_recusou("MONTAGEM_ENCAIXES_DEMAIS", 3, 4)
	await _capturar("3_encaixes_demais")
	_apertar(_tela.defletor("sa"))
	_recusou("MONTAGEM_ENCAIXES_DEMAIS", 3, 4)
	_contar(2, 3)
	_exigir(_botao("Barra/Salvar").disabled, "a recusa mudou a frota")


func _tirar_e_colocar() -> void:
	_tocar("I3T")
	_apertar(_botao("Orientacao/Tirar"))
	_contar(1, 3)
	_no_lugar("sa", "")
	_apertar(_tela.nave("si"))
	_tocar("S1F")
	_contar(2, 3)
	_no_lugar("si", "S1F")


## Uma nave passa por todos os quadrantes livres; a outra sai de C1T para ela passar ali.
func _passar_pelos_quadrantes() -> void:
	var passou: Dictionary[String, bool] = {"S1F": true}
	for setor: String in TelaDaFrota.SETORES:
		for linha: String in TelaDaFrota.LINHAS:
			for coluna: String in TelaDaFrota.COLUNAS:
				var quadrante: String = setor + coluna + linha
				if quadrante in ["S1F", "C1T", "C2T"]:
					continue
				_mover("si", quadrante)
				passou[quadrante] = true
	_mover("fc", "S2F")
	_mover("si", "C1T")
	passou["C1T"] = true
	_contar(2, 3)
	_exigir(passou.size() == 26, "a nave passou por %d quadrantes" % passou.size())
	print("QUADRANTES %d" % passou.size())


func _trocar_encaixes() -> void:
	_apertar(_tela.defletor("fc"))
	_contar(2, 2)
	_apertar(_tela.defletor("si"))
	_contar(2, 3)
	_apertar(_modulo("Tirar_al"))
	_contar(2, 2)
	_apertar(_modulo("Acoplar_br"))
	_contar(2, 3)
	_apertar(_modulo("Acoplar_br"))
	_recusou("MONTAGEM_MODULOS_DEMAIS", 2, 3)
	_contar(2, 3)
	await _capturar("4_encaixes")


func _salvar_a_primeira() -> void:
	# A mudança por salvar continua na vaga 1 enquanto o jogador olha a 2.
	_apertar(_tela.vaga(2))
	_contar(0, 0)
	_apertar(_tela.vaga(1))
	_no_lugar("si", "C1T")
	_apertar(_botao("Barra/Salvar"))
	await _esperar(func() -> bool: return _tela.aviso() == tr("FROTA_GUARDADA"), "a frota salva")
	_exigir(_botao("Barra/Salvar").disabled, "a frota salva ainda pede para salvar")


func _montar_a_segunda() -> void:
	_apertar(_tela.vaga(2))
	_apertar(_tela.nave("fc"))
	_tocar("C3M")
	_apertar(_botao("Barra/Usar"))
	_recusou("MONTAGEM_NAVES_FALTANDO", 2, 1)
	_apertar(_tela.nave("sa"))
	_tocar("I1T")
	_apertar(_tela.defletor("sa"))
	_apertar(_modulo("Acoplar_al"))
	_contar(2, 2)
	_apertar(_botao("Barra/Usar"))
	await _esperar(func() -> bool: return _tela.aviso() == tr("FROTA_ATIVADA"), "a frota em uso")
	_exigir(_botao("Barra/Usar").text == tr("FROTA_EM_USO"), "a frota 2 não aparece em uso")
	await _capturar("5_em_uso")
	# O fim da tela, onde ficam os defletores e os módulos.
	_modulo("Acoplar_br").grab_focus()
	await _capturar("6_fim_da_tela")


func _voltar_e_abrir() -> void:
	_apertar(_botao("Barra/Voltar"))
	await _esperar(func() -> bool: return _principal.tela() is TelaDeInicio, "a volta")
	if _falhou:
		return
	_apertar(_principal.tela().get_node("Margem/Coluna/Frota") as Button)
	_tela = _principal.tela()
	_no_lugar("fc", "C3M")
	_no_lugar("sa", "I1T")
	_contar(2, 2)


func _mover(peca: String, quadrante: String) -> void:
	_apertar(_tela.nave(peca))
	_tocar(quadrante)
	_no_lugar(peca, quadrante)


func _tocar(quadrante: String) -> void:
	_apertar(_tela.celula(quadrante))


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


func _botao(caminho: String) -> Button:
	return _tela.get_node("Margem/Coluna/" + caminho)


func _modulo(nome: String) -> Button:
	return _tela.get_node("Margem/Coluna/Rolagem/Conteudo/Modulos").find_child(nome, true, false)


func _contar(naves: int, encaixes: int) -> void:
	var de_naves: Label = _tela.get_node("Margem/Coluna/Barra/Contadores/Naves")
	var de_encaixes: Label = _tela.get_node("Margem/Coluna/Barra/Contadores/Encaixes")
	var certo: bool = de_naves.text == tr("FROTA_NAVES") % [naves, 2] and de_encaixes.text == tr("FROTA_ENCAIXES") % [encaixes, 3]
	_exigir(certo, "esperava %d naves e %d encaixes, e a tela mostra %s, %s" % [naves, encaixes, de_naves.text, de_encaixes.text])


## Confere o botão da nave e o quadrante. Sem quadrante, a nave está fora do cubo.
func _no_lugar(peca: String, quadrante: String) -> void:
	var onde: String = tr("FROTA_FORA") if quadrante.is_empty() else quadrante
	_exigir(_tela.nave(peca).text.ends_with("\n" + onde), "%s não está em %s" % [peca, onde])
	if not quadrante.is_empty():
		var curto: String = tr("CURTO_" + peca.to_upper())
		_exigir(_tela.celula(quadrante).text.ends_with("\n" + curto), "%s não aparece em %s" % [peca, quadrante])


func _recusou(chave: String, limite: int = 0, usadas: int = 0) -> void:
	var frase: String = tr(chave).format({"limite": limite, "usadas": usadas})
	print("RECUSA %s" % _tela.aviso())
	_exigir(_tela.aviso() == frase, "esperava \"%s\", e a tela mostra \"%s\"" % [frase, _tela.aviso()])


func _exigir(certo: bool, senao: String) -> void:
	if not certo:
		_falhar(senao)


func _esperar(pronto: Callable, o_que: String) -> void:
	var limite: int = Time.get_ticks_msec() + PRAZO
	while not _falhou and not pronto.call():
		if Time.get_ticks_msec() > limite:
			var mostra: String = _tela.aviso() if is_instance_valid(_tela) else ""
			_falhar("não chegou: %s. A tela mostra \"%s\"" % [o_que, mostra])
			return
		await get_tree().process_frame


func _capturar(nome: String) -> void:
	if _capturas.is_empty() or _falhou:
		return
	# O foco rola a tela, e os textos novos mudam as medidas.
	for quadro: int in 3:
		await RenderingServer.frame_post_draw
	var erro: Error = get_viewport().get_texture().get_image().save_png(_capturas.path_join("frota_%s.png" % nome))
	_exigir(erro == OK, "captura %s: %s" % [nome, error_string(erro)])


func _falhar(motivo: String) -> void:
	# Só a primeira falha interessa.
	if _falhou:
		return
	_falhou = true
	push_error("conferência falhou: " + motivo)
	get_tree().quit(1)
