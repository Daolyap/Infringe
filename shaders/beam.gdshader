// A transport beam: an open cylinder of light, brightest at its core line of
// sight and fading at both ends, with bands rising (or falling) through it.
shader_type spatial;
render_mode unshaded, blend_add, cull_disabled, depth_draw_never, shadows_disabled;

uniform vec3 colour : source_color = vec3(0.35, 1.0, 0.9);
uniform float intensity = 1.0;
uniform float flow = 1.0;  // +1 rising, -1 falling

void fragment() {
	float v = UV.y;  // 0 top, 1 bottom
	float ends = smoothstep(0.0, 0.12, v) * smoothstep(1.0, 0.75, v);
	float facing = abs(dot(NORMAL, VIEW));
	float body = 0.25 + 0.75 * pow(facing, 1.5);
	float bands = 0.55 + 0.45 * sin((v * 26.0 + TIME * 5.0 * flow) );
	float bands2 = 0.7 + 0.3 * sin((v * 61.0 + TIME * 9.0 * flow) + UV.x * 12.566);
	ALBEDO = colour * ends * body * bands * bands2 * intensity * 0.9;
}
