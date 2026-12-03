// A police light bar: red and blue halves flashing in turn, unshaded and
// bright enough to bloom. `side` picks the half (0 red, 1 blue); `on` 0..1.
shader_type spatial;
render_mode unshaded, shadows_disabled;

uniform float side = 0.0;
uniform float on = 1.0;

void fragment() {
	float phase = fract(TIME * 2.2 + side * 0.5);
	float flash = step(phase, 0.22) + step(0.33, phase) * step(phase, 0.45);
	vec3 c = side < 0.5 ? vec3(1.0, 0.08, 0.06) : vec3(0.1, 0.25, 1.0);
	ALBEDO = mix(c * 0.12, c * 5.0, clamp(flash, 0.0, 1.0) * on);
}
