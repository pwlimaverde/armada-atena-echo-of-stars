class_name TelaDeEvolucao
extends Tela
## Evolução das peças: liberar, subir de nível e trocar atributos.
## Quem sabe custos e regras é a `EvolucaoDasPecas`; esta tela só desenha e repassa toques.

## Segundos sem toque para o botão de comprar voltar, depois que ele muda de oferta.
const INTERVALO: float = 0.8

var _evolucao: EvolucaoDasPecas
var _botoes: Dictionary[String, Button] = {}
## Um por nível: o título, a grade e os botões, pela letra.
var _titulos: Array[Label] = []
var _grades: Array[GridContainer] = []
var _letras: Array[Dictionary] = []
var _aviso_no_fim: String = ""
var _buscando: bool = false
## A peça e o nível do último desenho.
var _peca_desenhada: String = ""
var _nivel_desenhado: int = 0

@onready var _servidor: ClienteDoJogo = Servidor
@onready var _voltar: Button = $Margem/Coluna/Barra/Voltar
@onready var _moedas: Label = $Margem/Coluna/Barra/Moedas
@onready var _aviso: Label = $Margem/Coluna/Orientacao/Aviso
@onready var _tentar: Button = $Margem/Coluna/Orientacao/Tentar
@onready var _corpo: BoxContainer = $Margem/Coluna/Corpo
@onready var _lista: GridContainer = $Margem/Coluna/Corpo/Lista/Pecas
@onready var _rolagem: ScrollContainer = $Margem/Coluna/Corpo/Painel/Rolagem
@onready var _detalhe: VBoxContainer = $Margem/Coluna/Corpo/Painel/Rolagem/Detalhe
@onready var _nome_da_peca: Label = $Margem/Coluna/Corpo/Painel/Rolagem/Detalhe/Nome
@onready var _sobre: Label = $Margem/Coluna/Corpo/Painel/Rolagem/Detalhe/Sobre
@onready var _evoluir: Button = $Margem/Coluna/Corpo/Painel/Evoluir
@onready var _intervalo: Timer = $Intervalo


func _ready() -> void:
	_servidor.jogador_recebido.connect(_ao_receber_jogador.unbind(1))
	_servidor.jogador_falhou.connect(_ao_falhar_jogador)
	_servidor.peca_evoluida.connect(_ao_evoluir)
	_servidor.evolucao_falhou.connect(_ao_falhar_evolucao)
	_voltar.pressed.connect(pediu_voltar.emit)
	_voltar.grab_focus()
	_tentar.pressed.connect(_buscar)
	_evoluir.pressed.connect(_ao_apertar_evoluir)
	_evoluir.gui_input.connect(_ao_insistir)
	_intervalo.wait_time = INTERVALO
	_intervalo.timeout.connect(_desenhar)
	resized.connect(_ajustar_a_tela)
	_ajustar_a_tela()
	_corpo.hide()
	if _servidor.evolucao() != null:
		_montar()
	# O saldo pode ter mudado em uma luta. Com uma mudança a caminho, a resposta dela já o traz.
	if not _servidor.evoluindo():
		_buscar()


func aviso() -> String:
	return _aviso.text


func moedas() -> String:
	return _moedas.text


func peca(codigo: String) -> Button:
	return _botoes[codigo]


## O botão de uma letra, no lugar contado a partir de 0.
func atributo(lugar: int, letra: String) -> Button:
	return _letras[lugar][letra]


func evoluir() -> Button:
	return _evoluir


func _buscar() -> void:
	_buscando = true
	_tentar.hide()
	_avisar(tr("EVOLUCAO_CARREGANDO"))
	_servidor.ver_jogador()


## Em pé, a lista fica em cima e a peça escolhida embaixo.
func _ajustar_a_tela() -> void:
	var deitada: bool = size.x > size.y
	_corpo.vertical = not deitada
	_lista.columns = 2 if deitada else 3


## Uma vez por tela: as peças que existem não mudam aqui.
func _montar() -> void:
	_evolucao = _servidor.evolucao()
	for codigo: String in _evolucao.pecas():
		_botoes[codigo] = _novo_botao(_lista, Vector2(190, LADO_MINIMO), _ao_escolher.bind(codigo))
		_ocupar_a_coluna(_botoes[codigo])
	_deixar_rolar(_lista)
	_corpo.show()
	_desenhar()


func _criar_lugar() -> void:
	var lugar: int = _letras.size()
	var titulo: Label = Label.new()
	titulo.auto_translate_mode = Node.AUTO_TRANSLATE_MODE_DISABLED
	titulo.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	_detalhe.add_child(titulo)
	_titulos.append(titulo)
	var grade: GridContainer = GridContainer.new()
	grade.columns = 3
	_detalhe.add_child(grade)
	_grades.append(grade)
	var botoes: Dictionary[String, Button] = {}
	for letra: String in _evolucao.letras():
		botoes[letra] = _novo_botao(grade, Vector2(LADO_MINIMO, LADO_MINIMO), _ao_tocar_atributo.bind(lugar, letra))
		_ocupar_a_coluna(botoes[letra])
	_letras.append(botoes)
	_deixar_rolar(_detalhe)


func _ocupar_a_coluna(botao: Button) -> void:
	botao.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	botao.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART


func _desenhar() -> void:
	_moedas.text = tr("EVOLUCAO_MOEDAS") % _evolucao.moedas()
	var escolhida: String = _evolucao.escolhida()
	for codigo: String in _botoes:
		var liberada: bool = _evolucao.nivel(codigo) > 0
		_botoes[codigo].text = _nome(codigo) + "\n" + _situacao(codigo)
		_botoes[codigo].theme_type_variation = _aparencia(codigo == escolhida, liberada)
	_nome_da_peca.text = _nome(escolhida) + " - " + _situacao(escolhida)
	_sobre.text = tr("SOBRE_" + escolhida.to_upper())
	var nivel: int = _evolucao.nivel(escolhida)
	if nivel == 0 and not _evolucao.letras().is_empty():
		_sobre.text += "\n" + tr("EVOLUCAO_VEM_COM_LASER")
	while _letras.size() < _evolucao.lugares():
		_criar_lugar()
	for lugar: int in _letras.size():
		_desenhar_lugar(lugar)
	# O mesmo botão passa a vender o próximo nível: um toque que sobrou não pode comprá-lo.
	if escolhida == _peca_desenhada and nivel != _nivel_desenhado:
		_intervalo.start()
	_peca_desenhada = escolhida
	_nivel_desenhado = nivel
	var custo: int = _evolucao.custo(escolhida)
	if custo < 0:
		_evoluir.text = tr("EVOLUCAO_NIVEL_MAXIMO")
	elif nivel == 0:
		_evoluir.text = tr("EVOLUCAO_LIBERAR") % custo
	else:
		_evoluir.text = tr("EVOLUCAO_SUBIR") % [nivel + 1, custo]
	_evoluir.disabled = custo < 0 or _servidor.evoluindo() or not _intervalo.is_stopped()


func _desenhar_lugar(lugar: int) -> void:
	var existe: bool = lugar < _evolucao.lugares()
	_titulos[lugar].visible = existe
	_grades[lugar].visible = existe
	if not existe:
		return
	var em_uso: PackedStringArray = _evolucao.atributos()
	var do_proximo: bool = lugar >= em_uso.size()
	if lugar == 0:
		_titulos[lugar].text = tr("EVOLUCAO_ARMA_PRINCIPAL")
	else:
		_titulos[lugar].text = tr("EVOLUCAO_ATRIBUTO_NOVO" if do_proximo else "EVOLUCAO_ATRIBUTO") % (lugar + 1)
	var marcada: String = _evolucao.novo_atributo() if do_proximo else em_uso[lugar]
	var opcoes: PackedStringArray = _evolucao.opcoes(lugar)
	for letra: String in _letras[lugar]:
		var botao: Button = atributo(lugar, letra)
		botao.visible = letra in opcoes
		botao.text = _nome_do_atributo(letra)
		if letra == marcada:
			botao.text += "\n" + tr("EVOLUCAO_ESCOLHIDO" if do_proximo else "EVOLUCAO_EM_USO")
		botao.theme_type_variation = _aparencia(letra == marcada, false)
		botao.disabled = _servidor.evoluindo() or not _evolucao.pode(lugar, letra)


func _situacao(codigo: String) -> String:
	var nivel: int = _evolucao.nivel(codigo)
	return tr("EVOLUCAO_NAO_LIBERADA") if nivel == 0 else tr("EVOLUCAO_NIVEL") % nivel


## Maiúscula é arma, e minúscula é escudo.
func _nome_do_atributo(letra: String) -> String:
	return tr(("ARMA_" if letra == letra.to_upper() else "ESCUDO_") + letra.to_upper())


func _aparencia(marcado: bool, ocupado: bool) -> StringName:
	if marcado:
		return &"QuadranteEscolhido"
	return &"QuadranteOcupado" if ocupado else &"Quadrante"


func _avisar(texto: String) -> void:
	_aviso.text = texto


## A frase da recusa, o pedido a caminho ou, sem nenhum dos dois, a dica.
func _responder(recusa: String) -> void:
	_desenhar()
	if not recusa.is_empty():
		_avisar(recusa)
	elif _servidor.evoluindo():
		_avisar(tr("EVOLUCAO_ENVIANDO"))
	else:
		_avisar(tr("EVOLUCAO_DICA"))


func _ao_escolher(codigo: String) -> void:
	_evolucao.escolher(codigo)
	_rolagem.scroll_vertical = 0
	_responder("")


func _ao_tocar_atributo(lugar: int, letra: String) -> void:
	if lugar >= _evolucao.atributos().size():
		_responder(_evolucao.escolher_atributo(letra))
	elif not _servidor.evoluindo():
		_aviso_no_fim = tr("EVOLUCAO_TROCADO") % _nome(_evolucao.escolhida())
		_responder(_servidor.trocar_atributo(lugar, letra))


func _ao_apertar_evoluir() -> void:
	# Com pedido a caminho, o cliente ignora o toque; o aviso dele também não muda.
	if not _servidor.evoluindo():
		var escolhida: String = _evolucao.escolhida()
		var nova: bool = _evolucao.nivel(escolhida) == 0
		_aviso_no_fim = tr("EVOLUCAO_LIBERADA" if nova else "EVOLUCAO_SUBIU") % _nome(escolhida)
	_responder(_servidor.evoluir_peca())


## Chega também com o botão desligado. Quem continua tocando recomeça o intervalo.
func _ao_insistir(evento: InputEvent) -> void:
	if evento.is_pressed() and not _intervalo.is_stopped():
		_intervalo.start()


func _ao_receber_jogador() -> void:
	if _servidor.evolucao() == null:
		_avisar(tr("EVOLUCAO_SEM_CUSTOS"))
		_tentar.show()
		return
	_tentar.hide()
	if _evolucao == null:
		_montar()
	else:
		_desenhar()
	if _buscando:
		_responder("")
	_buscando = false


func _ao_evoluir() -> void:
	if _evolucao == null:
		return
	_desenhar()
	# Vazio se o pedido saiu antes de a tela abrir de novo.
	_avisar(_aviso_no_fim if not _aviso_no_fim.is_empty() else tr("EVOLUCAO_DICA"))


func _ao_falhar_jogador(codigo: String, mensagem: String) -> void:
	_buscando = false
	_avisar(_texto_da_falha(codigo, mensagem))
	_tentar.show()


func _ao_falhar_evolucao(codigo: String, mensagem: String) -> void:
	if _evolucao == null:
		return
	_desenhar()
	_avisar(_texto_da_falha(codigo, mensagem))
	# Sem resposta, não se sabe se o servidor cobrou: ele é quem diz como a peça ficou.
	_servidor.ver_jogador()
