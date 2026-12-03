// Grey-box surface: a tint with 1 m and 10 m world-space grid lines, so
// sizes and speeds read at a glance in shots. Placeholder art only.
shader_type spatial;

uniform vec3 tint : source_color = vec3(0.5);
uniform float roughness_v = 0.85;

varying vec3 world_pos;
varying vec3 world_n;

void vertex() {
	world_pos = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz;
	world_n = normalize((MODEL_MATRIX * vec4(NORMAL, 0.0)).xyz);
}

float grid(vec2 p, float spacing, float width) {
	vec2 g = abs(fract(p / spacing - 0.5) - 0.5) * spacing;
	vec2 fw = fwidth(p);
	vec2 l = 1.0 - smoothstep(vec2(width) - fw, vec2(width) + fw, g);
	return max(l.x, l.y);
}

void fragment() {
	vec3 n = abs(world_n);
	vec2 p = n.y > 0.5 ? world_pos.xz : (n.x > 0.5 ? world_pos.zy : world_pos.xy);
	float minor = grid(p, 1.0, 0.012);
	float major = grid(p, 10.0, 0.025);
	vec3 c = tint;
	c = mix(c, c * 0.72, minor);
	c = mix(c, c * 0.45, major);
	ALBEDO = c;
	ROUGHNESS = roughness_v;
}
