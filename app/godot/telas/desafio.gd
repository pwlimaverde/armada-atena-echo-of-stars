class_name TelaDeDesafio
extends Tela
## A Arena antes da luta: quantas lutas com prêmio restam hoje e um toque para desafiar.
## O rival só vem com a luta já decidida, e é a batalha que o apresenta.

@onready var _servidor: ClienteDoJogo = Servidor
@onready var _aviso: Label = $Margem/Coluna/Aviso
@onready var _tentar: Button = $Margem/Coluna/Tentar
@onready var _desafiar: Button = $Margem/Coluna/Botoes/Desafiar
@onready var _treinar: Button = $Margem/Coluna/Botoes/Treinar
@onready var _voltar: Button = $Margem/Coluna/Botoes/Voltar


func _ready() -> void:
	_servidor.jogador_recebido.connect(_ao_receber_jogador.unbind(1))
	_servidor.jogador_falhou.connect(_ao_falhar_jogador)
	_tentar.pressed.connect(_buscar)
	_desafiar.pressed.connect(_lutar.bind(true))
	_treinar.pressed.connect(_lutar.bind(false))
	_voltar.pressed.connect(pediu_voltar.emit)
	_buscar()


func aviso() -> String:
	return _aviso.text


## O dia pode ter virado, e a última luta já conta.
func _buscar() -> void:
	_tentar.hide()
	_desafiar.disabled = true
	_voltar.grab_focus()
	_aviso.text = tr("ARENA_CARREGANDO")
	_servidor.ver_jogador()


func _lutar(na_arena: bool) -> void:
	_servidor.escolher_arena(na_arena)
	pediu_tela.emit(Nome.BATALHA)


func _ao_receber_jogador() -> void:
	var restam: int = _servidor.lutas_restantes()
	_tentar.hide()
	# A última do dia pode estar paga e ainda não vista: desafiar busca a mesma luta.
	_desafiar.disabled = restam <= 0 and not _servidor.tem_luta_da_arena_pendente()
	_aviso.text = tr("ARENA_RESTAM") % restam if restam > 0 else tr("ARENA_ENCERRADA")
	(_treinar if _desafiar.disabled else _desafiar).grab_focus()


func _ao_falhar_jogador(codigo: String, mensagem: String) -> void:
	_aviso.text = _texto_da_falha(codigo, mensagem)
	_tentar.show()
	_tentar.grab_focus()
