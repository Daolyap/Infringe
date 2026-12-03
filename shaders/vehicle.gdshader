shader_type spatial;
// A vehicle part (Vehicles.pixel_material): plain PBR colour, metal and
// gloss like the model's own material; in pixel-art mode the authored detail
// tile for its kind (paint, glass, tyre, chrome: assets/pixel/vehicle.png)
// multiplies it, projected in the car's own space at 16 px/m so it rides
// with the car and never swims.
global uniform float pixel_art;
global uniform sampler2D px_vehicle : filter_nearest_mipmap_anisotropic, repeat_enable;
uniform vec4 albedo : source_color = vec4(0.5, 0.5, 0.5, 1.0);
uniform float metallic = 0.0;
uniform float roughness = 0.5;
uniform vec4 emission : source_color = vec4(0.0, 0.0, 0.0, 1.0);
uniform float emission_k = 0.0;
uniform int tile = -1;  // 0 paint, 1 glass, 2 tyre, 3 chrome, -1 none
varying vec3 op;
varying vec3 on;

void vertex() {
	op = VERTEX;
	on = NORMAL;
}

void fragment() {
	vec3 c = albedo.rgb;
	if (pixel_art > 0.5 && tile >= 0) {
		vec3 an = abs(on);
		vec2 uv = an.x > an.y && an.x > an.z ? op.zy : (an.y > an.z ? op.xz : op.xy);
		vec2 cell = fract(uv * 0.5);
		vec3 t = texture(px_vehicle, vec2((cell.x + float(tile)) * 0.2, 1.0 - cell.y)).rgb;
		c *= t * 2.0;
	}
	ALBEDO = c;
	METALLIC = metallic;
	ROUGHNESS = roughness;
	EMISSION = emission.rgb * emission_k;
}
