class_name TelaDaAcademia
extends Tela
## As lições: quais estão concluídas, qual fazer agora e o que abre as outras.

@onready var _servidor: ClienteDoJogo = Servidor
@onready var _aviso: Label = $Margem/Coluna/Rolagem/Conteudo/Aviso
@onready var _licoes: Control = $Margem/Coluna/Rolagem/Conteudo/Licoes
@onready var _tentar: Button = $Margem/Coluna/Tentar
@onready var _voltar: Button = $Margem/Coluna/Voltar


func _ready() -> void:
	_servidor.academia_recebida.connect(_mostrar)
	_servidor.academia_falhou.connect(_ao_falhar)
	_tentar.pressed.connect(_buscar)
	_voltar.pressed.connect(pediu_voltar.emit)
	_buscar()


func aviso() -> String:
	return _aviso.text


## O botão da lição, ou nulo se a lista ainda não chegou.
func botao(licao: int) -> Button:
	return _licoes.get_node_or_null(str(licao))


func _buscar() -> void:
	_tentar.hide()
	_voltar.grab_focus()
	_aviso.text = tr("ACADEMIA_CARREGANDO")
	_servidor.ver_academia()


func _mostrar() -> void:
	for antigo: Node in _licoes.get_children():
		_licoes.remove_child(antigo)
		antigo.queue_free()
	var academia: AcademiaDoJogador = _servidor.academia()
	var numeros: PackedInt32Array = academia.licoes()
	var feitas: int = 0
	var da_vez: Button = null
	for numero: int in numeros:
		var novo: Button = _novo_botao(_licoes, Vector2(560, LADO_MINIMO), _abrir.bind(numero))
		novo.name = str(numero)
		if academia.feita(numero):
			feitas += 1
			novo.text = tr("ACADEMIA_LICAO_FEITA") % [numero, academia.titulo(numero)]
		elif academia.aberta(numero):
			novo.text = tr("ACADEMIA_LICAO_ABERTA") % [numero, academia.titulo(numero)]
			da_vez = novo if da_vez == null else da_vez
		else:
			novo.text = tr("ACADEMIA_LICAO_FECHADA") % [numero, academia.titulo(numero), numero - 1]
			novo.disabled = true
	_deixar_rolar(_licoes)
	_tentar.hide()
	_aviso.text = tr("ACADEMIA_FEITAS") % [feitas, numeros.size()]
	(_voltar if da_vez == null else da_vez).grab_focus()


func _abrir(licao: int) -> void:
	if _servidor.academia().escolher(licao):
		pediu_tela.emit(Nome.LICAO)


func _ao_falhar(codigo: String, mensagem: String) -> void:
	_aviso.text = _texto_da_falha(codigo, mensagem)
	_tentar.show()
	_tentar.grab_focus()
