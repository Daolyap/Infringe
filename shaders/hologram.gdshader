// Holograms aboard the ship: additive light with scanlines that climb,
// a bright rim and a nervous flicker.
shader_type spatial;
render_mode unshaded, blend_add, cull_disabled, depth_draw_never, shadows_disabled;

uniform vec3 colour : source_color = vec3(0.3, 1.0, 0.85);
uniform float strength = 1.0;
uniform float scan = 18.0;

varying vec3 wp;

float hash(float p) { return fract(sin(p * 91.3) * 43758.5453); }

void vertex() {
	wp = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz;
}

void fragment() {
	float rim = pow(1.0 - abs(dot(NORMAL, VIEW)), 2.0);
	float lines = 0.55 + 0.45 * step(0.45, fract(wp.y * scan - TIME * 0.9));
	float flick = 0.88 + 0.12 * hash(floor(TIME * 12.0));
	ALBEDO = colour * (0.18 + 0.9 * rim) * lines * flick * strength;
}
