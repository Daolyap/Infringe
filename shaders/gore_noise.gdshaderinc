// Shared noise for gore shaders: value noise and fbm in 3D (cheap, no textures).
float gh_hash(vec3 p) {
	p = fract(p * 0.3183099 + vec3(0.1, 0.2, 0.3));
	p *= 17.0;
	return fract(p.x * p.y * p.z * (p.x + p.y + p.z));
}
float gh_noise(vec3 x) {
	vec3 i = floor(x);
	vec3 f = fract(x);
	f = f * f * (3.0 - 2.0 * f);
	return mix(mix(mix(gh_hash(i + vec3(0, 0, 0)), gh_hash(i + vec3(1, 0, 0)), f.x),
				   mix(gh_hash(i + vec3(0, 1, 0)), gh_hash(i + vec3(1, 1, 0)), f.x), f.y),
			   mix(mix(gh_hash(i + vec3(0, 0, 1)), gh_hash(i + vec3(1, 0, 1)), f.x),
				   mix(gh_hash(i + vec3(0, 1, 1)), gh_hash(i + vec3(1, 1, 1)), f.x), f.y), f.z);
}
float gh_fbm(vec3 p) {
	float v = 0.0;
	float a = 0.5;
	for (int i = 0; i < 4; i++) {
		v += a * gh_noise(p);
		p = p * 2.03 + vec3(1.7, 9.2, 3.1);
		a *= 0.5;
	}
	return v;
}
// Flesh colours as LINEAR albedo (shader constants are not sRGB-converted).
// Picked in sRGB and converted: e.g. fresh blood sRGB (0.36, 0.02, 0.02).
const vec3 GH_MUSCLE = vec3(0.17, 0.007, 0.006);
const vec3 GH_MUSCLE_LIGHT = vec3(0.38, 0.033, 0.024);
const vec3 GH_FAT = vec3(0.71, 0.51, 0.17);
const vec3 GH_BONE = vec3(0.79, 0.71, 0.54);
const vec3 GH_MARROW = vec3(0.21, 0.013, 0.007);
const vec3 GH_BLOOD = vec3(0.105, 0.0015, 0.0015);
const vec3 GH_BLOOD_DARK = vec3(0.035, 0.0008, 0.0006);
const vec3 GH_BLOOD_DRY = vec3(0.022, 0.003, 0.002);
const vec3 GH_BRASS = vec3(0.6, 0.32, 0.064);

// Blood with body: thicker (darker) where it pools, patchy at the edges.
vec3 gh_blood(vec3 p, float amount, float age) {
	float thick = gh_fbm(p * 60.0);
	vec3 fresh = mix(GH_BLOOD, GH_BLOOD_DARK, smoothstep(0.35, 0.75, thick * amount));
	return mix(fresh, GH_BLOOD_DRY, age);
}
