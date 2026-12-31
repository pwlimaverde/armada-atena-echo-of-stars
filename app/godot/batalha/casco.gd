class_name Casco
## As formas do tema Nebulosa: cascos lisos, feitos por código, com uma silhueta por classe.
## A proa aponta para -Z. O corpo leva a cor do lado; os detalhes, a do tema.
## Classes: "i" interceptador, "c" cruzador, "t" nave-mãe; o resto é artilheiro.

const LADOS: int = 14

## Cada forma é montada uma vez e serve a todas as naves da classe.
static var _prontas: Dictionary[String, ArrayMesh] = {}


static func corpo(classe: String) -> ArrayMesh:
	return _pronta("corpo_" + classe, _montar_corpo.bind(classe))


static func detalhes(classe: String) -> ArrayMesh:
	return _pronta("detalhes_" + classe, _montar_detalhes.bind(classe))


## O rastro de luz, a partir da popa.
static func chama(classe: String) -> ArrayMesh:
	return _pronta("chama_" + classe, _montar_chama.bind(classe))


## Onde o rastro começa.
static func popa(classe: String) -> float:
	match classe:
		"i":
			return 0.85
		"c":
			return 1.05
		"t":
			return 1.5
		_:
			return 0.9


static func _pronta(nome: String, montar: Callable) -> ArrayMesh:
	if nome not in _prontas:
		var malha: SurfaceTool = SurfaceTool.new()
		malha.begin(Mesh.PRIMITIVE_TRIANGLES)
		montar.call(malha)
		malha.generate_normals()
		_prontas[nome] = malha.commit()
	return _prontas[nome]


## Em cada seção: z, meia largura, meia altura e quanto sobe.
static func _montar_corpo(malha: SurfaceTool, classe: String) -> void:
	match classe:
		"i":
			_fuso(malha, 0.0, [Vector4(-1.3, 0.0, 0.0, 0.0), Vector4(-0.8, 0.13, 0.1, 0.0), Vector4(0.0, 0.27, 0.2, 0.02), Vector4(0.6, 0.3, 0.2, 0.02), Vector4(0.9, 0.18, 0.13, 0.0), Vector4(0.92, 0.0, 0.0, 0.0)])
			_asas(malha, [Vector2(0.15, -0.35), Vector2(1.15, 0.75), Vector2(1.15, 1.0), Vector2(0.15, 0.7)], 0.0, 0.05)
		"c":
			_fuso(malha, 0.0, [Vector4(-1.25, 0.0, 0.0, 0.0), Vector4(-1.05, 0.26, 0.17, 0.0), Vector4(-0.4, 0.48, 0.32, 0.0), Vector4(0.6, 0.56, 0.38, 0.0), Vector4(1.05, 0.42, 0.28, 0.0), Vector4(1.1, 0.0, 0.0, 0.0)])
			_asas(malha, [Vector2(0.4, -0.1), Vector2(0.85, 0.15), Vector2(0.85, 0.85), Vector2(0.4, 0.9)], 0.0, 0.08)
		"t":
			_fuso(malha, 0.0, [Vector4(-1.75, 0.0, 0.0, 0.0), Vector4(-1.45, 0.5, 0.2, 0.0), Vector4(-0.6, 1.15, 0.42, 0.0), Vector4(0.4, 1.35, 0.5, 0.0), Vector4(1.2, 0.95, 0.4, 0.0), Vector4(1.55, 0.6, 0.28, 0.0), Vector4(1.6, 0.0, 0.0, 0.0)])
			_fuso(malha, 0.0, [Vector4(-0.3, 0.0, 0.0, 0.5), Vector4(0.1, 0.3, 0.28, 0.5), Vector4(0.8, 0.36, 0.42, 0.45), Vector4(1.25, 0.0, 0.0, 0.35)])
		_:
			_fuso(malha, 0.0, [Vector4(-0.55, 0.0, 0.0, 0.0), Vector4(-0.45, 0.32, 0.28, 0.0), Vector4(0.0, 0.56, 0.44, 0.0), Vector4(0.55, 0.54, 0.42, 0.0), Vector4(0.95, 0.3, 0.25, 0.0), Vector4(0.97, 0.0, 0.0, 0.0)])
			_asas(malha, [Vector2(0.4, 0.2), Vector2(0.95, 0.6), Vector2(0.95, 1.05), Vector2(0.4, 0.75)], 0.0, 0.07)


static func _montar_detalhes(malha: SurfaceTool, classe: String) -> void:
	match classe:
		"i":
			# Cabine e pontas das asas.
			_fuso(malha, 0.0, [Vector4(-0.5, 0.0, 0.0, 0.12), Vector4(-0.15, 0.12, 0.12, 0.16), Vector4(0.35, 0.0, 0.0, 0.2)])
			for lado: float in [-1.0, 1.0]:
				_fuso(malha, lado * 1.15, [Vector4(0.45, 0.0, 0.0, 0.0), Vector4(0.8, 0.08, 0.08, 0.0), Vector4(1.1, 0.0, 0.0, 0.0)])
		"c":
			# Ponte e um motor de cada lado.
			_fuso(malha, 0.0, [Vector4(-0.1, 0.0, 0.0, 0.35), Vector4(0.25, 0.2, 0.18, 0.42), Vector4(0.7, 0.18, 0.16, 0.42), Vector4(0.85, 0.0, 0.0, 0.38)])
			for lado: float in [-1.0, 1.0]:
				_fuso(malha, lado * 0.9, [Vector4(-0.35, 0.0, 0.0, 0.0), Vector4(-0.1, 0.16, 0.16, 0.0), Vector4(0.9, 0.18, 0.18, 0.0), Vector4(1.1, 0.0, 0.0, 0.0)])
		"t":
			# Dois braços à frente e a faixa do convés.
			for lado: float in [-1.0, 1.0]:
				_fuso(malha, lado * 1.05, [Vector4(-1.6, 0.0, 0.0, 0.0), Vector4(-1.1, 0.13, 0.13, 0.0), Vector4(0.6, 0.24, 0.24, 0.0), Vector4(1.5, 0.16, 0.16, 0.0), Vector4(1.6, 0.0, 0.0, 0.0)])
			_fuso(malha, 0.0, [Vector4(-1.2, 0.0, 0.0, 0.3), Vector4(-0.7, 0.22, 0.14, 0.38), Vector4(-0.2, 0.0, 0.0, 0.46)])
		_:
			# Os dois canhões passam da proa: é o que distingue o artilheiro.
			for lado: float in [-1.0, 1.0]:
				_fuso(malha, lado * 0.27, [Vector4(-1.35, 0.0, 0.0, 0.05), Vector4(-1.33, 0.12, 0.12, 0.05), Vector4(-1.1, 0.12, 0.12, 0.05), Vector4(-1.05, 0.08, 0.08, 0.05), Vector4(0.0, 0.11, 0.11, 0.05), Vector4(0.1, 0.0, 0.0, 0.05)])
			_fuso(malha, 0.0, [Vector4(-0.1, 0.0, 0.0, 0.38), Vector4(0.25, 0.2, 0.14, 0.42), Vector4(0.6, 0.0, 0.0, 0.38)])


static func _montar_chama(malha: SurfaceTool, classe: String) -> void:
	var fogo: Array[Vector4] = [Vector4(-0.05, 0.0, 0.0, 0.0), Vector4(0.05, 0.14, 0.11, 0.0), Vector4(0.45, 0.1, 0.08, 0.0), Vector4(1.2, 0.0, 0.0, 0.0)]
	match classe:
		"c":
			for lado: float in [-1.0, 1.0]:
				_fuso(malha, lado * 0.9, fogo, true)
		"t":
			for lado: float in [-0.6, 0.0, 0.6]:
				_fuso(malha, lado, fogo, true)
		_:
			_fuso(malha, 0.0, fogo, true)


## Liga seções ovais ao longo de Z. `apaga` some com a cor até a última.
static func _fuso(malha: SurfaceTool, ao_lado: float, secoes: Array[Vector4], apaga: bool = false) -> void:
	malha.set_smooth_group(0)
	for numero: int in secoes.size() - 1:
		var frente: Vector4 = secoes[numero]
		var tras: Vector4 = secoes[numero + 1]
		for lado: int in LADOS:
			var a: Vector3 = _na_secao(frente, lado, ao_lado)
			var b: Vector3 = _na_secao(frente, lado + 1, ao_lado)
			var c: Vector3 = _na_secao(tras, lado + 1, ao_lado)
			var d: Vector3 = _na_secao(tras, lado, ao_lado)
			for ponto: Vector3 in ([] if a.is_equal_approx(b) else [a, c, b]) + ([] if c.is_equal_approx(d) else [a, d, c]):
				var resto: float = inverse_lerp(secoes[-1].x, secoes[0].x, ponto.z) if apaga else 1.0
				malha.set_color(Color(1.0, 1.0, 1.0, resto))
				malha.add_vertex(ponto)


static func _na_secao(secao: Vector4, lado: int, ao_lado: float) -> Vector3:
	var angulo: float = TAU * (lado % LADOS) / LADOS
	return Vector3(ao_lado + cos(angulo) * secao.y, secao.w + sin(angulo) * secao.z, secao.x)


## Uma chapa de quatro pontos, em x e z, e o espelho dela do outro lado.
static func _asas(malha: SurfaceTool, pontos: Array[Vector2], altura: float, meia_grossura: float) -> void:
	# Faces planas.
	malha.set_smooth_group(-1)
	malha.set_color(Color.WHITE)
	for lado: float in [1.0, -1.0]:
		var cima: Array[Vector3] = []
		var baixo: Array[Vector3] = []
		for ponto: Vector2 in pontos:
			cima.append(Vector3(ponto.x * lado, altura + meia_grossura, ponto.y))
			baixo.append(Vector3(ponto.x * lado, altura - meia_grossura, ponto.y))
		_quadro(malha, cima[0], cima[1], cima[2], cima[3], lado < 0.0)
		_quadro(malha, baixo[3], baixo[2], baixo[1], baixo[0], lado < 0.0)
		for numero: int in 4:
			var proximo: int = (numero + 1) % 4
			_quadro(malha, cima[numero], baixo[numero], baixo[proximo], cima[proximo], lado < 0.0)


static func _quadro(malha: SurfaceTool, a: Vector3, b: Vector3, c: Vector3, d: Vector3, espelhado: bool) -> void:
	var pontos: Array[Vector3] = [a, b, c, a, c, d]
	if espelhado:
		pontos.reverse()
	for ponto: Vector3 in pontos:
		malha.add_vertex(ponto)
