// A halo around the planet's limb: a slightly larger shell, additive, bright
// where you look across it, lit on the day side.
shader_type spatial;
render_mode unshaded, blend_add, cull_back, depth_draw_never, shadows_disabled;

uniform vec3 sun_dir = vec3(0.6, 0.35, 0.72);
uniform vec3 colour : source_color = vec3(0.3, 0.55, 1.0);

void fragment() {
	vec3 wn = normalize((INV_VIEW_MATRIX * vec4(NORMAL, 0.0)).xyz);
	float edge = 1.0 - max(dot(NORMAL, VIEW), 0.0);
	float halo = pow(edge, 5.0) * smoothstep(1.0, 0.92, edge);
	float day = smoothstep(-0.3, 0.4, dot(wn, normalize(sun_dir)));
	ALBEDO = colour * halo * (0.1 + 1.6 * day);
}
