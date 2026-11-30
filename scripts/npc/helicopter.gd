class_name Helicopter
extends RigidBody3D
## The police helicopter (alert MARTIAL and up, Dispatch): it circles you
## `heli.orbit_m` out and `heli.altitude_m` up, nose toward you, banking into
## its turns, a searchlight on you (bright at night), and a marksman in the
## door taking aimed shots. It flies as a frozen kinematic body; anything
## that unfreezes it (a punch, a grab, telekinesis, the beam, a ram) brings
## it down: the rotor winds down, it tumbles, and where it hits the ground
## the crew is thrown out dead (blamed on you) in a cloud of dust.
## When the alert drops it flies off. Numbers: "heli".

var state := "flying"  ## flying, leaving, falling, wrecked
var _rotor: Node3D
var _tail_rotor: Node3D
var _light: SpotLight3D
var _cone_mat: ShaderMaterial
var _sound: AudioStreamPlayer3D
var _vel := Vector3.ZERO
var _angle := 0.0
var _fire_t := 2.0
var _rpm := 1.0
var _fall_t := 0.0
var _rng := RandomNumberGenerator.new()


static func spawn(parent: Node, at: Vector3) -> Helicopter:
	var h := Helicopter.new()
	h.name = "Helicopter"
	# Placed BEFORE it enters the tree: a frozen kinematic body added at the
	# origin and then moved counts as moving there in one step, and anything
	# standing near the origin rides that "platform" (the Reaper left at
	# 9,000 m/s). Parents (City, the world) sit at the origin.
	h.position = at
	parent.add_child(h)
	return h


func _ready() -> void:
	add_to_group("helicopters")
	add_to_group("cars")  # a crashed helicopter burns and blows like a car
	set_meta("police_vehicle", true)
	add_to_group("siren_car")  # carries the siren's position like a cruiser
	_rng.seed = get_instance_id()
	mass = 2400.0
	freeze_mode = RigidBody3D.FREEZE_MODE_KINEMATIC
	freeze = true
	contact_monitor = true
	max_contacts_reported = 4
	_build()


func _build() -> void:
	var body := StandardMaterial3D.new()
	body.albedo_color = Color(0.08, 0.1, 0.18)
	body.metallic = 0.5
	body.roughness = 0.35
	var white := StandardMaterial3D.new()
	white.albedo_color = Color(0.8, 0.82, 0.85)
	white.roughness = 0.4
	var glass := StandardMaterial3D.new()
	glass.albedo_color = Color(0.1, 0.14, 0.18)
	glass.metallic = 0.6
	glass.roughness = 0.05
	var dark := StandardMaterial3D.new()
	dark.albedo_color = Color(0.05, 0.05, 0.05)
	# [size, position, material, collides]
	var parts := [[Vector3(1.8, 1.7, 4.2), Vector3(0, 0, 0), body, true],
		[Vector3(1.6, 1.2, 1.3), Vector3(0, 0.1, -2.5), glass, true],
		[Vector3(1.82, 0.35, 4.0), Vector3(0, -0.45, 0.1), white, false],
		[Vector3(0.45, 0.5, 4.6), Vector3(0, 0.3, 4.3), body, true],
		[Vector3(0.12, 1.4, 0.8), Vector3(0, 0.9, 6.4), body, false],
		[Vector3(0.12, 0.1, 3.4), Vector3(-0.75, -1.25, -0.2), dark, false],
		[Vector3(0.12, 0.1, 3.4), Vector3(0.75, -1.25, -0.2), dark, false],
		[Vector3(0.4, 0.4, 0.5), Vector3(0, 1.05, -0.2), dark, false]]
	for p: Array in parts:
		var mi := MeshInstance3D.new()
		var bm := BoxMesh.new()
		bm.size = p[0]
		mi.mesh = bm
		mi.material_override = p[2]
		mi.position = p[1]
		add_child(mi)
		if p[3]:
			var cs := CollisionShape3D.new()
			var box := BoxShape3D.new()
			box.size = p[0]
			cs.shape = box
			cs.position = p[1]
			add_child(cs)
	_rotor = Node3D.new()
	_rotor.position = Vector3(0, 1.35, -0.2)
	add_child(_rotor)
	for i in 2:
		var blade := MeshInstance3D.new()
		var bb := BoxMesh.new()
		bb.size = Vector3(10.5, 0.05, 0.32)
		blade.mesh = bb
		blade.material_override = dark
		blade.rotation.y = i * PI * 0.5
		_rotor.add_child(blade)
	_tail_rotor = Node3D.new()
	_tail_rotor.position = Vector3(0.12, 0.9, 6.5)
	add_child(_tail_rotor)
	var tb := MeshInstance3D.new()
	var tbm := BoxMesh.new()
	tbm.size = Vector3(0.04, 1.5, 0.15)
	tb.mesh = tbm
	tb.material_override = dark
	_tail_rotor.add_child(tb)
	_light = SpotLight3D.new()
	_light.position = Vector3(0, -1.0, -2.2)
	_light.spot_range = 90.0
	_light.spot_angle = 11.0
	_light.light_color = Color(1.0, 0.97, 0.9)
	_light.shadow_enabled = false
	add_child(_light)
	# The beam you see in the air: a faint additive cone along the light.
	var cone := CylinderMesh.new()
	cone.top_radius = 0.25
	cone.bottom_radius = 5.0
	cone.height = 30.0  # stops short of you: from inside, a cone is a tunnel
	cone.cap_top = false
	cone.cap_bottom = false
	cone.radial_segments = 24
	_cone_mat = ShaderMaterial.new()
	_cone_mat.shader = preload("res://shaders/beam.gdshader")
	_cone_mat.set_shader_parameter("colour", Color(0.55, 0.55, 0.5))
	_cone_mat.set_shader_parameter("flow", 0.0)
	var cm := MeshInstance3D.new()
	cm.mesh = cone
	cm.material_override = _cone_mat
	cm.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
	cm.transform = Transform3D(Basis(Vector3.RIGHT, -PI * 0.5), Vector3(0, 0, -15.0))
	_light.add_child(cm)
	_sound = AudioStreamPlayer3D.new()
	_sound.stream = Synth.rotor()
	_sound.unit_size = 40.0
	_sound.max_db = 3.0
	_sound.volume_db = -4.0
	_sound.bus = "Sfx" if AudioServer.get_bus_index("Sfx") != -1 else "Master"
	add_child(_sound)
	_sound.play()


func _exit_tree() -> void:
	if _sound:
		_sound.stop()


## Fly off (the alert dropped).
func leave() -> void:
	if state == "flying":
		state = "leaving"


func _player() -> Node3D:
	return get_tree().get_first_node_in_group("player") as Node3D


func _physics_process(dt: float) -> void:
	_rotor.rotate_y(dt * 28.0 * _rpm)
	_tail_rotor.rotate_x(dt * 40.0 * _rpm)
	if state == "wrecked" or state == "falling":
		_light.visible = false
	if state == "wrecked":
		_rpm = move_toward(_rpm, 0.0, dt * 0.5)
		_sound.volume_db = move_toward(_sound.volume_db, -60.0, dt * 20.0)
		return
	if (state == "flying" or state == "leaving") and not freeze:
		_shot_down()
	if state == "falling":
		_fall(dt)
		return
	var pl := _player()
	if pl == null:
		return
	var here := global_position
	var target: Vector3
	if state == "leaving":
		var away := here - pl.global_position
		away.y = 0.0
		target = here + away.normalized() * 60.0 + Vector3.UP * 20.0
		if here.distance_to(pl.global_position) > Tuning.number("heli.leave_m", 260.0):
			queue_free()
			return
	else:
		# Circle the player, slowly, at a fixed radius and height.
		_angle += dt * Tuning.number("heli.orbit_dps", 9.0) * PI / 180.0
		var r := Tuning.number("heli.orbit_m", 42.0)
		target = pl.global_position + Vector3(cos(_angle) * r, Tuning.number("heli.altitude_m", 32.0), sin(_angle) * r)
	var want := (target - here).limit_length(Tuning.number("heli.speed", 22.0))
	_vel = _vel.lerp(want, clampf(dt * 0.8, 0.0, 1.0))
	var np := here + _vel * dt
	# Nose toward you (or away, leaving), banking with the sideways drift.
	var look := (pl.global_position - np) if state == "flying" else _vel
	look.y = 0.0
	var yaw := atan2(look.x, look.z) + PI if look.length() > 0.1 else rotation.y
	var b := Basis(Vector3.UP, yaw)
	var side := _vel.dot(b.x)
	var fwd := _vel.dot(-b.z)
	b = b * Basis(Vector3.FORWARD, clampf(side * 0.02, -0.35, 0.35)) * Basis(Vector3.RIGHT, clampf(-fwd * 0.015, -0.25, 0.25))
	global_transform = Transform3D(b.orthonormalized(), np)
	# The searchlight follows you; bright at night.
	_light.light_energy = lerpf(0.6, 6.0, Daylight.night)
	_cone_mat.set_shader_parameter("intensity", 0.3 * Daylight.night)
	if state == "flying":
		_light.look_at(pl.global_position, Vector3.UP)
		_fire_t -= dt
		if _fire_t <= 0.0:
			_fire_t = Tuning.number("heli.fire_every_s", 1.6) * _rng.randf_range(0.8, 1.2)
			_fire(pl)


## The marksman in the door: an aimed shot, hitscan, at you.
func _fire(pl: Node3D) -> void:
	var muzzle := global_transform * Vector3(0.95, -0.3, -0.8)
	var aim := pl.global_position + Vector3.UP * _rng.randf_range(0.6, 1.5)
	var dir := (aim - muzzle).normalized()
	var spread := deg_to_rad(Tuning.number("heli.spread_deg", 1.4)) + (pl.get("velocity") as Vector3).length() * 0.004 if pl.get("velocity") is Vector3 else 0.0
	var side := dir.cross(Vector3.UP).normalized()
	var up := side.cross(dir).normalized()
	var a := _rng.randf() * TAU
	dir = (dir + (side * cos(a) + up * sin(a)) * tan(spread * sqrt(_rng.randf()))).normalized()
	var end := muzzle + dir * 200.0
	var q := PhysicsRayQueryParameters3D.create(muzzle, end, 1)
	q.exclude = [get_rid()]
	var hit := get_world_3d().direct_space_state.intersect_ray(q)
	if not hit.is_empty():
		end = hit["position"]
		if hit["collider"] == pl and pl.has_method("take_damage"):
			pl.call("take_damage", Tuning.number("heli.damage", 14.0), muzzle)
	var tr := get_tree().get_first_node_in_group("tracers") as Tracers
	if tr:
		tr.shot(muzzle, end)
	Sfx.at(self, "rifle_shot", muzzle)


## Something unfroze it: it's going down.
func _shot_down() -> void:
	state = "falling"
	_fall_t = 0.0
	remove_from_group("siren_car")
	gravity_scale = 1.0
	linear_velocity = _vel
	angular_velocity = Vector3(_rng.randf_range(-0.6, 0.6), _rng.randf_range(2.0, 3.5), _rng.randf_range(-0.6, 0.6))
	var lod := get_tree().get_first_node_in_group("physics_lod") as PhysicsLod
	if lod:
		var one: Array[RigidBody3D] = [self]
		lod.track("car", self, one, true)
	var cs := get_tree().get_first_node_in_group("conscience") as Conscience
	if cs:
		cs.violence(global_position, 30.0, 12.0)  # whatever it lands on is on you
	Sfx.at(self, "impact_heavy", global_position)


func _fall(dt: float) -> void:
	_fall_t += dt
	_rpm = move_toward(_rpm, 0.2, dt * 0.4)
	# A spinning tail: torque about the up axis while it drops.
	apply_torque(Vector3.UP * mass * 4.0)
	var hit_ground := get_contact_count() > 0 and _fall_t > 0.3
	if hit_ground or _fall_t > 12.0:
		_crash()


## Down: dust, the crew thrown out dead, a wreck left in the street.
func _crash() -> void:
	state = "wrecked"
	var at := global_position
	var dust := get_tree().get_first_node_in_group("dust") as Dust
	if dust:
		dust.plume(at, 14.0)
	Sfx.at(self, "impact_heavy", at, {"volume_db": 6.0})
	Sfx.at(self, "car_hit", at, {"volume_db": 4.0})
	var reaper := _player() as Reaper
	if reaper:
		reaper.add_shake(clampf(0.4 - at.distance_to(reaper.global_position) / 120.0, 0.0, 0.3))
	_throw_crew.call_deferred(at)


func _throw_crew(at: Vector3) -> void:
	var parent := get_tree().get_first_node_in_group("city") as Node
	if parent == null:
		parent = get_parent()
	for i in 2:
		var p := at + global_transform.basis.x * (2.2 if i == 0 else -2.2) + Vector3.UP * 0.6
		var cop := Police.spawn_officer(parent, Transform3D(Basis(), p), _rng, "police")
		cop.passive = true
		var r := cop.ragdoll
		Conscience.blame(r)
		r.go_physical()
		r.take_hit("torso_upper", 9000.0, true, r.segment_position("torso_upper"), Vector3.UP, Vector3.UP * 300.0)
