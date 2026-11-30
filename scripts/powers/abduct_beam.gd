class_name AbductBeam
extends Node3D
## Power 3, the ship's beam (PLAN D25: Destroy All Humans' signature verb).
## Hold LMB: a column of light comes down where you aim (it follows the aim
## with some weight) and lifts whatever stands in it: people (knocked limp,
## spinning slowly toward the axis), cars, debris, and street furniture it
## tears loose. What reaches `beam.harvest_h` above the ground is taken up:
## the living are abducted (an act the Conscience weighs, essence for the
## ship), corpses and things are harvested. Let go and everything in it
## drops, hard (impacts boosted). The beam runs on a charge that drains
## while it's on and refills when it's off. Numbers: "beam".

signal harvested(what: Object, alive: bool)

const COLOUR := Color(1.0, 0.3, 0.45)

var reaper: Reaper
var charge := 1.0
var on := false
var foot := Vector3.INF
var _beam: Beam
var _held: Dictionary = {}  # instance id -> Object (Ragdoll or RigidBody3D)
var _rip_t := 0.0
var _tick := 0
var _sound: AudioStreamPlayer3D


func _ready() -> void:
	reaper = get_parent() as Reaper
	_sound = AudioStreamPlayer3D.new()
	_sound.stream = Synth.beam()
	_sound.unit_size = 18.0
	_sound.max_db = 4.0
	_sound.bus = "Sfx" if AudioServer.get_bus_index("Sfx") != -1 else "Master"
	_sound.top_level = true
	add_child(_sound)


func _exit_tree() -> void:
	if _sound:
		_sound.stop()


func _physics_process(dt: float) -> void:
	var want := reaper.power == "beam" and bool(reaper.intent.get("primary", false)) and charge > 0.0 and not reaper.restrained
	if want:
		charge = maxf(0.0, charge - dt / maxf(Tuning.number("beam.max_s", 9.0), 0.5))
		_step(dt)
	else:
		charge = minf(1.0, charge + dt / maxf(Tuning.number("beam.recharge_s", 6.0), 0.5))
		if on:
			release()


## Where the beam should stand: the ground under the aim (up to beam.reach).
func aim_point() -> Vector3:
	var cam := reaper.camera
	var from := cam.global_position
	var dir := -cam.global_basis.z
	var q := PhysicsRayQueryParameters3D.create(from, from + dir * Tuning.number("beam.reach", 120.0), 1)
	q.exclude = [reaper.get_rid()]
	var hit := get_world_3d().direct_space_state.intersect_ray(q)
	if hit.is_empty():
		return Vector3.INF
	return hit["position"]


func _step(dt: float) -> void:
	var target := aim_point()
	if target == Vector3.INF and foot == Vector3.INF:
		return
	if not on:
		on = true
		foot = target
		_beam = Beam.make(reaper.get_parent(), foot, 140.0, Tuning.number("beam.radius", 3.5), COLOUR, 1.0)
		_beam.target = 1.3
		Sfx.at(self, "tk_push", foot, {"pitch": 0.35, "volume_db": 4.0})
		_sound.global_position = foot + Vector3.UP * 2.0
		_sound.volume_db = -30.0
		_sound.play()
	if target != Vector3.INF:
		foot = foot.move_toward(target, Tuning.number("beam.follow_mps", 14.0) * dt)
	_beam.global_position = foot
	# The column strains as it carries more: louder and a little higher.
	_sound.global_position = foot + Vector3.UP * 2.0
	_sound.volume_db = move_toward(_sound.volume_db, -8.0 + minf(_held.size(), 8) * 0.6, dt * 40.0)
	_sound.pitch_scale = 1.0 + minf(_held.size(), 10) * 0.025
	_tick += 1
	if _tick % 3 == 0:
		_gather()
	_lift(dt)
	_rip_t -= dt
	if _rip_t <= 0.0:
		_rip_t = 0.6
		_rip_props()


## Take in what stands in the column (a sphere query sliced up the beam).
func _gather() -> void:
	var r := Tuning.number("beam.radius", 3.5)
	var space := get_world_3d().direct_space_state
	var q := PhysicsShapeQueryParameters3D.new()
	var cyl := CylinderShape3D.new()
	cyl.radius = r
	cyl.height = Tuning.number("beam.harvest_h", 24.0) + 4.0
	q.shape = cyl
	q.transform = Transform3D(Basis(), foot + Vector3.UP * (cyl.height * 0.5 - 0.5))
	q.collision_mask = 1 | 2 | 4 | 64
	q.exclude = [reaper.get_rid()]
	var cap := int(Tuning.number("beam.max_items", 14))
	for h in space.intersect_shape(q, 64):
		if _held.size() >= cap:
			break
		var col: Object = h["collider"]
		if col is SegmentBody:
			var rd := (col as SegmentBody).ragdoll
			if _held.has(rd.get_instance_id()) or float(rd.get_meta("armour", 1.0)) < 1.0:
				continue  # a rival resists the beam until it's broken
			Conscience.blame(rd)
			rd.go_physical()
			rd.knock_out(2.0)
			rd.wake()
			_held[rd.get_instance_id()] = rd
		elif col is RigidBody3D:
			var rb := col as RigidBody3D
			if _held.has(rb.get_instance_id()) or rb.mass > Tuning.number("beam.max_kg", 3000.0):
				continue
			var building := rb.get_parent() as BenchBuilding
			if building:
				continue  # structure stays: the beam takes the loose, not the load-bearing
			rb.freeze = false
			rb.sleeping = false
			_held[rb.get_instance_id()] = rb


## Lift, pull toward the axis, spin slowly; take up what reaches the top.
func _lift(dt: float) -> void:
	var up_v := Tuning.number("beam.lift_mps", 6.5)
	var top := foot.y + Tuning.number("beam.harvest_h", 24.0)
	var blend := clampf(dt * 3.0, 0.0, 1.0)
	for id: int in _held.keys():
		var ov: Variant = _held[id]  # untyped: a freed entry must not be assigned to a typed var
		if not is_instance_valid(ov):
			_held.erase(id)
			continue
		var o: Object = ov
		var bodies: Array = []
		var centre := Vector3.ZERO
		if o is Ragdoll:
			var rd := o as Ragdoll
			for b: RigidBody3D in rd.bodies.values():
				if b.collision_layer != 0 and not b.freeze:
					bodies.append(b)
			centre = rd.segment_position("torso_upper")
			rd.wake()
		else:
			bodies = [o]
			centre = (o as RigidBody3D).global_position
		var off := Vector3(foot.x - centre.x, 0.0, foot.z - centre.z)
		var swirl := off.cross(Vector3.UP).normalized() * 1.2 if off.length() > 0.2 else Vector3.ZERO
		var want := Vector3.UP * up_v + off * 1.2 + swirl
		for b: RigidBody3D in bodies:
			b.linear_velocity = b.linear_velocity.lerp(want, blend)
			b.angular_velocity = b.angular_velocity.lerp(Vector3(0.3, 0.8, 0.2), blend * 0.3)
		if centre.y > top:
			_harvest(id, o)


func _harvest(id: int, o: Object) -> void:
	_held.erase(id)
	var alive := o is Ragdoll and (o as Ragdoll).is_alive()
	var at := (o as Ragdoll).segment_position("torso_upper") if o is Ragdoll else (o as Node3D).global_position
	var cs := get_tree().get_first_node_in_group("conscience") as Conscience
	if cs and o is Ragdoll:
		cs.abducted(o as Ragdoll, alive)
	var v := Voyage.of(get_tree())
	if v:
		v.essence += int(Tuning.number("beam.essence_alive", 6) if alive else Tuning.number("beam.essence", 2))
		v.save_soon()
	var flash := Beam.make(_beam.get_parent() if is_instance_valid(_beam) else get_parent(), at, 6.0, 1.2, Color(1.0, 0.85, 0.9), 1.0)
	flash.target = 3.0
	flash.life = 0.5
	Sfx.at(self, "tk_push", at, {"pitch": 1.7, "volume_db": -2.0})
	harvested.emit(o, alive)
	(o as Node).queue_free()


## The beam tears street furniture and trees out of the ground beneath it.
func _rip_props() -> void:
	var space := get_world_3d().direct_space_state
	var q := PhysicsShapeQueryParameters3D.new()
	var s := SphereShape3D.new()
	s.radius = Tuning.number("beam.radius", 3.5)
	q.shape = s
	q.transform = Transform3D(Basis(), foot + Vector3.UP)
	q.collision_mask = 1
	for h in space.intersect_shape(q, 16):
		if h["collider"] is PropBody:
			var rb := (h["collider"] as PropBody).rip(foot)
			if rb:
				_held[rb.get_instance_id()] = rb
			return


## Let go: everything falls, and lands hard.
func release() -> void:
	on = false
	for id: int in _held:
		var ov: Variant = _held[id]
		if not is_instance_valid(ov):
			continue
		var o: Object = ov
		if o is Ragdoll:
			(o as Ragdoll).boost_impacts(Tuning.number("strength.thrown_impact_k", 6.0), 5.0)
			(o as Ragdoll).knock_out(3.0)
	_held.clear()
	if is_instance_valid(_beam):
		_beam.fade(0.4)
	_beam = null
	foot = Vector3.INF
	if _sound:
		_sound.stop()


func held_count() -> int:
	return _held.size()
