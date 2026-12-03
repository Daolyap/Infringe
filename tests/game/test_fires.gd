extends TestCase
## Cars burn and explode: a crash or blows set a wreck burning, it blows
## after a while, the blast throws people (on you), sets the next car going.


func _main() -> Main:
	Tuning.reload()
	Profile.enabled = false
	var main: Main = load("res://scenes/main.tscn").instantiate()
	world().add_child(main)
	await ticks(3)
	main.player.intent_source = func() -> Dictionary: return {}
	return main


func test_crash_burns_then_explodes_and_chains() -> void:
	var main := await _main()
	var fires := main.get_node("Fires") as Fires
	Tuning.set_value("fire.burn_s", 2.0)
	var at := TestRange.GORE_PAD + Vector3(0, 0, -8)
	var a := CityChunk.make_car(1)
	a.transform = Transform3D(Basis(), at + Vector3(0, 6, 0))
	main.world.add_child(a)
	var b := CityChunk.make_car(2)
	b.transform = Transform3D(Basis(), at + Vector3(4.5, 0.05, 0))
	main.world.add_child(b)
	var pad := (main.world as TestRange).get_node("GorePad") as GorePad
	main.player.global_position = at + Vector3(0, 0.1, 30)
	await ticks(2)
	a.freeze = false
	a.linear_velocity = Vector3(0, -30, 0)  # slammed into the ground
	var burned := false
	for i in 120:
		await ticks(1)
		if fires.burning() > 0:
			burned = true
			break
	check(burned, "the crash set it burning")
	# Someone standing beside it, wherever it came to rest.
	await ticks(30)
	var spot := a.global_position
	spot.y = at.y + 0.1
	var who := pad.spawn_person(Transform3D(Basis(), spot + Vector3(-2.5, 0, 0)))
	who.set_meta("role", "civilian")
	var kills0 := int(main.conscience.morality.counts.get("innocent_kill", 0))
	for i in 240:
		await ticks(1)
	check(a.get_node_or_null("Fire") != null and not a.is_in_group("cars"), "it exploded, a burning shell")
	check(not who.is_alive(), "the blast killed someone nearby")
	check(int(main.conscience.morality.counts.get("innocent_kill", 0)) > kills0, "on you")
	check(not b.is_in_group("cars") or fires.burning() > 0, "the next car caught (chain)")
	check(tree.get_nodes_in_group("blocks").size() >= int(Tuning.number("fire.panels", 5)), "panels torn off as blocks (%d)" % tree.get_nodes_in_group("blocks").size())
	check(Fires.car_box(b).size.length() > 3.0, "a car's box is found")
	Tuning.reload()


func test_police_vehicle_counts() -> void:
	var main := await _main()
	var fires := main.get_node("Fires") as Fires
	var acts: Array = []
	main.conscience.acted.connect(func(a: String, _p: Vector3) -> void: acts.append(a))
	var c := Traffic.make_cruiser()
	c.transform = Transform3D(Basis(), TestRange.GORE_PAD + Vector3(0, 0.05, -8))
	main.world.add_child(c)
	await ticks(2)
	c.freeze = false
	fires.hurt(c, 500.0)
	await ticks(3)
	check(acts.has("vehicle_kill"), "a police vehicle destroyed counts (%s)" % str(acts))


func _verts(c: RigidBody3D) -> Array:
	var out: Array = []
	for mi in c.get_node("Model").find_children("*", "MeshInstance3D", true, false):
		out.append((mi as MeshInstance3D).mesh)
	return out


## More voxel destruction: a blow dents the body where it lands and a hard
## one knocks bits of panel off; the other cars of the kind are untouched.
func test_a_blow_dents_the_car_and_knocks_panel_off() -> void:
	var main := await _main()
	var fires := main.get_node("Fires") as Fires
	var at := TestRange.GORE_PAD + Vector3(0, 0, -8)
	var a := Vehicles.make("hatch", 1)
	a.transform = Transform3D(Basis(), at + Vector3(0, 0.05, 0))
	main.world.add_child(a)
	var b := Vehicles.make("hatch", 1)
	b.transform = Transform3D(Basis(), at + Vector3(5, 0.05, 0))
	main.world.add_child(b)
	await ticks(2)
	var before := _verts(a)
	var shared := _verts(b)
	var blocks0 := tree.get_nodes_in_group("blocks").size()
	var box := Fires.car_box(a)
	var hit := a.global_transform * Vector3(box.end.x, 0.7, 0.0)  # the side of the car, door height
	var t0 := Time.get_ticks_usec()
	fires.hurt(a, 20.0, hit, -a.global_basis.x)
	note("a dent with chunks: %.1f ms on the main thread" % ((Time.get_ticks_usec() - t0) / 1000.0))
	await ticks(4)  # the dent is made on a worker and handed over within 2 frames
	var after := _verts(a)
	var changed := 0
	for i in after.size():
		if after[i] != before[i]:
			changed += 1
	check(changed > 0, "the body dented (%d meshes now its own)" % changed)
	var same := 0
	for i in shared.size():
		if _verts(b)[i] == shared[i]:
			same += 1
	check(same == shared.size(), "the other hatch is untouched")
	check(tree.get_nodes_in_group("blocks").size() > blocks0, "bits of panel came off")


## A slam craters the street and throws chunks of it; a building doesn't.
func test_a_slam_craters_the_ground() -> void:
	var main := await _main()
	var sd := main.get_node("StreetDamage") as StreetDamage
	var at := TestRange.GORE_PAD + Vector3(0, 0.1, -12)
	check(not sd.crater(at, 2.0, 5.0), "a soft landing leaves nothing")
	check(sd.crater(at, 2.0, 40.0), "a slam craters it")
	await ticks(2)
	check(sd.craters() == 1, "one crater")
	check(tree.get_nodes_in_group("street_chunks").size() >= 2, "chunks of the ground flew (%d)" % tree.get_nodes_in_group("street_chunks").size())
	sd.clear()
	await ticks(1)
	check(sd.craters() == 0, "clear takes them")
