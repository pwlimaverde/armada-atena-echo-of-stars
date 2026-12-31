class_name Peca
extends Node3D
## Uma nave ou nave-mãe no tema Nebulosa. Mostra a vida que o evento trouxe.

const ESCUDO: Shader = preload("res://batalha/spatial_escudo.gdshader")
const BRILHO: Shader = preload("res://batalha/spatial_brilho.gdshader")
const COR_DO_JOGADOR: Color = Color("3df0a0")
const COR_DO_RIVAL: Color = Color("ff4d55")
const COR_DO_HANGAR: Color = Color("b46cff")
const COR_DO_DEFLETOR: Color = Color("6fcaff")
const COR_EXPOSTA: Color = Color("ffd24a")
const BRILHO_DO_ESCUDO: float = 0.25
const FORCA_DA_EXPLOSAO: float = 0.9
const SEGUNDOS_DO_AVANCO: float = 0.4
## Da placa, em pixels. Com o Hangar aceso, a da nave-mãe tem mais uma linha.
const ALTURA_DA_PLACA: float = 48.0
const LINHA_DO_HANGAR: float = 24.0
const LARGURA_DA_BARRA: float = 114.0
## Placa mais perto que isto da nave não precisa do fio.
const FIO_MINIMO: float = 24.0

## Velocidade da luta: a animação acompanha.
var ritmo: float = 1.0:
	set(valor):
		ritmo = valor
		_estilhacos.speed_scale = valor
		_destrocos.speed_scale = valor
## Quanto a placa saiu do lugar dela, em pixels, para não cobrir outra.
var desvio_da_placa: Vector2 = Vector2.ZERO

var _vida_cheia: float = 1.0
var _vida: float = 1.0
var _tem_carga: bool = false
## Do defletor, no último evento. Antes do primeiro, está cheio.
var _carga: float = INF
var _material: StandardMaterial3D
var _escudo: ShaderMaterial = ShaderMaterial.new()
var _fogo: ShaderMaterial = ShaderMaterial.new()
var _movimento: Tween
var _clarao: Tween
var _bolha_acesa: Tween
var _nave_mae: bool = false
var _largura_da_placa: float = 0.0

@onready var _corpo: MeshInstance3D = $Corpo
@onready var _detalhes: MeshInstance3D = $Corpo/Detalhes
@onready var _propulsor: MeshInstance3D = $Corpo/Propulsor
@onready var _base: MeshInstance3D = $Base
@onready var _bolha: MeshInstance3D = $Bolha
@onready var _estilhacos: CPUParticles3D = $Estilhacos
@onready var _bolha_do_hangar: MeshInstance3D = $BolhaDoHangar
@onready var _anel_do_hangar: MeshInstance3D = $AnelDoHangar
@onready var _explosao: MeshInstance3D = $Explosao
@onready var _destrocos: CPUParticles3D = $Destrocos
@onready var _placa: Node3D = $Placa
@onready var _fio: MeshInstance3D = $Placa/Fio
@onready var _barra: MeshInstance3D = $Placa/Barra
@onready var _numero: Label3D = $Placa/Numero
@onready var _nome: Label3D = $Placa/Nome
@onready var _hangar: Label3D = $Placa/Hangar


func montar(codigo: String, do_rival: bool, com_defletor: bool, vida_cheia: float) -> void:
	var cor: Color = COR_DO_RIVAL if do_rival else COR_DO_JOGADOR
	_material = _com_luz(cor)
	_material.emission_enabled = true
	_material.emission_energy_multiplier = 0.0
	# O brilho da borda separa a nave do fundo escuro, sem mudar a cor do lado.
	_material.rim_enabled = true
	_material.rim = 0.7
	_material.rim_tint = 0.4
	_material.metallic = 0.25
	_material.roughness = 0.35
	# A classe da nave é a segunda letra do código.
	var classe: String = codigo.right(1)
	_corpo.mesh = Casco.corpo(classe)
	_corpo.material_override = _material
	_detalhes.mesh = Casco.detalhes(classe)
	_propulsor.mesh = Casco.chama(classe)
	_propulsor.position.z = Casco.popa(classe)
	# A forma da base repete o que a cor diz: disco é do jogador, quadrado é do rival.
	_base.mesh = _base_do_rival() if do_rival else _base_do_jogador()
	_base.material_override = _sem_luz(Color(cor, 0.35))
	# Cada lado aponta para o outro.
	_corpo.rotation.y = PI if do_rival else 0.0
	_nave_mae = codigo == "t"
	if _nave_mae:
		_base.scale = Vector3(1.6, 1.0, 1.6)
		_bolha.scale = Vector3.ONE * 1.5
	_nomear(tr("PECA_" + codigo.to_upper()))
	_barra.material_override = _por_cima(cor, 11)
	_fio.material_override = _por_cima(cor.lightened(0.6), 9)
	_escudo.shader = ESCUDO
	_escudo.set_shader_parameter(&"cor", COR_DO_DEFLETOR)
	_escudo.set_shader_parameter(&"brilho", BRILHO_DO_ESCUDO)
	# O valor do shader não serve de começo para a animação: precisa estar no material.
	_escudo.set_shader_parameter(&"onda", 1.0)
	_bolha.material_override = _escudo
	_tem_carga = com_defletor
	_bolha.visible = com_defletor
	_estilhacos.material_override = _sem_luz(COR_DO_DEFLETOR)
	_bolha_do_hangar.material_override = _sem_luz(Color(COR_DO_HANGAR, 0.35))
	_anel_do_hangar.material_override = _sem_luz(COR_DO_HANGAR)
	_hangar.text = tr("PECA_HANGAR")
	_hangar.modulate = COR_DO_HANGAR
	_destrocos.material_override = _sem_luz(cor)
	_fogo.shader = BRILHO
	_fogo.set_shader_parameter(&"cor", Color("ffb060"))
	_fogo.set_shader_parameter(&"forca", FORCA_DA_EXPLOSAO)
	_explosao.material_override = _fogo
	_explosao.visible = false
	_vida_cheia = vida_cheia
	_mostrar_vida(vida_cheia)


func mover(destino: Vector3) -> void:
	_parar(_movimento)
	_movimento = _animar().set_trans(Tween.TRANS_SINE)
	_movimento.tween_property(self, "position", destino, SEGUNDOS_DO_AVANCO)
	# O rastro cresce na partida e volta ao tamanho dele na chegada.
	_movimento.parallel().tween_property(_propulsor, "scale:z", 1.0, SEGUNDOS_DO_AVANCO).from(2.6)


func sofrer_dano(vida: float) -> void:
	_mostrar_vida(vida)
	_piscar(Color.WHITE, 0.8)


func consertar(vida: float) -> void:
	_mostrar_vida(vida)
	_piscar(Color("50ff90"), 0.2)


## Acende a bolha. Se perdeu carga, com uma onda a partir de `lado`, de onde veio o tiro.
## Sem carga, ela estilhaça.
func mudar_defletor(carga: float, lado: Vector3) -> void:
	var atingido: bool = carga < _carga and lado.length() > 0.05
	_carga = carga
	_tem_carga = carga > 0.0
	_bolha.visible = _tem_carga
	_parar(_bolha_acesa)
	if not _tem_carga:
		_estilhacos.restart()
		return
	_bolha_acesa = _animar()
	var aceso: float = 0.45 if Ajustes.reduzir_claroes else 0.7
	_bolha_acesa.tween_property(_escudo, "shader_parameter/brilho", BRILHO_DO_ESCUDO, 0.3).from(aceso)
	# A animação parada no meio deixaria o anel aceso.
	_escudo.set_shader_parameter(&"onda", 1.0)
	if atingido:
		_escudo.set_shader_parameter(&"impacto", lado.normalized())
		_bolha_acesa.parallel().tween_property(_escudo, "shader_parameter/onda", 1.0, 0.5).from(0.0)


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
	_nomear(tr("PECA_T_EXPOSTA"))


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


## Em pixels.
func tamanho_da_placa() -> Vector2:
	return Vector2(_largura_da_placa, ALTURA_DA_PLACA + 2.0 * _subida())


## Do centro da nave até onde a placa encosta, em unidades.
func alto() -> float:
	return 1.9 if _nave_mae else 1.2


## O que a nave ocupa, para outra placa não cobrir.
func raio() -> float:
	return 1.4 if _nave_mae else 0.9


## `lugar` é o centro da placa, com a escala de um pixel. `nave` é onde a nave está, em
## pixels a partir desse centro, com y para cima.
func por_placa(lugar: Transform3D, nave: Vector2) -> void:
	var subida: float = _subida()
	_placa.global_transform = lugar.translated_local(Vector3(0.0, -subida, 0.0))
	var metade: Vector2 = tamanho_da_placa() / 2.0
	var ponta: Vector2 = nave.clamp(-metade, metade)
	var fio: Vector2 = nave - ponta
	_fio.visible = desvio_da_placa.length() > FIO_MINIMO and fio.length() > 1.0
	if _fio.visible:
		var meio: Vector2 = ponta + fio / 2.0
		var grossura: Vector2 = Vector2(fio.y, -fio.x).normalized() * 3.0
		_fio.transform = Transform3D(
			Vector3(grossura.x, grossura.y, 0.0),
			Vector3(fio.x, fio.y, 0.0),
			Vector3.BACK,
			Vector3(meio.x, meio.y + subida, 0.0)
		)


## Para o teste conferir onde a placa está mesmo.
func centro_da_placa() -> Vector3:
	return _placa.to_global(Vector3(0.0, _subida(), 0.0))


func _nomear(nome: String) -> void:
	_nome.text = nome
	var tamanho: Vector2 = ThemeDB.fallback_font.get_string_size(nome, HORIZONTAL_ALIGNMENT_LEFT, -1, _nome.font_size)
	_largura_da_placa = maxf(tamanho.x * _nome.pixel_size, LARGURA_DA_BARRA) + 6.0


## Do nome e da barra ao centro da placa, que sobe com a linha do Hangar.
func _subida() -> float:
	return LINHA_DO_HANGAR / 2.0 if _hangar.visible else 0.0


## No ritmo da luta.
func _animar() -> Tween:
	return create_tween().set_speed_scale(ritmo)


## A vida zera no evento de dano que vem antes.
func _explodir() -> void:
	_parar(_movimento)
	_aparecer(false)
	_bolha.visible = false
	_bolha_do_hangar.visible = false
	acender_hangar(false)
	_explosao.visible = true
	var explosao: Tween = _animar()
	explosao.tween_property(_explosao, "scale", Vector3.ONE * 2.5, 0.5).from(Vector3.ONE * 0.3)
	var forca: float = FORCA_DA_EXPLOSAO * (0.4 if Ajustes.reduzir_claroes else 1.0)
	explosao.parallel().tween_property(_fogo, "shader_parameter/forca", 0.0, 0.5).from(forca)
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
	desvio_da_placa = Vector2.ZERO
	_base.visible = visivel
	_placa.visible = visivel


func _piscar(cor: Color, forca: float) -> void:
	_parar(_clarao)
	if Ajustes.reduzir_claroes:
		forca *= 0.3
	_material.emission = cor
	_material.emission_energy_multiplier = forca
	_clarao = _animar()
	_clarao.tween_property(_material, "emission_energy_multiplier", 0.0, 0.25).from(forca)


## Nada em 3D cobre a placa.
func _por_cima(cor: Color, ordem: int) -> StandardMaterial3D:
	var material: StandardMaterial3D = _sem_luz(cor)
	material.no_depth_test = true
	material.render_priority = ordem
	return material


func _parar(animacao: Tween) -> void:
	if animacao != null:
		animacao.kill()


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
