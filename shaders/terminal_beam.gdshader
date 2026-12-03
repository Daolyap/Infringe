// The fan of light from the holo-table's emitter up to the terminal pane.
shader_type spatial;
render_mode unshaded, blend_add, cull_disabled, depth_draw_never, shadows_disabled, fog_disabled;

uniform vec3 tint : source_color = vec3(0.35, 0.95, 0.8);
uniform float strength = 1.0;

void fragment() {
	// UV.y 0 at the emitter, 1 at the pane; UV.x across.
	float across = 1.0 - pow(abs(UV.x - 0.5) * 2.0, 3.0);
	float rays = 0.6 + 0.4 * sin(UV.x * 60.0 + TIME * 1.3) * sin(UV.x * 23.0 - TIME * 0.7);
	float a = mix(0.12, 0.025, UV.y) * across * rays * strength;
	ALBEDO = tint * a;
}
