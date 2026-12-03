extends TestCase
## M1 bench pieces: the test ragdoll holds together; the building stands
## frozen and collapses from the ground floor up.


func _ground(w: Node3D) -> void:
	var g := StaticBody3D.new()
	var cs := CollisionShape3D.new()
	var box := BoxShape3D.new()
	box.size = Vector3(400, 1, 400)
	cs.shape = box
	g.add_child(cs)
	g.position.y = -0.5
	w.add_child(g)


func test_ragdoll_mass_and_holds_together() -> void:
	var w := world()
	_ground(w)
	var r := BenchRagdoll.build(Transform3D(Basis.from_euler(Vector3(0.8, 0, 0.3)), Vector3(0, 6, 0)))
	w.add_child(r)
	var bodies: Array = r.get_meta("bodies")
	var kg := 0.0
	for b: RigidBody3D in bodies:
		kg += b.mass
	near(kg, 75.0, 0.5, "mass kg")
	check(bodies.size() == 11, "11 segments")
	await ticks(240)
	var pelvis: RigidBody3D = bodies[0]
	var head: RigidBody3D = bodies[2]
	var gap := pelvis.global_position.distance_to(head.global_position)
	note("pelvis-head %.2f m" % gap)
	check(gap < 1.0, "joints hold (no stretching apart)")
	var top := 0.0
	for b: RigidBody3D in bodies:
		check(b.global_position.y > -0.2, "%s above ground" % b.name)
		top = maxf(top, b.linear_velocity.length())
	check(top < 3.0, "came to rest without exploding (%.2f m/s)" % top)


func test_building_stands_frozen_then_collapses() -> void:
	var w := world()
	_ground(w)
	var lod := PhysicsLod.new()
	w.add_child(lod)
	var b := BenchBuilding.new()
	w.add_child(b)
	await ticks(30)
	note("%d pieces" % b.piece_count())
	check(b.piece_count() > 300, "a real building's worth of pieces")
	check(int(Performance.get_monitor(Performance.PHYSICS_3D_ACTIVE_OBJECTS)) < 5, "standing building costs no simulation")
	var top_y := 0.0
	for p in b.pieces:
		top_y = maxf(top_y, p.global_position.y)
	b.demolish_ground_floor()
	check(b.loose_count() == b.piece_count(), "losing the ground floor frees everything above (%d of %d)" % [b.loose_count(), b.piece_count()])
	await ticks(300)
	var top_after := 0.0
	for p in b.pieces:
		if is_instance_valid(p):
			top_after = maxf(top_after, p.global_position.y)
	note("top %.1f m -> %.1f m, %d pieces left" % [top_y, top_after, b.piece_count()])
	check(top_after < top_y * 0.6, "it came down")


func test_partial_damage_keeps_the_rest_standing() -> void:
	var w := world()
	_ground(w)
	var b := BenchBuilding.new()
	w.add_child(b)
	await ticks(5)
	# One corner column on the top storey: only it and what it alone holds fall.
	var target: RigidBody3D
	for p in b.pieces:
		if p.get_meta("kind") == "column" and p.get_meta("storey") == b.storeys - 1:
			target = p
			break
	b.break_loose(target)
	note("loose %d of %d" % [b.loose_count(), b.piece_count()])
	check(b.loose_count() < 10, "local damage stays local")


func test_no_floating_on_hidden_interior_columns() -> void:
	# The owner smashed a building's whole visible ground floor (walls and
	# outer columns) and it floated on the interior columns he couldn't see.
	var w := world()
	_ground(w)
	var lod := PhysicsLod.new()
	w.add_child(lod)
	var b := BenchBuilding.new()
	w.add_child(b)
	await ticks(30)
	var outer: Array[RigidBody3D] = []
	for p in b.pieces:
		if int(p.get_meta("storey")) != 0 or p.get_meta("kind") == "slab":
			continue
		var lp := p.position
		var edge := lp.x < 0.3 or lp.z < 0.3 or lp.x > b.bays.x * BenchBuilding.BAY - 0.3 or lp.z > b.bays.y * BenchBuilding.BAY - 0.3
		if p.get_meta("kind") == "wall" or edge:
			outer.append(p)
	for p in outer:
		b.shatter(p)
	b.call("_cascade")
	note("smashed %d outer ground-floor pieces; loose now %d of %d" % [outer.size(), b.loose_count(), b.piece_count()])
	check(b.loose_count() > b.piece_count() * 0.8, "the storey gives way and what's above falls")
	# A small hole in one wall does not bring it down.
	var b2 := BenchBuilding.new()
	w.add_child(b2)
	b2.position = Vector3(60, 0, 0)
	await ticks(30)
	for p in b2.pieces:
		if int(p.get_meta("storey")) == 0 and p.get_meta("kind") == "wall":
			b2.shatter(p)
			break
	b2.call("_cascade")
	check(b2.loose_count() < 10, "one panel gone: it stands (%d loose)" % b2.loose_count())
