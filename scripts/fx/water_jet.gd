class_name WaterJet
extends Node3D
## A broken hydrant gushes: a column of water spraying up and falling back
## (GPU particles, gravity), a hiss (Synth.rain, pitched up), for
## `props.hydrant_s` seconds, then it sputters out and frees itself.

var _life := 0.0
var _p: GPUParticles3D
var _sound: AudioStreamPlayer3D


static func spawn(parent: Node, at: Vector3) -> WaterJet:
	var j := WaterJet.new()
	j.name = "WaterJet"
	j.position = at  # parents (chunks) sit at the origin
	parent.add_child(j)
	return j


func _ready() -> void:
	_life = Tuning.number("props.hydrant_s", 25.0)
	_p = GPUParticles3D.new()
	_p.amount = 900
	_p.lifetime = 1.6
	_p.local_coords = false
	_p.visibility_aabb = AABB(Vector3(-8, -2, -8), Vector3(16, 18, 16))
	var pm := ParticleProcessMaterial.new()
	pm.direction = Vector3.UP
	pm.spread = 11.0
	pm.initial_velocity_min = 10.0
	pm.initial_velocity_max = 14.0
	pm.gravity = Vector3(0, -9.8, 0)
	pm.scale_min = 0.07
	pm.scale_max = 0.2
	pm.collision_mode = ParticleProcessMaterial.COLLISION_RIGID
	pm.collision_bounce = 0.1
	pm.collision_friction = 0.8
	var g := Gradient.new()
	g.colors = PackedColorArray([Color(0.85, 0.92, 1.0, 0.45), Color(0.75, 0.85, 0.95, 0.15)])
	var gt := GradientTexture1D.new()
	gt.gradient = g
	pm.color_ramp = gt
	_p.process_material = pm
	var q := QuadMesh.new()
	q.size = Vector2(0.5, 0.8)
	var m := StandardMaterial3D.new()
	m.shading_mode = BaseMaterial3D.SHADING_MODE_UNSHADED
	m.billboard_mode = BaseMaterial3D.BILLBOARD_PARTICLES
	m.vertex_color_use_as_albedo = true
	m.transparency = BaseMaterial3D.TRANSPARENCY_ALPHA
	var rg := Gradient.new()
	rg.colors = PackedColorArray([Color(1, 1, 1, 1), Color(1, 1, 1, 0)])
	var rt := GradientTexture2D.new()
	rt.gradient = rg
	rt.fill = GradientTexture2D.FILL_RADIAL
	rt.fill_from = Vector2(0.5, 0.5)
	rt.fill_to = Vector2(0.5, 0.0)
	m.albedo_texture = rt
	q.material = m
	_p.draw_pass_1 = q
	_p.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
	_p.position = Vector3(0, 0.4, 0)
	add_child(_p)
	_sound = AudioStreamPlayer3D.new()
	_sound.stream = Synth.rain()
	_sound.pitch_scale = 1.6
	_sound.unit_size = 10.0
	_sound.volume_db = -4.0
	_sound.bus = "Sfx" if AudioServer.get_bus_index("Sfx") != -1 else "Master"
	_sound.position = Vector3(0, 0.6, 0)
	add_child(_sound)
	_sound.play()


func _process(dt: float) -> void:
	_life -= dt
	# Sputtering out over the last few seconds.
	var k := clampf(_life / 4.0, 0.0, 1.0)
	_p.amount_ratio = k
	_sound.volume_db = -4.0 + linear_to_db(maxf(k, 0.001))
	if _life <= -2.0:
		queue_free()


func _exit_tree() -> void:
	if _sound:
		_sound.stop()
