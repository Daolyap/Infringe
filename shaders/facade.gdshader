// City building facades (M3, placeholder art until a modular kit): world-space
// storeys and window bays, so a building's chunks (when it breaks) line up
// seamlessly with its intact box. Per-building colour as an instance uniform,
// so every building shares one material and batches.
shader_type spatial;

instance uniform vec3 tint : source_color = vec3(0.6, 0.58, 0.54);
uniform float floor_h = 3.5;
uniform float bay_w = 3.2;

varying vec3 wp;
varying vec3 wn;

float hash(vec2 p) { return fract(sin(dot(p, vec2(127.1, 311.7))) * 43758.5453); }

void vertex() {
	wp = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz;
	wn = normalize((MODEL_MATRIX * vec4(NORMAL, 0.0)).xyz);
}

void fragment() {
	vec3 n = abs(wn);
	vec3 col = tint;
	float rough = 0.85;
	float metal = 0.0;
	if (n.y > 0.5) {
		// Roofs: tar and gravel.
		col = vec3(0.22, 0.22, 0.23) * (0.85 + 0.3 * hash(floor(wp.xz * 2.0)));
	} else {
		float u = n.x > 0.5 ? wp.z : wp.x;
		float storey = floor(wp.y / floor_h);
		float fy = fract(wp.y / floor_h);
		float fx = fract(u / bay_w);
		// Floor bands between storeys.
		float band = step(0.9, fy);
		// Windows: a pane per bay per storey; the ground floor is a shopfront.
		bool ground = storey < 1.0;
		vec2 win = ground ? vec2(0.08, 0.92) : vec2(0.2, 0.8);
		vec2 winy = ground ? vec2(0.05, 0.78) : vec2(0.25, 0.8);
		float in_win = step(win.x, fx) * step(fx, win.y) * step(winy.x, fy) * step(fy, winy.y);
		if (in_win > 0.5 && band < 0.5) {
			// Glass: dark, glossy, the odd lit or curtained pane.
			float h = hash(vec2(floor(u / bay_w), storey) + floor(wp.xz * 0.01));
			col = mix(vec3(0.06, 0.08, 0.1), vec3(0.18, 0.17, 0.15), step(0.82, h));
			rough = 0.08;
			metal = 0.3;
		} else {
			col = tint * (0.92 + 0.08 * hash(floor(wp.xy * 4.0) + floor(wp.zy * 4.0))) * (band > 0.5 ? 0.8 : 1.0);
		}
	}
	ALBEDO = col;
	ROUGHNESS = rough;
	METALLIC = metal;
}
