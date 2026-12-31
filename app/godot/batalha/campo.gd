class_name Campo
extends Node3D
## O espaço da luta. Anima o que o leitor manda e não decide nada.

signal vida_da_nave_mae_mudou(do_rival: bool, fracao: float)
signal nave_mae_exposta(do_rival: bool)
signal terminou

const PECA: PackedScene = preload("res://batalha/peca.tscn")
## Entre quadrantes vizinhos. Medida do protótipo 12.
const ESPACO: float = 6.0
## Folga em volta das peças, para o nome e a barra de vida caberem na tela.
const FOLGA: Vector2 = Vector2(3.4, 4.2)
## Altura da tela livre do painel de cima e do botão de baixo.
const ALTURA_LIVRE: float = 0.72
const DISTANCIA_MINIMA: float = 30.0
const GIRO_DEITADO: Vector2 = Vector2(0.62, 0.27)
const GIRO_EM_PE: Vector2 = Vector2(0.3, 0.62)

var _leitor: LeitorDaLuta
var _pecas: Array[Peca] = []
var _naves_mae: Dictionary[bool, Peca] = {}
var _tiros: Array[Tiro] = []
var _centro: Vector3 = Vector3.ZERO
var _distancia: float = 0.0

@onready var _camera: Camera3D = $Camera
@onready var _frota: Node3D = $Frota
@onready var _disparos: Node3D = $Disparos


func _ready() -> void:
	set_process(false)


func assistir(leitor: LeitorDaLuta) -> void:
	_limpar()
	_leitor = leitor
	for numero: int in leitor.quantidade_de_pecas():
		var peca: Peca = PECA.instantiate()
		_frota.add_child(peca)
		peca.position = leitor.lugar_da_peca(numero) * ESPACO
		peca.montar(
			leitor.codigo_da_peca(numero),
			leitor.e_do_rival(numero),
			leitor.tem_defletor(numero),
			leitor.vida_cheia(numero)
		)
		_pecas.append(peca)
		if leitor.e_nave_mae(numero):
			_naves_mae[leitor.e_do_rival(numero)] = peca
	leitor.avancou.connect(_ao_avancar)
	leitor.atirou.connect(_ao_atirar)
	leitor.sofreu_dano.connect(_ao_sofrer_dano)
	leitor.foi_consertada.connect(_ao_ser_consertada)
	leitor.defletor_mudou.connect(_ao_mudar_defletor)
	leitor.caiu.connect(_ao_cair)
	leitor.destruida.connect(_ao_ser_destruida)
	leitor.exposta.connect(_ao_ficar_exposta)
	leitor.voltou.connect(_ao_voltar)
	leitor.terminou.connect(terminou.emit)
	_enquadrar(1.0)
	set_process(true)


## A luta para onde está. Só `assistir` recomeça.
func parar() -> void:
	set_process(false)


func segundos() -> float:
	return _leitor.segundos() if _leitor != null else 0.0


func pecas() -> Array[Peca]:
	return _pecas


func _process(delta: float) -> void:
	_leitor.avancar(delta)
	_enquadrar(1.0 - exp(-6.0 * delta))


func _limpar() -> void:
	for peca: Peca in _pecas:
		peca.queue_free()
	_pecas.clear()
	_naves_mae.clear()


func _ao_avancar(numero: int, lugar: Vector3) -> void:
	_pecas[numero].mover(lugar * ESPACO)


func _ao_atirar(numero: int, alvo: int, disparo: StringName) -> void:
	_tiro_livre().disparar(disparo, _pecas[numero].position, _pecas[alvo].position)


func _ao_sofrer_dano(numero: int, vida: float) -> void:
	_pecas[numero].sofrer_dano(vida)
	_avisar_nave_mae(numero, vida)


func _ao_ser_consertada(numero: int, vida: float) -> void:
	_pecas[numero].consertar(vida)
	_avisar_nave_mae(numero, vida)


func _ao_mudar_defletor(numero: int, carga: float) -> void:
	_pecas[numero].mudar_defletor(carga)


func _ao_cair(numero: int) -> void:
	_pecas[numero].cair()
	_nave_mae_de(numero).acender_hangar(true)


func _ao_ser_destruida(numero: int) -> void:
	_pecas[numero].destruir()


func _ao_ficar_exposta(numero: int) -> void:
	_pecas[numero].expor()
	nave_mae_exposta.emit(_leitor.e_do_rival(numero))


func _ao_voltar(numero: int, vida: float, lugar: Vector3) -> void:
	var nave_mae: Peca = _nave_mae_de(numero)
	nave_mae.acender_hangar(false)
	_pecas[numero].voltar(vida, nave_mae.position, lugar * ESPACO)


func _nave_mae_de(numero: int) -> Peca:
	return _naves_mae[_leitor.e_do_rival(numero)]


func _avisar_nave_mae(numero: int, vida: float) -> void:
	if _leitor.e_nave_mae(numero):
		var fracao: float = vida / _leitor.vida_cheia(numero)
		vida_da_nave_mae_mudou.emit(_leitor.e_do_rival(numero), fracao)


func _tiro_livre() -> Tiro:
	for tiro: Tiro in _tiros:
		if tiro.livre():
			return tiro
	var novo: Tiro = Tiro.new()
	_disparos.add_child(novo)
	_tiros.append(novo)
	return novo


## Põe na tela todas as peças em campo. Em pé, mostra a luta mais de cima.
func _enquadrar(parte: float) -> void:
	var lugares: Array[Vector3] = []
	for peca: Peca in _pecas:
		if peca.em_campo():
			lugares.append(peca.position)
	if lugares.is_empty():
		return
	var caixa: AABB = AABB(lugares[0], Vector3.ZERO)
	for lugar: Vector3 in lugares:
		caixa = caixa.expand(lugar)
	_centro = _centro.lerp(caixa.get_center(), parte)

	var tela: Vector2 = get_viewport().get_visible_rect().size
	var giro: Vector2 = GIRO_EM_PE if tela.y > tela.x else GIRO_DEITADO
	var olhar: Vector3 = Vector3(sin(giro.x) * cos(giro.y), sin(giro.y), cos(giro.x) * cos(giro.y))
	var direita: Vector3 = Vector3.UP.cross(olhar).normalized()
	var cima: Vector3 = olhar.cross(direita)
	var altura: float = tan(deg_to_rad(_camera.fov) / 2.0)
	var largura: float = altura * tela.x / tela.y
	altura *= ALTURA_LIVRE
	var distancia: float = DISTANCIA_MINIMA
	for lugar: Vector3 in lugares:
		var ponto: Vector3 = lugar - caixa.get_center()
		var fundo: float = ponto.dot(olhar)
		distancia = maxf(distancia, (absf(ponto.dot(direita)) + FOLGA.x) / largura + fundo)
		distancia = maxf(distancia, (absf(ponto.dot(cima)) + FOLGA.y) / altura + fundo)
	_distancia = lerpf(_distancia, distancia, parte)
	_camera.look_at_from_position(_centro + olhar * _distancia, _centro)
	for peca: Peca in _pecas:
		peca.virar_placa(_camera.global_basis)
