extends "res://testes/conferencia.gd"
## Treina nas três forças e põe duas frotas do jogador no campo de provas, contra o servidor
## do jogo. Nada disso paga nem gasta luta do dia.
##
## Precisa da lição 1 vencida e de como `conferir_frota` deixa a conta: a frota 2 em uso, com
## um Canhão laser, e a 3 vazia.
## godot --headless --path app/godot res://testes/conferir_treino.tscn
## Opção: --capturas=<pasta>, que exige janela.

const CONTEUDO: String = "Margem/Coluna/Rolagem/Conteudo/"

var _batalha: TelaDaBatalha
var _restavam: int = -1
var _titulo: String = ""
var _lados: String = ""

@onready var _servidor: ClienteDoJogo = Servidor


func _etapas() -> Array[Callable]:
	return [_abrir_o_treino, _treinar_nas_tres_forcas, _copiar_para_a_vazia, _lutar_nas_provas, _trocar_os_lados, _nada_foi_gasto]


func _abrir_o_treino() -> void:
	var treinar: Button = _principal.tela().get_node("Margem/Coluna/Botoes/Lutar")
	await _esperar(func() -> bool: return treinar.is_visible_in_tree() and _servidor.lutas_restantes() >= 0, "o jogador")
	if _falhou:
		return
	_restavam = _servidor.lutas_restantes()
	_apertar(treinar)
	await _esperar(func() -> bool: return _principal.tela() is TelaDeTreino, "o treino")
	await _capturar("treino_1_forcas")


func _treinar_nas_tres_forcas() -> void:
	for forca: String in ["Facil", "Parecido", "Dificil"]:
		_apertar(_principal.tela().get_node("Margem/Coluna/" + forca))
		await _ate_o_rival()
		if _falhou:
			return
		var rival: PackedStringArray = _batalha.apresentacao()
		print("TREINO %s: %s, %s" % [forca, rival[0], rival[1]])
		_exigir(rival[2] == tr("RIVAL_COMPUTADOR") and not rival[0].is_empty(), "o rival do treino é: %s" % rival)
		await _ver_ate_o_fim()
		if _falhou:
			return
		_sem_premio()
		_exigir(_proximo().text == tr("RESULTADO_TREINAR_DE_NOVO"), "depois do treino, o botão é: %s" % _proximo().text)
		_principal.voltar()
		await _esperar(func() -> bool: return _principal.tela() is TelaDeTreino, "a volta ao treino")


func _copiar_para_a_vazia() -> void:
	await _abrir_as_provas()
	if _falhou:
		return
	var provas: TelaDeProvas = _principal.tela()
	_exigir(provas.aviso() == tr("PROVAS_PAR") % [2, 1], "as provas abrem com: %s" % provas.aviso())
	# Escolher a do outro lado troca as duas: nunca é a mesma contra ela.
	_apertar(provas.sua(1))
	_exigir(provas.aviso() == tr("PROVAS_PAR") % [1, 2], "trocar as frotas deu em: %s" % provas.aviso())
	_apertar(provas.sua(2))
	_apertar(provas.rival(3))
	_exigir(_das_provas("Lutar").disabled and provas.aviso() == tr("PROVAS_FALTA") % 3, "com a vaga 3 vazia: %s" % provas.aviso())
	await _capturar("provas_1_vaga_vazia")
	_apertar(_das_provas("Copiar"))
	await _esperar(func() -> bool: return _principal.tela() is TelaDaFrota, "a frota")
	if _falhou:
		return
	var frota: TelaDaFrota = _principal.tela()
	_apertar(frota.get_node(CONTEUDO + "Modulos").find_child("Tirar_al", true, false))
	_apertar(frota.get_node("Margem/Coluna/Barra/Salvar"))
	await _esperar(func() -> bool: return frota.aviso() == tr("FROTA_GUARDADA"), "a cópia salva")
	_principal.voltar()
	await _esperar(func() -> bool: return _principal.tela() is TelaDeProvas, "a volta às provas")


func _lutar_nas_provas() -> void:
	var provas: TelaDeProvas = _principal.tela()
	_apertar(provas.rival(3))
	_exigir(provas.aviso() == tr("PROVAS_PAR") % [2, 3], "com a cópia salva: %s" % provas.aviso())
	await _capturar("provas_2_prontas")
	if _falhou:
		return
	_apertar(_das_provas("Lutar"))
	await _ate_o_rival()
	_rival_e_a_frota(3)
	await _ver_ate_o_fim()
	if _falhou:
		return
	_sem_premio()
	_titulo = _texto("Titulo")
	_lados = _texto("Restam")
	print("PROVAS %s: %s" % [_titulo, _lados])
	# A cópia perdeu o Canhão laser, e não levou nada no lugar.
	_exigir(_texto("Frota").ends_with(tr("RIVAL_SEM_MODULOS")), "a frota 3 é: %s" % _texto("Frota"))
	await _capturar("provas_3_resultado")


## O que o resultado disse do outro lado é o que acontece ao assistir a ele, e vice-versa.
func _trocar_os_lados() -> void:
	_exigir(_proximo().text == tr("PROVAS_TROCAR"), "depois das provas, o botão é: %s" % _proximo().text)
	if _falhou:
		return
	_apertar(_proximo())
	await _ate_o_rival()
	_rival_e_a_frota(2)
	await _ver_ate_o_fim()
	if _falhou:
		return
	_sem_premio()
	print("PROVAS %s: %s" % [_texto("Titulo"), _texto("Restam")])
	_exigir(_lados == _quem_vence(_texto("Titulo"), 3, 2), "a primeira luta disse: %s" % _lados)
	_exigir(_texto("Restam") == _quem_vence(_titulo, 2, 3), "a segunda luta disse: %s" % _texto("Restam"))


func _nada_foi_gasto() -> void:
	_principal.voltar()
	await _esperar(func() -> bool: return _principal.tela() is TelaDeProvas, "a volta às provas")
	var chegou: Array[bool] = [false]
	_servidor.jogador_recebido.connect(func(_apelido: String) -> void: chegou[0] = true, CONNECT_ONE_SHOT)
	_servidor.ver_jogador()
	await _esperar(func() -> bool: return chegou[0], "o jogador, no fim")
	_exigir(_servidor.lutas_restantes() == _restavam, "restavam %d lutas, e agora %d" % [_restavam, _servidor.lutas_restantes()])


func _abrir_as_provas() -> void:
	if _falhou:
		return
	_apertar(_principal.tela().get_node("Margem/Coluna/Provas"))
	await _esperar(func() -> bool: return _principal.tela() is TelaDeProvas, "o campo de provas")


func _quem_vence(titulo: String, sua: int, rival: int) -> String:
	if titulo == tr("RESULTADO_EMPATE"):
		return tr("PROVAS_TROCADA_EMPATE")
	var vencedora: int = sua if titulo == tr("RESULTADO_VITORIA") else rival
	return tr("PROVAS_TROCADA").format({"frota": tr("FROTA_VAGA") % vencedora})


func _rival_e_a_frota(numero: int) -> void:
	if _falhou:
		return
	var rival: PackedStringArray = _batalha.apresentacao()
	_exigir(rival[0] == tr("FROTA_VAGA") % numero and rival[2] == tr("RIVAL_PROVAS"), "o rival das provas é: %s" % rival)


func _sem_premio() -> void:
	_exigir(_texto("Premio") == tr("RESULTADO_SEM_PREMIO"), "o prêmio é: %s" % _texto("Premio"))


## Antes da luta, a tela ainda não mostra a frota do rival.
func _ate_o_rival() -> void:
	await _esperar(func() -> bool: return _principal.tela() is TelaDaBatalha, "a batalha")
	if _falhou:
		return
	_batalha = _principal.tela()
	await _esperar(func() -> bool: return not _batalha.apresentacao().is_empty(), "o rival")
	if not _falhou:
		_exigir(_batalha.campo().pecas().is_empty(), "a frota do rival aparece antes da luta")


func _ver_ate_o_fim() -> void:
	if _falhou:
		return
	_apertar(_grande())
	_apertar(_batalha.get_node("Margem/Coluna/Botoes/Controles/Pular"))
	await _esperar(func() -> bool: return _grande().is_visible_in_tree(), "o fim da luta")
	if _falhou:
		return
	_apertar(_grande())
	await _esperar(func() -> bool: return _principal.tela() is TelaDeResultado, "o resultado")


func _das_provas(nome: String) -> Button:
	return _principal.tela().get_node("Margem/Coluna/Botoes/" + nome)


func _texto(nome: String) -> String:
	return (_principal.tela().get_node(CONTEUDO + nome) as Label).text


func _grande() -> Button:
	return _batalha.get_node("Margem/Coluna/Botoes/Lutar")


func _proximo() -> Button:
	return _principal.tela().get_node("Margem/Coluna/Botoes/Proximo")
