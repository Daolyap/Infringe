shader_type spatial;
// The sea (owner: "a defined coastline"). World-space swell so neighbouring
// blocks' planes join without seams; deep teal, lighter on the crests, a
// glint toward the sun. Opaque, so the stylise pass bands and inks it like
// everything else. In pixel art the authored sea tile scrolls slowly.
global uniform float pixel_art;
global uniform float wet;
global uniform sampler2D px_sea : source_color, filter_nearest_mipmap_anisotropic, repeat_enable;

uniform float from_z = -1e9;  // the far sea plane draws only beyond the coast
varying vec3 wp;
varying float crest;

float swell(vec2 p, float t) {
	return sin(p.x * 0.11 + t * 0.9) * 0.22 + sin(p.y * 0.07 - t * 0.7 + p.x * 0.03) * 0.3
		+ sin((p.x + p.y) * 0.23 + t * 1.7) * 0.08;
}

void vertex() {
	wp = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz;
	float t = TIME;
	float h = swell(wp.xz, t);
	VERTEX.y += h;
	crest = clamp(h * 1.6 + 0.4, 0.0, 1.0);
	float e = 0.5;
	float hx = swell(wp.xz + vec2(e, 0.0), t);
	float hz = swell(wp.xz + vec2(0.0, e), t);
	NORMAL = normalize(vec3(h - hx, e, h - hz));
}

void fragment() {
	if (wp.z < from_z) { discard; }
	vec3 deep = vec3(0.025, 0.09, 0.11);
	vec3 top = vec3(0.07, 0.2, 0.22);
	vec3 c = mix(deep, top, crest);
	if (pixel_art > 0.5) {
		c = texture(px_sea, wp.xz * 0.25 + vec2(TIME * 0.02, TIME * 0.01)).rgb * (0.75 + crest * 0.4);
	}
	ALBEDO = c;
	ROUGHNESS = mix(0.12, 0.05, wet);
	METALLIC = 0.2;
	SPECULAR = 0.6;
}
