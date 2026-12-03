// The Reaper's visor (owner, 2026-12-02: the HUD as "a biological visor").
// The HUD is drawn flat into a SubViewport; this shows it as if on the inside
// of a living lens close to the eye: the edges curve away (content is pulled
// toward the rim), colour splits a little toward the edges, the whole thing
// lags a head turn (the lens sits on flesh, not glass), the light of the
// words bleeds faintly into the lens, and a membrane rim with veins frames
// the view, pulsing with your heart (faster as you're hurt).
// It is a lens over the world too (owner: "want more of it"): it reads the
// screen behind it, so beads of moisture (more in rain) refract the street,
// the heartbeat swells the lens, and when you're badly hurt it fogs and
// blurs from the edges in.
shader_type canvas_item;

uniform sampler2D screen_tex : hint_screen_texture, filter_linear_mipmap, repeat_disable;
uniform float low = 0.0;             // 0 healthy .. 1 near death
uniform float wet = 0.08;            // lens moisture (rain raises it)
uniform float gain = 1.3;            // HUD brightness and solidity

uniform sampler2D hud_tex : filter_linear, repeat_disable;
uniform vec2 sway = vec2(0.0);      // uv offset from head movement (spring)
uniform float bulge = 0.07;          // edge curvature
uniform float split = 0.0012;         // colour split at the edges
uniform float bleed = 0.35;          // the words' light on the lens
uniform float rim_px = 4.0;         // membrane rim width
uniform float pulse = 0.0;           // 0..1 heartbeat
uniform float hurt = 0.0;            // 0..1 recent damage
uniform float time = 0.0;

float hash(vec2 p) { return fract(sin(dot(p, vec2(127.1, 311.7))) * 43758.5453); }
float noise(vec2 p) {
	vec2 i = floor(p);
	vec2 f = fract(p);
	f = f * f * (3.0 - 2.0 * f);
	return mix(mix(hash(i), hash(i + vec2(1, 0)), f.x), mix(hash(i + vec2(0, 1)), hash(i + vec2(1, 1)), f.x), f.y);
}

vec4 hud(vec2 s) {
	if (s.x < 0.0 || s.y < 0.0 || s.x > 1.0 || s.y > 1.0) {
		return vec4(0.0);
	}
	return texture(hud_tex, s);
}

void fragment() {
	vec2 px = 1.0 / SCREEN_PIXEL_SIZE;
	vec2 c = UV - 0.5;
	vec2 ca = vec2(c.x * px.x / px.y, c.y);
	float r2 = dot(ca, ca);
	// Curved lens: sample further out the nearer the edge; the edges lag more.
	float beat_swell = pulse * (0.004 + 0.02 * low);
	vec2 s = 0.5 + c * (1.0 + bulge * r2 - beat_swell) - sway * (0.55 + r2 * 1.6);
	vec2 sp = c * split * r2 * 3.0;
	vec4 g = hud(s);
	float r = hud(s + sp).r;
	float b = hud(s - sp).b;
	vec4 col = vec4(r, g.g, b, g.a);
	// Faint marks read faint on a bright street: lift the weak alphas.
	col.a = clamp(pow(col.a, 1.0 / gain), 0.0, 1.0);
	col.rgb = min(col.rgb * (0.85 + 0.15 * gain), vec3(1.0));
	// Light bleeding into the lens around the words.
	vec4 halo = vec4(0.0);
	for (int k = 0; k < 8; k++) {
		float a = float(k) * 0.785398;
		halo += hud(s + vec2(cos(a), sin(a)) * 3.5 * SCREEN_PIXEL_SIZE);
	}
	halo /= 8.0;
	col.rgb = col.rgb * col.a + halo.rgb * halo.a * bleed * (1.0 - col.a);
	col.a = col.a + halo.a * bleed * (1.0 - col.a);
	// The membrane rim: distance to the screen's edge in pixels, rounded corners.
	vec2 e = min(UV, 1.0 - UV) * px;
	float corner = 90.0;
	vec2 q = max(vec2(corner) - e, 0.0);
	float d = (q.x > 0.0 && q.y > 0.0) ? corner - length(q) : min(e.x, e.y);
	// Thin along the sides, thicker into the corners (an eye-hole, not a bezel).
	float into_corner = clamp(min(q.x, q.y) / corner, 0.0, 1.0);
	float wob = noise(UV * vec2(9.0, 5.0) + time * 0.07) * 5.0 + noise(UV * 37.0 - time * 0.11) * 2.0;
	float width = (rim_px + into_corner * 18.0 + wob * (0.4 + into_corner)) * (1.0 + hurt * 1.6 + pulse * (0.15 + 0.6 * low));
	float rim = 1.0 - smoothstep(width - 2.0, width + 2.0, d);
	// The lens's inner shadow, soft.
	float shade = (1.0 - smoothstep(width, width + 55.0, d)) * 0.38;
	// Veins creeping in from the rim, brighter on the beat.
	float near_rim = (1.0 - smoothstep(width, width + 45.0 + hurt * 120.0, d)) * (0.35 + 0.65 * into_corner + hurt);
	float v = noise(UV * vec2(px.x / px.y, 1.0) * 14.0 + vec2(time * 0.02, 0.0));
	float vein = (1.0 - smoothstep(0.0, 0.035, abs(v - 0.5))) * near_rim;
	vec3 flesh = mix(vec3(0.07, 0.012, 0.018), vec3(0.35, 0.03, 0.04), hurt);
	vec3 vein_c = mix(vec3(0.42, 0.06, 0.08), vec3(0.9, 0.12, 0.1), hurt) * (0.55 + 0.6 * pulse);
	float vein_a = vein * (0.22 + 0.35 * pulse + 0.3 * hurt);
	// A wet highlight along the inner lip of the rim.
	float lip = (1.0 - smoothstep(0.0, 4.0, abs(d - width))) * 0.35 * noise(UV * 60.0 + time * 0.3);
	// Beads of moisture on the lens: one at most per cell, sliding slowly
	// down, more toward the edges and in rain; each refracts what's behind.
	vec2 cell_px = vec2(64.0);
	vec2 fp = UV * px;
	vec2 cid = floor(fp / cell_px);
	vec2 refr = vec2(0.0);
	float spec = 0.0;
	float bead_edge = 0.0;
	for (int oy = -1; oy <= 0; oy++) {
		vec2 id = cid + vec2(0.0, float(oy));
		float h = hash(id);
		float edge_k = clamp(1.0 - min(d / (px.y * 0.28), 1.0), 0.0, 1.0);
		if (h > wet * (0.25 + 1.6 * edge_k)) {
			continue;
		}
		float slide = fract(time * (0.01 + 0.03 * hash(id + 7.0)) + hash(id + 3.0));
		vec2 ctr = (id + vec2(0.2 + 0.6 * hash(id + 1.0), 0.15 + 0.7 * hash(id + 2.0) + slide)) * cell_px;
		float rad = 4.0 + 9.0 * hash(id + 5.0);
		vec2 dv = (fp - ctr) / vec2(rad, rad * 1.15);
		float dl = length(dv);
		if (dl < 1.0) {
			float z = sqrt(1.0 - dl * dl);
			refr += -dv * (1.0 - z) * rad * 2.2 * SCREEN_PIXEL_SIZE;
			spec += pow(max(0.0, dot(normalize(vec3(-dv, z)), normalize(vec3(-0.4, -0.6, 0.7)))), 24.0);
			bead_edge += smoothstep(0.75, 1.0, dl) * 0.5;
		}
	}
	// The world behind the lens: curved a little, refracted by beads,
	// fogged and blurred from the edges in when you're badly hurt.
	float fog = smoothstep(0.08, 0.5, r2 * 1.6) * low * (0.75 + 0.25 * noise(UV * 4.0 + time * 0.15)) + low * low * 0.12;
	vec2 wuv = SCREEN_UV + c * (bulge * 0.25 * r2 - beat_swell * 0.5) + refr;
	vec3 world = textureLod(screen_tex, wuv, fog * 4.5).rgb;
	world = mix(world, vec3(0.32, 0.17, 0.18) + world * 0.35, clamp(fog * 0.65, 0.0, 0.8));
	world = world * (1.0 - bead_edge * 0.35) + vec3(spec * 0.8);
	world *= 1.0 - shade;
	// A soft dark backing round the words, so they hold against the sky.
	world *= 1.0 - clamp(halo.a * 0.55 * gain, 0.0, 0.6);
	// The HUD and the membrane over it, premultiplied, then onto the world.
	vec3 pm = col.rgb;
	float a = col.a;
	pm += vein_c * vein_a * (1.0 - a);
	a += vein_a * (1.0 - a);
	pm = mix(pm, flesh + vec3(lip), rim * 0.96);
	a = mix(a, 1.0, rim * 0.96);
	COLOR = vec4(pm + world * (1.0 - a), 1.0);
}
