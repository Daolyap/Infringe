// The holo-table's projected screen aboard the ship: the terminal's UI
// (a SubViewport) shown as light on a pane of glass hanging over the table.
// It unfolds from a line, has fine scanlines, a faint colour split, rare torn
// rows, a lit frame and a glassy tint where nothing is drawn.
shader_type spatial;
render_mode unshaded, blend_mix, cull_disabled, depth_draw_never, shadows_disabled, fog_disabled;

uniform sampler2D screen : source_color, filter_linear, repeat_disable;
uniform vec3 tint : source_color = vec3(0.35, 0.95, 0.8);
uniform float open = 1.0;
uniform float lines = 400.0;
uniform float split = 0.0005;

float hash(float p) { return fract(sin(p * 91.3) * 43758.5453); }

void fragment() {
	vec2 uv = UV;
	float o = clamp(open, 0.0, 1.0);
	float half_h = o * 0.5;
	if (abs(uv.y - 0.5) > half_h + 0.003) {
		discard;
	}
	vec2 s = vec2(uv.x, 0.5 + (uv.y - 0.5) / max(o, 0.002));
	// Now and then a row tears sideways for a frame.
	float tick = floor(TIME * 9.0);
	float row = floor(s.y * 70.0);
	s.x += step(0.988, hash(row + tick * 1.7)) * (hash(row * 3.1 + tick) - 0.5) * 0.012;
	vec4 c = texture(screen, s);
	float r = texture(screen, s + vec2(split, 0.0)).r;
	float b = texture(screen, s - vec2(split, 0.0)).b;
	c.rgb = vec3(r, c.g, b);
	float scan = 0.92 + 0.08 * sin(s.y * lines * 6.2832);
	float flick = 0.95 + 0.05 * hash(tick);
	// A sweep of brighter light climbing the pane.
	float sweep = smoothstep(0.08, 0.0, abs(fract(s.y + TIME * 0.12) - 0.5)) * 0.12;
	float dist = min(min(uv.x, 1.0 - uv.x), min(uv.y, 1.0 - uv.y) * 1.6);
	float frame = 1.0 - smoothstep(0.0, 0.004, dist);
	float glow = (1.0 - smoothstep(0.0, 0.05, dist)) * 0.18;
	// Unfolding: the seam is white-hot while it opens.
	float seam = (1.0 - o) * (1.0 - smoothstep(0.0, 0.01, abs(abs(uv.y - 0.5) - half_h)));
	vec3 col = c.rgb * (1.55 + sweep) * scan * flick;
	ALBEDO = col + tint * (frame * 0.9 + glow + 0.03) + vec3(seam * 2.0);
	ALPHA = clamp(max(0.84 + 0.16 * c.a, 0.1 + glow + frame * 0.8 + seam), 0.0, 1.0);
}
