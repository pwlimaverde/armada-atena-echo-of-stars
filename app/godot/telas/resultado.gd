class_name TelaDeResultado
extends Tela
## O resultado da última luta: a frase do momento decisivo, o prêmio, a frota do rival e os
## números. Tudo vem pronto do `LeitorDaLuta`. Na Academia, a explicação da lição toma o
## lugar da frase. Na campanha, aparecem as estrelas da luta e o Farol que acendeu.

var _na_arena: bool = false
var _leitor: LeitorDaLuta
## O que o botão da direita faz.
var _acao: Callable = _lutar

@onready var _servidor: ClienteDoJogo = Servidor
@onready var _titulo: Label = $Margem/Coluna/Rolagem/Conteudo/Titulo
@onready var _frase: Label = $Margem/Coluna/Rolagem/Conteudo/Frase
@onready var _fim: Label = $Margem/Coluna/Rolagem/Conteudo/Fim
@onready var _premio: Label = $Margem/Coluna/Rolagem/Conteudo/Premio
@onready var _restam: Label = $Margem/Coluna/Rolagem/Conteudo/Restam
@onready var _titulo_da_frota: Label = $Margem/Coluna/Rolagem/Conteudo/TituloDaFrota
@onready var _frota: Label = $Margem/Coluna/Rolagem/Conteudo/Frota
@onready var _titulo_dos_numeros: Label = $Margem/Coluna/Rolagem/Conteudo/TituloDosNumeros
@onready var _numeros: GridContainer = $Margem/Coluna/Rolagem/Conteudo/Numeros
@onready var _voltar: Button = $Margem/Coluna/Botoes/Voltar
@onready var _ajustar: Button = $Margem/Coluna/Botoes/Ajustar
@onready var _proximo: Button = $Margem/Coluna/Botoes/Proximo


func _ready() -> void:
	_voltar.pressed.connect(pediu_voltar.emit)
	_ajustar.pressed.connect(pediu_tela.emit.bind(Nome.FROTA))
	_proximo.pressed.connect(func() -> void: _acao.call())
	_servidor.academia_recebida.connect(_ao_receber_academia)
	_servidor.academia_falhou.connect(_ao_falhar_academia)
	_proximo.grab_focus()
	_leitor = _servidor.luta_vista()
	_mostrar(_leitor)
	if _leitor.licao() > 0:
		_mostrar_licao(_leitor.licao(), _leitor.resultado() == &"vitoria")
	elif _leitor.missao() > 0:
		_mostrar_missao(_leitor.resultado() == &"vitoria")
	elif _leitor.das_provas():
		_mostrar_provas()


func _mostrar(leitor: LeitorDaLuta) -> void:
	_titulo.text = tr("RESULTADO_" + String(leitor.resultado()).to_upper())
	_escrever(_frase, leitor.frase())
	_escrever(_fim, leitor.fim())
	_premio.text = leitor.premio()
	_titulo_da_frota.text = tr("RESULTADO_FROTA") % leitor.apelido_do_rival()
	_frota.text = "\n".join(leitor.frota_do_rival())
	_mostrar_numeros(leitor.numeros())
	# Sem lutas com prêmio, o toque leva ao treino, e não a uma recusa.
	var restam: int = _servidor.lutas_restantes()
	_na_arena = leitor.da_arena() and restam > 0
	_escrever(_restam, _texto_das_lutas(restam) if leitor.da_arena() else "")
	if _na_arena:
		_proximo.text = tr("RESULTADO_PROXIMO")
	else:
		_proximo.text = tr("RESULTADO_TREINAR" if leitor.da_arena() else "RESULTADO_TREINAR_DE_NOVO")


func _texto_das_lutas(restam: int) -> String:
	return tr("ARENA_RESTAM") % restam if restam > 0 else tr("ARENA_ENCERRADA")


## Os três primeiros são o cabeçalho.
func _mostrar_numeros(celulas: PackedStringArray) -> void:
	_titulo_dos_numeros.visible = not celulas.is_empty()
	if celulas.is_empty():
		return
	var todas: PackedStringArray = ["", tr("BATALHA_VOCE"), tr("BATALHA_RIVAL")]
	todas.append_array(celulas)
	for posicao: int in todas.size():
		var celula: Label = Label.new()
		celula.auto_translate_mode = Node.AUTO_TRANSLATE_MODE_DISABLED
		celula.text = todas[posicao]
		if posicao % 3 > 0:
			celula.horizontal_alignment = HORIZONTAL_ALIGNMENT_RIGHT
		_numeros.add_child(celula)


## Vazio, o texto não ocupa lugar.
func _escrever(rotulo: Label, texto: String) -> void:
	rotulo.text = texto
	rotulo.visible = not texto.is_empty()


func _lutar() -> void:
	_servidor.escolher_arena(_na_arena)
	pediu_troca.emit(Nome.BATALHA)


## A mesma dupla dá sempre a mesma luta: o que há de novo é o outro lado.
func _mostrar_provas() -> void:
	_titulo_da_frota.text = _leitor.apelido_do_rival()
	_escrever(_restam, _leitor.lados_trocados())
	_mostrar_botao("PROVAS_TROCAR", func() -> void:
		_servidor.trocar_lados()
		pediu_troca.emit(Nome.BATALHA))


## Vencida, a campanha mostra o que abriu: buscá-la aqui copiaria a frota para o Eco antes da
## chegada. Perdida, tentar de novo não custa nada.
func _mostrar_missao(venceu: bool) -> void:
	if not venceu:
		_mostrar_botao("BATALHA_TENTAR_DE_NOVO", _repetir_missao)
		return
	var campanha: CampanhaDoJogador = _servidor.campanha()
	var linhas: PackedStringArray = [tr("MISSAO_ESTRELAS") % _leitor.estrelas()]
	# A campanha guardada ainda é a de antes da luta.
	var farol: String = campanha.farol_que_acendeu()
	if campanha.estrelas() == 0 and not farol.is_empty():
		linhas.append(farol)
	_escrever(_restam, "\n".join(linhas))
	_voltar.hide()
	_mostrar_botao("RESULTADO_CAMPANHA", pediu_voltar.emit)
	# A vitória pode ter aberto um nível, e com ele a frota de outro rank.
	_servidor.ver_jogador()


func _repetir_missao() -> void:
	_servidor.escolher_missao()
	pediu_troca.emit(Nome.BATALHA)


func _mostrar_licao(licao: int, venceu: bool) -> void:
	# A frota da lição não é a do jogador.
	_ajustar.hide()
	_titulo_da_frota.text = tr("LICAO_RIVAL")
	_titulo.text = tr("LICAO_CERTA" if venceu else "LICAO_ERRADA")
	if venceu:
		_buscar_a_proxima()
	elif licao == 1:
		# Só há uma resposta: a luta guiada repete até a vitória.
		_mostrar_botao("BATALHA_TENTAR_DE_NOVO", pediu_troca.emit.bind(Nome.BATALHA))
	else:
		_escrever(_frase, tr("LICAO_ERROU"))
		_mostrar_botao("LICAO_OUTRA_RESPOSTA", pediu_troca.emit.bind(Nome.LICAO))


## A explicação e a lição que a vitória abriu vêm do servidor.
func _buscar_a_proxima() -> void:
	_escrever(_frase, "")
	_escrever(_restam, tr("ACADEMIA_CARREGANDO"))
	_proximo.text = tr("LICAO_PROXIMA")
	_proximo.disabled = true
	_voltar.grab_focus()
	_servidor.ver_academia()


func _ao_receber_academia() -> void:
	var academia: AcademiaDoJogador = _servidor.academia()
	var licao: int = _leitor.licao()
	_escrever(_frase, academia.explicacao(licao))
	_escrever(_restam, tr("LICAO_ABRIU") if licao == 1 else "")
	var proxima: int = academia.depois_de(licao)
	if proxima > 0:
		academia.escolher(proxima)
		_mostrar_botao("LICAO_PROXIMA", pediu_troca.emit.bind(Nome.LICAO))
	else:
		_escrever(_restam, tr("LICAO_TODAS"))
		_proximo.hide()


func _ao_falhar_academia(codigo: String, mensagem: String) -> void:
	_escrever(_restam, _texto_da_falha(codigo, mensagem))
	_mostrar_botao("BATALHA_TENTAR_DE_NOVO", _buscar_a_proxima)


func _mostrar_botao(texto: String, acao: Callable) -> void:
	_acao = acao
	_proximo.text = tr(texto)
	_proximo.disabled = false
	_proximo.grab_focus()
