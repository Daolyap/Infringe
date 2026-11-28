// A room surface (floor or wall) carrying persistent blood from a BloodCanvas.
// Blood has thickness (darker, glossier, slightly raised where it pools) and
// wetness (fresh red and glossy, drying to brown-black and matte with rewinds).
shader_type spatial;
#include "res://shaders/gore_noise.gdshaderinc"

uniform vec4 base_color : source_color = vec4(0.3, 0.28, 0.25, 1.0);
uniform sampler2D base_tex : source_color, filter_linear_mipmap, repeat_enable;
uniform bool has_base_tex = false;
uniform float base_tex_scale = 1.0;
uniform sampler2D base_normal : hint_normal, filter_linear_mipmap, repeat_enable;
uniform sampler2D base_rough : hint_roughness_g, filter_linear_mipmap, repeat_enable;
uniform bool has_base_maps = false;
uniform float base_roughness = 0.6;
uniform sampler2D blood_tex : filter_linear, repeat_disable;
uniform vec3 plane_origin;
uniform vec3 plane_u = vec3(1.0, 0.0, 0.0);
uniform vec3 plane_v = vec3(0.0, 0.0, 1.0);
uniform vec2 plane_size = vec2(16.0, 12.0);

varying vec3 wpos;

void vertex() {
	wpos = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz;
}

void fragment() {
	vec3 d = wpos - plane_origin;
	vec2 puv = vec2(dot(d, plane_u), dot(d, plane_v)) / plane_size;
	vec3 col = base_color.rgb;
	if (has_base_tex) {
		col *= texture(base_tex, vec2(dot(d, plane_u), dot(d, plane_v)) * base_tex_scale).rgb;
	}
	vec2 tuv = vec2(dot(d, plane_u), dot(d, plane_v)) * base_tex_scale;
	float rough = base_roughness;
	vec3 nmap = vec3(0.5, 0.5, 1.0);
	if (has_base_maps) {
		rough = texture(base_rough, tuv).g * base_roughness * 1.4;
		nmap = texture(base_normal, tuv).rgb;
	}
	NORMAL_MAP = nmap;
	vec4 b = texture(blood_tex, puv);
	float amount = b.a;
	if (amount > 0.002 && puv.x >= 0.0 && puv.y >= 0.0 && puv.x <= 1.0 && puv.y <= 1.0) {
		float wet = clamp(b.g / max(amount, 1e-3), 0.0, 1.0);
		float thick = smoothstep(0.05, 0.95, amount);
		vec3 fresh = mix(GH_BLOOD * 1.3, GH_BLOOD_DARK, thick);
		vec3 bcol = mix(GH_BLOOD_DRY * mix(1.6, 0.8, thick), fresh, wet);
		// Thin films stain; thick pools cover.
		col = mix(col, col * bcol * 6.0, smoothstep(0.0, 0.2, amount) * (1.0 - thick));
		col = mix(col, bcol, thick);
		rough = mix(rough, mix(0.55, 0.06, wet), smoothstep(0.05, 0.4, amount));
		// Meniscus: a raised edge where blood thickness changes.
		vec2 px = vec2(1.0) / vec2(textureSize(blood_tex, 0));
		float ax = texture(blood_tex, puv + vec2(px.x, 0.0)).a - texture(blood_tex, puv - vec2(px.x, 0.0)).a;
		float ay = texture(blood_tex, puv + vec2(0.0, px.y)).a - texture(blood_tex, puv - vec2(0.0, px.y)).a;
		vec3 bn = normalize(vec3(-ax * 2.5, -ay * 2.5, 1.0)) * 0.5 + 0.5;
		// Blood fills the grout: thick blood flattens the surface's own relief.
		NORMAL_MAP = mix(nmap, bn, smoothstep(0.1, 0.6, amount));
	}
	ALBEDO = col;
	ROUGHNESS = rough;
	SPECULAR = 0.5;
}
