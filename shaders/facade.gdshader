// City building facades (M3): world-space storeys and window bays, so a
// building's chunks (when it breaks) line up seamlessly with its intact box.
// Per-building colour and style as instance uniforms, so every building
// shares one material and batches.
//   style 0  punched windows in render
//   style 1  tall narrow windows, close set
//   style 2  ribbon glazing (office): continuous bands with mullions
//   style 3  brick, punched windows with pale sills and lintels
// Relief without geometry (owner: "just squares"): windows are recessed
// (darker toward their frames, ambient occlusion in the reveal), with a frame,
// a sill and a lintel; the wall has a slight per-storey weathering streak.
shader_type spatial;

instance uniform vec3 tint : source_color = vec3(0.6, 0.58, 0.54);
instance uniform float style = 0.0;
uniform float floor_h = 3.5;
global uniform float night;
global uniform float wet;
// Pixel art (Stylise mode 2): authored cells, one bay x one storey each, in
// 64 px slots (pipeline/pixel: render a/b, tall a/b, ribbon a/b, brick a/b,
// ground a/b); alpha < 1 marks glass. 16 px per metre.
global uniform float pixel_art;
global uniform sampler2D px_facades : source_color, filter_nearest_mipmap_anisotropic;
global uniform sampler2D px_roof : source_color, filter_nearest_mipmap_anisotropic, repeat_enable;

varying vec3 wp;
varying vec3 wn;

float hash(vec2 p) { return fract(sin(dot(p, vec2(127.1, 311.7))) * 43758.5453); }

void vertex() {
	wp = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz;
	wn = normalize((MODEL_MATRIX * vec4(NORMAL, 0.0)).xyz);
}

// Distance (in cell units) from the window's edge, >0 inside.
float inside(vec2 p, vec2 lo, vec2 hi) {
	vec2 d = min(p - lo, hi - p);
	return min(d.x, d.y);
}

// The pixel-art facade: returns false where it doesn't apply.
void pixel_facade(vec3 n, int st, inout vec3 col, inout vec3 emit, inout float rough) {
	if (n.y > 0.5) {
		col = texture(px_roof, wp.xz * 0.5).rgb;
		rough = 0.9;
		return;
	}
	float u = n.x > 0.5 ? wp.z : wp.x;
	float storey = floor(wp.y / floor_h);
	bool ground = storey < 1.0;
	float bay_w = ground ? 3.2 : (st == 1 ? 2.2 : (st == 2 ? 1.6 : 3.2));
	float cw = ground ? 52.0 : (st == 1 ? 36.0 : (st == 2 ? 26.0 : 52.0));
	float bay = floor(u / bay_w);
	float fx = fract(u / bay_w);
	float fy = fract(wp.y / floor_h);
	float h = hash(vec2(bay, storey) + floor(wp.xz * 0.01));
	int slot = (ground ? 8 : st * 2) + int(step(0.5, h));
	vec2 tuv = vec2((float(slot) * 64.0 + min(floor(fx * cw), cw - 1.0) + 0.5) / 640.0, (min(floor((1.0 - fy) * 56.0), 55.0) + 0.5) / 64.0);
	vec4 tx = texture(px_facades, tuv);
	bool glass = tx.a < 0.9;
	col = tx.rgb;
	// Painted render takes the building's colour (authored in light greys).
	if (!ground && st <= 1 && !glass) {
		col *= tint / vec3(0.72, 0.68, 0.62);
	} else if (!glass) {
		col *= mix(vec3(1.0), tint / vec3(0.6, 0.58, 0.54), 0.25);
	}
	rough = glass ? 0.12 : 0.85;
	if (glass) {
		float on = step(ground ? 0.35 : 0.58, hash(vec2(bay * 1.7, storey * 3.1) + floor(wp.xz * 0.013)));
		vec3 lamp = mix(vec3(1.0, 0.7, 0.4), vec3(0.55, 0.7, 1.0), step(0.93, h));
		emit = lamp * on * night * 0.8;
		col = mix(col, lamp * 0.5, on * night);
	}
}

void fragment() {
	vec3 n = abs(wn);
	vec3 col = tint;
	float rough = 0.85;
	float metal = 0.0;
	float ao = 1.0;
	vec3 emit = vec3(0.0);
	int st = int(style + 0.5);
	if (pixel_art > 0.5) {
		pixel_facade(n, st, col, emit, rough);
	} else if (n.y > 0.5) {
		// Roofs: tar and gravel.
		col = vec3(0.22, 0.22, 0.23) * (0.85 + 0.3 * hash(floor(wp.xz * 2.0)));
	} else {
		float u = n.x > 0.5 ? wp.z : wp.x;
		float bay_w = st == 1 ? 2.2 : (st == 2 ? 1.6 : 3.2);
		float storey = floor(wp.y / floor_h);
		float fy = fract(wp.y / floor_h);
		float fx = fract(u / bay_w);
		bool ground = storey < 1.0;
		// Window rectangle in the cell, by style.
		vec2 lo = vec2(0.2, 0.25);
		vec2 hi = vec2(0.8, 0.8);
		if (st == 1) { lo = vec2(0.3, 0.14); hi = vec2(0.7, 0.86); }
		if (st == 2) { lo = vec2(0.0, 0.34); hi = vec2(1.0, 0.82); }
		if (st == 3) { lo = vec2(0.24, 0.24); hi = vec2(0.76, 0.78); }
		if (ground) { lo = vec2(0.06, 0.05); hi = vec2(0.94, 0.78); bay_w = 3.2; fx = fract(u / bay_w); }
		vec2 c = vec2(fx, fy);
		float din = inside(c, lo, hi);
		// Wall: render or brick, a slab line between storeys, rain streaks.
		vec3 wall = tint;
		if (st == 3 && !ground) {
			vec2 b = vec2(u * 4.4, wp.y * 13.0);
			b.x += 0.5 * mod(floor(b.y), 2.0);
			float mortar = step(0.9, fract(b.x)) + step(0.86, fract(b.y));
			wall = tint * vec3(1.05, 0.78, 0.66) * (0.85 + 0.25 * hash(floor(b)));
			wall = mix(wall, vec3(0.62, 0.6, 0.56), clamp(mortar, 0.0, 1.0) * 0.7);
		} else {
			wall = tint * (0.93 + 0.07 * hash(floor(wp.xy * 4.0) + floor(wp.zy * 4.0)));
		}
		float streak = 0.06 * smoothstep(0.0, 1.0, hash(vec2(floor(u * 1.3), storey))) * (1.0 - fy);
		wall *= 1.0 - streak;
		float slab = step(0.93, fy);
		wall *= slab > 0.5 ? 0.78 : 1.0;
		col = wall;
		if (din > 0.0) {
			// Glass, set back in its reveal: darker and occluded near the frame.
			float h = hash(vec2(floor(u / bay_w), storey) + floor(wp.xz * 0.01));
			vec3 glass = mix(vec3(0.05, 0.07, 0.09), vec3(0.2, 0.18, 0.15), step(0.84, h));
			// Ribbon glazing: mullions.
			if (st == 2 && !ground && fract(u / bay_w) > 0.94) { glass = tint * 0.55; }
			float reveal = smoothstep(0.0, 0.06, din);
			col = mix(tint * 0.45, glass, reveal);
			ao = mix(0.45, 1.0, reveal);
			rough = mix(0.8, 0.06, reveal);
			metal = 0.3 * reveal;
			// At night some windows are lit (warm, a few cold TV-blue), shops more.
			float on = step(ground ? 0.35 : 0.58, hash(vec2(floor(u / bay_w) * 1.7, storey * 3.1) + floor(wp.xz * 0.013)));
			vec3 lamp = mix(vec3(1.0, 0.7, 0.4), vec3(0.55, 0.7, 1.0), step(0.93, h));
			emit = lamp * on * reveal * night * (ground ? 0.75 : 0.8);
		} else if (din > -0.035) {
			// The frame round the window.
			col = st == 3 ? vec3(0.8, 0.78, 0.72) : mix(tint, vec3(0.15), 0.55);
			rough = 0.5;
		} else if (!ground && st != 2) {
			// Sill below, lintel above: pale stone, slightly proud.
			bool sill = c.x > lo.x - 0.04 && c.x < hi.x + 0.04 && c.y < lo.y && c.y > lo.y - 0.05;
			bool lintel = c.x > lo.x - 0.03 && c.x < hi.x + 0.03 && c.y > hi.y && c.y < hi.y + 0.04;
			if (sill || lintel) {
				col = st == 3 ? vec3(0.78, 0.75, 0.68) : tint * 1.18;
				ao = sill ? 1.0 : 0.85;
			}
			// The shadow a sill casts on the wall below it.
			if (c.x > lo.x - 0.04 && c.x < hi.x + 0.04 && c.y < lo.y - 0.05 && c.y > lo.y - 0.11) {
				ao = 0.7;
			}
		}
	}
	// Voxel buildings (VoxelBuilding): faces a blow opened carry a vertex
	// colour with r 0: g 1 plaster, 0.5 floorboards, 0 broken concrete. Each
	// 0.5 m block varies a little, so the break reads as blocks.
	if (COLOR.r < 0.5) {
		vec3 cell = floor(wp * 2.0 - wn * 0.25);
		float hb = hash(cell.xy + cell.zz * 1.37);
		if (COLOR.g > 0.75) {
			col = vec3(0.70, 0.66, 0.58) * (0.9 + 0.1 * hb);
			rough = 0.9;
		} else if (COLOR.g > 0.25) {
			float board = step(0.9, fract((n.x > 0.5 ? wp.z : wp.x) * 5.0));
			col = vec3(0.33, 0.24, 0.16) * (0.85 + 0.2 * hb) * (1.0 - 0.3 * board);
			rough = 0.75;
		} else {
			vec3 conc = st == 3 ? tint * vec3(1.0, 0.75, 0.62) : vec3(0.52, 0.5, 0.47);
			col = conc * (0.72 + 0.36 * hb);
			rough = 0.95;
		}
		// A little fill: rooms behind a hole otherwise read as black voids
		// (the room shading of Interior does the same).
		emit = col * 0.14;
		metal = 0.0;
		ao = 0.85 + 0.15 * hb;
	}
	// Rain darkens walls, glosses everything.
	col *= 1.0 - 0.22 * wet * (n.y > 0.5 ? 0.6 : 1.0);
	rough = mix(rough, rough * 0.45, wet);
	ALBEDO = col;
	ROUGHNESS = rough;
	METALLIC = metal;
	AO = ao;
	AO_LIGHT_AFFECT = 0.4;
	EMISSION = emit;
}
