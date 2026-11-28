// Torn meat: dark wet muscle with fat and membrane, glossy only in places.
shader_type spatial;
#include "res://shaders/gore_noise.gdshaderinc"

varying vec3 mpos;

void vertex() {
	mpos = VERTEX;
}

void fragment() {
	float n = gh_fbm(mpos * 160.0);
	float fat = smoothstep(0.62, 0.72, gh_noise(mpos * 90.0 + vec3(3.0)));
	vec3 col = mix(GH_MUSCLE * 0.45, GH_MUSCLE, n);
	col = mix(col, GH_FAT * 0.7, fat);
	col = mix(col, GH_BLOOD_DARK, smoothstep(0.55, 0.8, gh_noise(mpos * 60.0)));
	ALBEDO = col;
	ROUGHNESS = mix(0.5, 0.15, smoothstep(0.4, 0.7, gh_noise(mpos * 45.0)));
	SPECULAR = 0.45;
}
