// City ground (M3): asphalt roads along the block edges with dashed centre
// lines, raised concrete pavements with slab joints. World-space, so chunks join.
shader_type spatial;

uniform float chunk = 100.0;
uniform float road = 14.0;
uniform float pavement = 4.0;
global uniform float wet;  // rain (Weather): darker, glossy, with puddles in the dips
global uniform float pixel_art;
global uniform sampler2D px_asphalt : source_color, filter_nearest_mipmap_anisotropic, repeat_enable;
global uniform sampler2D px_pavement : source_color, filter_nearest_mipmap_anisotropic, repeat_enable;

varying vec3 wp;

float hash(vec2 p) { return fract(sin(dot(p, vec2(127.1, 311.7))) * 43758.5453); }
float noise(vec2 p) {
	vec2 i = floor(p);
	vec2 f = fract(p);
	vec2 u = f * f * (3.0 - 2.0 * f);
	return mix(mix(hash(i), hash(i + vec2(1, 0)), u.x), mix(hash(i + vec2(0, 1)), hash(i + vec2(1, 1)), u.x), u.y);
}

void vertex() {
	wp = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz;
}

void fragment() {
	vec2 c = mod(wp.xz, chunk);
	vec2 e = min(c, chunk - c);  // distance to the nearest block edge (road centre)
	float to_edge = min(e.x, e.y);
	vec3 col;
	float rough;
	if (to_edge < road * 0.5) {
		// Asphalt with grit; a dashed centre line along each road.
		col = vec3(0.055, 0.055, 0.06) * (0.8 + 0.4 * noise(wp.xz * 3.0));
		if (pixel_art > 0.5) { col = texture(px_asphalt, wp.xz * 0.5).rgb; }
		rough = 0.9;
		float along = e.x < e.y ? wp.z : wp.x;
		float line = step(min(e.x, e.y), 0.12) * step(0.5, fract(along / 6.0));
		// No lines inside crossings.
		line *= step(road * 0.5, max(e.x, e.y));
		col = mix(col, pixel_art > 0.5 ? vec3(0.86, 0.84, 0.78) : vec3(0.75, 0.72, 0.6), line);
	} else {
		// Pavement slabs (and the lots behind them).
		col = vec3(0.3, 0.29, 0.28) * (0.88 + 0.2 * noise(wp.xz * 1.5));
		vec2 slab = abs(fract(wp.xz / 1.5) - 0.5);
		col *= 1.0 - 0.25 * step(0.47, max(slab.x, slab.y));
		if (pixel_art > 0.5) { col = texture(px_pavement, wp.xz * 0.5).rgb; }
		rough = 0.8;
		// Kerb edge.
		col *= 1.0 - 0.35 * step(to_edge, road * 0.5 + 0.2);
	}
	// Wet: everything darkens and shines; puddles gather in the low spots.
	float puddle = smoothstep(0.6, 0.72, noise(wp.xz * 0.35) * 0.7 + noise(wp.xz * 1.7) * 0.3) * wet;
	col *= 1.0 - 0.35 * wet;
	col = mix(col, vec3(0.02, 0.022, 0.026), puddle * 0.7);
	rough = mix(rough, 0.25, wet * 0.8);
	rough = mix(rough, 0.08, puddle);
	ALBEDO = col;
	ROUGHNESS = rough;
	METALLIC = puddle * 0.2;
	if (pixel_art > 0.5 && wet < 0.1) { SPECULAR = 0.15; ROUGHNESS = 1.0; }
}
