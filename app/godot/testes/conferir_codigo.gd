extends "res://testes/conferencia.gd"
## Leva a conta de um aparelho a outro pela tela, contra o servidor do jogo. Cada aparelho é
## uma pasta de dados. Um modo por vez:
## --gerar cria o código e escreve "CODIGO <código>";
## --entrar=<código> --comandante=<apelido> erra um código, entra com o certo e espera o apelido.
## Se já houver conta aqui, passa pela confirmação e confere que manter não troca nada.
## Com --repetir, usa o código de novo, e o servidor recusa.
## godot --headless --path app/godot res://testes/conferir_codigo.tscn -- --gerar

## Bem formado e nunca criado. O servidor aceita 5 errados por endereço em 10 minutos.
const ERRADO: String = "zzzz zzzz"
const CONTEUDO: String = "Margem/Coluna/Rolagem/Conteudo/"
const GUARDADOS: Array[String] = ["user://conta.token", "user://conta_de_teste.token"]

var _codigo: String = ""
var _comandante: String = ""
var _tinha_conta: bool = false

@onready var _servidor: ClienteDoJogo = Servidor


func _etapas() -> Array[Callable]:
	var etapas: Array[Callable] = [_abrir_a_tela]
	for argumento: String in OS.get_cmdline_user_args():
		if argumento.begins_with("--entrar="):
			_codigo = argumento.trim_prefix("--entrar=")
		elif argumento.begins_with("--comandante="):
			_comandante = argumento.trim_prefix("--comandante=")
	if _codigo.is_empty():
		etapas.append(_gerar)
		etapas.append(_vencer)
		return etapas
	etapas.append(_codigo_errado)
	etapas.append(_entrar)
	if "--repetir" in OS.get_cmdline_user_args():
		etapas.append(_codigo_gasto)
	return etapas


func _abrir_a_tela() -> void:
	_tinha_conta = _servidor.tem_conta()
	var caminho: String = "Margem/Coluna/Conta/Botoes/JaJoga"
	if _tinha_conta:
		_apertar(_principal.aba(Tela.Nome.PERFIL))
		caminho = "Margem/Coluna/Botoes/Aparelho"
	_apertar(_principal.tela().get_node(caminho))
	await _na_tela()
	if _falhou:
		return
	_exigir(_controle("Levar").visible == _tinha_conta, "sem conta, a tela oferece criar código")


func _gerar() -> void:
	_apertar(_botao("Levar/Criar"))
	_exigir(_botao("Levar/Criar").disabled, "dá para pedir dois códigos ao mesmo tempo")
	var rotulo: Label = _controle("Levar/Codigo")
	await _esperar(rotulo.is_visible_in_tree, "o código")
	if _falhou:
		return
	print("CODIGO %s" % rotulo.text)
	_exigir(rotulo.text.length() == 9 and rotulo.text[4] == "-", "o código não está em dois grupos de 4")
	var prazo: String = (_controle("Levar/Prazo") as Label).text
	_exigir(prazo in [tr("CODIGO_PRAZO") % [10, 0], tr("CODIGO_PRAZO") % [9, 59]], "o prazo é: %s" % prazo)
	await _capturar("codigo_1_criado")


## O fim do prazo, sem esperar 10 minutos: a tela recebe um código que já venceu. O do servidor
## continua valendo.
func _vencer() -> void:
	_servidor.codigo_criado.emit("AAAA-AAAA", 0)
	_exigir(not _controle("Levar/Codigo").visible and _aviso() == tr("CODIGO_VENCEU"), "vencido, a tela mostra: %s" % _aviso())


func _codigo_errado() -> void:
	var antes: String = _guardado()
	_escrever("  ")
	_exigir(_aviso() == tr("CODIGO_VAZIO"), "sem código, a tela mostra: %s" % _aviso())
	_escrever(ERRADO)
	if _tinha_conta:
		_exigir(_controle("Confirmar").visible and _botao("Confirmar/Botoes/Manter").has_focus(), "a troca não pediu confirmação")
		await _capturar("codigo_2_confirmar")
		_apertar(_botao("Confirmar/Botoes/Manter"))
		_exigir(_controle("Trazer").visible and not _controle("Confirmar").visible, "manter a conta não voltou à tela")
		_escrever(ERRADO)
		_apertar(_botao("Confirmar/Botoes/Trocar"))
	_exigir(_principal.voltar() and _principal.tela() is TelaDeCodigo, "dá para sair no meio da troca")
	await _esperar(func() -> bool: return not _botao("Trazer/Linha/Entrar").disabled, "a recusa do código")
	if _falhou:
		return
	print("RECUSA %s" % _aviso())
	_exigir(_aviso().begins_with("Este código não vale mais"), "o código errado mostra: %s" % _aviso())
	_exigir(_servidor.tem_conta() == _tinha_conta and _guardado() == antes, "o código errado mexeu na conta")
	await _capturar("codigo_3_recusado" if _tinha_conta else "codigo_4_sem_conta")


func _entrar() -> void:
	var antes: String = _guardado()
	# Como quem digita com pressa.
	_escrever(_codigo.to_lower().replace("-", " "))
	if _tinha_conta:
		_apertar(_botao("Confirmar/Botoes/Trocar"))
	await _esperar(func() -> bool: return _principal.tela() is TelaDeInicio, "a volta à primeira tela")
	if _falhou:
		return
	var topo: Topo = _principal.topo()
	var esperado: String = tr("INICIO_COMANDANTE") % _comandante
	await _esperar(func() -> bool: return topo.comandante() == esperado, "o apelido da conta do código")
	_exigir(_servidor.tem_conta() and _guardado() != antes, "a conta nova não ficou guardada")
	print("ENTROU %s" % topo.comandante())


func _codigo_gasto() -> void:
	await _abrir_a_tela()
	if _falhou:
		return
	var antes: String = _guardado()
	_escrever(_codigo)
	_apertar(_botao("Confirmar/Botoes/Trocar"))
	await _esperar(func() -> bool: return not _botao("Trazer/Linha/Entrar").disabled, "a recusa do código gasto")
	if _falhou:
		return
	_exigir(_aviso().begins_with("Este código não vale mais") and _guardado() == antes, "o código valeu duas vezes")


func _na_tela() -> void:
	await _esperar(func() -> bool: return _principal.tela() is TelaDeCodigo, "a tela do código")


func _escrever(codigo: String) -> void:
	var campo: LineEdit = _controle("Trazer/Linha/Campo")
	campo.text = codigo
	campo.text_submitted.emit(codigo)


## O que o aparelho guarda, sem escrever em lugar nenhum: é segredo.
func _guardado() -> String:
	var tudo: String = ""
	for arquivo: String in GUARDADOS:
		if FileAccess.file_exists(arquivo):
			tudo += FileAccess.get_file_as_string(arquivo)
	return tudo


func _aviso() -> String:
	return (_principal.tela() as TelaDeCodigo).aviso()


func _controle(caminho: String) -> Control:
	return _principal.tela().get_node(CONTEUDO + caminho)


func _botao(caminho: String) -> Button:
	return _controle(caminho)
