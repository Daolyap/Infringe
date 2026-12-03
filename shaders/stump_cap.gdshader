// A severed segment's cut face (DESIGN §6.1): skin rim, yellow fat, wet
// fibrous muscle, and the bone cross-section with marrow. Tallymen show a
// brass gear and springs where the bone should be: mechanism inside meat.
shader_type spatial;
render_mode cull_disabled;
#include "res://shaders/gore_noise.gdshaderinc"

uniform vec4 skin_col : source_color = vec4(0.8, 0.6, 0.5, 1.0);
uniform float tallyman = 0.0;
uniform float blood_age = 0.0;

varying vec3 mpos;

void vertex() {
	mpos = VERTEX;
}

void fragment() {
	float radial = UV.x;          // 0 at the rim, 1 at the centre
	float bone_r = UV.y / 10.0;   // metres
	vec2 bp = UV2;                // metres from the bone centre in the cap plane
	float bd = length(bp);
	float fib = gh_fbm(vec3(bp * 260.0, 0.0) + mpos * 30.0);
	vec3 col = mix(GH_MUSCLE, GH_MUSCLE_LIGHT, fib * 0.8);
	float rough = 0.18;
	float metal = 0.0;
	// Fascia streaks through the muscle.
	float fascia = smoothstep(0.62, 0.7, gh_noise(vec3(bp * 90.0, 1.0)));
	col = mix(col, vec3(0.62, 0.45, 0.42), fascia * 0.35);
	// Fat ring then skin at the rim.
	float rim_noise = (gh_noise(mpos * 120.0) - 0.5) * 0.05;
	if (radial < 0.05 + rim_noise) {
		col = skin_col.rgb * 0.9;
		rough = 0.5;
	} else if (radial < 0.16 + rim_noise * 2.0) {
		col = mix(GH_FAT, GH_FAT * 0.8, gh_noise(mpos * 240.0));
		rough = 0.3;
	}
	if (tallyman > 0.5) {
		// Brass gear: teeth around a hub, with a coiled spring of gut-string around it.
		float ang = atan(bp.y, bp.x);
		float gr = bone_r * 1.8 * (1.0 + 0.12 * step(0.0, sin(ang * 14.0)));
		if (bd < gr) {
			col = GH_BRASS * (0.75 + 0.35 * gh_noise(vec3(bp * 500.0, 2.0)));
			metal = 1.0;
			rough = 0.3;
			if (bd < bone_r * 0.5) {
				col *= 0.45;
			}
		} else if (bd < gr * 1.6 && abs(sin(bd * 900.0 + ang)) < 0.25) {
			col = vec3(0.55, 0.4, 0.3);
			rough = 0.35;
		}
	} else if (bd < bone_r) {
		// Cortical bone ring with marrow.
		float ring = bd / bone_r;
		col = ring > 0.45 ? GH_BONE * (0.85 + 0.15 * gh_noise(vec3(bp * 800.0, 3.0))) : GH_MARROW * (0.8 + 0.4 * gh_noise(vec3(bp * 900.0, 4.0)));
		rough = ring > 0.45 ? 0.45 : 0.25;
	}
	// Blood pooling on the face, glossy when fresh.
	float b = smoothstep(0.55, 0.95, gh_noise(mpos * 45.0)) * 0.5;
	col = mix(col, gh_blood(mpos, 1.0, blood_age), b);
	ALBEDO = col;
	METALLIC = metal;
	ROUGHNESS = mix(rough, 0.6, blood_age * (1.0 - metal));
	SPECULAR = 0.6;
}
