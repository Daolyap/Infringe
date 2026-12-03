class_name SprayPower
extends Node3D
## A held-button cone power (fire, radiation, poison; frost predates it):
## hold LMB while `reaper.power == power_id` and a stream leaves your hand;
## every 3rd tick a cone of spheres along the view doses the people in it
## (`_dose_person`) and the cars (`_dose_car`). It runs on a charge like heat
## vision (`<section>.max_s` to lock, `cool_s` to recover). Subclasses set
## the look in `_style()` and the effects; numbers live in their tuning
## section (`reach`, `cone_r`, `max_s`, `cool_s`).

var reaper: Reaper
var power_id := ""
var section := ""
var heat := 0.0
var locked := false
var on := false
var dose: Dictionary = {}  # ragdoll id -> seconds in the cone
var _stream: GPUParticles3D
var _sound: AudioStreamPlayer3D
var _tick := 0
var _seen_cars: Dictionary = {}

## Look: particle colours (start, end), speed, spread (deg), size, additive,
## gravity, the loop sound and its pitch.
var colour_a := Color(1, 1, 1, 0.3)
var colour_b := Color(1, 1, 1, 0.0)
var speed := 16.0
var spread := 12.0
var size := 0.5
var additive := false
var gravity := Vector3(0, -1, 0)
var sound: AudioStream
var sound_pitch := 1.0


func _style() -> void:
	pass


func _dose_person(_r: Ragdoll, _seconds: float, _step: float) -> void:
	pass


func _dose_car(_car: RigidBody3D, _step: float) -> void:
	pass


func k(name: String, fallback: float) -> float:
	return Tuning.number(section + "." + name, fallback)


func _ready() -> void:
	reaper = get_parent() as Reaper
	_style()
	_stream = GPUParticles3D.new()
	_stream.amount = 180
	_stream.lifetime = 0.8
	_stream.local_coords = false
	_stream.emitting = false
	_stream.visibility_aabb = AABB(Vector3(-20, -20, -20), Vector3(40, 40, 40))
	var pm := ParticleProcessMaterial.new()
	pm.direction = Vector3(0, 0, -1)
	pm.spread = spread
	pm.initial_velocity_min = speed * 0.75
	pm.initial_velocity_max = speed
	pm.gravity = gravity
	pm.damping_min = 4.0
	pm.damping_max = 8.0
	pm.scale_min = size * 0.6
	pm.scale_max = size
	var curve := Curve.new()
	curve.add_point(Vector2(0, 0.35))
	curve.add_point(Vector2(1, 1.8))
	var ct := CurveTexture.new()
	ct.curve = curve
	pm.scale_curve = ct
	var g := Gradient.new()
	g.colors = PackedColorArray([colour_a, colour_b])
	var gt := GradientTexture1D.new()
	gt.gradient = g
	pm.color_ramp = gt
	_stream.process_material = pm
	var q := QuadMesh.new()
	q.size = Vector2(0.6, 0.6)
	var m := StandardMaterial3D.new()
	m.shading_mode = BaseMaterial3D.SHADING_MODE_UNSHADED
	m.billboard_mode = BaseMaterial3D.BILLBOARD_PARTICLES
	m.vertex_color_use_as_albedo = true
	m.transparency = BaseMaterial3D.TRANSPARENCY_ALPHA
	if additive:
		m.blend_mode = BaseMaterial3D.BLEND_MODE_ADD
	var rg := Gradient.new()
	rg.colors = PackedColorArray([Color(1, 1, 1, 1), Color(1, 1, 1, 0)])
	var rt := GradientTexture2D.new()
	rt.gradient = rg
	rt.fill = GradientTexture2D.FILL_RADIAL
	rt.fill_from = Vector2(0.5, 0.5)
	rt.fill_to = Vector2(0.5, 0.0)
	m.albedo_texture = rt
	q.material = m
	_stream.draw_pass_1 = q
	_stream.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
	add_child(_stream)
	_sound = AudioStreamPlayer3D.new()
	_sound.stream = sound if sound else Synth.rain()
	_sound.pitch_scale = sound_pitch
	_sound.unit_size = 8.0
	_sound.volume_db = -3.0
	_sound.bus = "Sfx" if AudioServer.get_bus_index("Sfx") != -1 else "Master"
	add_child(_sound)


func _exit_tree() -> void:
	if _sound:
		_sound.stop()


func _physics_process(dt: float) -> void:
	var want := reaper.power == power_id and bool(reaper.intent.get("primary", false)) and not locked and not reaper.restrained
	if want:
		heat = minf(1.0, heat + dt / maxf(k("max_s", 5.0), 0.1))
		if heat >= 1.0:
			locked = true
		_spray(dt)
	else:
		heat = maxf(0.0, heat - dt / maxf(k("cool_s", 2.5), 0.1))
		if locked and heat <= 0.0:
			locked = false
		if on:
			on = false
			_stream.emitting = false
			_sound.stop()


func _spray(dt: float) -> void:
	var cam := reaper.camera
	var dir := -cam.global_basis.z
	_stream.global_transform = Transform3D(cam.global_basis, cam.global_position + dir * 1.4 + cam.global_basis.y * -0.45 + cam.global_basis.x * 0.35)
	if not on:
		on = true
		_stream.emitting = true
		_sound.play()
	_sound.global_position = cam.global_position + dir * 2.0
	_tick += 1
	if _tick % 3 != 0:
		return
	var step := dt * 3.0
	var space := get_world_3d().direct_space_state
	var q := PhysicsShapeQueryParameters3D.new()
	var sp := SphereShape3D.new()
	q.shape = sp
	q.collision_mask = 1 | 2
	var reach := k("reach", 12.0)
	var seen := {}
	_seen_cars.clear()
	var own: Array[RID] = [reaper.get_rid()]
	q.exclude = own
	for i in 5:
		var d := reach * (i + 1) / 5.0
		sp.radius = lerpf(0.6, k("cone_r", 2.6), float(i) / 4.0)
		q.transform = Transform3D(Basis(), cam.global_position + dir * d)
		for h in space.intersect_shape(q, 24):
			var col: Object = h["collider"]
			if col is SegmentBody:
				var sb := col as SegmentBody
				if seen.has(sb.ragdoll):
					continue
				seen[sb.ragdoll] = true
				var id := sb.ragdoll.get_instance_id()
				dose[id] = float(dose.get(id, 0.0)) + step
				Conscience.blame(sb.ragdoll)
				_dose_person(sb.ragdoll, float(dose[id]), step)
			elif col is RigidBody3D and (col as Node).is_in_group("cars") and not _seen_cars.has(col):
				_seen_cars[col] = true
				_dose_car(col as RigidBody3D, step)
	var cs := get_tree().get_first_node_in_group("conscience") as Conscience
	if cs:
		cs.violence(cam.global_position + dir * reach * 0.5, reach * 0.6, 1.0)
