class_name Topo
extends MarginContainer
## Nome, rank, nível, experiência e moedas, em todas as telas menos na luta.

@onready var _servidor: ClienteDoJogo = Servidor
@onready var _comandante: Label = $Linha/Comandante
@onready var _nivel: Label = $Linha/Nivel
@onready var _experiencia: ProgressBar = $Linha/Experiencia
@onready var _moedas: Label = $Linha/Moedas


func _ready() -> void:
	_servidor.jogador_recebido.connect(_mostrar)
	_servidor.formacao_guardada.connect(_mostrar_numeros)
	_servidor.peca_evoluida.connect(_mostrar_numeros)
	_servidor.conta_criada.connect(_limpar)
	_servidor.conta_trocada.connect(_limpar)
	_limpar()


## Vazio até o servidor dizer de quem é a conta.
func comandante() -> String:
	return _comandante.text


func moedas() -> String:
	return _moedas.text


func _limpar() -> void:
	_comandante.text = ""
	_nivel.text = ""
	_moedas.text = ""
	_experiencia.hide()


func _mostrar(apelido: String) -> void:
	_comandante.text = tr("INICIO_COMANDANTE") % apelido
	_mostrar_numeros()


func _mostrar_numeros() -> void:
	_nivel.text = _servidor.nivel()
	_moedas.text = tr("TOPO_MOEDAS") % _servidor.moedas()
	var fracao: float = _servidor.fracao_do_nivel()
	_experiencia.visible = fracao >= 0.0
	_experiencia.value = fracao
