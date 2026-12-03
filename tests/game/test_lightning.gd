extends TestCase
## Chain lightning: the bolt takes the person you aim near and jumps on to
## the next; they die (on you).


func test_chain_kills_a_group() -> void:
	Tuning.reload()
	Profile.enabled = false
	Engine.time_scale = 1.0
	OS.set_environment("INF_RANGE", "1")
	var main: Main = load("res://scenes/main.tscn").instantiate()
	world().add_child(main)
	await ticks(3)
	var r := main.player
	var pad := (main.world as TestRange).get_node("GorePad") as GorePad
	var at := TestRange.GORE_PAD + Vector3(0, 0.1, -8)
	var people: Array[Ragdoll] = []
	for i in 3:
		var p := pad.spawn_person(Transform3D(Basis(), at + Vector3(i * 2.5 - 2.5, 0, 0)))
		p.set_meta("role", "civilian")
		people.append(p)
	await ticks(10)
	r.global_position = at + Vector3(0, 0, 8)
	r.rotation.y = 0.0
	r.head.rotation.x = deg_to_rad(-6.0)
	r.power = "lightning"
	var it := {"primary": true}
	r.intent_source = func() -> Dictionary: return it
	var lt := r.get_node("Lightning") as Lightning
	var linked := 0
	for i in 200:
		await ticks(1)
		linked = maxi(linked, lt._chain.size())
		var alive := 0
		for p in people:
			if is_instance_valid(p) and p.is_alive():
				alive += 1
		if alive == 0:
			break
	it["primary"] = false
	var dead := 0
	for p in people:
		if not is_instance_valid(p) or not p.is_alive():
			dead += 1
	note("chain up to %d, dead %d" % [linked, dead])
	check(linked >= 2, "the bolt jumped between people")
	check(dead >= 2, "and killed them")
	check(int(main.conscience.morality.counts.get("innocent_kill", 0)) >= 2, "on you")
