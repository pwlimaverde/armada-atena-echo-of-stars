shader_type spatial;
// Luz sem sólido: forte no meio e apagada na borda. A cor do vértice, se houver, apaga a ponta.
render_mode unshaded, blend_add, depth_draw_never, cull_back, shadows_disabled;

uniform vec4 cor : source_color = vec4(1.0);
uniform float forca : hint_range(0.0, 1.0) = 1.0;

void fragment() {
	float frente = clamp(dot(NORMAL, VIEW), 0.0, 1.0);
	ALBEDO = mix(cor.rgb, vec3(1.0), pow(frente, 6.0) * 0.5);
	ALPHA = pow(frente, 1.5) * forca * COLOR.a;
}
