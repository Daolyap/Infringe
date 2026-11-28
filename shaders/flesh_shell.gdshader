// The interior shell, seen through wounds: wet striated muscle.
shader_type spatial;
#include "res://shaders/gore_noise.gdshaderinc"

uniform float tallyman = 0.0;
uniform float blood_age = 0.0;
varying vec3 mpos;

void vertex() {
	mpos = VERTEX;
}

void fragment() {
	float fib = gh_fbm(vec3(mpos.x * 40.0, mpos.y * 260.0, mpos.z * 40.0));
	vec3 col = mix(GH_MUSCLE * 0.35, GH_MUSCLE * 1.2, fib);
	float metal = 0.0;
	if (tallyman > 0.5 && gh_noise(mpos * 70.0) > 0.68) {
		col = GH_BRASS * 0.8;
		metal = 1.0;
	}
	ALBEDO = mix(col, GH_BLOOD_DRY, blood_age * 0.6);
	METALLIC = metal;
	ROUGHNESS = 0.4 + 0.3 * blood_age;
	SPECULAR = 0.35;
}
