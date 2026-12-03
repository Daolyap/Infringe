class_name Voxels
extends Node3D
## Voxel debris (owner, 2026-12-02: "voxelesque physics? performative but
## physically impressive"): bursts of small cubes in the colour of what broke
## (facade, brick, glass, car paint, ice, asphalt) that fly, tumble, bounce
## off the street and the buildings and lie there a while before shrinking
## away. All on the GPU: a pool of one-shot GPUParticles3D emitters (`POOL`)
## colliding with a height field that follows the camera, so a collapse
## throws thousands of cubes for the cost of a few draws. The rigid rubble
## (Rubble) stays for the pieces you can kick about; this is the spray.
## `burst(at, extent, col, n, push, size)`. "voxels" tuning. Group "voxels".

const POOL := 14

var _emitters: Array[GPUParticles3D] = []
var _mats: Array[ParticleProcessMaterial] = []
var _next := 0
var _field: GPUParticlesCollisionHeightField3D
var _rng := RandomNumberGenerator.new()


func _ready() -> void:
	add_to_group("voxels")
	_rng.seed = 909
	var cube := BoxMesh.new()
	cube.size = Vector3.ONE
	var m := StandardMaterial3D.new()
	m.vertex_color_use_as_albedo = true
	m.roughness = 0.9
	cube.material = m
	var shrink := Curve.new()
	shrink.add_point(Vector2(0.0, 1.0))
	shrink.add_point(Vector2(0.8, 1.0))
	shrink.add_point(Vector2(1.0, 0.0))
	var st := CurveTexture.new()
	st.curve = shrink
	for i in POOL:
		var p := GPUParticles3D.new()
		p.one_shot = true
		p.emitting = false
		p.amount = int(Tuning.number("voxels.max_per_burst", 160))
		p.lifetime = Tuning.number("voxels.life_s", 7.0)
		p.explosiveness = 0.95
		p.local_coords = false
		p.visibility_aabb = AABB(Vector3(-30, -10, -30), Vector3(60, 40, 60))
		p.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
		var pm := ParticleProcessMaterial.new()
		pm.emission_shape = ParticleProcessMaterial.EMISSION_SHAPE_BOX
		pm.emission_box_extents = Vector3.ONE
		pm.direction = Vector3.UP
		pm.spread = 60.0
		pm.initial_velocity_min = 2.0
		pm.initial_velocity_max = 7.0
		pm.gravity = Vector3(0, -9.8, 0)
		pm.angular_velocity_min = -540.0
		pm.angular_velocity_max = 540.0
		pm.particle_flag_rotate_y = true
		pm.scale_min = 0.6
		pm.scale_max = 1.5
		pm.scale_curve = st
		pm.hue_variation_min = -0.02
		pm.hue_variation_max = 0.02
		pm.collision_mode = ParticleProcessMaterial.COLLISION_RIGID
		pm.collision_friction = 0.55
		pm.collision_bounce = 0.25
		pm.collision_use_scale = true
		p.process_material = pm
		p.draw_pass_1 = cube
		p.collision_base_size = 0.2
		add_child(p)
		_emitters.append(p)
		_mats.append(pm)
	# What they land on: the street, roofs, rubble, round the camera.
	_field = GPUParticlesCollisionHeightField3D.new()
	_field.size = Vector3(96, 80, 96)
	_field.resolution = GPUParticlesCollisionHeightField3D.RESOLUTION_256
	_field.update_mode = GPUParticlesCollisionHeightField3D.UPDATE_MODE_WHEN_MOVED
	_field.follow_camera_enabled = true
	add_child(_field)


## Cubes of `col` from a box of half-size `extent` round `at`, thrown along
## `push` (and up). `size` the cube edge (m). Far away, fewer.
func burst(at: Vector3, extent: Vector3, col: Color, n: int, push: Vector3, size := 0.18) -> void:
	if Tuning.number("voxels.enabled", 1.0) < 0.5:
		return
	var cam := get_viewport().get_camera_3d()
	if cam:
		var d := cam.global_position.distance_to(at)
		if d > Tuning.number("voxels.far_m", 120.0):
			return
		if d > 50.0:
			n = n / 2
	n = clampi(n, 4, int(Tuning.number("voxels.max_per_burst", 160)))
	var i := _next
	_next = (_next + 1) % POOL
	var p := _emitters[i]
	var pm := _mats[i]
	p.emitting = false
	p.restart()
	p.amount_ratio = float(n) / float(p.amount)
	p.global_position = at
	pm.emission_box_extents = extent.max(Vector3.ONE * 0.05)
	var dir := (push.normalized() + Vector3.UP * 0.8).normalized() if push.length() > 0.1 else Vector3.UP
	pm.direction = dir
	var sp := push.length()
	pm.initial_velocity_min = 1.5 + sp * 0.2
	pm.initial_velocity_max = 4.0 + sp * 0.6
	pm.color = col
	pm.scale_min = size * 0.55
	pm.scale_max = size * 1.6
	p.emitting = true


func clear() -> void:
	for p in _emitters:
		p.emitting = false
		p.restart()
		p.emitting = false
