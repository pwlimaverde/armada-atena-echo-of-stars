shader_type sky;
// Céu do tema Nebulosa. O gás, que é suave, sai em um quarto da resolução; as estrelas, na tela inteira.
// O Compatibility não faz a passada menor: nele, o gás também é calculado na tela inteira.
#if CURRENT_RENDERER != RENDERER_COMPATIBILITY
#define GAS_EM_UM_QUARTO
render_mode use_quarter_res_pass;
#endif

uniform vec3 cor_do_fundo : source_color = vec3(0.025, 0.02, 0.07);
uniform vec3 cor_do_gas : source_color = vec3(0.36, 0.16, 0.62);
uniform vec3 cor_do_brilho : source_color = vec3(0.72, 0.28, 0.56);
// O gás fica escuro para as naves, os tiros e as letras se destacarem.
uniform float forca_do_gas : hint_range(0.0, 1.0) = 0.55;
uniform float forca_das_estrelas : hint_range(0.0, 2.0) = 1.0;

float sorteio(vec3 p) {
	p = fract(p * 0.1031);
	p += dot(p, p.zyx + 31.32);
	return fract((p.x + p.y) * p.z);
}

float ruido(vec3 p) {
	vec3 i = floor(p);
	vec3 f = fract(p);
	f = f * f * (3.0 - 2.0 * f);
	vec2 u = vec2(0.0, 1.0);
	float perto = mix(mix(sorteio(i), sorteio(i + u.yxx), f.x), mix(sorteio(i + u.xyx), sorteio(i + u.yyx), f.x), f.y);
	float longe = mix(mix(sorteio(i + u.xxy), sorteio(i + u.yxy), f.x), mix(sorteio(i + u.xyy), sorteio(i + u.yyy), f.x), f.y);
	return mix(perto, longe, f.z);
}

float nuvem(vec3 p) {
	float soma = 0.0;
	float peso = 0.5;
	for (int camada = 0; camada < 4; camada++) {
		soma += ruido(p) * peso;
		p = p * 2.03 + 17.1;
		peso *= 0.5;
	}
	return soma;
}

vec3 estrelas(vec3 lado, float celulas, float raio) {
	vec3 celula = floor(lado * celulas);
	float sorte = sorteio(celula + 7.0);
	if (sorte < 0.86) {
		return vec3(0.0);
	}
	vec3 centro = celula + 0.3 + 0.4 * vec3(sorteio(celula + 11.0), sorteio(celula + 23.0), sorteio(celula + 37.0));
	float longe = length(cross(lado, normalize(centro)));
	float luz = (1.0 - smoothstep(0.0, raio, longe)) * (sorte - 0.84) * 6.0;
	return mix(vec3(0.75, 0.82, 1.0), vec3(1.0, 0.8, 0.95), sorteio(celula + 51.0)) * luz;
}

vec3 nebulosa(vec3 lado) {
	float dobra = nuvem(lado * 1.7 + 4.0);
	float gas = smoothstep(0.38, 0.78, nuvem(lado * 2.4 + dobra * 2.2));
	float brilho = smoothstep(0.5, 0.85, nuvem(lado * 3.6 - dobra * 1.8 + 9.0));
	return cor_do_fundo + (cor_do_gas * gas + cor_do_brilho * brilho * gas) * forca_do_gas;
}

void sky() {
	if (AT_QUARTER_RES_PASS) {
		COLOR = nebulosa(EYEDIR);
	} else {
#ifdef GAS_EM_UM_QUARTO
		vec3 gas = QUARTER_RES_COLOR.rgb;
#else
		vec3 gas = nebulosa(EYEDIR);
#endif
		vec3 luz = estrelas(EYEDIR, 34.0, 0.0024) + estrelas(EYEDIR, 71.0, 0.0014) * 0.7;
		// Sem o grão, o escuro mostra faixas.
		float grao = (sorteio(vec3(FRAGCOORD.xy, 1.0)) - 0.5) / 400.0;
		COLOR = gas + luz * forca_das_estrelas + grao;
	}
}
