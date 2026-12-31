class_name TelaDeResultado
extends Tela
## O resultado da última luta: a frase do momento decisivo, o prêmio, a frota do rival e os
## números. Tudo vem pronto do `LeitorDaLuta`.

var _na_arena: bool = false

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
	_proximo.pressed.connect(_lutar)
	_proximo.grab_focus()
	_mostrar(_servidor.luta_vista())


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
