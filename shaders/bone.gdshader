// Broken bone stubs (and brass for Tallymen), bloodied toward the cut.
shader_type spatial;
#include "res://shaders/gore_noise.gdshaderinc"

uniform float tallyman = 0.0;
uniform float blood_age = 0.0;
varying vec3 mpos;

void vertex() {
	mpos = VERTEX;
}

void fragment() {
	float n = gh_fbm(mpos * 400.0);
	vec3 col = tallyman > 0.5 ? GH_BRASS * (0.7 + 0.4 * n) : GH_BONE * vec3(0.8, 0.72, 0.6) * (0.55 + 0.3 * n);
	float blood = smoothstep(0.3, 0.6, gh_noise(mpos * 120.0));
	col = mix(col, gh_blood(mpos, 1.0, blood_age), clamp(blood * 0.9 + 0.25, 0.0, 1.0));
	ALBEDO = col;
	METALLIC = tallyman > 0.5 ? 1.0 - blood : 0.0;
	ROUGHNESS = tallyman > 0.5 ? 0.3 : mix(0.5, 0.15, blood);
}
