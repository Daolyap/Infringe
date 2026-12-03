// Skin (and cloth) with wounds revealed in layers (DESIGN §6.3): torn edge,
// fat, muscle, then a hole through to the interior shell; around it bruising,
// wet blood and runs of blood toward the ground. Never a red blob.
shader_type spatial;
// Double-sided: the insides of sleeves and trouser legs show on severed parts.
render_mode cull_disabled, depth_draw_opaque;
#include "res://shaders/gore_noise.gdshaderinc"

uniform sampler2D albedo_tex : source_color, filter_linear_mipmap, repeat_enable;
uniform sampler2D normal_tex : hint_normal, filter_linear_mipmap, repeat_enable;
uniform bool has_normal = false;
uniform vec4 tint : source_color = vec4(1.0);
uniform float roughness_base = 0.6;
uniform bool is_cloth = false;
global uniform float pixel_art;
global uniform sampler2D px_vehicle : filter_nearest_mipmap_anisotropic, repeat_enable;
uniform bool alpha_clip = false;
// Wounds in this mesh's model space: xyz = centre, w = radius (m).
uniform vec4 wounds[16];
// xyz = direction the round travelled (model space), w = kind (0 entry, 1 exit, 2 blunt, 3 sever-tear).
uniform vec4 wound_dirs[16];
uniform int wound_count = 0;
// Model-space "down" for blood runs (updated as the body moves).
uniform vec3 down_model = vec3(0.0, -1.0, 0.0);
// 0 fresh .. 1 dried: the body has lain through rewinds.
uniform float blood_age = 0.0;
// x pale (the dead drain), y charred (fire), z sick (radiation), w poisoned
// (blue lips, mottled). Set by Ragdoll.set_condition.
uniform vec4 condition = vec4(0.0);
uniform float tallyman = 0.0;

varying vec3 mpos;

void vertex() {
	mpos = VERTEX;
}

void fragment() {
	vec4 base = texture(albedo_tex, UV) * tint;
	if (alpha_clip && base.a < 0.5) {
		discard;
	}
	vec3 col = base.rgb;
	if (pixel_art > 0.5) {
		// Pixel art: colours snap to a few tones per channel (sRGB-ish) and
		// clothes take the authored fold/weave detail (tile 4 of px_vehicle).
		vec3 g = pow(col, vec3(1.0 / 2.2));
		g = floor(g * 9.0 + 0.5) / 9.0;
		col = pow(g, vec3(2.2));
		if (is_cloth) {
			vec2 cell = fract(UV * 6.0);
			col *= texture(px_vehicle, vec2((cell.x + 4.0) * 0.2, cell.y)).rgb * 2.0;
		}
	}
	if (tallyman > 0.5 && !is_cloth) {
		// Pallid, waxy, faintly yellowed: meat kept warm, not alive.
		float l = dot(col, vec3(0.3, 0.55, 0.15));
		col = mix(col, vec3(l * 0.95, l * 0.92, l * 0.78), 0.65);
		col *= 0.9 + 0.1 * gh_noise(mpos * 40.0);
	}
	float rough = roughness_base;
	float spec = 0.4;
	float wet = 0.0;
	float in_wound = 0.0;
	float n_layer = 0.0;
	for (int i = 0; i < 16; i++) {
		if (i >= wound_count) break;
		vec3 c = wounds[i].xyz;
		float r = wounds[i].w;
		float kind = wound_dirs[i].w;
		vec3 d = mpos - c;
		float dist = length(d);
		// Ragged edge: perturb the distance with noise in model space.
		float rag = gh_fbm(mpos * (kind > 0.5 ? 55.0 : 85.0) + vec3(float(i) * 3.1));
		float rn = dist / r + (rag - 0.5) * (kind > 0.5 ? 0.55 : 0.35);
		float hole = (kind > 2.5) ? 0.0 : (kind > 0.5 ? 0.42 : 0.3);
		if (is_cloth) {
			hole *= 1.25;
		}
		if (rn < hole) {
			discard;
		}
		// Rings outward from the hole. Entries: dark wet hole with a reddish-brown
		// abrasion collar. Exits and tears: everted ragged edge showing muscle and fat.
		float t = (rn - hole) / max(1.0 - hole, 1e-3);
		in_wound = max(in_wound, 1.0 - smoothstep(0.1, 0.3, t));
		vec3 layer = col;
		if (!is_cloth) {
			if (kind < 0.5) {
				if (t < 0.12) {
					layer = GH_BLOOD_DARK * (0.7 + 0.6 * gh_noise(mpos * 400.0));
				} else if (t < 0.3) {
					layer = mix(vec3(0.16, 0.03, 0.02), col * vec3(0.5, 0.25, 0.22), smoothstep(0.12, 0.3, t));
				} else {
					layer = mix(col, col * vec3(0.6, 0.38, 0.42), smoothstep(1.2, 0.3, t) * 0.6);
				}
			} else {
				if (t < 0.12) {
					layer = mix(GH_MUSCLE, GH_MUSCLE_LIGHT, gh_noise(mpos * 300.0)) * 0.8;
				} else if (t < 0.2) {
					layer = mix(GH_FAT * 0.75, GH_MUSCLE_LIGHT, 0.3 + 0.5 * gh_noise(mpos * 200.0));
				} else if (t < 0.28) {
					layer = mix(col * vec3(0.8, 0.55, 0.5), GH_MUSCLE, 0.3);
				} else {
					layer = mix(col, col * vec3(0.55, 0.32, 0.38), smoothstep(1.4, 0.28, t) * 0.7);
				}
			}
		} else if (t < 0.2) {
			// Frayed, blood-dark cloth edge.
			layer = col * 0.35;
		}
		// Wet blood around the wound, heavier close in; soaks wide into cloth.
		float soak_r = (is_cloth ? 2.4 : 1.35) * (kind > 2.5 ? 0.45 : 1.0);
		float soak = smoothstep(soak_r, 0.25, rn + (gh_noise(mpos * 30.0) - 0.5) * 0.6);
		// Runs of blood toward the ground from the wound.
		vec3 dn = normalize(down_model);
		float along = dot(d, dn);
		vec3 perp = d - dn * along;
		float run_len = r * (is_cloth ? 3.5 : 6.0) * (0.6 + 0.8 * gh_noise(vec3(float(i) * 7.0, 0.0, 0.0)));
		float run_w = r * 0.32 * (0.6 + 0.8 * gh_noise(mpos * 25.0 + vec3(float(i))));
		float run = (along > 0.0 && along < run_len) ? smoothstep(run_w, run_w * 0.3, length(perp)) * (1.0 - along / run_len) : 0.0;
		// Patchy coverage: blood beads and smears rather than painting the skin evenly.
		float patch = smoothstep(0.25, 0.65, gh_fbm(mpos * 48.0 + vec3(float(i) * 1.3)) + soak * 0.55);
		float blood = clamp(max(soak * patch, run * 0.9), 0.0, 1.0);
		vec3 bcol = gh_blood(mpos + vec3(float(i)), blood, blood_age);
		col = mix(layer, bcol, blood * (t < 0.24 && !is_cloth ? 0.3 : 0.92));
		wet = max(wet, blood * (1.0 - blood_age));
	}
	if (!FRONT_FACING) {
		// Inside of cloth or skin: darker, a little bloodied.
		col *= is_cloth ? 0.45 : 0.3;
		NORMAL = -NORMAL;
	}
	// Conditions over everything (wounds included, as on a real body).
	if (!is_cloth) {
		float g = dot(col, vec3(0.3, 0.59, 0.11));
		col = mix(col, vec3(g * 1.02, g * 1.04, g * 1.12) * 0.92 + vec3(0.03, 0.03, 0.05), condition.x);
		col = mix(col, col * vec3(0.72, 1.0, 0.5) + vec3(0.02, 0.05, 0.0), condition.z);
		col = mix(col, vec3(g * 0.8, g * 0.85, g * 1.05) * vec3(0.85, 0.9, 1.15), condition.w * 0.8);
	}
	float ember = 0.0;
	if (condition.y > 0.0) {
		vec2 cell = floor(UV * 90.0);
		float crack = step(0.93, fract(sin(dot(cell, vec2(12.9898, 78.233))) * 43758.5453));
		ember = crack * smoothstep(0.4, 1.0, condition.y);
		col = mix(col, vec3(0.045, 0.032, 0.028), condition.y * 0.92);
	}
	ALBEDO = col;
	EMISSION = vec3(1.0, 0.32, 0.05) * ember * 1.4;
	// Wet blood is glossy, but the torn tissue inside a wound is not a mirror.
	ROUGHNESS = mix(mix(rough, 0.14, wet), 0.45, in_wound);
	SPECULAR = mix(mix(spec, 0.6, wet), 0.3, in_wound);
	if (has_normal) {
		NORMAL_MAP = texture(normal_tex, UV).rgb;
	}
	if (tallyman > 0.5 && !is_cloth) {
		ROUGHNESS = mix(ROUGHNESS, 0.35, 0.5);
	}
}
