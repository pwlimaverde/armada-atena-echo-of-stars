class_name TelaDaFrota
extends Tela
## Montagem do cubo: colocar, mover e tirar naves, e acoplar defletores e módulos.
## Quem sabe as regras é a `OficinaDaFrota`; esta tela só desenha e repassa toques.

## De cima para baixo, como o cubo.
const SETORES: Array[String] = ["S", "C", "I"]
## Da frente para trás.
const LINHAS: Array[String] = ["F", "M", "T"]
const COLUNAS: Array[String] = ["1", "2", "3"]

var _oficina: OficinaDaFrota
var _celulas: Dictionary[String, Button] = {}
var _naves: Dictionary[String, Button] = {}
var _defletores: Dictionary[String, Button] = {}
## Tirar, quantidade e acoplar de cada módulo.
var _tirar_modulo: Dictionary[String, Button] = {}
var _quantos: Dictionary[String, Label] = {}
var _vagas: Array[Button] = []
var _ranks: Array[Button] = []
## O que dizer quando o servidor guardar o que esta tela mandou. Conferido no envio: até a
## resposta, o jogador pode abrir outra vaga.
var _aviso_ao_guardar: String = ""

@onready var _servidor: ClienteDoJogo = Servidor
@onready var _aviso: Label = $Margem/Coluna/Orientacao/Aviso
@onready var _tirar: Button = $Margem/Coluna/Orientacao/Tirar
@onready var _tentar: Button = $Margem/Coluna/Orientacao/Tentar
@onready var _naves_em_uso: Label = $Margem/Coluna/Barra/Contadores/Naves
@onready var _encaixes_em_uso: Label = $Margem/Coluna/Barra/Contadores/Encaixes
@onready var _voltar: Button = $Margem/Coluna/Barra/Voltar
@onready var _salvar: Button = $Margem/Coluna/Barra/Salvar
@onready var _usar: Button = $Margem/Coluna/Barra/Usar
@onready var _evoluir: Button = $Margem/Coluna/Rolagem/Conteudo/Naves/Evoluir
@onready var _rolagem: Control = $Margem/Coluna/Rolagem
@onready var _conteudo: Control = $Margem/Coluna/Rolagem/Conteudo
@onready var _cubo: GridContainer = $Margem/Coluna/Rolagem/Conteudo/Cubo
@onready var _lista_de_modulos: GridContainer = $Margem/Coluna/Rolagem/Conteudo/Modulos


func _ready() -> void:
	_servidor.jogador_recebido.connect(_ao_receber_jogador.unbind(1))
	_servidor.jogador_falhou.connect(_ao_falhar_jogador)
	_servidor.formacao_guardada.connect(_ao_guardar)
	_servidor.formacao_falhou.connect(_ao_falhar_formacao)
	_voltar.pressed.connect(pediu_voltar.emit)
	_voltar.grab_focus()
	_tirar.pressed.connect(_ao_tirar)
	_tentar.pressed.connect(_buscar)
	_salvar.pressed.connect(_ao_salvar)
	_usar.pressed.connect(_ao_usar)
	_evoluir.pressed.connect(pediu_tela.emit.bind(Nome.EVOLUCAO))
	resized.connect(_ajustar_a_tela)
	_ajustar_a_tela()
	if _servidor.oficina() == null:
		_buscar()
	else:
		_montar()


func aviso() -> String:
	return _aviso.text


func celula(quadrante: String) -> Button:
	return _celulas[quadrante]


func nave(peca: String) -> Button:
	return _naves[peca]


func defletor(peca: String) -> Button:
	return _defletores[peca]


func vaga(numero: int) -> Button:
	return _vagas[numero - 1]


func _buscar() -> void:
	_mostrar_montagem(false)
	_tentar.hide()
	_avisar(tr("FROTA_CARREGANDO"))
	_servidor.ver_jogador()


func _mostrar_montagem(pronta: bool) -> void:
	_rolagem.visible = pronta
	_tirar.visible = pronta
	for no: Control in [$Margem/Coluna/Barra/Vagas, $Margem/Coluna/Barra/Contadores, _salvar, _usar]:
		no.visible = pronta


## Em pé, um setor embaixo do outro: lado a lado, o quadrante ficaria menor que um dedo.
func _ajustar_a_tela() -> void:
	var deitada: bool = size.x > size.y
	_cubo.columns = SETORES.size() if deitada else 1
	_lista_de_modulos.columns = 2 if deitada else 1


func _montar() -> void:
	_oficina = _servidor.oficina()
	for setor: String in SETORES:
		_criar_setor(setor)
	_completar()
	_mostrar_montagem(true)
	_desenhar()
	if _servidor.guardando():
		_avisar(tr("FROTA_SALVANDO"))
	else:
		_orientar()


## Cria o botão do que o servidor liberou depois que a tela abriu, no lugar dele na lista.
func _completar() -> void:
	var naves: PackedStringArray = _oficina.naves_liberadas()
	for lugar: int in naves.size():
		var peca: String = naves[lugar]
		if peca not in _naves:
			_naves[peca] = _novo_botao($Margem/Coluna/Rolagem/Conteudo/Naves, Vector2(216, LADO_MINIMO), _ao_escolher.bind(peca))
			_defletores[peca] = _novo_botao($Margem/Coluna/Rolagem/Conteudo/Defletores, Vector2(216, LADO_MINIMO), _ao_trocar_defletor.bind(peca))
		_naves[peca].get_parent().move_child(_naves[peca], lugar)
		_defletores[peca].get_parent().move_child(_defletores[peca], lugar)
	var modulos: PackedStringArray = _oficina.modulos_liberados()
	for lugar: int in modulos.size():
		if modulos[lugar] not in _quantos:
			_criar_modulo(modulos[lugar])
		_lista_de_modulos.move_child(_quantos[modulos[lugar]].get_parent(), lugar)
	for numero: int in range(_vagas.size() + 1, _oficina.quantidade_de_vagas() + 1):
		_vagas.append(_novo_botao($Margem/Coluna/Barra/Vagas, Vector2(LADO_MINIMO, LADO_MINIMO), _ao_abrir_vaga.bind(numero)))
	for rank: int in range(_ranks.size(), _oficina.quantidade_de_ranks()):
		var botao: Button = _novo_botao($Margem/Coluna/Barra/Ranks, Vector2(LADO_MINIMO, LADO_MINIMO), _ao_abrir_rank.bind(rank))
		botao.text = tr("RANK_%d" % rank)
		_ranks.append(botao)
	($Margem/Coluna/Barra/Ranks as Control).visible = _ranks.size() > 1
	_deixar_rolar(_conteudo)


func _criar_setor(setor: String) -> void:
	var coluna: VBoxContainer = VBoxContainer.new()
	coluna.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	var nome: Label = Label.new()
	nome.text = "FROTA_SETOR_" + setor
	nome.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	coluna.add_child(nome)
	var grade: GridContainer = GridContainer.new()
	grade.columns = COLUNAS.size()
	coluna.add_child(grade)
	_cubo.add_child(coluna)
	for linha: String in LINHAS:
		for numero: String in COLUNAS:
			var quadrante: String = setor + numero + linha
			var botao: Button = _novo_botao(grade, Vector2(LADO_MINIMO, LADO_MINIMO), _ao_tocar.bind(quadrante))
			botao.size_flags_horizontal = Control.SIZE_EXPAND_FILL
			botao.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
			_celulas[quadrante] = botao


func _criar_modulo(modulo: String) -> void:
	var linha: HBoxContainer = HBoxContainer.new()
	linha.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_lista_de_modulos.add_child(linha)
	var nome: Label = Label.new()
	nome.text = _nome(modulo)
	nome.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	linha.add_child(nome)
	var tirar: Button = _novo_botao(linha, Vector2(LADO_MINIMO, LADO_MINIMO), _ao_desacoplar.bind(modulo))
	tirar.name = "Tirar_" + modulo
	tirar.text = "-"
	tirar.tooltip_text = tr("FROTA_DESACOPLAR") % _nome(modulo)
	_tirar_modulo[modulo] = tirar
	var quantos: Label = Label.new()
	quantos.auto_translate_mode = Node.AUTO_TRANSLATE_MODE_DISABLED
	linha.add_child(quantos)
	_quantos[modulo] = quantos
	var acoplar: Button = _novo_botao(linha, Vector2(LADO_MINIMO, LADO_MINIMO), _ao_acoplar.bind(modulo))
	acoplar.name = "Acoplar_" + modulo
	acoplar.text = "+"
	acoplar.tooltip_text = tr("FROTA_ACOPLAR") % _nome(modulo)


func _desenhar() -> void:
	_naves_em_uso.text = tr("FROTA_NAVES") % [_oficina.naves_em_uso(), _oficina.limite_de_naves()]
	_encaixes_em_uso.text = tr("FROTA_ENCAIXES") % [_oficina.encaixes_em_uso(), _oficina.limite_de_encaixes()]
	for quadrante: String in _celulas:
		_desenhar_celula(quadrante)
	for peca: String in _naves:
		_desenhar_nave(peca)
	for modulo: String in _quantos:
		_quantos[modulo].text = tr("FROTA_QUANTOS") % [_oficina.quantos_modulos(modulo), _oficina.limite_do_modulo(modulo)]
		_tirar_modulo[modulo].disabled = _oficina.quantos_modulos(modulo) == 0
	for titulo: Control in [$Margem/Coluna/Rolagem/Conteudo/TituloDosDefletores, $Margem/Coluna/Rolagem/Conteudo/Defletores]:
		titulo.visible = _oficina.defletor_liberado() and _oficina.naves_em_uso() > 0
	_desenhar_barra()


func _desenhar_celula(quadrante: String) -> void:
	var botao: Button = _celulas[quadrante]
	var peca: String = "t" if _oficina.e_da_nave_mae(quadrante) else _oficina.nave_em(quadrante)
	var titulo: String = tr("FROTA_COM_DEFLETOR") % quadrante if _oficina.tem_defletor(peca) else quadrante
	botao.text = titulo if peca.is_empty() else titulo + "\n" + tr("CURTO_" + peca.to_upper())
	botao.tooltip_text = "" if peca.is_empty() else _nome(peca)
	botao.theme_type_variation = _aparencia(peca, not peca.is_empty())


func _desenhar_nave(peca: String) -> void:
	var quadrante: String = _oficina.quadrante_da(peca)
	var no_cubo: bool = not quadrante.is_empty()
	_naves[peca].text = _nome(peca) + "\n" + (quadrante if no_cubo else tr("FROTA_FORA"))
	_naves[peca].theme_type_variation = _aparencia(peca, no_cubo)
	var com_defletor: bool = _oficina.tem_defletor(peca)
	_defletores[peca].visible = no_cubo
	_defletores[peca].text = _nome(peca) + "\n" + tr("FROTA_DEFLETOR_SIM" if com_defletor else "FROTA_DEFLETOR_NAO")
	_defletores[peca].theme_type_variation = &"QuadranteOcupado" if com_defletor else &"Quadrante"


func _aparencia(peca: String, ocupado: bool) -> StringName:
	if not peca.is_empty() and peca == _oficina.escolhida():
		return &"QuadranteEscolhido"
	return &"QuadranteOcupado" if ocupado else &"Quadrante"


func _desenhar_barra() -> void:
	var ativa: bool = _oficina.vaga() == _oficina.vaga_ativa()
	for numero: int in range(1, _vagas.size() + 1):
		var botao: Button = vaga(numero)
		botao.text = tr("FROTA_VAGA_ATIVA" if numero == _oficina.vaga_ativa() else "FROTA_VAGA") % numero
		botao.theme_type_variation = &"QuadranteEscolhido" if numero == _oficina.vaga() else &"Quadrante"
	for rank: int in _ranks.size():
		_ranks[rank].theme_type_variation = &"QuadranteEscolhido" if rank == _oficina.rank() else &"Quadrante"
	_salvar.text = tr("FROTA_SALVAR" if _oficina.mudou() else "FROTA_SALVA")
	_salvar.disabled = _servidor.guardando() or not _oficina.mudou()
	_usar.text = tr("FROTA_EM_USO" if ativa else "FROTA_USAR")
	_usar.disabled = _servidor.guardando() or ativa
	var escolhida: String = _oficina.escolhida()
	_tirar.disabled = escolhida.is_empty() or _oficina.quadrante_da(escolhida).is_empty()


## A frase da recusa ou, sem ela, o próximo passo.
func _responder(recusa: String) -> void:
	_desenhar()
	if recusa.is_empty():
		_orientar()
	else:
		_avisar(recusa)


func _orientar() -> void:
	var escolhida: String = _oficina.escolhida()
	if escolhida.is_empty():
		_avisar(tr("FROTA_DICA"))
	else:
		var fora: bool = _oficina.quadrante_da(escolhida).is_empty()
		_avisar(tr("FROTA_COLOCAR" if fora else "FROTA_MOVER") % _nome(escolhida))


func _avisar(texto: String) -> void:
	_aviso.text = texto


func _ao_escolher(peca: String) -> void:
	_oficina.escolher(peca)
	_responder("")


func _ao_tocar(quadrante: String) -> void:
	_responder(_oficina.tocar(quadrante))


func _ao_tirar() -> void:
	_oficina.tirar_escolhida()
	_responder("")


func _ao_trocar_defletor(peca: String) -> void:
	_responder(_oficina.trocar_defletor(peca))


func _ao_acoplar(modulo: String) -> void:
	_responder(_oficina.acoplar(modulo))


func _ao_desacoplar(modulo: String) -> void:
	_oficina.desacoplar(modulo)
	_responder("")


func _ao_abrir_vaga(numero: int) -> void:
	_oficina.abrir_vaga(numero)
	_responder("")


func _ao_abrir_rank(rank: int) -> void:
	_oficina.abrir_rank(rank)
	_responder("")


func _ao_salvar() -> void:
	_servidor.salvar_formacao()
	_esperar_a_resposta("FROTA_GUARDADA")


func _ao_usar() -> void:
	var falta: String = _oficina.conferir_para_lutar()
	if not falta.is_empty():
		_avisar(falta)
		return
	_servidor.ativar_formacao()
	_esperar_a_resposta("FROTA_ATIVADA")


func _esperar_a_resposta(aviso_no_fim: String) -> void:
	# Incompleta também se salva, mas o jogador precisa saber que ela não luta.
	_aviso_ao_guardar = (tr(aviso_no_fim) % _oficina.vaga() + " " + _oficina.conferir_para_lutar()).strip_edges()
	_desenhar()
	_avisar(tr("FROTA_SALVANDO"))


func _ao_receber_jogador() -> void:
	if _servidor.oficina() == null:
		_avisar(tr("FROTA_SEM_LIMITES"))
		_tentar.show()
	elif _oficina == null:
		_montar()
	else:
		_completar()
		_desenhar()


func _ao_guardar() -> void:
	if _oficina == null:
		return
	_completar()
	_desenhar()
	# Vazio se quem mandou salvar foi a tela de antes, que o jogador fechou no meio.
	if _aviso_ao_guardar.is_empty():
		_orientar()
	else:
		_avisar(_aviso_ao_guardar)


func _ao_falhar_jogador(codigo: String, mensagem: String) -> void:
	# Com a frota na tela, dá para seguir montando com o que já veio.
	if _oficina == null:
		_avisar(_texto_da_falha(codigo, mensagem))
		_tentar.show()


func _ao_falhar_formacao(codigo: String, mensagem: String) -> void:
	if _oficina == null:
		return
	_desenhar()
	_avisar(_texto_da_falha(codigo, mensagem))
