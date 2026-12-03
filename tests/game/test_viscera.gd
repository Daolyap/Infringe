extends TestCase
## Guts spill from opened torsos and hang, physically, from the wound.

var _w: Node3D
var _guts: Viscera


func _setup() -> void:
	Tuning.reload()
	_w = world()
	var f := StaticBody3D.new()
	var cs := CollisionShape3D.new()
	var box := BoxShape3D.new()
	box.size = Vector3(40, 0.2, 40)
	cs.shape = box
	f.add_child(cs)
	f.position = Vector3(0, -0.1, 0)
	_w.add_child(f)
	var lod := PhysicsLod.new()
	_w.add_child(lod)
	_guts = Viscera.new()
	_w.add_child(_guts)


func _ropes() -> int:
	var n := 0
	for c in _guts.get_children():
		if c.name.begins_with("Guts"):
			n += 1
	return n


func test_chest_burst_spills_guts_from_the_belly() -> void:
	await _setup()
	var r := Ragdoll.spawn(_w, Ragdoll.DEFAULT_VARIANT, Transform3D.IDENTITY)
	await ticks(10)
	r.take_hit("torso_upper", 30000.0, true, r.segment_position("torso_upper"), Vector3.BACK, Vector3.ZERO)
	await ticks(5)
	check(_ropes() == 2, "two ropes of gut (%d)" % _ropes())
	await ticks(180)
	# They hang and lie on the ground rather than flying apart.
	for c in _guts.get_children():
		for b in c.get_children():
			if b is RigidBody3D:
				check((b as RigidBody3D).global_position.y > -0.1, "gut above the floor (%.2f)" % (b as RigidBody3D).global_position.y)
				check((b as RigidBody3D).global_position.length() < 12.0, "gut stays near the body")


func test_torn_in_half_hangs_guts_from_both_halves() -> void:
	await _setup()
	var r := Ragdoll.spawn(_w, Ragdoll.DEFAULT_VARIANT, Transform3D.IDENTITY)
	await ticks(10)
	r.sever("torso_upper")
	await ticks(5)
	check(_ropes() == 3, "ropes from both halves (%d)" % _ropes())


func test_gut_punch_opens_the_belly_once() -> void:
	await _setup()
	var r := Ragdoll.spawn(_w, Ragdoll.DEFAULT_VARIANT, Transform3D.IDENTITY)
	await ticks(10)
	r.take_hit("torso_lower", 5000.0, true, r.segment_position("torso_lower"), Vector3.BACK, Vector3.ZERO)
	r.take_hit("torso_lower", 5000.0, true, r.segment_position("torso_lower"), Vector3.BACK, Vector3.ZERO)
	await ticks(5)
	check(_ropes() == 1, "one rope from one opened belly (%d)" % _ropes())
