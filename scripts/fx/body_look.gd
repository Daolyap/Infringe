class_name BodyLook
extends RefCounted
## Gives a body visual its gore materials: wound-layer shaders on skin and
## clothes (one material per mesh, since each carries its own wounds), and
## shared cap, shell and bone shaders.

const WOUND := preload("res://shaders/wound_layers.gdshader")
const CAP := preload("res://shaders/stump_cap.gdshader")
const SHELL := preload("res://shaders/flesh_shell.gdshader")
const BONE := preload("res://shaders/bone.gdshader")


## Returns {mesh_name: ShaderMaterial} for meshes that take wounds.
static func apply(meshes: Array, tallyman: bool, shared: Dictionary) -> Dictionary:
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
			m.set_shader_parameter("roughness_base", 0.85 if cloth else 0.55)
			m.set_shader_parameter("alpha_clip", mname.begins_with("hair") or mname.begins_with("brow") or mname.begins_with("lash"))
			m.set_shader_parameter("tallyman", 1.0 if tallyman else 0.0)
			mi.material_override = m
			wound_mats[n] = m
			if n.ends_with("_skin") and src and src.albedo_texture:
				skin_col = src.albedo_color
	(shared["cap"] as ShaderMaterial).set_shader_parameter("skin_col", Color(0.82, 0.62, 0.52) if not tallyman else Color(0.7, 0.66, 0.55))
	return wound_mats
