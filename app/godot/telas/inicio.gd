class_name TelaDeInicio
extends Tela
## Na primeira vez, a abertura: a história, o nome e direto para a lição 1.
## Depois, a porta de entrada, provisória até a Base (G12).

## Sem conta que sirva, o jogador só segue criando outra.
const SEM_CONTA: Array[String] = ["token_invalido", "conta_nao_lida"]

## Entre criar a conta e a lição 1.
var _abrindo: bool = false

@onready var _servidor: ClienteDoJogo = Servidor
@onready var _comandante: Label = $Margem/Coluna/Comandante
@onready var _historia: Control = $Margem/Coluna/Historia
@onready var _espaco: Control = $Margem/Coluna/Espaco
@onready var _aviso: Label = $Margem/Coluna/Aviso
@onready var _conta: Control = $Margem/Coluna/Conta
@onready var _apelido: LineEdit = $Margem/Coluna/Conta/Apelido
@onready var _criar: Button = $Margem/Coluna/Conta/Botoes/Criar
@onready var _ja_joga: Button = $Margem/Coluna/Conta/Botoes/JaJoga
@onready var _tentar: Button = $Margem/Coluna/Tentar
@onready var _lutar: Button = $Margem/Coluna/Botoes/Lutar
@onready var _arena: Button = $Margem/Coluna/Botoes/Arena
@onready var _campanha: Button = $Margem/Coluna/Botoes/Campanha
@onready var _frota: Button = $Margem/Coluna/Botoes/Frota
@onready var _academia: Button = $Margem/Coluna/Botoes/Academia
@onready var _aparelho: Button = $Margem/Coluna/Botoes/Aparelho
@onready var _som: Button = $Margem/Coluna/Botoes/Som
@onready var _claroes: Button = $Margem/Coluna/Botoes/Claroes


func _ready() -> void:
	_servidor.conta_criada.connect(_ao_criar_conta)
	_servidor.conta_falhou.connect(_ao_falhar_conta)
	_servidor.jogador_recebido.connect(_ao_receber_jogador)
	_servidor.jogador_falhou.connect(_ao_falhar_jogador)
	_lutar.pressed.connect(_abrir_a_luta)
	_arena.pressed.connect(pediu_tela.emit.bind(Nome.DESAFIO))
	_campanha.pressed.connect(pediu_tela.emit.bind(Nome.CAMPANHA))
	_frota.pressed.connect(pediu_tela.emit.bind(Nome.FROTA))
	_academia.pressed.connect(pediu_tela.emit.bind(Nome.ACADEMIA))
	_aparelho.pressed.connect(pediu_tela.emit.bind(Nome.CODIGO))
	_ja_joga.pressed.connect(pediu_tela.emit.bind(Nome.CODIGO))
	_som.pressed.connect(_trocar_som)
	_claroes.pressed.connect(_trocar_claroes)
	_escrever_ajustes()
	_criar.pressed.connect(_criar_conta)
	_apelido.text_submitted.connect(_criar_conta.unbind(1))
	_tentar.pressed.connect(_ver_jogador)
	_mostrar_conta(_servidor.tem_conta())
	if _servidor.tem_conta():
		_servidor.ver_jogador()
	elif _servidor.guarda_conta():
		# O erro só chega uma vez, ao abrir o jogo, e o jogador pode voltar aqui depois.
		_avisar(tr("ERRO_CONTA_NAO_LIDA"))


## Se o botão perdeu o foco, a tecla de confirmar ainda abre a luta.
func _unhandled_input(evento: InputEvent) -> void:
	var sem_foco: bool = get_viewport().gui_get_focus_owner() == null
	if sem_foco and _lutar.is_visible_in_tree() and evento.is_action_pressed(&"ui_accept"):
		get_viewport().set_input_as_handled()
		_lutar.pressed.emit()


func aviso() -> String:
	return _aviso.text


func comandante() -> String:
	return _comandante.text


func _mostrar_conta(tem: bool) -> void:
	_historia.visible = not tem
	# Na abertura, a história precisa do lugar dele.
	_espaco.visible = tem
	_conta.visible = not tem
	_lutar.visible = tem
	_arena.visible = tem
	_campanha.visible = tem
	_frota.visible = tem
	_academia.visible = tem
	_aparelho.visible = tem
	_som.visible = tem
	_claroes.visible = tem
	_escrever_o_botao()
	_tentar.hide()
	if tem:
		_lutar.grab_focus()
	else:
		_apelido.grab_focus()


## Até a primeira vitória, o botão leva à lição 1: o treino ainda está fechado.
func _escrever_o_botao() -> void:
	_lutar.text = "INICIO_PRIMEIRA_LUTA" if _servidor.primeira_luta() else "INICIO_LUTAR"


func _trocar_som() -> void:
	Ajustes.com_som = not Ajustes.com_som
	_escrever_ajustes()


func _trocar_claroes() -> void:
	Ajustes.reduzir_claroes = not Ajustes.reduzir_claroes
	_escrever_ajustes()


func _escrever_ajustes() -> void:
	_som.text = "AJUSTE_SOM_LIGADO" if Ajustes.com_som else "AJUSTE_SOM_DESLIGADO"
	_claroes.text = "AJUSTE_CLAROES_REDUZIDOS" if Ajustes.reduzir_claroes else "AJUSTE_CLAROES_NORMAIS"


func _abrir_a_luta() -> void:
	if not _servidor.primeira_luta():
		pediu_tela.emit(Nome.TREINO)
		return
	_servidor.escolher_licao(1, 1)
	pediu_tela.emit(Nome.BATALHA)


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


func _ver_jogador() -> void:
	_tentar.hide()
	_lutar.grab_focus()
	_avisar("")
	_servidor.ver_jogador()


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
	_apelido.grab_focus()


func _ao_receber_jogador(apelido: String) -> void:
	_sair_do_formulario()
	_comandante.text = tr("INICIO_COMANDANTE") % apelido
	_comandante.show()
	_tentar.hide()
	_avisar("")
	_escrever_o_botao()
	if _abrindo and _servidor.primeira_luta():
		_abrir_a_luta()
	_abrindo = false


func _ao_falhar_jogador(codigo: String, mensagem: String) -> void:
	_sair_do_formulario()
	_avisar(_texto_da_falha(codigo, mensagem))
	if codigo in SEM_CONTA:
		_comandante.hide()
		_mostrar_conta(false)
	else:
		_tentar.show()


func _avisar(texto: String) -> void:
	_aviso.text = texto
	_aviso.visible = not texto.is_empty()
