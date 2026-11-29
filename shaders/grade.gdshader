shader_type canvas_item;
// The morality grade (PLAN D19) and the desensitisation cues, as one pass
// over the finished frame. Only drawn while something is non-zero.
//   sick:   persistent, from corruption: dirtier, sick-tinted, crushed
//   clean:  persistent, saviour path: a little warmer and cleaner
//   drain:  cue, an innocent's death that lands: colour drains, edges close in
//   warmth: cue, the same death once you're corrupt: warm, saturated, punchy

uniform sampler2D screen : hint_screen_texture, filter_linear_mipmap;
uniform float sick = 0.0;
uniform float clean = 0.0;
uniform float drain = 0.0;
uniform float warmth = 0.0;
uniform float time_s = 0.0;

float luma(vec3 c) { return dot(c, vec3(0.2126, 0.7152, 0.0722)); }

void fragment() {
	vec2 uv = SCREEN_UV;
	vec2 d = uv - 0.5;
	float r = length(d * vec2(1.6, 1.0));
	// A drained moment: a little blur toward the edges (tunnel vision).
	float blur = drain * smoothstep(0.25, 0.9, r) * 3.0;
	vec3 c = textureLod(screen, uv, blur).rgb;
	float y = luma(c);

	// Persistent: sick tint (olive-brown shadows, dirty highlights), less contrast in the mids.
	vec3 sick_c = mix(c, vec3(y) * vec3(1.05, 0.98, 0.78), 0.45);
	sick_c = mix(sick_c, sick_c * vec3(1.0, 0.92, 0.82), 0.5);
	c = mix(c, sick_c, sick);
	// Saviour: cleaner, faintly warm.
	c = mix(c, c * vec3(1.04, 1.01, 0.96) + 0.01, clean);

	// Drain: desaturate hard, darken, close the edges.
	y = luma(c);
	vec3 drained = mix(c, vec3(y) * vec3(0.92, 0.95, 1.0), 0.85) * 0.82;
	c = mix(c, drained, drain);
	c *= 1.0 - drain * smoothstep(0.35, 1.0, r) * 0.75;

	// Warmth: saturate, push reds and golds, lift contrast.
	y = luma(c);
	vec3 sat = mix(vec3(y), c, 1.45) * vec3(1.12, 0.98, 0.86);
	sat = (sat - 0.5) * 1.08 + 0.5;
	c = mix(c, max(sat, 0.0), warmth);
	// Corrupt kills pulse a faint red at the rim.
	c += vec3(0.25, 0.02, 0.0) * warmth * smoothstep(0.5, 1.1, r) * (0.6 + 0.4 * sin(time_s * 9.0));

	COLOR = vec4(c, 1.0);
}
