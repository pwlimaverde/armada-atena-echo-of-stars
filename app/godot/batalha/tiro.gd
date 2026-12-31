class_name Tiro
extends MeshInstance3D
## Um disparo de luz: uma forma por arma. Volta para a reserva quando acaba.

const CORES: Dictionary[StringName, Color] = {
	&"laser": Color("ff6b6b"),
	&"missil": Color("4fc0ff"),
	&"bomba": Color("ffab3d"),
	&"pulso": Color("dfe8ff"),
}

## Velocidade da luta: a animação acompanha.
var ritmo: float = 1.0

var _material: StandardMaterial3D = StandardMaterial3D.new()
var _feixe: BoxMesh = BoxMesh.new()
var _esfera: SphereMesh = SphereMesh.new()
var _anel: TorusMesh = TorusMesh.new()
var _rastro: MeshInstance3D = MeshInstance3D.new()


func _ready() -> void:
	_feixe.size = Vector3(0.12, 0.12, 1.0)
	_anel.inner_radius = 0.7
	_anel.outer_radius = 0.9
	_material.shading_mode = BaseMaterial3D.SHADING_MODE_UNSHADED
	_material.transparency = BaseMaterial3D.TRANSPARENCY_ALPHA
	# Soma com o fundo, como luz.
	_material.blend_mode = BaseMaterial3D.BLEND_MODE_ADD
	material_override = _material
	# Fino na ponta e atrás do míssil, que voa para -Z.
	var cauda: CylinderMesh = CylinderMesh.new()
	cauda.top_radius = 0.0
	cauda.bottom_radius = 0.18
	cauda.height = 2.4
	_rastro.mesh = cauda
	_rastro.material_override = _material
	_rastro.rotation.x = PI / 2.0
	_rastro.position.z = cauda.height / 2.0
	add_child(_rastro)
	hide()


func livre() -> bool:
	return not visible


## `disparo` é o nome que o leitor manda.
func disparar(disparo: StringName, de: Vector3, ate: Vector3) -> void:
	_material.albedo_color = CORES.get(disparo, Color.WHITE)
	transform = Transform3D(Basis.IDENTITY, de)
	_rastro.visible = disparo == &"missil"
	show()
	var animacao: Tween = create_tween().set_speed_scale(ritmo)
	match disparo:
		&"laser":
			_ligar(animacao, de, ate)
		&"missil":
			_apontar(de, ate)
			_voar(animacao, 0.2, ate, 0.35)
		&"bomba":
			_voar(animacao, 0.4, ate, 0.45)
			animacao.tween_property(self, "scale", Vector3.ONE * 4.0, 0.2)
			animacao.parallel().tween_property(_material, "albedo_color:a", 0.0, 0.2)
		_:
			mesh = _anel
			animacao.tween_property(self, "position", ate, 0.35)
			animacao.parallel().tween_property(self, "scale", Vector3.ONE * 2.0, 0.35).from(Vector3.ONE * 0.4)
	animacao.tween_callback(hide)


func _ligar(animacao: Tween, de: Vector3, ate: Vector3) -> void:
	mesh = _feixe
	_apontar((de + ate) / 2.0, ate)
	scale = Vector3(1.0, 1.0, maxf(de.distance_to(ate), 0.1))
	animacao.tween_property(_material, "albedo_color:a", 0.0, 0.25)


func _voar(animacao: Tween, raio: float, ate: Vector3, segundos: float) -> void:
	_esfera.radius = raio
	_esfera.height = raio * 2.0
	mesh = _esfera
	animacao.tween_property(self, "position", ate, segundos)


func _apontar(de: Vector3, ate: Vector3) -> void:
	if de.distance_to(ate) < 0.05:
		return
	var cima: Vector3 = Vector3.RIGHT if absf((ate - de).normalized().y) > 0.99 else Vector3.UP
	look_at_from_position(de, ate, cima)
