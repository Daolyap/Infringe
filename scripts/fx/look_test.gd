class_name LookTest
extends MeshInstance3D
## F1 > Look test: the art-direction options (owner, 2026-12-01) shown over
## the real game: off (as built), pixel (crisp low-res, posterised), ink
## (banded light, outlines), pixel + ink. A full-screen pass parented to the
## camera; `LOOK=<0-3>` sets it for shots.

const MODES := ["As built", "Pixel art (240p, posterised)", "Ink (banded light, outlines)", "Pixel + ink"]

var _mat: ShaderMaterial


func _ready() -> void:
	var q := QuadMesh.new()
	q.size = Vector2(2, 2)
	mesh = q
	_mat = ShaderMaterial.new()
	_mat.shader = load("res://shaders/look_test.gdshader")
	material_override = _mat
	extra_cull_margin = 16384.0
	cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
	set_mode(int(OS.get_environment("LOOK")) if OS.get_environment("LOOK") != "" else 0)
	DebugHook.pick(self, "Look test", "Art direction", MODES, func(i: int) -> String:
		set_mode(i)
		return MODES[i])


func set_mode(m: int) -> void:
	_mat.set_shader_parameter("mode", m)
	visible = m != 0
