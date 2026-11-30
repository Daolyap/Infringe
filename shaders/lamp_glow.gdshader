// Street lamp heads and the pools of light under them: dark by day, warm
// at night (the `night` global, Daylight). The pool is an additive disc on
// the pavement, brightest under the head; no real light per lamp.
shader_type spatial;
render_mode unshaded, blend_add, depth_draw_never, shadows_disabled, cull_disabled;

global uniform float night;
uniform vec3 colour : source_color = vec3(1.0, 0.72, 0.42);
uniform bool pool = false;
uniform float strength = 1.0;

void fragment() {
	float k = night * strength;
	if (pool) {
		float r = length(UV - vec2(0.5)) * 2.0;
		k *= pow(clamp(1.0 - r, 0.0, 1.0), 1.8) * 0.9;
	} else {
		k *= 3.0;
	}
	ALBEDO = colour * k;
}
