// Rain streaks: stretched, faint, lit a little by whatever is around.
shader_type spatial;
render_mode unshaded, blend_add, cull_disabled, depth_draw_never, shadows_disabled;

global uniform float night;

void fragment() {
	float x = abs(UV.x - 0.5) * 2.0;
	float a = (1.0 - x) * smoothstep(0.0, 0.3, UV.y) * smoothstep(1.0, 0.7, UV.y);
	ALBEDO = mix(vec3(0.55, 0.6, 0.65), vec3(0.35, 0.4, 0.5), night) * a * 0.35 * COLOR.a;
}
