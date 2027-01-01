class_name BarraDeNavegacao
extends MarginContainer
## As cinco abas. Deitada, a barra fica do lado esquerdo, e em pé, embaixo.

signal tocou(aba: Tela.Nome)

const TEXTOS: Dictionary[Tela.Nome, String] = {
	Tela.Nome.INICIO: "ABA_BASE",
	Tela.Nome.FROTA: "ABA_FROTA",
	Tela.Nome.CAMPANHA: "ABA_CAMPANHA",
	Tela.Nome.TREINO: "ABA_TREINAR",
	Tela.Nome.PERFIL: "ABA_PERFIL",
}

var _botoes: Dictionary[Tela.Nome, Button] = {}

@onready var _abas: BoxContainer = $Abas


func _ready() -> void:
	for nome: Tela.Nome in TEXTOS:
		var novo: Button = Button.new()
		novo.auto_translate_mode = Node.AUTO_TRANSLATE_MODE_DISABLED
		novo.custom_minimum_size = Vector2(120, Tela.LADO_MINIMO)
		novo.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		novo.pressed.connect(tocou.emit.bind(nome))
		_abas.add_child(novo)
		_botoes[nome] = novo


func deitar(deitada: bool) -> void:
	_abas.vertical = deitada


## A aba aberta tem outra borda e uma marca no nome.
func marcar(aberta: Tela.Nome) -> void:
	for nome: Tela.Nome in _botoes:
		var texto: String = tr(TEXTOS[nome])
		_botoes[nome].text = tr("ABA_ABERTA") % texto if nome == aberta else texto
		_botoes[nome].theme_type_variation = &"AbaAberta" if nome == aberta else &"Aba"


func aba(nome: Tela.Nome) -> Button:
	return _botoes[nome]
