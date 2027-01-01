class_name PainelDaBase
extends ScrollContainer
## O lobby: um único próximo passo, a frota em uso, os Faróis e a Arena. Fica dentro da
## primeira tela, que fala com o servidor e a chama quando algo chega.

signal pediu_tela(nome: Tela.Nome)

const BOTOES: Dictionary[StringName, String] = {
	&"licao": "PASSO_IR_LICAO",
	&"missao": "PASSO_IR_MISSAO",
	&"arena": "PASSO_IR_ARENA",
	&"treino": "PASSO_IR_TREINO",
}

@onready var _servidor: ClienteDoJogo = Servidor
@onready var _frase: Label = $Conteudo/Frase
@onready var _passo: Button = $Conteudo/Passo
@onready var _blocos: GridContainer = $Conteudo/Blocos
@onready var _vitrine: VitrineDaFrota = $Conteudo/Blocos/Frota/Vitrine
@onready var _naves: Label = $Conteudo/Blocos/Frota/Naves
@onready var _falta: Label = $Conteudo/Blocos/Progresso/Falta
@onready var _farois: Label = $Conteudo/Blocos/Progresso/Farois
@onready var _lutas: Label = $Conteudo/Blocos/Progresso/Lutas
@onready var _arena: Button = $Conteudo/Blocos/Progresso/Arena


func _ready() -> void:
	_passo.pressed.connect(_dar_o_passo)
	_arena.pressed.connect(pediu_tela.emit.bind(Tela.Nome.DESAFIO))
	resized.connect(_ajustar_a_tela)
	_ajustar_a_tela()


## Até a resposta, o passo antigo não aparece: ele pode já ter sido dado.
func esperar() -> void:
	_passo.hide()
	_frase.text = tr("BASE_CARREGANDO")


## Sem as lições e as missões, só a primeira luta é certa.
func falhar() -> void:
	if _servidor.primeira_luta():
		mostrar_o_passo()
	else:
		_passo.hide()
		_frase.text = ""


func mostrar_o_passo() -> void:
	if _servidor.destino_do_passo().is_empty():
		esperar()
		return
	var primeira: bool = _servidor.primeira_luta()
	_frase.text = tr("PASSO_PRIMEIRA") if primeira else _servidor.frase_do_passo()
	_passo.text = tr("INICIO_PRIMEIRA_LUTA" if primeira else BOTOES[_servidor.destino_do_passo()])
	_passo.show()
	_mostrar_farois()


func mostrar_o_jogador() -> void:
	_falta.text = _servidor.falta_para_o_nivel()
	_falta.visible = not _falta.text.is_empty()
	var restam: int = _servidor.lutas_restantes()
	_lutas.text = tr("ARENA_RESTAM") % restam if restam > 0 else tr("ARENA_ENCERRADA")
	var pecas: PackedStringArray = _servidor.pecas_da_frota()
	_vitrine.visible = not pecas.is_empty()
	_vitrine.mostrar(pecas, _servidor.lugares_da_frota())
	var nomes: PackedStringArray = []
	for peca: String in pecas.slice(1):
		nomes.append(tr("PECA_" + peca.to_upper()))
	_naves.text = tr("BASE_SEM_FROTA") if pecas.is_empty() else ", ".join(nomes)


func passo() -> Button:
	return _passo


func frase() -> String:
	return _frase.text


func vitrine() -> VitrineDaFrota:
	return _vitrine


func _mostrar_farois() -> void:
	var campanha: CampanhaDoJogador = _servidor.campanha()
	if campanha == null:
		return
	var linhas: PackedStringArray = [campanha.resumo()]
	for farol: int in range(1, campanha.quantidade_de_farois() + 1):
		linhas.append(campanha.texto_do_farol(farol))
	_farois.text = "\n".join(linhas)


func _ajustar_a_tela() -> void:
	_blocos.columns = 2 if size.x > size.y else 1


## Um toque leva à lição ou à missão já escolhida.
func _dar_o_passo() -> void:
	# A luta guiada não tem pergunta.
	if _servidor.primeira_luta():
		_servidor.escolher_licao(1, 1)
		pediu_tela.emit(Tela.Nome.BATALHA)
		return
	match _servidor.destino_do_passo():
		&"licao":
			if _servidor.academia().escolher(_servidor.numero_do_passo()):
				pediu_tela.emit(Tela.Nome.LICAO)
		&"missao":
			if _servidor.campanha().escolher(_servidor.numero_do_passo()):
				pediu_tela.emit(Tela.Nome.MISSAO)
		&"arena":
			pediu_tela.emit(Tela.Nome.DESAFIO)
		&"treino":
			pediu_tela.emit(Tela.Nome.TREINO)
