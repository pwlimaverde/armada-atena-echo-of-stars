class_name TelaDaMissao
extends Tela
## Uma missão da campanha: a história, a dica, a frota inimiga e a melhor marca. Lutar usa a
## formação em uso no rank do capítulo, e é ela que "Preparar a frota" abre.

@onready var _servidor: ClienteDoJogo = Servidor
@onready var _rolagem: ScrollContainer = $Margem/Coluna/Rolagem
@onready var _numero: Label = $Margem/Coluna/Rolagem/Conteudo/Numero
@onready var _titulo: Label = $Margem/Coluna/Rolagem/Conteudo/Titulo
@onready var _historia: Label = $Margem/Coluna/Rolagem/Conteudo/Historia
@onready var _dica: Label = $Margem/Coluna/Rolagem/Conteudo/Dica
@onready var _premio: Label = $Margem/Coluna/Rolagem/Conteudo/Premio
@onready var _titulo_do_rival: Label = $Margem/Coluna/Rolagem/Conteudo/TituloDoRival
@onready var _rival: Label = $Margem/Coluna/Rolagem/Conteudo/Rival
@onready var _aviso: Label = $Margem/Coluna/Rolagem/Conteudo/Aviso
@onready var _frota: Label = $Margem/Coluna/Rolagem/Conteudo/Frota
@onready var _voltar: Button = $Margem/Coluna/Botoes/Voltar
@onready var _preparar: Button = $Margem/Coluna/Botoes/Preparar
@onready var _lutar: Button = $Margem/Coluna/Botoes/Lutar


func _ready() -> void:
	_servidor.campanha_recebida.connect(_mostrar)
	_servidor.campanha_falhou.connect(_ao_falhar)
	_voltar.pressed.connect(pediu_voltar.emit)
	_preparar.pressed.connect(pediu_tela.emit.bind(Nome.FROTA))
	_lutar.pressed.connect(pediu_troca.emit.bind(Nome.BATALHA))
	_servidor.escolher_missao()
	_mostrar()
	if _servidor.campanha().espera_a_copia():
		# O jogador pode ter voltado agora da montagem, com a formação que faltava.
		_avisar(tr("CAMPANHA_CARREGANDO"))
		_servidor.ver_campanha()


func aviso() -> String:
	return _aviso.text


func _mostrar() -> void:
	var campanha: CampanhaDoJogador = _servidor.campanha()
	_numero.text = tr("MISSAO_NUMERO") % [campanha.escolhida(), campanha.quantidade_de_missoes()]
	_titulo.text = campanha.titulo()
	_historia.text = campanha.historia()
	_dica.text = campanha.dica()
	if campanha.estrelas() > 0:
		_premio.text = tr("MISSAO_VENCIDA") % campanha.estrelas()
	else:
		_premio.text = tr("LICAO_PREMIO") % campanha.premio()
	_rival.text = "\n".join(campanha.frota_do_rival())
	_frota.text = TelaDaCampanha.texto_da_frota(self, campanha.rank())
	var espera: bool = campanha.espera_a_copia()
	_titulo_do_rival.visible = not espera
	_rival.visible = not espera
	_avisar(tr("MISSAO_ESPERA_A_COPIA") if espera else "")
	_lutar.disabled = espera
	(_preparar if espera else _lutar).grab_focus()
	_rolagem.scroll_vertical = 0


func _avisar(texto: String) -> void:
	_aviso.text = texto
	_aviso.visible = not texto.is_empty()


func _ao_falhar(codigo: String, mensagem: String) -> void:
	_avisar(_texto_da_falha(codigo, mensagem))
