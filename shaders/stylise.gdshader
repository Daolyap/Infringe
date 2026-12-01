shader_type spatial;
// The game's look (owner, 2026-12-01: "stylised 3D"; ink chosen as the base).
// A full-screen pass over the opaque frame, drawn before every transparent
// thing (render_priority -128 on the material) so rain, mist, blood in flight
// and particles land on top of it.
//   ink:   light in soft bands (hue kept), inked outlines where depth jumps
//          (silhouettes) or the surface turns (creases), fading with distance;
//          strong reds (blood) keep their punch.
//   pixel: the frame resolved at `pixel_h` lines, colours quantised in a
//          perceptual space.
// mode 0 plain, 1 ink, 2 ink + pixel, 3 pixel.
render_mode unshaded, depth_draw_never, depth_test_disabled, cull_disabled, fog_disabled, shadows_disabled;

uniform sampler2D screen_tex : hint_screen_texture, filter_nearest;
uniform sampler2D depth_tex : hint_depth_texture, filter_nearest;
uniform sampler2D normal_tex : hint_normal_roughness_texture, filter_nearest;
uniform int mode = 1;
uniform float pixel_h = 240.0;
uniform float levels = 12.0;
uniform float bands = 4.0;
uniform float band_soft = 0.35;      // 0 hard steps .. 1 no banding
uniform float band_floor = 0.78;
uniform float line_px = 1.25;        // outline width at 1080p
uniform float line_far = 140.0;      // outlines gone by here (m)
uniform float depth_k = 0.06;        // depth jump (relative) that inks
uniform float crease_k = 0.45;       // normal change that inks
uniform vec3 ink : source_color = vec3(0.03, 0.025, 0.03);

void vertex() {
	POSITION = vec4(VERTEX.xy, 1.0, 1.0);
}

float lin_depth(vec2 uv, mat4 inv_proj) {
	float d = texture(depth_tex, uv).r;
	vec4 v = inv_proj * vec4(uv * 2.0 - 1.0, d, 1.0);
	return -v.z / v.w;
}

vec3 nrm(vec2 uv) {
	return texture(normal_tex, uv).xyz * 2.0 - 1.0;
}

void fragment() {
	vec2 uv = SCREEN_UV;
	bool pixel = mode == 2 || mode == 3;
	bool inked = mode == 1 || mode == 2;
	vec2 px = max(line_px * (VIEWPORT_SIZE.y / 1080.0), 1.0) / VIEWPORT_SIZE;
	if (pixel) {
		vec2 res = vec2(pixel_h * VIEWPORT_SIZE.x / VIEWPORT_SIZE.y, pixel_h);
		uv = (floor(uv * res) + 0.5) / res;
		px = 1.0 / res;
	}
	vec3 c = texture(screen_tex, uv).rgb;
	float d = lin_depth(uv, INV_PROJECTION_MATRIX);
	bool sky = texture(depth_tex, uv).r <= 0.000001;  // reverse-Z: far plane is 0
	if (inked && !sky) {
		// Soft bands of light, hue kept.
		float l = max(dot(c, vec3(0.2126, 0.7152, 0.0722)), 0.00001);
		float sl = pow(l, 1.0 / 2.2) * bands;
		float stepped = floor(sl) + smoothstep(0.5 - band_soft * 0.5, 0.5 + band_soft * 0.5, fract(sl));
		// Never darker than `band_floor` of the true light: night and shadow
		// keep their detail instead of dropping into black.
		float lb = max(pow(stepped / bands, 2.2), l * band_floor);
		vec3 banded = c * (lb / l);
		// Blood and other strong reds keep their full colour.
		float red = smoothstep(0.35, 0.7, (c.r - max(c.g, c.b)) / max(c.r, 0.0001));
		c = mix(banded, c * 1.08, red);
		// Ink: silhouettes from depth jumps, creases from normals.
		float dl = lin_depth(uv - vec2(px.x, 0.0), INV_PROJECTION_MATRIX);
		float dr = lin_depth(uv + vec2(px.x, 0.0), INV_PROJECTION_MATRIX);
		float du = lin_depth(uv - vec2(0.0, px.y), INV_PROJECTION_MATRIX);
		float dd = lin_depth(uv + vec2(0.0, px.y), INV_PROJECTION_MATRIX);
		// Second difference: flat slopes (a street seen edge-on) don't ink.
		float jump = (abs(dl + dr - 2.0 * d) + abs(du + dd - 2.0 * d)) / max(d, 0.3);
		vec3 n = nrm(uv);
		float crease = (1.0 - dot(n, nrm(uv + vec2(px.x, 0.0)))) + (1.0 - dot(n, nrm(uv + vec2(0.0, px.y))));
		float edge = max(smoothstep(depth_k, depth_k * 2.0, jump), smoothstep(crease_k, crease_k * 1.8, crease));
		edge *= 1.0 - smoothstep(line_far * 0.5, line_far, d);
		c = mix(c, ink, edge * 0.92);
	}
	if (pixel) {
		vec3 sc = pow(clamp(c, 0.0, 1.0), vec3(1.0 / 2.2));
		sc = floor(sc * levels + 0.5) / levels;
		c = pow(sc, vec3(2.2));
	}
	ALBEDO = c;
}
