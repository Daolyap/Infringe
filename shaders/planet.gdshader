// The world below, seen from the ship (PLAN D25): oceans, continents, ice,
// slow clouds, a day side lit by the sun and a night side pricked with city
// lights, all from 3D noise on the sphere (no textures). Unshaded: the
// lighting is its own.
shader_type spatial;
render_mode unshaded, shadows_disabled;

uniform vec3 sun_dir = vec3(0.6, 0.35, 0.72);
uniform float seed = 3.0;

varying vec3 on;  // object-space normal

float h3(vec3 p) { return fract(sin(dot(p, vec3(127.1, 311.7, 74.7))) * 43758.5453); }
float noise(vec3 p) {
	vec3 i = floor(p);
	vec3 f = fract(p);
	f = f * f * (3.0 - 2.0 * f);
	return mix(mix(mix(h3(i), h3(i + vec3(1, 0, 0)), f.x), mix(h3(i + vec3(0, 1, 0)), h3(i + vec3(1, 1, 0)), f.x), f.y),
			mix(mix(h3(i + vec3(0, 0, 1)), h3(i + vec3(1, 0, 1)), f.x), mix(h3(i + vec3(0, 1, 1)), h3(i + vec3(1, 1, 1)), f.x), f.y), f.z);
}
float fbm(vec3 p) {
	float a = 0.5;
	float s = 0.0;
	for (int i = 0; i < 6; i++) {
		s += a * noise(p);
		p = p * 2.03 + vec3(1.7, 9.2, 3.1);
		a *= 0.5;
	}
	return s;
}

void vertex() {
	on = normalize(NORMAL);
}

void fragment() {
	vec3 n = normalize(on);
	vec3 wn = normalize((INV_VIEW_MATRIX * vec4(NORMAL, 0.0)).xyz);
	float land_n = fbm(n * 2.2 + seed);
	float land = smoothstep(0.5, 0.53, land_n);
	float lat = abs(n.y);
	vec3 ocean = mix(vec3(0.01, 0.04, 0.1), vec3(0.02, 0.09, 0.18), smoothstep(0.35, 0.5, land_n));
	float dry = fbm(n * 5.0 + seed * 2.0);
	vec3 ground = mix(vec3(0.07, 0.13, 0.05), vec3(0.32, 0.26, 0.15), smoothstep(0.45, 0.65, dry));
	ground = mix(ground, vec3(0.2, 0.2, 0.19), smoothstep(0.6, 0.75, land_n));  // mountains
	vec3 col = mix(ocean, ground, land);
	float ice = smoothstep(0.78, 0.86, lat + 0.08 * fbm(n * 8.0));
	col = mix(col, vec3(0.85, 0.88, 0.92), ice);
	// Clouds drift (rotate the lookup slowly about the axis).
	float a = TIME * 0.004;
	vec3 cn = vec3(n.x * cos(a) - n.z * sin(a), n.y, n.x * sin(a) + n.z * cos(a));
	float cloud = smoothstep(0.52, 0.72, fbm(cn * 3.5 + vec3(seed * 3.0)));
	col = mix(col, vec3(0.95), cloud * 0.85);
	// Light: day side, a soft terminator, the night side dark.
	vec3 sd = normalize(sun_dir);
	float day = smoothstep(-0.12, 0.35, dot(wn, sd));
	vec3 lit = col * (0.02 + 1.25 * day);
	// City lights on land at night, clustered, dimmed by cloud.
	float cities = smoothstep(0.68, 0.82, fbm(n * 26.0 + seed)) * land * (1.0 - ice) * (1.0 - cloud * 0.8);
	lit += vec3(1.0, 0.62, 0.3) * cities * (1.0 - day) * 0.9;
	// Ocean glint toward the sun.
	float spec = pow(max(dot(NORMAL, normalize((VIEW_MATRIX * vec4(sd, 0.0)).xyz + VIEW)), 0.0), 60.0);
	lit += vec3(1.0, 0.95, 0.85) * spec * (1.0 - land) * (1.0 - cloud) * day * 0.6;
	// Atmosphere toward the limb.
	float rim = pow(1.0 - max(dot(NORMAL, VIEW), 0.0), 3.0);
	lit += vec3(0.3, 0.55, 1.0) * rim * (0.15 + 0.85 * day);
	ALBEDO = lit;
}
