extends "res://testes/conferencia.gd"
## Libera, sobe e troca atributos pela tela, contra o servidor do jogo.
##
## Precisa de uma conta com as peças iniciais e moedas para liberar duas peças e subir duas
## ao nível 2, mas não para o nível 3.
## godot --headless --path app/godot res://testes/conferir_evolucao.tscn
## No fim, a Oficina está no nível 1, Interceptador Ferro e Reator estão no 2, e o CI confere o que foi cobrado.

var _tela: TelaDeEvolucao

@onready var _servidor: ClienteDoJogo = Servidor


func _etapas() -> Array[Callable]:
	return [_abrir_a_tela, _insistir_no_modulo, _liberar_com_dois_toques, _subir_com_dois_toques, _trocar_de_graca, _recusar_sem_moedas, _subir_o_modulo, _voltar_e_abrir]


func _abrir_a_tela() -> void:
	var frota: Button = _principal.tela().get_node("Margem/Coluna/Botoes/Frota")
	await _esperar(frota.is_visible_in_tree, "o botão da frota")
	if _falhou:
		return
	_apertar(frota)
	await _esperar(func() -> bool: return _principal.tela() is TelaDaFrota, "a tela da frota")
	if _falhou:
		return
	var evoluir: Button = _principal.tela().get_node("Margem/Coluna/Rolagem/Conteudo/Naves/Evoluir")
	await _esperar(evoluir.is_visible_in_tree, "o botão de evoluir")
	await _capturar("frota_7_evoluir")
	await _abrir_a_evolucao(evoluir)


func _abrir_a_evolucao(botao: Button) -> void:
	_apertar(botao)
	await _esperar(func() -> bool: return _principal.tela() is TelaDeEvolucao, "a tela de evolução")
	if _falhou:
		return
	_tela = _principal.tela()
	await _esperar(func() -> bool: return _tela.aviso() == tr("EVOLUCAO_DICA"), "as peças do servidor")


## O toque que chega depois da resposta cai no mesmo botão, que já oferece o nível 2. O saldo
## paga: só a tela impede a segunda compra.
func _insistir_no_modulo() -> void:
	_apertar(_tela.peca("bo"))
	var antes: int = _numeros(_tela.moedas())[0]
	var custo: int = _numeros(_tela.evoluir().text)[-1]
	_clicar(_tela.evoluir())
	await _esperar(func() -> bool: return _tela.aviso() == tr("EVOLUCAO_LIBERADA") % tr("PECA_BO"), "a compra do módulo")
	if _falhou:
		return
	_exigir(_numeros(_tela.evoluir().text)[-1] <= _numeros(_tela.moedas())[0], "o saldo não paga a segunda compra: a conferência não prova nada")
	# Juntos, passam do intervalo do botão: cada toque precisa recomeçá-lo.
	for toque: int in 8:
		_clicar(_tela.evoluir())
		await get_tree().create_timer(0.2).timeout
	await _esperar(func() -> bool: return not _servidor.evoluindo() and not _tela.evoluir().disabled, "o botão de volta")
	var depois: int = _numeros(_tela.moedas())[0]
	print("INSISTENCIA bo: %d - %d = %d" % [antes, custo, depois])
	_exigir(depois == antes - custo, "insistir cobrou de novo: o saldo foi de %d para %d" % [antes, depois])
	_no_nivel("bo", 1)


## Como o dedo: vale também em botão desligado, que `_apertar` recusa.
func _clicar(botao: Button) -> void:
	for apertado: bool in [true, false]:
		var evento: InputEventMouseButton = InputEventMouseButton.new()
		evento.button_index = MOUSE_BUTTON_LEFT
		evento.pressed = apertado
		evento.position = botao.get_global_rect().get_center()
		evento.global_position = evento.position
		get_viewport().push_input(evento, true)


func _liberar_com_dois_toques() -> void:
	_apertar(_tela.peca("fi"))
	await _capturar("evolucao_1_nao_liberada")
	await _comprar("EVOLUCAO_LIBERADA", "fi")
	_no_nivel("fi", 1)
	_em_uso(["L"])


func _subir_com_dois_toques() -> void:
	_apertar(_tela.evoluir())
	_recusou(tr("RECUSA_ATRIBUTOS_INCOMPLETOS"))
	_exigir(_tela.atributo(1, "L").disabled, "a tela deixa repetir o laser")
	_apertar(_tela.atributo(1, "m"))
	await _capturar("evolucao_2_atributo_escolhido")
	await _comprar("EVOLUCAO_SUBIU", "fi")
	_no_nivel("fi", 2)
	_em_uso(["L", "m"])


func _trocar_de_graca() -> void:
	var antes: String = _tela.moedas()
	_exigir(not _tela.atributo(0, "m").visible, "a tela oferece escudo no nível 1")
	_exigir(_tela.atributo(2, "m").disabled and _tela.atributo(2, "L").disabled, "a tela deixa repetir atributo")
	await _trocar(0, "B", ["B", "m"])
	await _trocar(1, "L", ["B", "L"])
	# A arma que já está no outro lugar troca com ele.
	await _trocar(0, "L", ["L", "B"])
	_exigir(_tela.moedas() == antes, "trocar mudou o saldo de %s para %s" % [antes, _tela.moedas()])
	await _capturar("evolucao_3_trocado")


func _recusar_sem_moedas() -> void:
	_apertar(_tela.atributo(2, "l"))
	var custo: int = _numeros(_tela.evoluir().text)[1]
	_apertar(_tela.evoluir())
	_recusou(tr("RECUSA_MOEDAS_INSUFICIENTES").format({"custo": custo, "moedas": _numeros(_tela.moedas())[0]}))
	_no_nivel("fi", 2)
	await _capturar("evolucao_4_sem_moedas")


func _subir_o_modulo() -> void:
	_apertar(_tela.peca("br"))
	await _comprar("EVOLUCAO_SUBIU", "br")
	_no_nivel("br", 2)
	await _capturar("evolucao_5_modulo")


func _voltar_e_abrir() -> void:
	var antes: String = _tela.moedas()
	_apertar(_tela.get_node("Margem/Coluna/Barra/Voltar") as Button)
	await _esperar(func() -> bool: return _principal.tela() is TelaDaFrota, "a volta")
	if _falhou:
		return
	var frota: TelaDaFrota = _principal.tela()
	_exigir(frota.nave("fi").is_visible_in_tree(), "a nave liberada não chegou à frota")
	await _abrir_a_evolucao(frota.get_node("Margem/Coluna/Rolagem/Conteudo/Naves/Evoluir") as Button)
	if _falhou:
		return
	_apertar(_tela.peca("fi"))
	_no_nivel("fi", 2)
	_em_uso(["L", "B"])
	_no_nivel("br", 2)
	_exigir(_tela.moedas() == antes, "o saldo mudou ao abrir de novo")


## Dois toques no mesmo instante, e o saldo cai uma vez o custo que o botão mostrava.
func _comprar(pronto: String, peca: String) -> void:
	var antes: int = _numeros(_tela.moedas())[0]
	var numeros: Array[int] = _numeros(_tela.evoluir().text)
	var custo: int = numeros[-1]
	_tela.evoluir().pressed.emit()
	_tela.evoluir().pressed.emit()
	_exigir(_tela.evoluir().disabled, "o botão aceita outro toque com o pedido a caminho")
	await _esperar(func() -> bool: return _tela.aviso() == tr(pronto) % tr("PECA_" + peca.to_upper()), "a compra de " + peca)
	var depois: int = _numeros(_tela.moedas())[0]
	print("COMPRA %s: %d - %d = %d" % [peca, antes, custo, depois])
	_exigir(depois == antes - custo, "%s custa %d, e o saldo foi de %d para %d" % [peca, custo, antes, depois])
	await _esperar(func() -> bool: return not _tela.evoluir().disabled, "o botão de volta")


func _trocar(lugar: int, letra: String, ficam: Array[String]) -> void:
	_apertar(_tela.atributo(lugar, letra))
	await _esperar(func() -> bool: return _tela.aviso() == tr("EVOLUCAO_TROCADO") % tr("PECA_FI"), "a troca por " + letra)
	_em_uso(ficam)


func _no_nivel(peca: String, nivel: int) -> void:
	var certo: String = "\n" + tr("EVOLUCAO_NIVEL") % nivel
	_exigir(_tela.peca(peca).text.ends_with(certo), "%s não está no nível %d: %s" % [peca, nivel, _tela.peca(peca).text])


## As letras em uso na peça escolhida, uma por nível.
func _em_uso(letras: Array[String]) -> void:
	for lugar: int in letras.size():
		var texto: String = _tela.atributo(lugar, letras[lugar]).text
		_exigir(texto.ends_with("\n" + tr("EVOLUCAO_EM_USO")), "o nível %d não usa %s" % [lugar + 1, letras[lugar]])


func _recusou(frase: String) -> void:
	print("RECUSA %s" % _tela.aviso())
	_exigir(_tela.aviso() == frase, "esperava \"%s\", e a tela mostra \"%s\"" % [frase, _tela.aviso()])


func _numeros(texto: String) -> Array[int]:
	var achados: Array[int] = []
	for parte: String in texto.split(" "):
		if parte.is_valid_int():
			achados.append(parte.to_int())
	return achados
