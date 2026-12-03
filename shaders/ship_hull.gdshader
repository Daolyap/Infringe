// The mothership's hull, inside (PLAN D25): dark gunmetal plates in a
// staggered grid, grooved seams, and a few seams that glow and breathe.
// Walls map around the ship's axis (cylindrical), floors and ceilings flat,
// so plates follow the curve of the room. Both faces draw (the dome is seen
// from inside).
shader_type spatial;
render_mode cull_disabled;

uniform vec3 base : source_color = vec3(0.16, 0.165, 0.19);
uniform vec3 glow : source_color = vec3(0.25, 0.95, 0.85);
uniform float glow_k = 2.2;
uniform float plate = 1.5;
uniform vec3 centre = vec3(0.0);
uniform float radius = 14.0;
uniform float seam_share = 0.72;
// Straight walls (the decks behind the bridge): plates run along the wall
// instead of round the ship's axis.
uniform bool box_map = false;

varying vec3 wp;
varying vec3 wn;

float hash(vec2 p) { return fract(sin(dot(p, vec2(127.1, 311.7))) * 43758.5453); }

void vertex() {
	wp = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz;
	wn = normalize((MODEL_MATRIX * vec4(NORMAL, 0.0)).xyz);
}

void fragment() {
	if (!FRONT_FACING) {
		NORMAL = -NORMAL;
	}
	vec3 rel = wp - centre;
	vec2 uv;
	if (abs(wn.y) > 0.6) {
		uv = rel.xz;
	} else if (box_map) {
		vec3 t = normalize(cross(vec3(0.0, 1.0, 0.0), wn));
		uv = vec2(dot(rel, t), rel.y);
	} else {
		uv = vec2(atan(rel.x, rel.z) * radius, rel.y);
	}
	vec2 g = uv / vec2(plate, plate * 0.72);
	g.x += 0.5 * mod(floor(g.y), 2.0);
	vec2 f = fract(g);
	vec2 id = floor(g);
	float edge = min(min(f.x, 1.0 - f.x), min(f.y, 1.0 - f.y));
	float groove = 1.0 - smoothstep(0.0, 0.03, edge);
	float h = hash(id);
	vec3 col = base * (0.75 + 0.5 * h);
	// Fine brushed grain and a few bolt heads near the corners.
	col *= 0.94 + 0.06 * hash(floor(uv * 40.0));
	vec2 corner = min(f, 1.0 - f);
	float bolt = 1.0 - smoothstep(0.018, 0.026, length(corner - vec2(0.06, 0.08)));
	col = mix(col, base * 1.8, bolt);
	col *= 1.0 - 0.65 * groove;
	// Glowing seams: the lower edge of some plates, breathing slowly.
	float seam = (1.0 - smoothstep(0.0, 0.016, abs(f.y - 0.02))) * step(seam_share, h);
	float pulse = 0.55 + 0.45 * sin(TIME * 1.1 + id.x * 0.61 + id.y * 1.7);
	ALBEDO = col;
	METALLIC = 0.8;
	ROUGHNESS = mix(0.3, 0.62, h);
	AO = 1.0 - 0.5 * groove;
	EMISSION = glow * seam * glow_k * pulse;
}
