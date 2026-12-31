class_name Campo
extends Node3D
## O espaço da luta. Anima o que o leitor manda e não decide nada.

signal vida_da_nave_mae_mudou(do_rival: bool, fracao: float)
signal nave_mae_exposta(do_rival: bool)
signal terminou

const PECA: PackedScene = preload("res://batalha/peca.tscn")
## Entre quadrantes vizinhos. Medida do protótipo 12.
const ESPACO: float = 6.0
## Da borda da área ao centro das naves, em pixels: em cima cabe a placa.
const MARGEM_DO_LADO: float = 70.0
const MARGEM_DE_CIMA: float = 64.0
const MARGEM_DE_BAIXO: float = 30.0
## Da nave mais próxima à câmera.
const DISTANCIA_MINIMA: float = 30.0
## Deitada, a tela mostra a luta de lado, com o jogador à esquerda. Em pé, mais de cima.
const GIRO_DEITADO: Vector2 = Vector2(1.25, 0.3)
const GIRO_EM_PE: Vector2 = Vector2(0.25, 0.7)
## Por segundo da luta: quanto a câmera segue as naves e a placa volta para a dela.
const PRESSA_DA_CAMERA: float = 3.0
const PRESSA_DA_PLACA: float = 4.0

## Parte da tela livre do painel e dos botões, em pixels. A tela da batalha informa.
var area: Rect2 = Rect2():
	set(valor):
		var mudou: bool = valor != area
		area = valor
		# Pausada, a luta não se enquadra sozinha quando o aparelho gira.
		if mudou and _pausada:
			_enquadrar(INF)

var _leitor: LeitorDaLuta
var _pecas: Array[Peca] = []
var _naves_mae: Dictionary[bool, Peca] = {}
var _tiros: Array[Tiro] = []
## De onde veio o último tiro contra cada peça: é onde o escudo ondula.
var _atacantes: Dictionary[int, Vector3] = {}
var _pausada: bool = false
var _pulando: bool = false
var _velocidade: float = 1.0
var _giro: Vector2 = Vector2.ZERO
## Onde a câmera está, nos eixos dela: direita, cima e para trás.
var _olho: Vector3 = Vector3.ZERO

@onready var _camera: Camera3D = $Camera
@onready var _frota: Node3D = $Frota
@onready var _disparos: Node3D = $Disparos


func _ready() -> void:
	set_process(false)


func assistir(leitor: LeitorDaLuta) -> void:
	_limpar()
	pausar(false)
	_leitor = leitor
	_leitor.mudar_velocidade(_velocidade)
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
		peca.ritmo = _velocidade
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
	_enquadrar(INF)
	set_process(true)


## A luta para onde está. Só `assistir` recomeça.
func parar() -> void:
	set_process(false)


## Para também as animações e as partículas.
func pausar(pausada: bool) -> void:
	_pausada = pausada
	process_mode = Node.PROCESS_MODE_DISABLED if pausada else Node.PROCESS_MODE_INHERIT


func pausada() -> bool:
	return _pausada


## Vale também para as próximas lutas.
func mudar_velocidade(velocidade: float) -> void:
	_velocidade = velocidade
	if _leitor != null:
		_leitor.mudar_velocidade(velocidade)
	for peca: Peca in _pecas:
		peca.ritmo = velocidade
	for tiro: Tiro in _tiros:
		tiro.ritmo = velocidade


## Vai ao fim. Os tiros que faltavam sairiam todos juntos: não são desenhados.
func pular() -> void:
	pausar(false)
	_pulando = true
	_leitor.pular()
	_pulando = false


func pulando() -> bool:
	return _pulando


func segundos() -> float:
	return _leitor.segundos() if _leitor != null else 0.0


func pecas() -> Array[Peca]:
	return _pecas


func _process(delta: float) -> void:
	_leitor.avancar(delta)
	_enquadrar(delta * _velocidade)


func _limpar() -> void:
	for peca: Peca in _pecas:
		peca.queue_free()
	_pecas.clear()
	_naves_mae.clear()
	_atacantes.clear()


func _ao_avancar(numero: int, lugar: Vector3) -> void:
	_pecas[numero].mover(lugar * ESPACO)


func _ao_atirar(numero: int, alvo: int, disparo: StringName) -> void:
	_atacantes[alvo] = _pecas[numero].position
	if _pulando:
		return
	_soar(disparo)
	_tiro_livre().disparar(disparo, _pecas[numero].position, _pecas[alvo].position)


func _ao_sofrer_dano(numero: int, vida: float) -> void:
	_pecas[numero].sofrer_dano(vida)
	_soar(&"dano")
	_avisar_nave_mae(numero, vida)


func _ao_ser_consertada(numero: int, vida: float) -> void:
	_pecas[numero].consertar(vida)
	_soar(&"conserto")
	_avisar_nave_mae(numero, vida)


func _ao_mudar_defletor(numero: int, carga: float) -> void:
	var peca: Peca = _pecas[numero]
	var atacante: Vector3 = _atacantes.get(numero, peca.position)
	peca.mudar_defletor(carga, atacante - peca.position)
	_soar(&"escudo" if carga > 0.0 else &"escudo_quebrado")


func _ao_cair(numero: int) -> void:
	_pecas[numero].cair()
	_soar(&"queda")
	_nave_mae_de(numero).acender_hangar(true)


func _ao_ser_destruida(numero: int) -> void:
	_pecas[numero].destruir()
	_soar(&"destruicao")


func _ao_ficar_exposta(numero: int) -> void:
	_pecas[numero].expor()
	_soar(&"exposta")
	nave_mae_exposta.emit(_leitor.e_do_rival(numero))


func _ao_voltar(numero: int, vida: float, lugar: Vector3) -> void:
	var nave_mae: Peca = _nave_mae_de(numero)
	nave_mae.acender_hangar(false)
	_pecas[numero].voltar(vida, nave_mae.position, lugar * ESPACO)
	_soar(&"volta")


## Ao pular, os sons que faltavam sairiam todos juntos.
func _soar(nome: StringName) -> void:
	if not _pulando:
		Sons.tocar(nome)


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
	novo.ritmo = _velocidade
	_disparos.add_child(novo)
	_tiros.append(novo)
	return novo


## Põe na tela todas as naves em campo, o mais perto que der. Em pé, mostra a luta mais de cima.
func _enquadrar(passou: float) -> void:
	var vivas: Array[Peca] = _pecas.filter(func(peca: Peca) -> bool: return peca.em_campo())
	if vivas.is_empty():
		return
	var tela: Vector2 = get_viewport().get_visible_rect().size
	var giro: Vector2 = GIRO_EM_PE if tela.y > tela.x else GIRO_DEITADO
	if giro != _giro:
		# Os eixos mudaram: o lugar antigo não vale.
		_giro = giro
		passou = INF
	var para_tras: Vector3 = Vector3(sin(giro.x) * cos(giro.y), sin(giro.y), cos(giro.x) * cos(giro.y))
	var direita: Vector3 = Vector3.UP.cross(para_tras).normalized()
	var eixos: Basis = Basis(direita, para_tras.cross(direita), para_tras)
	# Pixels que uma unidade ocupa, a uma unidade da câmera.
	var lente: float = tela.y / 2.0 / tan(deg_to_rad(_camera.fov) / 2.0)
	_olho = _olho.lerp(_lugar_da_camera(vivas, eixos, tela, lente), 1.0 - exp(-PRESSA_DA_CAMERA * passou))
	_camera.global_transform = Transform3D(eixos, eixos * _olho)
	_por_placas(vivas, eixos, tela, lente, exp(-PRESSA_DA_PLACA * passou))


## O ponto mais próximo de onde cada nave cabe na área, com a margem.
func _lugar_da_camera(vivas: Array[Peca], eixos: Basis, tela: Vector2, lente: float) -> Vector3:
	var meio: Vector2 = tela / 2.0
	# Quanto se vê para cada lado, a uma unidade da câmera. O mínimo cobre a área ainda sem tamanho.
	var esquerda: float = maxf(meio.x - area.position.x - MARGEM_DO_LADO, 40.0) / lente
	var direita: float = maxf(area.end.x - meio.x - MARGEM_DO_LADO, 40.0) / lente
	var cima: float = maxf(meio.y - area.position.y - MARGEM_DE_CIMA, 40.0) / lente
	var baixo: float = maxf(area.end.y - meio.y - MARGEM_DE_BAIXO, 40.0) / lente
	var maior: Vector2 = Vector2(-INF, -INF)
	var menor: Vector2 = Vector2(INF, INF)
	var frente: float = -INF
	for peca: Peca in vivas:
		var lugar: Vector3 = peca.position * eixos
		maior = maior.max(Vector2(lugar.x + lugar.z * direita, lugar.y + lugar.z * cima))
		menor = menor.min(Vector2(lugar.x - lugar.z * esquerda, lugar.y - lugar.z * baixo))
		frente = maxf(frente, lugar.z)
	var distancia: float = maxf(
		maxf((maior.x - menor.x) / (direita + esquerda), (maior.y - menor.y) / (cima + baixo)),
		frente + DISTANCIA_MINIMA
	)
	return Vector3(
		(maior.x - distancia * direita + menor.x + distancia * esquerda) / 2.0,
		(maior.y - distancia * cima + menor.y + distancia * baixo) / 2.0,
		distancia
	)


## O nome e a vida ficam acima da nave, do mesmo tamanho a qualquer distância.
func _por_placas(vivas: Array[Peca], eixos: Basis, tela: Vector2, lente: float, resto: float) -> void:
	var naturais: PackedVector2Array = []
	var desejados: PackedVector2Array = []
	var tamanhos: PackedVector2Array = []
	# Centro na tela e raio.
	var naves: PackedVector3Array = []
	# Pixels por unidade, na distância de cada nave.
	var escalas: PackedFloat32Array = []
	for peca: Peca in vivas:
		var da_camera: Vector3 = peca.position * eixos - _olho
		var escala: float = lente / maxf(-da_camera.z, 1.0)
		var nave: Vector2 = tela / 2.0 + Vector2(da_camera.x, -da_camera.y) * escala
		var tamanho: Vector2 = peca.tamanho_da_placa()
		var natural: Vector2 = nave - Vector2(0.0, peca.alto() * escala + tamanho.y / 2.0 + 4.0)
		escalas.append(escala)
		naves.append(Vector3(nave.x, nave.y, peca.raio() * escala))
		tamanhos.append(tamanho)
		naturais.append(natural)
		desejados.append(natural + peca.desvio_da_placa * resto)
	var centros: PackedVector2Array = ArrumadorDePlacas.arrumar(desejados, tamanhos, naves, area)
	for numero: int in vivas.size():
		var peca: Peca = vivas[numero]
		var centro: Vector2 = centros[numero]
		peca.desvio_da_placa = centro - naturais[numero]
		var ate_a_nave: Vector2 = Vector2(naves[numero].x - centro.x, centro.y - naves[numero].y)
		var pixel: float = 1.0 / escalas[numero]
		var lugar: Vector3 = peca.position - eixos * Vector3(ate_a_nave.x, ate_a_nave.y, 0.0) * pixel
		peca.por_placa(Transform3D(eixos * Basis.from_scale(Vector3.ONE * pixel), lugar), ate_a_nave)
