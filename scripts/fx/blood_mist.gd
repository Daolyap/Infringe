class_name BloodMist
extends Node3D
## A burst of fine blood mist (GPU particles): the red cloud that hangs for
## a second where a body part is blown apart. Pooled: `puff()` restarts the
## oldest emitter at the burst, so nothing is created mid-fight.

const POOL := 6

var _emitters: Array[GPUParticles3D] = []
var _next := 0


func _ready() -> void:
	add_to_group("blood_mist")
	var mat := ParticleProcessMaterial.new()
	mat.emission_shape = ParticleProcessMaterial.EMISSION_SHAPE_SPHERE
	mat.emission_sphere_radius = 0.18
	mat.direction = Vector3(0, 0, -1)
	mat.spread = 75.0
	mat.initial_velocity_min = 1.5
	mat.initial_velocity_max = 7.0
	mat.damping_min = 5.0
	mat.damping_max = 9.0
	mat.gravity = Vector3(0, -1.2, 0)
	mat.scale_min = 0.2
	mat.scale_max = 0.55
	var grow := Curve.new()
	grow.add_point(Vector2(0, 0.4))
	grow.add_point(Vector2(1, 1.8))
	var gc := CurveTexture.new()
	gc.curve = grow
	mat.scale_curve = gc
	var ramp := Gradient.new()
	ramp.set_color(0, Color(0.2, 0.0, 0.0, 0.9))
	ramp.set_color(1, Color(0.12, 0.0, 0.0, 0.0))
	var gt := GradientTexture1D.new()
	gt.gradient = ramp
	mat.color_ramp = gt
	var quad := QuadMesh.new()
	quad.size = Vector2(0.6, 0.6)
	var dm := StandardMaterial3D.new()
	dm.transparency = BaseMaterial3D.TRANSPARENCY_ALPHA
	dm.vertex_color_use_as_albedo = true
	dm.billboard_mode = BaseMaterial3D.BILLBOARD_PARTICLES
	dm.albedo_texture = _soft_dot()
	# Unshaded: lit by the sky, thin red over grey reads as pink, not blood.
	dm.shading_mode = BaseMaterial3D.SHADING_MODE_UNSHADED
	dm.disable_receive_shadows = true
	quad.material = dm
	for i in POOL:
		var e := GPUParticles3D.new()
		e.amount = 70
		e.lifetime = 1.6
		e.one_shot = true
		e.explosiveness = 0.92
		e.emitting = false
		e.process_material = mat
		e.draw_pass_1 = quad
		e.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
		e.visibility_aabb = AABB(Vector3(-4, -4, -4), Vector3(8, 8, 8))
		add_child(e)
		_emitters.append(e)


## Mist at `p` blown along `dir` (any length; zero = all round), `amount` 0..2.
func puff(p: Vector3, dir: Vector3, amount := 1.0) -> void:
	GameSettings.ensure()
	if GameSettings.gore == GameSettings.GORE_OFF:
		return
	var e := _emitters[_next]
	_next = (_next + 1) % _emitters.size()
	var d := dir.normalized() if dir.length() > 0.01 else Vector3.UP
	e.global_transform = Transform3D(Basis.looking_at(d, Vector3.UP if absf(d.y) < 0.95 else Vector3.RIGHT), p)
	e.amount_ratio = clampf(amount * 0.5, 0.2, 1.0)
	e.restart()


static func _soft_dot() -> Texture2D:
	var img := Image.create(32, 32, false, Image.FORMAT_RGBA8)
	for y in 32:
		for x in 32:
			var r := Vector2(x - 15.5, y - 15.5).length() / 15.5
			var a := clampf(1.0 - r, 0.0, 1.0)
			img.set_pixel(x, y, Color(1, 1, 1, a * a))
	return ImageTexture.create_from_image(img)
