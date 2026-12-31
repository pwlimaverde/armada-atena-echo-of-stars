class_name TelaDeProvas
extends Tela
## Campo de provas: escolhe duas frotas salvas do mesmo rank para lutarem entre si.
## Quem diz se cada uma está pronta é a `OficinaDaFrota`, e quem decide é o servidor.

var _oficina: OficinaDaFrota
var _sua: int = 0
var _rival: int = 0
## A frota que os botões de ajustar e copiar abrem.
var _para_ajustar: int = 0
var _ranks: Array[Button] = []
var _suas: Array[Button] = []
var _rivais: Array[Button] = []

@onready var _servidor: ClienteDoJogo = Servidor
@onready var _conteudo: Control = $Margem/Coluna/Rolagem/Conteudo
@onready var _escolhas: Control = $Margem/Coluna/Rolagem/Conteudo/Escolhas
@onready var _lista_de_ranks: Control = $Margem/Coluna/Rolagem/Conteudo/Escolhas/Ranks
@onready var _aviso: Label = $Margem/Coluna/Aviso
@onready var _tentar: Button = $Margem/Coluna/Botoes/Tentar
@onready var _lutar: Button = $Margem/Coluna/Botoes/Lutar
@onready var _ajustar: Button = $Margem/Coluna/Botoes/Ajustar
@onready var _copiar: Button = $Margem/Coluna/Botoes/Copiar
@onready var _voltar: Button = $Margem/Coluna/Botoes/Voltar


func _ready() -> void:
	_servidor.jogador_recebido.connect(_ao_receber_jogador.unbind(1))
	_servidor.jogador_falhou.connect(_ao_falhar_jogador)
	_tentar.pressed.connect(_buscar)
	_lutar.pressed.connect(_ao_lutar)
	_ajustar.pressed.connect(_ao_ajustar)
	_copiar.pressed.connect(_ao_copiar)
	_voltar.pressed.connect(pediu_voltar.emit)
	_voltar.grab_focus()
	if _servidor.oficina() == null:
		_buscar()
	else:
		_montar()


func aviso() -> String:
	return _aviso.text


func sua(numero: int) -> Button:
	return _suas[numero - 1]


func rival(numero: int) -> Button:
	return _rivais[numero - 1]


func _buscar() -> void:
	_mostrar_escolhas(false)
	_tentar.hide()
	_aviso.text = tr("FROTA_CARREGANDO")
	_servidor.ver_jogador()


func _mostrar_escolhas(prontas: bool) -> void:
	for no: Control in [_escolhas, _lutar, _ajustar, _copiar]:
		no.visible = prontas


func _montar() -> void:
	_oficina = _servidor.oficina()
	for rank: int in _oficina.quantidade_de_ranks():
		var botao: Button = _novo_botao(_lista_de_ranks, Vector2(LADO_MINIMO, LADO_MINIMO), _ao_abrir_rank.bind(rank))
		botao.text = tr("RANK_%d" % rank)
		_ranks.append(botao)
	_lista_de_ranks.visible = _ranks.size() > 1
	_mostrar_escolhas(true)
	_montar_vagas()
	(_ajustar if _lutar.disabled else _lutar).grab_focus()


func _montar_vagas() -> void:
	for botao: Button in _suas + _rivais:
		botao.queue_free()
	_suas.clear()
	_rivais.clear()
	for numero: int in range(1, _oficina.quantidade_de_vagas() + 1):
		_suas.append(_novo_botao($Margem/Coluna/Rolagem/Conteudo/Escolhas/Suas, Vector2(250, LADO_MINIMO), _ao_escolher_sua.bind(numero)))
		_rivais.append(_novo_botao($Margem/Coluna/Rolagem/Conteudo/Escolhas/Rivais, Vector2(250, LADO_MINIMO), _ao_escolher_rival.bind(numero)))
	_deixar_rolar(_conteudo)
	_sua = maxi(_oficina.vaga_ativa(), 1)
	_rival = _melhor_rival()
	_desenhar()


## A que o jogador acabou de ajustar ou a primeira pronta, fora a dele. Sem nenhuma, a
## primeira que ele pode montar.
func _melhor_rival() -> int:
	if _oficina.vaga() != _sua and _pronta(_oficina.vaga()):
		return _oficina.vaga()
	var primeira: int = 0
	for numero: int in range(1, _rivais.size() + 1):
		if numero == _sua:
			continue
		if _pronta(numero):
			return numero
		if primeira == 0:
			primeira = numero
	return primeira


func _pronta(numero: int) -> bool:
	return _oficina.estado_da_vaga(numero) == &"pronta"


func _desenhar() -> void:
	for rank: int in _ranks.size():
		_ranks[rank].theme_type_variation = &"QuadranteEscolhido" if rank == _oficina.rank() else &"Quadrante"
	for numero: int in range(1, _suas.size() + 1):
		var texto: String = _texto_da_vaga(numero)
		sua(numero).text = texto
		sua(numero).theme_type_variation = &"QuadranteEscolhido" if numero == _sua else &"Quadrante"
		rival(numero).text = texto
		rival(numero).theme_type_variation = &"QuadranteEscolhido" if numero == _rival else &"Quadrante"
	var falta: int = 0
	for numero: int in [_rival, _sua]:
		if not _pronta(numero):
			falta = numero
	_lutar.disabled = falta > 0
	_aviso.text = tr("PROVAS_FALTA") % falta if falta > 0 else tr("PROVAS_PAR") % [_sua, _rival]
	_para_ajustar = falta if falta > 0 else _rival
	_ajustar.text = tr("PROVAS_AJUSTAR") % _para_ajustar
	# Só em vaga vazia: a cópia não passa por cima do que o jogador montou.
	var vazia: bool = _oficina.estado_da_vaga(_para_ajustar) == &"vazia" and not _oficina.vaga_mudou(_para_ajustar)
	_copiar.visible = vazia and _oficina.vaga_ativa() > 0
	_copiar.text = tr("PROVAS_COPIAR") % _para_ajustar


func _texto_da_vaga(numero: int) -> String:
	var estado: String = tr("PROVAS_" + String(_oficina.estado_da_vaga(numero)).to_upper())
	if _oficina.vaga_mudou(numero):
		estado = tr("PROVAS_MUDOU") % estado
	var nome: String = tr("FROTA_VAGA_ATIVA" if numero == _oficina.vaga_ativa() else "FROTA_VAGA") % numero
	return nome + "\n" + estado


## Escolher a que está do outro lado troca as duas de lugar.
func _ao_escolher_sua(numero: int) -> void:
	if numero == _rival:
		_rival = _sua
	_sua = numero
	_desenhar()


func _ao_escolher_rival(numero: int) -> void:
	if numero == _sua:
		_sua = _rival
	_rival = numero
	_desenhar()


func _ao_abrir_rank(rank: int) -> void:
	_oficina.abrir_rank(rank)
	_montar_vagas()


func _ao_lutar() -> void:
	_servidor.escolher_provas(_oficina.rank(), _sua, _rival)
	pediu_tela.emit(Nome.BATALHA)


func _ao_ajustar() -> void:
	_oficina.abrir_vaga(_para_ajustar)
	pediu_tela.emit(Nome.FROTA)


func _ao_copiar() -> void:
	_oficina.copiar_ativa(_para_ajustar)
	pediu_tela.emit(Nome.FROTA)


func _ao_receber_jogador() -> void:
	if _servidor.oficina() == null:
		_aviso.text = tr("FROTA_SEM_LIMITES")
		_tentar.show()
	elif _oficina == null:
		_montar()
	else:
		_desenhar()


func _ao_falhar_jogador(codigo: String, mensagem: String) -> void:
	# Com as frotas na tela, dá para seguir com o que já veio.
	if _oficina == null:
		_aviso.text = _texto_da_falha(codigo, mensagem)
		_tentar.show()
