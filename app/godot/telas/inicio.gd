class_name TelaDeInicio
extends Tela
## Na primeira vez, a abertura: a história, o nome e direto para a lição 1.
## Depois, a Base.

## Sem conta que sirva, o jogador só segue criando outra.
const SEM_CONTA: Array[String] = ["token_invalido", "conta_nao_lida"]

## Entre criar a conta e a lição 1.
var _abrindo: bool = false
## As lições e as missões desta visita já chegaram. Antes, o passo mostrado poderia ser o antigo.
var _com_progresso: bool = false

@onready var _servidor: ClienteDoJogo = Servidor
@onready var _titulos: Array[Control] = [$Margem/Coluna/Titulo, $Margem/Coluna/Subtitulo]
@onready var _historia: Control = $Margem/Coluna/Historia
@onready var _aviso: Label = $Margem/Coluna/Aviso
@onready var _conta: Control = $Margem/Coluna/Conta
@onready var _apelido: LineEdit = $Margem/Coluna/Conta/Apelido
@onready var _criar: Button = $Margem/Coluna/Conta/Botoes/Criar
@onready var _ja_joga: Button = $Margem/Coluna/Conta/Botoes/JaJoga
@onready var _tentar: Button = $Margem/Coluna/Tentar
@onready var _base: PainelDaBase = $Margem/Coluna/Base


func _ready() -> void:
	_servidor.conta_criada.connect(_ao_criar_conta)
	_servidor.conta_falhou.connect(_ao_falhar_conta)
	_servidor.jogador_recebido.connect(_ao_receber_jogador.unbind(1))
	_servidor.jogador_falhou.connect(_ao_falhar_jogador)
	_servidor.base_recebida.connect(_ao_receber_base)
	_servidor.base_falhou.connect(_ao_falhar_base)
	_base.pediu_tela.connect(pediu_tela.emit)
	_ja_joga.pressed.connect(pediu_tela.emit.bind(Nome.CODIGO))
	_criar.pressed.connect(_criar_conta)
	_apelido.text_submitted.connect(_criar_conta.unbind(1))
	_tentar.pressed.connect(_buscar)
	_mostrar_conta(_servidor.tem_conta())
	if _servidor.tem_conta():
		_buscar()
	elif _servidor.guarda_conta():
		# O erro só chega uma vez, ao abrir o jogo, e o jogador pode voltar aqui depois.
		_avisar(tr("ERRO_CONTA_NAO_LIDA"))


## Se o botão perdeu o foco, a tecla de confirmar ainda dá o próximo passo.
func _unhandled_input(evento: InputEvent) -> void:
	var sem_foco: bool = get_viewport().gui_get_focus_owner() == null
	if sem_foco and _base.passo().is_visible_in_tree() and evento.is_action_pressed(&"ui_accept"):
		get_viewport().set_input_as_handled()
		_base.passo().pressed.emit()


func com_barra() -> bool:
	return not _conta.visible


func aviso() -> String:
	return _aviso.text


func base() -> PainelDaBase:
	return _base


func _mostrar_conta(tem: bool) -> void:
	_historia.visible = not tem
	for titulo: Control in _titulos:
		titulo.visible = not tem
	_conta.visible = not tem
	_base.visible = tem
	_tentar.hide()
	mudou_a_barra.emit()
	if not tem:
		_focar_campo(_apelido)


func _criar_conta() -> void:
	# Enter no campo não passa pelo botão. Um segundo pedido poderia criar outra conta.
	if _criar.disabled:
		return
	_ocupar(true)
	_avisar(tr("CONTA_CRIANDO"))
	_servidor.criar_conta(_apelido.text)


func _ocupar(ocupado: bool) -> void:
	_criar.disabled = ocupado
	_ja_joga.disabled = ocupado
	_apelido.editable = not ocupado


func _buscar() -> void:
	_tentar.hide()
	_avisar("")
	_com_progresso = false
	_base.esperar()
	_servidor.ver_jogador()
	_servidor.ver_base()


func _ao_criar_conta() -> void:
	# O formulário fica travado até a resposta: um toque a mais pediria treino, que está fechado.
	_abrindo = true
	_servidor.ver_jogador()


func _sair_do_formulario() -> void:
	if _abrindo and _conta.visible:
		_ocupar(false)
		_mostrar_conta(true)


func _ao_falhar_conta(codigo: String, mensagem: String) -> void:
	_ocupar(false)
	_avisar(_texto_da_falha(codigo, mensagem))
	_focar_campo(_apelido)


func _ao_receber_jogador() -> void:
	_sair_do_formulario()
	_base.mostrar_o_jogador()
	var abrindo: bool = _abrindo
	_abrindo = false
	if abrindo and _servidor.primeira_luta():
		_base.passo().pressed.emit()
	elif abrindo:
		_buscar()
	elif _com_progresso:
		_mostrar_o_passo()


func _ao_falhar_jogador(codigo: String, mensagem: String) -> void:
	_sair_do_formulario()
	_avisar(_texto_da_falha(codigo, mensagem))
	if codigo in SEM_CONTA:
		_mostrar_conta(false)
	else:
		_base.falhar()
		_oferecer_de_novo()


func _ao_receber_base() -> void:
	_com_progresso = true
	_mostrar_o_passo()


func _mostrar_o_passo() -> void:
	var estava: bool = _base.passo().visible
	_base.mostrar_o_passo()
	if not estava and _base.passo().visible and not _tentar.visible:
		_base.passo().grab_focus()


func _ao_falhar_base(codigo: String, mensagem: String) -> void:
	# Sem conta que sirva, quem avisa é a resposta do jogador.
	if _conta.visible or codigo in SEM_CONTA:
		return
	_avisar(_texto_da_falha(codigo, mensagem))
	_base.falhar()
	_oferecer_de_novo()


func _oferecer_de_novo() -> void:
	_tentar.show()
	_tentar.grab_focus()


func _avisar(texto: String) -> void:
	_aviso.text = texto
	_aviso.visible = not texto.is_empty()
