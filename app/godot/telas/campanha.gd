class_name TelaDaCampanha
extends Tela
## Os capítulos, com os Faróis, as missões e as estrelas. O que está fechado diz como abrir.

## O nome da Prata pede outro artigo.
const PRATA: int = 1

@onready var _servidor: ClienteDoJogo = Servidor
@onready var _aviso: Label = $Margem/Coluna/Rolagem/Conteudo/Aviso
@onready var _missoes: Control = $Margem/Coluna/Rolagem/Conteudo/Missoes
@onready var _tentar: Button = $Margem/Coluna/Tentar
@onready var _voltar: Button = $Margem/Coluna/Voltar


## O texto que diz com que frota as missões do rank lutam.
static func texto_da_frota(tela: Tela, rank: int) -> String:
	return tela.tr("CAMPANHA_FROTA_PRATA" if rank == PRATA else "CAMPANHA_FROTA") % tela.tr("RANK_%d" % rank)


func _ready() -> void:
	_servidor.campanha_recebida.connect(_mostrar)
	_servidor.campanha_falhou.connect(_ao_falhar)
	_tentar.pressed.connect(_buscar)
	_voltar.pressed.connect(pediu_voltar.emit)
	_buscar()


func aviso() -> String:
	return _aviso.text


## O botão da missão, ou nulo se a lista ainda não chegou.
func botao(missao: int) -> Button:
	return _missoes.get_node_or_null("Missao%d" % missao)


## O texto do Farol, ou nulo se a lista ainda não chegou.
func farol(numero: int) -> Label:
	return _missoes.get_node_or_null("Farol%d" % numero)


func _buscar() -> void:
	_tentar.hide()
	_voltar.grab_focus()
	_aviso.text = tr("CAMPANHA_CARREGANDO")
	_servidor.ver_campanha()


func _mostrar() -> void:
	for antigo: Node in _missoes.get_children():
		_missoes.remove_child(antigo)
		antigo.queue_free()
	var campanha: CampanhaDoJogador = _servidor.campanha()
	var ranks: PackedInt32Array = campanha.capitulos()
	for posicao: int in ranks.size():
		_mostrar_capitulo(campanha, posicao + 1, ranks[posicao])
	_deixar_rolar(_missoes)
	_tentar.hide()
	_aviso.text = campanha.resumo()
	var da_vez: Button = botao(campanha.da_vez())
	(_voltar if da_vez == null else da_vez).grab_focus()


func _mostrar_capitulo(campanha: CampanhaDoJogador, numero: int, rank: int) -> void:
	_novo_texto(tr("CAMPANHA_CAPITULO") % [numero, campanha.nome_do_capitulo(rank)]).theme_type_variation = &"Aviso"
	_novo_texto(texto_da_frota(self, rank))
	var ultimo_farol: int = 0
	for missao: int in campanha.missoes_do_capitulo(rank):
		var da_missao: int = campanha.farol_da_missao(missao)
		if da_missao != ultimo_farol:
			ultimo_farol = da_missao
			_novo_texto(campanha.texto_do_farol(da_missao)).name = "Farol%d" % da_missao
		var novo: Button = _novo_botao(_missoes, Vector2(640, LADO_MINIMO), _abrir.bind(missao))
		novo.name = "Missao%d" % missao
		novo.text = campanha.texto_da_missao(missao)
		novo.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
		novo.disabled = not campanha.aberta(missao)


func _novo_texto(texto: String) -> Label:
	var novo: Label = Label.new()
	novo.auto_translate_mode = Node.AUTO_TRANSLATE_MODE_DISABLED
	novo.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	novo.text = texto
	_missoes.add_child(novo)
	return novo


func _abrir(missao: int) -> void:
	if _servidor.campanha().escolher(missao):
		pediu_tela.emit(Nome.MISSAO)


func _ao_falhar(codigo: String, mensagem: String) -> void:
	_aviso.text = _texto_da_falha(codigo, mensagem)
	_tentar.show()
	_tentar.grab_focus()
