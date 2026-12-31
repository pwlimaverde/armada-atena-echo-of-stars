class_name TelaDeInicio
extends Tela
## Porta de entrada provisória. A abertura (G7) e a Base (G12) tomam o lugar dela.

@onready var _lutar: Button = $Margem/Coluna/Lutar


func _ready() -> void:
	_lutar.pressed.connect(pediu_tela.emit.bind(Nome.BATALHA))
	_lutar.grab_focus()


## Se o botão perdeu o foco, a tecla de confirmar ainda abre a luta.
func _unhandled_input(evento: InputEvent) -> void:
	var sem_foco: bool = get_viewport().gui_get_focus_owner() == null
	if sem_foco and is_visible_in_tree() and evento.is_action_pressed(&"ui_accept"):
		get_viewport().set_input_as_handled()
		_lutar.pressed.emit()
