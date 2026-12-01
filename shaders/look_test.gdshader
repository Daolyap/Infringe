shader_type spatial;
// Art-direction look test (owner, 2026-12-01: realistic vs pixel art vs
// something else). A full-screen pass over the finished 3D frame, so the
// options can be judged in the real game. Not optimised: a chosen look would
// be built properly (e.g. a real low-resolution render for pixel art).
// mode 0 off, 1 pixel (crisp low-res, posterised), 2 ink (banded light,
// outlines from depth), 3 pixel + ink.
render_mode unshaded, depth_draw_never, depth_test_disabled, cull_disabled, fog_disabled, shadows_disabled;

uniform sampler2D screen_tex : hint_screen_texture, filter_nearest;
uniform sampler2D depth_tex : hint_depth_texture, filter_nearest;
uniform int mode = 0;
uniform float pixel_h = 240.0;
uniform float levels = 12.0;
uniform float bands = 4.0;

void vertex() {
	POSITION = vec4(VERTEX.xy, 1.0, 1.0);
}

float lin_depth(vec2 uv, mat4 inv_proj) {
	float d = texture(depth_tex, uv).r;
	vec4 v = inv_proj * vec4(uv * 2.0 - 1.0, d, 1.0);
	return -v.z / v.w;
}

void fragment() {
	vec2 uv = SCREEN_UV;
	vec2 px = 1.0 / VIEWPORT_SIZE;
	if (mode == 1 || mode == 3) {
		vec2 res = vec2(pixel_h * VIEWPORT_SIZE.x / VIEWPORT_SIZE.y, pixel_h);
		uv = (floor(uv * res) + 0.5) / res;
		px = 1.0 / res;
	}
	vec3 c = texture(screen_tex, uv).rgb;
	if (mode == 1 || mode == 3) {
		// Quantise in perceptual (sRGB-like) space: in linear light a few
		// levels turn shadows into false colours.
		vec3 sc = pow(clamp(c, 0.0, 1.0), vec3(1.0 / 2.2));
		sc = floor(sc * levels + 0.5) / levels;
		c = pow(sc, vec3(2.2));
	}
	if (mode == 2 || mode == 3) {
		// Banded light: keep the hue, step the brightness.
		float l = max(dot(c, vec3(0.3, 0.59, 0.11)), 0.0001);
		float lb = (floor(l * bands * 2.0) + 0.6) / (bands * 2.0);
		c = c / l * lb;
		// Ink where depth jumps (silhouettes, edges of things).
		float d = lin_depth(uv, INV_PROJECTION_MATRIX);
		float e = 0.0;
		e += abs(lin_depth(uv + vec2(px.x, 0.0), INV_PROJECTION_MATRIX) - d);
		e += abs(lin_depth(uv - vec2(px.x, 0.0), INV_PROJECTION_MATRIX) - d);
		e += abs(lin_depth(uv + vec2(0.0, px.y), INV_PROJECTION_MATRIX) - d);
		e += abs(lin_depth(uv - vec2(0.0, px.y), INV_PROJECTION_MATRIX) - d);
		float edge = smoothstep(0.04, 0.09, e / max(d, 0.5));
		c = mix(c, vec3(0.015, 0.012, 0.012), edge * 0.9);
	}
	ALBEDO = c;
}
