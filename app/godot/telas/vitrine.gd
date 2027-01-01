class_name VitrineDaFrota
extends SubViewportContainer
## A frota em uso, em 3D e parada: só desenha de novo quando muda, para poupar o celular.

## Entre quadrantes vizinhos.
const ESPACO: float = 2.8
const LUGAR_DA_CAMERA: Vector3 = Vector3(9.0, 6.5, -11.5)
const DETALHES: Material = preload("res://temas/nebulosa/detalhes.tres")
const PROPULSOR: Material = preload("res://temas/nebulosa/propulsor.tres")

@onready var _tela: SubViewport = $Tela
@onready var _naves: Node3D = $Tela/Naves
@onready var _camera: Camera3D = $Tela/Camera


func _ready() -> void:
	_camera.look_at_from_position(LUGAR_DA_CAMERA, Vector3.ZERO)
	resized.connect(_desenhar)


func mostrar(pecas: PackedStringArray, lugares: PackedVector3Array) -> void:
	for antiga: Node in _naves.get_children():
		antiga.free()
	for numero: int in pecas.size():
		# A classe da nave é a segunda letra do código.
		var classe: String = pecas[numero].right(1)
		var nave: MeshInstance3D = _nova(Casco.corpo(classe), _cor_do_jogador(), _naves)
		nave.position = lugares[numero] * ESPACO
		_nova(Casco.detalhes(classe), DETALHES, nave)
		_nova(Casco.chama(classe), PROPULSOR, nave).position.z = Casco.popa(classe)
	_desenhar()


func quantas() -> int:
	return _naves.get_child_count()


func _desenhar() -> void:
	_tela.render_target_update_mode = SubViewport.UPDATE_ONCE


func _nova(malha: Mesh, material: Material, pai: Node3D) -> MeshInstance3D:
	var nova: MeshInstance3D = MeshInstance3D.new()
	nova.mesh = malha
	nova.material_override = material
	pai.add_child(nova)
	return nova


func _cor_do_jogador() -> StandardMaterial3D:
	var material: StandardMaterial3D = StandardMaterial3D.new()
	material.albedo_color = Peca.COR_DO_JOGADOR
	material.metallic = 0.25
	material.roughness = 0.35
	return material
