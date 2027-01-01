class_name TelaDeCodigo
extends Tela
## Leva a conta a outro aparelho, com um código de uso único, ou traz a de outro para cá.
## Trazer passa por cima da conta guardada aqui: por isso a tela pergunta antes.

var _entrando: bool = false
## No relógio do jogo, quando o código que está na tela vence.
var _vence_em: int = 0

@onready var _servidor: ClienteDoJogo = Servidor
@onready var _aviso: Label = $Margem/Coluna/Rolagem/Conteudo/Aviso
@onready var _levar: Control = $Margem/Coluna/Rolagem/Conteudo/Levar
@onready var _codigo: Label = $Margem/Coluna/Rolagem/Conteudo/Levar/Codigo
@onready var _prazo: Label = $Margem/Coluna/Rolagem/Conteudo/Levar/Prazo
@onready var _criar: Button = $Margem/Coluna/Rolagem/Conteudo/Levar/Criar
@onready var _trazer: Control = $Margem/Coluna/Rolagem/Conteudo/Trazer
@onready var _campo: LineEdit = $Margem/Coluna/Rolagem/Conteudo/Trazer/Linha/Campo
@onready var _entrar: Button = $Margem/Coluna/Rolagem/Conteudo/Trazer/Linha/Entrar
@onready var _confirmar: Control = $Margem/Coluna/Rolagem/Conteudo/Confirmar
@onready var _manter: Button = $Margem/Coluna/Rolagem/Conteudo/Confirmar/Botoes/Manter
@onready var _trocar: Button = $Margem/Coluna/Rolagem/Conteudo/Confirmar/Botoes/Trocar
@onready var _voltar: Button = $Margem/Coluna/Voltar
@onready var _relogio: Timer = $Relogio


func _ready() -> void:
	_servidor.codigo_criado.connect(_ao_criar_codigo)
	_servidor.codigo_falhou.connect(_ao_falhar_codigo)
	_servidor.conta_trocada.connect(_ao_trocar_conta)
	_servidor.entrada_falhou.connect(_ao_falhar_entrada)
	_criar.pressed.connect(_criar_codigo)
	_entrar.pressed.connect(_conferir_entrada)
	_campo.text_submitted.connect(_conferir_entrada.unbind(1))
	_manter.pressed.connect(_perguntar.bind(false))
	_trocar.pressed.connect(_entrar_na_conta)
	_voltar.pressed.connect(pediu_voltar.emit)
	_relogio.timeout.connect(_escrever_prazo)
	_levar.visible = _servidor.tem_conta()
	if _levar.visible:
		_criar.grab_focus()
	else:
		_focar_campo(_campo)


## A conta nova precisa chegar nesta tela: em outra, o jogador veria os dados da antiga.
func pode_sair() -> bool:
	return not _entrando


func com_barra() -> bool:
	return _servidor.tem_conta()


func aviso() -> String:
	return _aviso.text


func _criar_codigo() -> void:
	_criar.disabled = true
	_avisar(tr("CODIGO_CRIANDO"))
	_servidor.criar_codigo()


func _ao_criar_codigo(codigo: String, segundos: int) -> void:
	_criar.disabled = false
	_criar.text = "CODIGO_CRIAR_OUTRO"
	_avisar("")
	_codigo.text = codigo
	_vence_em = Time.get_ticks_msec() + segundos * 1000
	_mostrar_codigo(true)
	_escrever_prazo()


func _ao_falhar_codigo(codigo: String, mensagem: String) -> void:
	_criar.disabled = false
	_avisar(_texto_da_falha(codigo, mensagem))


func _mostrar_codigo(mostrar: bool) -> void:
	_codigo.visible = mostrar
	_prazo.visible = mostrar
	if mostrar:
		_relogio.start()
	else:
		_relogio.stop()


func _escrever_prazo() -> void:
	var restam: int = ceili((_vence_em - Time.get_ticks_msec()) / 1000.0)
	if restam > 0:
		@warning_ignore("integer_division")
		_prazo.text = tr("CODIGO_PRAZO") % [restam / 60, restam % 60]
		return
	_mostrar_codigo(false)
	_avisar(tr("CODIGO_VENCEU"))


func _conferir_entrada() -> void:
	# Enter no campo não passa pelo botão.
	if _entrando or _confirmar.visible:
		return
	if _campo.text.strip_edges().is_empty():
		_avisar(tr("CODIGO_VAZIO"))
		_focar_campo(_campo)
	elif _servidor.guarda_conta():
		_avisar("")
		_perguntar(true)
	else:
		_entrar_na_conta()


## Com a pergunta na tela, só há duas saídas: manter a conta ou trocá-la.
func _perguntar(perguntar: bool) -> void:
	_confirmar.visible = perguntar
	_trazer.visible = not perguntar
	_levar.visible = not perguntar and _servidor.tem_conta()
	if perguntar:
		_manter.grab_focus()
	else:
		_focar_campo(_campo)


func _entrar_na_conta() -> void:
	if _entrando:
		return
	_ocupar(true)
	_avisar(tr("CODIGO_ENTRANDO"))
	_servidor.entrar_com_codigo(_campo.text)


func _ocupar(ocupado: bool) -> void:
	_entrando = ocupado
	_campo.editable = not ocupado
	for botao: Button in [_criar, _entrar, _manter, _trocar, _voltar]:
		botao.disabled = ocupado


## A primeira tela busca o dono da conta nova.
func _ao_trocar_conta() -> void:
	_ocupar(false)
	pediu_aba.emit(Nome.INICIO)


func _ao_falhar_entrada(codigo: String, mensagem: String) -> void:
	_ocupar(false)
	_perguntar(false)
	_avisar(_texto_da_falha(codigo, mensagem))


func _avisar(texto: String) -> void:
	_aviso.text = texto
	_aviso.visible = not texto.is_empty()
