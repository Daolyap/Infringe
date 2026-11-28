// Blood on the player's view (first-person splatter). Up to 24 splats, each
// an irregular wet blob that grows a drip downward and fades. Data per splat:
// splats[i] = (uv.x, uv.y, radius in screen heights, age 0..1),
// seeds[i] = random 0..1 for shape. Drawn over the 3D view, under the HUD.
shader_type canvas_item;

#define MAX_SPLATS 24
uniform vec4 splats[MAX_SPLATS];
uniform float seeds[MAX_SPLATS];
uniform int count = 0;
uniform float aspect = 1.777;

float hash(vec2 p) { return fract(sin(dot(p, vec2(127.1, 311.7))) * 43758.5453); }
float noise(vec2 p) {
	vec2 i = floor(p);
	vec2 f = fract(p);
	vec2 u = f * f * (3.0 - 2.0 * f);
	return mix(mix(hash(i), hash(i + vec2(1, 0)), u.x), mix(hash(i + vec2(0, 1)), hash(i + vec2(1, 1)), u.x), u.y);
}

float fbm(vec2 p) {
	return noise(p) * 0.55 + noise(p * 2.13) * 0.3 + noise(p * 4.7) * 0.15;
}

void fragment() {
	vec2 uv = SCREEN_UV;
	float a = 0.0;
	float thick = 0.0;
	float rim = 0.0;
	for (int i = 0; i < MAX_SPLATS; i++) {
		if (i >= count) break;
		vec4 s = splats[i];
		float seed = seeds[i];
		vec2 d = (uv - s.xy) * vec2(aspect, 1.0);
		float r = s.z;
		float dist = length(d);
		if (dist > r * 3.2) continue;
		float ang = atan(d.y, d.x);
		// Irregular body with sharp spikes where droplets shot outward.
		float body = r * (0.55 + 0.4 * fbm(vec2(ang * 1.7 + seed * 31.0, seed * 7.0)));
		float spike = pow(noise(vec2(ang * 6.0 + seed * 57.0, seed * 3.0)), 3.0) * r * 0.75;
		float edge = body + spike * smoothstep(0.0, 1.0, 1.0 - dist / (body + spike + 0.0001));
		float blob = 1.0 - smoothstep(edge * 0.9, edge, dist);
		// Satellite droplets thrown around the splat.
		float sat = 0.0;
		for (int k = 0; k < 6; k++) {
			float fk = float(k);
			float sa = hash(vec2(seed * 91.0, fk)) * 6.2832;
			float sd = r * (1.2 + 1.6 * hash(vec2(fk, seed * 17.0)));
			float sr = r * (0.05 + 0.12 * hash(vec2(seed * 5.0, fk * 3.0)));
			vec2 sp = vec2(cos(sa), sin(sa)) * sd;
			sat = max(sat, 1.0 - smoothstep(sr * 0.7, sr, length(d - sp)));
		}
		// A drip running down from the bigger splats, longer with age.
		float drip = 0.0;
		if (r > 0.025) {
			float drip_len = r * (0.3 + 4.0 * s.w) * (0.3 + seed);
			float dx = abs(d.x + r * (seed - 0.5) * 0.5);
			float dw = r * 0.12 * (1.0 - clamp(d.y / max(drip_len, 0.001), 0.0, 0.85));
			drip = (d.y > 0.0 && d.y < drip_len) ? 1.0 - smoothstep(dw * 0.5, dw, dx) : 0.0;
		}
		float fade = 1.0 - smoothstep(0.5, 1.0, s.w);
		float m = max(max(blob, sat), drip) * fade;
		float th = blob * clamp(1.0 - dist / max(edge, 0.0001), 0.0, 1.0);
		a = max(a, m);
		thick = max(thick, th * fade);
		// Wet highlight on the upper-left of each body.
		rim = max(rim, blob * fade * smoothstep(0.55, 0.95, dist / max(edge, 0.001)) * clamp(-(d.x + d.y) / max(dist, 0.0001), 0.0, 1.0));
	}
	// A translucent film: thin blood is lighter and see-through, thick is dark.
	vec3 thin_c = vec3(0.38, 0.015, 0.015);
	vec3 thick_c = vec3(0.1, 0.0, 0.0);
	vec3 col = mix(thin_c, thick_c, clamp(thick * 2.2, 0.0, 1.0)) + vec3(0.4, 0.22, 0.2) * rim * 0.5;
	COLOR = vec4(col, a * (0.5 + 0.4 * clamp(thick * 3.0, 0.0, 1.0)));
}
