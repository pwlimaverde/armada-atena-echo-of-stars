class_name TelaDaLicao
extends Tela
## Uma lição da Academia: a pergunta, as respostas e a frota do rival. Tocar em uma resposta
## começa a luta, e é ela que diz se deu certo.

@onready var _servidor: ClienteDoJogo = Servidor
@onready var _rolagem: ScrollContainer = $Margem/Coluna/Rolagem
@onready var _numero: Label = $Margem/Coluna/Rolagem/Conteudo/Numero
@onready var _titulo: Label = $Margem/Coluna/Rolagem/Conteudo/Titulo
@onready var _situacao: Label = $Margem/Coluna/Rolagem/Conteudo/Situacao
@onready var _respostas: Control = $Margem/Coluna/Rolagem/Conteudo/Respostas
@onready var _escolha: Label = $Margem/Coluna/Rolagem/Conteudo/Escolha
@onready var _premio: Label = $Margem/Coluna/Rolagem/Conteudo/Premio
@onready var _rival: Label = $Margem/Coluna/Rolagem/Conteudo/Rival
@onready var _naves: Label = $Margem/Coluna/Rolagem/Conteudo/Naves
@onready var _voltar: Button = $Margem/Coluna/Voltar


func _ready() -> void:
	_voltar.pressed.connect(pediu_voltar.emit)
	_mostrar(_servidor.academia())


## O botão da resposta que tem este número no contrato.
func resposta(opcao: int) -> Button:
	return _respostas.get_node_or_null(str(opcao))


func _mostrar(academia: AcademiaDoJogador) -> void:
	var licao: int = academia.escolhida()
	_numero.text = tr("LICAO_NUMERO") % [licao, academia.licoes().size()]
	_titulo.text = academia.titulo(licao)
	_situacao.text = academia.situacao()
	_premio.text = tr("LICAO_FEITA") if academia.feita(licao) else tr("LICAO_PREMIO") % academia.premio()
	_rival.text = "\n".join(academia.frota_do_rival())
	_naves.text = tr("LICAO_SUAS_NAVES") % academia.naves_do_jogador()
	var opcoes: PackedInt32Array = academia.opcoes()
	_escolha.visible = opcoes.size() > 1
	for opcao: int in opcoes:
		var novo: Button = _novo_botao(_respostas, Vector2(560, LADO_MINIMO), _lutar.bind(licao, opcao))
		novo.name = str(opcao)
		novo.text = academia.texto_da_opcao(opcao)
	_deixar_rolar(_respostas)
	if _respostas.get_child_count() > 0:
		(_respostas.get_child(0) as Button).grab_focus()
		_voltar_ao_topo()


## O foco rola a tela antes de ela ter as medidas, e esconderia o título e a pergunta.
func _voltar_ao_topo() -> void:
	for quadro: int in 2:
		await get_tree().process_frame
		if not is_inside_tree():
			return
	_rolagem.scroll_vertical = 0


func _lutar(licao: int, opcao: int) -> void:
	_servidor.escolher_licao(licao, opcao)
	pediu_troca.emit(Nome.BATALHA)
