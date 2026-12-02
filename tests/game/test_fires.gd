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
	check(get_tree().get_nodes_in_group("blocks").size() >= int(Tuning.number("fire.panels", 5)), "panels torn off as blocks (%d)" % get_tree().get_nodes_in_group("blocks").size())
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
