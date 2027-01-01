class_name TelaDeTreino
extends Tela
## Contra o computador, em três forças, e as portas da Academia e do campo de provas. A luta
## contra o computador não paga nem gasta luta do dia, e o rival só aparece com a luta já decidida.

@onready var _servidor: ClienteDoJogo = Servidor
@onready var _facil: Button = $Margem/Coluna/Rolagem/Conteudo/Facil
@onready var _parecido: Button = $Margem/Coluna/Rolagem/Conteudo/Parecido
@onready var _dificil: Button = $Margem/Coluna/Rolagem/Conteudo/Dificil
@onready var _academia: Button = $Margem/Coluna/Rolagem/Conteudo/Academia
@onready var _provas: Button = $Margem/Coluna/Rolagem/Conteudo/Provas
@onready var _voltar: Button = $Margem/Coluna/Voltar


func _ready() -> void:
	_facil.pressed.connect(_treinar.bind("facil"))
	_parecido.pressed.connect(_treinar.bind("parecido"))
	_dificil.pressed.connect(_treinar.bind("dificil"))
	_academia.pressed.connect(pediu_tela.emit.bind(Nome.ACADEMIA))
	_provas.pressed.connect(pediu_tela.emit.bind(Nome.PROVAS))
	_voltar.pressed.connect(pediu_voltar.emit)
	_deixar_rolar($Margem/Coluna/Rolagem/Conteudo as Control)
	_parecido.grab_focus()


func _treinar(forca: String) -> void:
	_servidor.escolher_treino(forca)
	pediu_tela.emit(Nome.BATALHA)
