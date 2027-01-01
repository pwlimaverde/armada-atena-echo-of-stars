class_name TelaDoPerfil
extends Tela
## Quem é o comandante, os ajustes deste aparelho e a porta para levar a conta a outro.

@onready var _servidor: ClienteDoJogo = Servidor
@onready var _nivel: Label = $Margem/Coluna/Nivel
@onready var _falta: Label = $Margem/Coluna/Falta
@onready var _som: Button = $Margem/Coluna/Botoes/Som
@onready var _claroes: Button = $Margem/Coluna/Botoes/Claroes
@onready var _aparelho: Button = $Margem/Coluna/Botoes/Aparelho


func _ready() -> void:
	_servidor.jogador_recebido.connect(_mostrar.unbind(1))
	_som.pressed.connect(_trocar_som)
	_claroes.pressed.connect(_trocar_claroes)
	_aparelho.pressed.connect(pediu_tela.emit.bind(Nome.CODIGO))
	_mostrar()
	_escrever_ajustes()
	_som.grab_focus()


func _mostrar() -> void:
	_nivel.text = _servidor.nivel()
	_falta.text = _servidor.falta_para_o_nivel()


func _trocar_som() -> void:
	Ajustes.com_som = not Ajustes.com_som
	_escrever_ajustes()


func _trocar_claroes() -> void:
	Ajustes.reduzir_claroes = not Ajustes.reduzir_claroes
	_escrever_ajustes()


func _escrever_ajustes() -> void:
	_som.text = "AJUSTE_SOM_LIGADO" if Ajustes.com_som else "AJUSTE_SOM_DESLIGADO"
	_claroes.text = "AJUSTE_CLAROES_REDUZIDOS" if Ajustes.reduzir_claroes else "AJUSTE_CLAROES_NORMAIS"
