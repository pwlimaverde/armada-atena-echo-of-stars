class_name Peca
extends Node3D
## Uma nave ou nave-mãe em forma simples. Mostra a vida que o evento trouxe.

const COR_DO_JOGADOR: Color = Color("3df0a0")
const COR_DO_RIVAL: Color = Color("ff4d55")
const COR_DO_HANGAR: Color = Color("b46cff")
const COR_DO_DEFLETOR: Color = Color("6fcaff")
const COR_EXPOSTA: Color = Color("ffd24a")
const SEGUNDOS_DO_AVANCO: float = 0.4

var _vida_cheia: float = 1.0
var _vida: float = 1.0
var _tem_carga: bool = false
var _material: StandardMaterial3D
var _movimento: Tween
var _clarao: Tween
var _bolha_acesa: Tween

@onready var _corpo: MeshInstance3D = $Corpo
@onready var _base: MeshInstance3D = $Base
@onready var _bolha: MeshInstance3D = $Bolha
@onready var _estilhacos: CPUParticles3D = $Estilhacos
@onready var _bolha_do_hangar: MeshInstance3D = $BolhaDoHangar
@onready var _anel_do_hangar: MeshInstance3D = $AnelDoHangar
@onready var _explosao: MeshInstance3D = $Explosao
@onready var _destrocos: CPUParticles3D = $Destrocos
@onready var _placa: Node3D = $Placa
@onready var _barra: MeshInstance3D = $Placa/Barra
@onready var _numero: Label3D = $Placa/Numero
@onready var _nome: Label3D = $Placa/Nome
@onready var _hangar: Label3D = $Placa/Hangar


func montar(codigo: String, do_rival: bool, com_defletor: bool, vida_cheia: float) -> void:
	var cor: Color = COR_DO_RIVAL if do_rival else COR_DO_JOGADOR
	_material = _com_luz(cor)
	_material.emission_enabled = true
	_material.emission_energy_multiplier = 0.0
	_corpo.mesh = _forma(codigo)
	_corpo.material_override = _material
	# A forma da base repete o que a cor diz: disco é do jogador, quadrado é do rival.
	_base.mesh = _base_do_rival() if do_rival else _base_do_jogador()
	_base.material_override = _com_luz(cor)
	# Cada lado aponta para o outro.
	_corpo.rotation.y = PI if do_rival else 0.0
	if codigo == "t":
		_base.scale = Vector3(1.6, 1.0, 1.6)
		_placa.position.y = 2.4
		_bolha.scale = Vector3.ONE * 1.5
	_nome.text = tr("PECA_" + codigo.to_upper())
	_barra.material_override = _sem_luz(cor)
	_bolha.material_override = _sem_luz(Color(COR_DO_DEFLETOR, 0.25))
	_tem_carga = com_defletor
	_bolha.visible = com_defletor
	_estilhacos.material_override = _sem_luz(COR_DO_DEFLETOR)
	_bolha_do_hangar.material_override = _sem_luz(Color(COR_DO_HANGAR, 0.35))
	_anel_do_hangar.material_override = _sem_luz(COR_DO_HANGAR)
	_hangar.text = tr("PECA_HANGAR")
	_hangar.modulate = COR_DO_HANGAR
	_destrocos.material_override = _sem_luz(cor)
	_explosao.material_override = _sem_luz(Color("ffb060", 0.9))
	_explosao.visible = false
	_vida_cheia = vida_cheia
	_mostrar_vida(vida_cheia)


func mover(destino: Vector3) -> void:
	_parar(_movimento)
	_movimento = create_tween().set_trans(Tween.TRANS_SINE)
	_movimento.tween_property(self, "position", destino, SEGUNDOS_DO_AVANCO)


func sofrer_dano(vida: float) -> void:
	_mostrar_vida(vida)
	_piscar(Color.WHITE, 0.8)


func consertar(vida: float) -> void:
	_mostrar_vida(vida)
	_piscar(Color("50ff90"), 0.2)


## Acende a bolha. Sem carga, ela estilhaça.
func mudar_defletor(carga: float) -> void:
	_tem_carga = carga > 0.0
	_bolha.visible = _tem_carga
	_parar(_bolha_acesa)
	if not _tem_carga:
		_estilhacos.restart()
		return
	_bolha_acesa = create_tween()
	_bolha_acesa.tween_property(_bolha.material_override, "albedo_color:a", 0.25, 0.3).from(0.7)


## Ainda volta pelo Hangar.
func cair() -> void:
	_explodir()


## Não volta: sobram os destroços.
func destruir() -> void:
	_explodir()
	_destrocos.restart()


## A nave-mãe ficou sem naves.
func expor() -> void:
	_material.albedo_color = COR_EXPOSTA
	_nome.text = tr("PECA_T_EXPOSTA")


## Na nave-mãe, enquanto uma nave caída espera para voltar.
func acender_hangar(aceso: bool) -> void:
	_anel_do_hangar.visible = aceso
	_hangar.visible = aceso


## Sai da nave-mãe até o lugar dela, com a bolha do Hangar.
func voltar(vida: float, origem: Vector3, destino: Vector3) -> void:
	_mostrar_vida(vida)
	_aparecer(true)
	_bolha_do_hangar.visible = true
	_bolha.visible = _tem_carga
	position = origem
	mover(destino)


func em_campo() -> bool:
	return _corpo.visible


func vida_desenhada() -> float:
	return _vida


## O que está mesmo na tela, para o teste comparar com `vida_desenhada`.
func barra_e_numero() -> Dictionary[String, Variant]:
	return {"fracao": _barra.scale.x if _barra.visible else 0.0, "numero": _numero.text}


func virar_placa(camera: Basis) -> void:
	_placa.global_basis = camera


## A vida zera no evento de dano que vem antes.
func _explodir() -> void:
	_parar(_movimento)
	_aparecer(false)
	_bolha.visible = false
	_bolha_do_hangar.visible = false
	acender_hangar(false)
	_explosao.visible = true
	var explosao: Tween = create_tween()
	explosao.tween_property(_explosao, "scale", Vector3.ONE * 2.5, 0.5).from(Vector3.ONE * 0.3)
	explosao.parallel().tween_property(_explosao.material_override, "albedo_color:a", 0.0, 0.5).from(0.9)
	explosao.tween_callback(_explosao.hide)


func _mostrar_vida(vida: float) -> void:
	_vida = vida
	_barra.visible = vida > 0.0
	if vida > 0.0:
		_barra.scale.x = vida / _vida_cheia
	# Para cima: quem ainda tem vida nunca aparece com zero.
	_numero.text = str(ceili(vida))


func _aparecer(visivel: bool) -> void:
	_corpo.visible = visivel
	_base.visible = visivel
	_placa.visible = visivel


func _piscar(cor: Color, forca: float) -> void:
	_parar(_clarao)
	_material.emission = cor
	_material.emission_energy_multiplier = forca
	_clarao = create_tween()
	_clarao.tween_property(_material, "emission_energy_multiplier", 0.0, 0.25).from(forca)


func _parar(animacao: Tween) -> void:
	if animacao != null:
		animacao.kill()


## A classe da nave é a segunda letra do código.
func _forma(codigo: String) -> Mesh:
	match codigo.right(1):
		"t":
			var nave_mae: SphereMesh = SphereMesh.new()
			nave_mae.radius = 1.4
			nave_mae.height = 1.8
			return nave_mae
		"i":
			var interceptador: PrismMesh = PrismMesh.new()
			interceptador.size = Vector3(1.6, 0.8, 1.6)
			return interceptador
		"c":
			var cruzador: BoxMesh = BoxMesh.new()
			cruzador.size = Vector3(1.3, 0.8, 2.0)
			return cruzador
		_:
			var artilheiro: CylinderMesh = CylinderMesh.new()
			artilheiro.top_radius = 0.35
			artilheiro.bottom_radius = 0.7
			artilheiro.height = 1.6
			return artilheiro


func _base_do_jogador() -> Mesh:
	var disco: CylinderMesh = CylinderMesh.new()
	disco.top_radius = 1.3
	disco.bottom_radius = 1.3
	disco.height = 0.08
	return disco


func _base_do_rival() -> Mesh:
	var quadrado: BoxMesh = BoxMesh.new()
	quadrado.size = Vector3(2.2, 0.08, 2.2)
	return quadrado


func _com_luz(cor: Color) -> StandardMaterial3D:
	var material: StandardMaterial3D = StandardMaterial3D.new()
	material.albedo_color = cor
	material.roughness = 0.5
	return material


func _sem_luz(cor: Color) -> StandardMaterial3D:
	var material: StandardMaterial3D = StandardMaterial3D.new()
	material.shading_mode = BaseMaterial3D.SHADING_MODE_UNSHADED
	material.albedo_color = cor
	if cor.a < 1.0:
		material.transparency = BaseMaterial3D.TRANSPARENCY_ALPHA
	return material
