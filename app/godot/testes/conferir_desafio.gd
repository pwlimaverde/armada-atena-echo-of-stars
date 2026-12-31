extends "res://testes/conferencia.gd"
## Desafia na Arena até acabarem as lutas com prêmio do dia, contra o servidor do jogo.
##
## Precisa de uma conta com a frota montada, a lição 1 vencida e as 10 lutas do dia.
## godot --headless --path app/godot res://testes/conferir_desafio.tscn
## Opções: --fechada confere só a recusa, em conta que ainda não venceu a lição 1, e
## --lutas=<n> para depois de n lutas.
## Escreve "RIVAL <nome>" a cada luta com prêmio, para o CI comparar com o banco.

const LUTAS_DO_DIA: int = 10

var _batalha: TelaDaBatalha
var _lutas: int = LUTAS_DO_DIA
var _chaves: Array[String] = []

@onready var _servidor: ClienteDoJogo = Servidor


func _etapas() -> Array[Callable]:
	for argumento: String in OS.get_cmdline_user_args():
		if argumento == "--fechada":
			return [_abrir_a_arena, _arena_fechada]
		if argumento.begins_with("--lutas="):
			_lutas = int(argumento.trim_prefix("--lutas="))
	if _lutas < LUTAS_DO_DIA:
		return [_abrir_a_arena, _lutar_todas]
	return [_abrir_a_arena, _lutar_todas, _frota_e_volta, _treinar_no_fim, _sem_lutas_na_arena, _recusa_oferece_treino]


func _abrir_a_arena() -> void:
	var arena: Button = _principal.tela().get_node("Margem/Coluna/Botoes/Arena")
	await _esperar(arena.is_visible_in_tree, "o botão da Arena")
	if _falhou:
		return
	_apertar(arena)
	await _esperar(func() -> bool: return _principal.tela() is TelaDeDesafio, "a tela de desafio")
	await _esperar(func() -> bool: return _aviso() != tr("ARENA_CARREGANDO"), "as lutas de hoje")
	_exigir(_aviso() == tr("ARENA_RESTAM") % LUTAS_DO_DIA, "a Arena mostra: %s" % _aviso())
	await _capturar("arena_1_desafio")


func _arena_fechada() -> void:
	_apertar(_do_desafio("Desafiar"))
	await _na_batalha()
	await _esperar(func() -> bool: return _batalha.aviso() != tr("BATALHA_PROCURANDO"), "a recusa")
	if _falhou:
		return
	print("RECUSA %s" % _batalha.aviso())
	_exigir("primeira lição" in _batalha.aviso(), "a Arena fechada mostra: %s" % _batalha.aviso())
	_exigir(not _grande().visible, "a Arena fechada oferece: %s" % _grande().text)
	_exigir(_batalha.get_node("Margem/Coluna/Botoes/Voltar").has_focus(), "sem foco para voltar")


## Um toque por luta: "Desafiar" na primeira, "Próximo rival" nas outras.
func _lutar_todas() -> void:
	_apertar(_do_desafio("Desafiar"))
	for luta: int in _lutas:
		await _na_batalha()
		await _apresentar("RIVAL")
		if luta == 0:
			await _capturar("arena_2_rival")
		await _ver_ate_o_fim()
		if _falhou:
			return
		var restam: int = LUTAS_DO_DIA - luta - 1
		_conferir_resultado(true, tr("ARENA_RESTAM") % restam if restam > 0 else tr("ARENA_ENCERRADA"))
		if luta == 0:
			await _capturar_o_resultado()
		if _falhou or luta == _lutas - 1:
			return
		var proximo: Button = _proximo()
		_exigir(proximo.text == tr("RESULTADO_PROXIMO"), "depois da luta %d, o botão é: %s" % [luta + 1, proximo.text])
		_apertar(proximo)


## Voltar da frota mostra o mesmo resultado, sem pedir outra luta.
func _frota_e_volta() -> void:
	var frase: String = _texto("Frase")
	_apertar(_principal.tela().get_node("Margem/Coluna/Botoes/Ajustar"))
	await _esperar(func() -> bool: return _principal.tela() is TelaDaFrota, "a tela da frota")
	_principal.voltar()
	await _esperar(func() -> bool: return _principal.tela() is TelaDeResultado, "a volta ao resultado")
	if not _falhou:
		_exigir(_texto("Frase") == frase, "o resultado mudou depois da frota")


## Sem lutas com prêmio, o mesmo botão leva ao treino.
func _treinar_no_fim() -> void:
	_exigir(_proximo().text == tr("RESULTADO_TREINAR"), "sem lutas com prêmio, o botão é: %s" % _proximo().text)
	if _falhou:
		return
	_apertar(_proximo())
	await _treinar_ate_o_fim()
	if _falhou:
		return
	_exigir(_proximo().text == tr("RESULTADO_TREINAR_DE_NOVO"), "depois do treino, o botão é: %s" % _proximo().text)


func _sem_lutas_na_arena() -> void:
	_principal.voltar()
	await _esperar(func() -> bool: return _principal.tela() is TelaDeDesafio, "a volta à Arena")
	await _esperar(func() -> bool: return _aviso() == tr("ARENA_ENCERRADA"), "o fim das lutas de hoje")
	if not _falhou:
		_exigir(_do_desafio("Desafiar").disabled, "sem lutas com prêmio, ainda dá para desafiar")


## A 11ª luta, pedida sem saber que o dia acabou: o servidor recusa, e o botão treina.
func _recusa_oferece_treino() -> void:
	_servidor.escolher_arena(true)
	_principal.abrir(Tela.Nome.BATALHA)
	await _na_batalha()
	await _esperar(func() -> bool: return _grande().is_visible_in_tree(), "a recusa da 11ª luta")
	if _falhou:
		return
	print("RECUSA %s" % _batalha.aviso())
	_exigir("acabaram" in _batalha.aviso() and _grande().text == tr("RESULTADO_TREINAR"), "a 11ª luta mostra: %s" % _batalha.aviso())
	if _falhou:
		return
	_apertar(_grande())
	await _treinar_ate_o_fim()


func _treinar_ate_o_fim() -> void:
	await _na_batalha()
	await _apresentar("TREINO")
	await _ver_ate_o_fim()
	if not _falhou:
		_conferir_resultado(false, "")


func _na_batalha() -> void:
	await _esperar(func() -> bool: return _principal.tela() is TelaDaBatalha, "a batalha")
	if not _falhou:
		_batalha = _principal.tela()


## Antes da luta, a tela diz quem é o rival e por que ele, e ainda não mostra a frota dele.
func _apresentar(tipo: String) -> void:
	await _esperar(func() -> bool: return not _batalha.apresentacao().is_empty(), "o rival")
	if _falhou:
		return
	var rival: PackedStringArray = _batalha.apresentacao()
	print("%s %s" % [tipo, rival[0]])
	_exigir(not rival[0].is_empty() and rival[1].begins_with("Nível "), "o rival é: %s" % rival)
	_exigir(rival[2] == tr("RIVAL_COMPUTADOR"), "o motivo do rival é: %s" % rival[2])
	_exigir(_batalha.campo().pecas().is_empty(), "a frota do rival aparece antes da luta")


func _ver_ate_o_fim() -> void:
	if _falhou:
		return
	_apertar(_grande())
	_exigir(_batalha.leitor() != null, "a luta não começou")
	if _falhou:
		return
	var chave: String = _batalha.leitor().chave()
	_exigir(chave not in _chaves, "a luta se repetiu")
	_chaves.append(chave)
	_apertar(_batalha.get_node("Margem/Coluna/Botoes/Controles/Pular"))
	await _esperar(func() -> bool: return _grande().is_visible_in_tree(), "o fim da luta")
	if _falhou:
		return
	_apertar(_grande())
	await _esperar(func() -> bool: return _principal.tela() is TelaDeResultado, "o resultado")


func _conferir_resultado(com_premio: bool, restam: String) -> void:
	var leitor: LeitorDaLuta = _servidor.luta_vista()
	print("FRASE %s" % _texto("Frase"))
	print("FIM %s %s" % [_texto("Titulo"), _texto("Fim")])
	_exigir(_texto("Titulo") == tr("RESULTADO_" + String(leitor.resultado()).to_upper()), "o título é: %s" % _texto("Titulo"))
	for nome: String in ["Frase", "Fim", "Premio"]:
		var texto: String = _texto(nome)
		_exigir(not texto.is_empty() and not "{" in texto and not "_" in texto, "%s mostra: %s" % [nome, texto])
	_exigir((_texto("Premio") != tr("RESULTADO_SEM_PREMIO")) == com_premio, "o prêmio é: %s" % _texto("Premio"))
	_exigir(_texto("Restam") == restam, "as lutas de hoje: %s" % _texto("Restam"))
	# Uma linha por nave no Bronze, que são 2, e a dos módulos.
	var frota: PackedStringArray = _texto("Frota").split("\n")
	_exigir(frota.size() == 3 and " em " in frota[0] and frota[2].begins_with("Módulos: "), "a frota do rival é: %s" % frota)
	# O cabeçalho e 8 números.
	_exigir(_principal.tela().get_node("Margem/Coluna/Rolagem/Conteudo/Numeros").get_child_count() == 27, "faltam números")
	_exigir(_proximo().has_focus(), "o resultado abriu sem foco")


func _capturar_o_resultado() -> void:
	if _capturas.is_empty() or _falhou:
		return
	await _capturar("arena_3_resultado")
	var rolagem: ScrollContainer = _principal.tela().get_node("Margem/Coluna/Rolagem")
	rolagem.scroll_vertical = 10_000
	await _capturar("arena_4_numeros")


func _aviso() -> String:
	return (_principal.tela() as TelaDeDesafio).aviso()


func _texto(nome: String) -> String:
	return (_principal.tela().get_node("Margem/Coluna/Rolagem/Conteudo/" + nome) as Label).text


func _do_desafio(nome: String) -> Button:
	return _principal.tela().get_node("Margem/Coluna/Botoes/" + nome)


## O botão grande da batalha: começar, tentar de novo, treinar ou ver o resultado.
func _grande() -> Button:
	return _batalha.get_node("Margem/Coluna/Botoes/Lutar")


func _proximo() -> Button:
	return _principal.tela().get_node("Margem/Coluna/Botoes/Proximo")
