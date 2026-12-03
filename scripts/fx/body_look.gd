class_name BodyLook
extends RefCounted
## Gives a body visual its gore materials: wound-layer shaders on skin and
## clothes (one material per mesh, since each carries its own wounds), and
## shared cap, shell and bone shaders.

const WOUND := preload("res://shaders/wound_layers.gdshader")
const CAP := preload("res://shaders/stump_cap.gdshader")
const SHELL := preload("res://shaders/flesh_shell.gdshader")
const BONE := preload("res://shaders/bone.gdshader")


## Grounded colour ranges multiplied over the source textures, so one body
## type doesn't read as a clone crowd (until real variants exist).
const CLOTH_TINTS := [Color(1, 1, 1), Color(0.55, 0.6, 0.78), Color(0.68, 0.68, 0.7), Color(0.52, 0.56, 0.44),
	Color(0.88, 0.78, 0.66), Color(0.36, 0.36, 0.4), Color(0.78, 0.48, 0.42), Color(0.45, 0.5, 0.62), Color(0.85, 0.85, 0.82)]
const SKIN_TINTS := [Color(1.04, 0.98, 0.96), Color(1, 1, 1), Color(0.9, 0.82, 0.76), Color(0.74, 0.6, 0.52),
	Color(0.56, 0.44, 0.38), Color(0.42, 0.32, 0.27)]
const HAIR_TINTS := [Color(1, 1, 1), Color(0.35, 0.3, 0.26), Color(0.2, 0.17, 0.15), Color(1.25, 1.1, 0.85), Color(0.75, 0.42, 0.28), Color(0.9, 0.9, 0.9)]


## The look for one person from their seed: {cloth, shoes, skin, hair}.
static func variation(look_seed: int) -> Dictionary:
	var rng := RandomNumberGenerator.new()
	rng.seed = look_seed
	return {
		"cloth": CLOTH_TINTS[rng.randi() % CLOTH_TINTS.size()],
		"shoes": Color(1, 1, 1) * rng.randf_range(0.55, 1.0),
		"skin": SKIN_TINTS[rng.randi() % SKIN_TINTS.size()],
		"hair": HAIR_TINTS[rng.randi() % HAIR_TINTS.size()],
	}


## Returns {mesh_name: ShaderMaterial} for meshes that take wounds.
## `look` (from variation()) tints clothes, skin and hair; empty = as imported.
static func apply(meshes: Array, tallyman: bool, shared: Dictionary, look: Dictionary = {}) -> Dictionary:
	var wound_mats := {}
	GameSettings.ensure()
	# Below Full, stumps show stopped clockwork, not meat (DESIGN §6.7).
	var clockwork := tallyman or GameSettings.gore != GameSettings.GORE_FULL
	if shared.is_empty():
		for key: String in ["cap", "shell", "bone"]:
			var m := ShaderMaterial.new()
			m.shader = {"cap": CAP, "shell": SHELL, "bone": BONE}[key]
			m.set_shader_parameter("tallyman", 1.0 if clockwork else 0.0)
			shared[key] = m
	var skin_col := Color(0.8, 0.6, 0.5)
	for mi: MeshInstance3D in meshes:
		var src := mi.mesh.surface_get_material(0) as BaseMaterial3D
		var mname := String(src.resource_name) if src else ""
		var n := String(mi.name)
		if n.contains("_cap_"):
			mi.material_override = shared["cap"]
		elif n.ends_with("_shell"):
			mi.material_override = shared["shell"]
		elif n.contains("_stub_"):
			mi.material_override = shared["bone"]
		elif mname.begins_with("eye") or mname.begins_with("teeth"):
			pass  # keep the imported material
		else:
			var m := ShaderMaterial.new()
			m.shader = WOUND
			if src:
				m.set_shader_parameter("albedo_tex", src.albedo_texture)
				m.set_shader_parameter("tint", src.albedo_color)
				if src.normal_enabled and src.normal_texture:
					m.set_shader_parameter("normal_tex", src.normal_texture)
					m.set_shader_parameter("has_normal", true)
			var cloth := mname.begins_with("cloth") or mname.begins_with("shoes")
			m.set_shader_parameter("is_cloth", cloth)
			if not look.is_empty() and src:
				var hairy := mname.begins_with("hair") or mname.begins_with("brow") or mname.begins_with("lash")
				var k: Color = look["shoes"] if mname.begins_with("shoes") else (look["cloth"] if cloth else (look["hair"] if hairy else look["skin"]))
				m.set_shader_parameter("tint", src.albedo_color * k)
			m.set_shader_parameter("roughness_base", 0.85 if cloth else 0.55)
			m.set_shader_parameter("alpha_clip", mname.begins_with("hair") or mname.begins_with("brow") or mname.begins_with("lash"))
			m.set_shader_parameter("tallyman", 1.0 if tallyman else 0.0)
			mi.material_override = m
			wound_mats[n] = m
			if n.ends_with("_skin") and src and src.albedo_texture:
				skin_col = src.albedo_color
	(shared["cap"] as ShaderMaterial).set_shader_parameter("skin_col", Color(0.82, 0.62, 0.52) if not tallyman else Color(0.7, 0.66, 0.55))
	return wound_mats
