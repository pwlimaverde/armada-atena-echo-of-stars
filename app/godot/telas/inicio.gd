class_name TelaDeInicio
extends Tela
## Porta de entrada provisória. A abertura (G7) e a Base (G12) tomam o lugar dela.

@onready var _lutar: Button = $Margem/Coluna/Lutar


func _ready() -> void:
	_lutar.pressed.connect(pediu_tela.emit.bind(Nome.BATALHA))
	_lutar.grab_focus()
