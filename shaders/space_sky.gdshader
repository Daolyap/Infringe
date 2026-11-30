// Space, from the ship: stars of a few sizes and colours, a faint violet
// nebula band, and the sun.
shader_type sky;

uniform vec3 sun_dir = vec3(0.6, 0.35, 0.72);

float h3(vec3 p) { return fract(sin(dot(p, vec3(127.1, 311.7, 74.7))) * 43758.5453); }
float noise(vec3 p) {
	vec3 i = floor(p);
	vec3 f = fract(p);
	f = f * f * (3.0 - 2.0 * f);
	return mix(mix(mix(h3(i), h3(i + vec3(1, 0, 0)), f.x), mix(h3(i + vec3(0, 1, 0)), h3(i + vec3(1, 1, 0)), f.x), f.y),
			mix(mix(h3(i + vec3(0, 0, 1)), h3(i + vec3(1, 0, 1)), f.x), mix(h3(i + vec3(0, 1, 1)), h3(i + vec3(1, 1, 1)), f.x), f.y), f.z);
}

float stars(vec3 d, float scale, float share) {
	vec3 p = d * scale;
	vec3 c = floor(p);
	float h = h3(c);
	if (h < 1.0 - share) {
		return 0.0;
	}
	vec3 at = c + vec3(h3(c + 1.3), h3(c + 2.7), h3(c + 4.1));
	float r = length(p - at);
	return smoothstep(0.12, 0.0, r) * (0.4 + 0.6 * h3(c + 9.1));
}

void sky() {
	vec3 d = EYEDIR;
	vec3 col = vec3(0.004, 0.004, 0.009);
	float neb = noise(d * 3.0) * 0.6 + noise(d * 7.0) * 0.4;
	float band = exp(-pow(d.y * 2.2 + d.x * 0.6, 2.0) * 2.0);
	col += vec3(0.05, 0.02, 0.08) * smoothstep(0.35, 0.8, neb) * band;
	float s = stars(d, 140.0, 0.035) + stars(d, 300.0, 0.03) * 0.6 + stars(d, 60.0, 0.02) * 1.5;
	vec3 tint = mix(vec3(0.75, 0.82, 1.0), vec3(1.0, 0.85, 0.7), h3(floor(d * 140.0)));
	col += tint * s * 1.4;
	float sd = max(dot(d, normalize(sun_dir)), 0.0);
	col += vec3(1.0, 0.92, 0.8) * (smoothstep(0.9993, 0.9997, sd) * 30.0 + pow(sd, 400.0) * 1.5 + pow(sd, 20.0) * 0.05);
	COLOR = col;
}
