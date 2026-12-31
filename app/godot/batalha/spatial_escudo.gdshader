shader_type spatial;
// Escudo do defletor: brilha na borda e ondula a partir do lado de onde veio o tiro.
render_mode unshaded, blend_add, depth_draw_never, cull_back, shadows_disabled;

uniform vec4 cor : source_color = vec4(0.44, 0.79, 1.0, 1.0);
uniform float brilho : hint_range(0.0, 1.0) = 0.25;
// Do centro para o atacante. A bolha não gira com a nave.
uniform vec3 impacto = vec3(0.0, 0.0, 1.0);
// Do impacto, em 0, ao lado oposto, em 1, quando ela some.
uniform float onda : hint_range(0.0, 1.0) = 1.0;

varying vec3 do_centro;

void vertex() {
	do_centro = VERTEX;
}

void fragment() {
	float borda = pow(1.0 - clamp(dot(NORMAL, VIEW), 0.0, 1.0), 2.5);
	float volta = acos(clamp(dot(normalize(do_centro), impacto), -1.0, 1.0)) / PI;
	float anel = (1.0 - smoothstep(0.0, 0.14, abs(volta - onda))) * (1.0 - onda);
	ALBEDO = cor.rgb;
	ALPHA = clamp(borda * (0.45 + brilho) + brilho * 0.35 + anel * 0.8, 0.0, 1.0);
}
