class_name Frost
extends Node3D
## Power 5, frost (M6). Hold LMB: a cone of freezing mist from your hands.
## Anyone held in it for `frost.freeze_s` freezes solid: they die (on you)
## and become an ice statue in the pose they were in (IceStatue), which
## topples like the rigid thing it now is. Hit a statue hard (a punch, a
## throw, a fall, telekinesis) and it shatters into frozen chunks.
## It runs on a charge like heat vision. A rival resists it. "frost" tuning.

const COLOUR := Color(0.75, 0.9, 1.0)

var reaper: Reaper
var heat := 0.0
var locked := false
var on := false
var _dose: Dictionary = {}  # ragdoll id -> seconds in the cone
var _mist: GPUParticles3D
var _sound: AudioStreamPlayer3D
var _tick := 0


func _ready() -> void:
	reaper = get_parent() as Reaper
	_mist = GPUParticles3D.new()
	_mist.amount = 150
	_mist.lifetime = 0.7
	_mist.local_coords = false
	_mist.emitting = false
	_mist.visibility_aabb = AABB(Vector3(-15, -15, -15), Vector3(30, 30, 30))
	var pm := ParticleProcessMaterial.new()
	pm.direction = Vector3(0, 0, -1)
	pm.spread = 14.0
	pm.initial_velocity_min = 14.0
	pm.initial_velocity_max = 20.0
	pm.gravity = Vector3(0, -1.0, 0)
	pm.damping_min = 6.0
	pm.damping_max = 10.0
	pm.scale_min = 0.3
	pm.scale_max = 0.6
	var curve := Curve.new()
	curve.add_point(Vector2(0, 0.3))
	curve.add_point(Vector2(1, 1.6))
	var ct := CurveTexture.new()
	ct.curve = curve
	pm.scale_curve = ct
	var g := Gradient.new()
	g.colors = PackedColorArray([Color(0.9, 0.97, 1.0, 0.22), Color(0.75, 0.88, 1.0, 0.0)])
	var gt := GradientTexture1D.new()
	gt.gradient = g
	pm.color_ramp = gt
	_mist.process_material = pm
	var q := QuadMesh.new()
	q.size = Vector2(0.6, 0.6)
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
	_mist.draw_pass_1 = q
	_mist.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
	add_child(_mist)
	_sound = AudioStreamPlayer3D.new()
	_sound.stream = Synth.rain()
	_sound.pitch_scale = 2.2
	_sound.unit_size = 8.0
	_sound.volume_db = -2.0
	_sound.bus = "Sfx" if AudioServer.get_bus_index("Sfx") != -1 else "Master"
	add_child(_sound)


func _exit_tree() -> void:
	if _sound:
		_sound.stop()


func _physics_process(dt: float) -> void:
	var want := reaper.power == "frost" and bool(reaper.intent.get("primary", false)) and not locked and not reaper.restrained
	if want:
		heat = minf(1.0, heat + dt / maxf(Tuning.number("frost.max_s", 5.0), 0.1))
		if heat >= 1.0:
			locked = true
		_spray(dt)
	else:
		heat = maxf(0.0, heat - dt / maxf(Tuning.number("frost.cool_s", 2.5), 0.1))
		if locked and heat <= 0.0:
			locked = false
		if on:
			on = false
			_mist.emitting = false
			_sound.stop()


func _spray(dt: float) -> void:
	var cam := reaper.camera
	var dir := -cam.global_basis.z
	# From your hand (low and to the right), not the middle of your view.
	_mist.global_transform = Transform3D(cam.global_basis, cam.global_position + dir * 1.4 + cam.global_basis.y * -0.45 + cam.global_basis.x * 0.35)
	if not on:
		on = true
		_mist.emitting = true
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
	q.collision_mask = 2
	var reach := Tuning.number("frost.reach", 12.0)
	var seen := {}
	for i in 5:
		var d := reach * (i + 1) / 5.0
		sp.radius = lerpf(0.6, Tuning.number("frost.cone_r", 2.6), float(i) / 4.0)
		q.transform = Transform3D(Basis(), cam.global_position + dir * d)
		for h in space.intersect_shape(q, 16):
			var sb := h["collider"] as SegmentBody
			if sb == null or seen.has(sb.ragdoll) or not sb.ragdoll.is_alive():
				continue
			if float(sb.ragdoll.get_meta("armour", 1.0)) < 1.0:
				continue  # a rival shrugs it off
			seen[sb.ragdoll] = true
			var id := sb.ragdoll.get_instance_id()
			_dose[id] = float(_dose.get(id, 0.0)) + step
			Conscience.blame(sb.ragdoll)
			sb.ragdoll.knock_out(0.5)  # numb, stiffening
			if float(_dose[id]) >= Tuning.number("frost.freeze_s", 0.9):
				_dose.erase(id)
				IceStatue.make(sb.ragdoll)
