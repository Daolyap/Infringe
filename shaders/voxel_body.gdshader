// Voxel people (VoxelFlesh): vertex colour per cell, UV.x the cell's class
// (0 skin, 1 cloth, 2 shoes, 3 hair, 4 eyes/teeth, 5 muscle, 6 fat, 7 bone,
// 8 organ). The person's look tints skin, clothes, shoes and hair per
// instance, so every intact segment of a variant shares one mesh. The
// body's condition (x pale, y charred, z sick, w poisoned) shades it.
shader_type spatial;
render_mode cull_back;

instance uniform vec4 cloth_tint : source_color = vec4(1.0);
instance uniform vec4 shoes_tint : source_color = vec4(1.0);
instance uniform vec4 hair_tint : source_color = vec4(1.0);
instance uniform vec4 skin_tint : source_color = vec4(1.0);
instance uniform vec4 condition = vec4(0.0);

varying flat int cls;

void vertex() {
	cls = int(UV.x + 0.5);
}

void fragment() {
	vec3 c = COLOR.rgb;
	if (cls == 1) { c *= cloth_tint.rgb; }
	else if (cls == 2) { c *= shoes_tint.rgb; }
	else if (cls == 3) { c *= hair_tint.rgb; }
	else if (cls == 0) { c *= skin_tint.rgb; }
	bool flesh = cls >= 5;
	if (cls == 0) {
		float g = dot(c, vec3(0.3, 0.55, 0.15));
		c = mix(c, vec3(g) * vec3(0.82, 0.86, 0.92), condition.x * 0.75);
		c = mix(c, c * vec3(0.75, 1.05, 0.6), condition.z * 0.6);
		c = mix(c, c * vec3(0.8, 0.55, 0.95), condition.w * 0.6);
	}
	c = mix(c, vec3(0.03, 0.025, 0.02), condition.y * 0.92);
	ALBEDO = c;
	ROUGHNESS = flesh ? 0.32 : (cls == 4 ? 0.2 : 0.82);
	SPECULAR = flesh ? 0.6 : 0.35;
}
