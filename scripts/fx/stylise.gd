class_name Stylise
extends MeshInstance3D
## The game's look (owner chose stylised 3D, 2026-12-01; ink is the base):
## a full-screen pass on the camera over the opaque frame. Modes: plain, ink
## (banded light + outlines, the default), ink + pixel, pixel. Settings >
## Look picks it (saved); F1 > Look switches it live; `LOOK=0..3` for shots.

const MODES := ["Plain", "Ink", "Ink + pixel", "Pixel"]

var mode := 1
var _mat: ShaderMaterial


func _ready() -> void:
	add_to_group("stylise")
	var q := QuadMesh.new()
	q.size = Vector2(2, 2)
	mesh = q
	_mat = ShaderMaterial.new()
	_mat.shader = load("res://shaders/stylise.gdshader")
	_mat.render_priority = Material.RENDER_PRIORITY_MIN  # before every transparent effect
	material_override = _mat
	extra_cull_margin = 16384.0
	cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
	var m := int(Settings.get_value("look"))
	if OS.get_environment("LOOK") != "":
		m = int(OS.get_environment("LOOK"))
	set_mode(m)
	DebugHook.pick(self, "Look", "Style", MODES, func(i: int) -> String:
		set_mode(i)
		return MODES[i])


func set_mode(m: int) -> void:
	mode = clampi(m, 0, MODES.size() - 1)
	_mat.set_shader_parameter("mode", mode)
	visible = mode != 0
