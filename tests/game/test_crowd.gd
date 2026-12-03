extends TestCase
## Civilians idle, then flee from violence; the dead and the far stay put.


func test_civilians_flee_from_a_killing() -> void:
	Tuning.reload()
	Tuning.set_value("crowd.cower_chance", 0.0)  # cowering has its own test
	for k in ["dive_chance", "stun_chance", "bold_chance", "kind_chance", "trip_per_s"]:
		Tuning.set_value("crowd." + k, 0.0)  # reactions too (test_reactions_vary): here, they run
	var w := world()
	var f := StaticBody3D.new()
	var cs := CollisionShape3D.new()
	var box := BoxShape3D.new()
	box.size = Vector3(300, 0.2, 300)
	cs.shape = box
	f.add_child(cs)
	f.position = Vector3(0, -0.1, 0)
	w.add_child(f)
	var crowd := Crowd.new()
	w.add_child(crowd)
	var near: Array[Civilian] = []
	for i in 4:
		var a := TAU * i / 4.0
		near.append(Civilian.spawn(w, Ragdoll.CIVILIANS[i], Transform3D(Basis(), Vector3(cos(a), 0, sin(a)) * 6.0)))
	var far_one := Civilian.spawn(w, Ragdoll.CIVILIANS[4], Transform3D(Basis(), Vector3(120, 0, 0)))
	var victim := Ragdoll.spawn(w, Ragdoll.CIVILIANS[5], Transform3D.IDENTITY)
	await ticks(60)
	var start: Array[float] = []
	for c in near:
		start.append(c.ragdoll.segment_position("torso_lower").length())
	victim.take_hit("head", 12000.0, true, victim.segment_position("head"), Vector3.BACK, Vector3.ZERO)
	await ticks(240)
	for i in near.size():
		var now := near[i].ragdoll.segment_position("torso_lower").length()
		note("%s %.1f -> %.1f m" % [near[i].ragdoll.variant, start[i], now])
		check(near[i].state == "panic", "%s panicked" % near[i].ragdoll.variant)
		check(now > start[i] + 8.0, "%s ran away" % near[i].ragdoll.variant)
		check(near[i].ragdoll.segment_position("head").y > 1.2, "%s is still on their feet" % near[i].ragdoll.variant)
	check(far_one.state == "calm", "someone 120 m away didn't notice")


func test_some_cower_and_the_hurt_limp() -> void:
	Tuning.reload()
	Tuning.set_value("crowd.cower_chance", 1.0)
	Tuning.set_value("crowd.dive_chance", 0.0)  # close by, they'd otherwise dive
	Tuning.set_value("crowd.stun_chance", 0.0)
	var w := world()
	var f := StaticBody3D.new()
	var cs := CollisionShape3D.new()
	var box := BoxShape3D.new()
	box.size = Vector3(300, 0.2, 300)
	cs.shape = box
	f.add_child(cs)
	f.position = Vector3(0, -0.1, 0)
	w.add_child(f)
	var crowd := Crowd.new()
	w.add_child(crowd)
	var scared := Civilian.spawn(w, Ragdoll.CIVILIANS[0], Transform3D(Basis(), Vector3(5, 0, 0)))
	var hurt := Civilian.spawn(w, Ragdoll.CIVILIANS[1], Transform3D(Basis(), Vector3(-5, 0, 0)))
	await ticks(30)
	hurt.hurt()
	Tuning.set_value("crowd.cower_chance", 0.0)
	crowd.alarm(Vector3(0, 0, 0), 30.0)  # hurt one hears first? both hear; only `scared` can cower
	Tuning.set_value("crowd.cower_chance", 1.0)
	scared.cowering = 0.0
	scared.state = "calm"
	scared.alarm(Vector3.ZERO, 0.0)
	check(scared.cowering > 0.0, "a scared civilian cowers first")
	var p0 := scared.ragdoll.segment_position("torso_lower")
	await ticks(60)
	check(scared.ragdoll.segment_position("torso_lower").distance_to(p0) < 1.0, "and stays put while cowering")
	await ticks(int(Tuning.number("crowd.cower_max_s", 5.0) * 60.0) + 120)
	check(scared.ragdoll.segment_position("torso_lower").distance_to(p0) > 4.0, "then runs")
	check(hurt.injured and hurt._run_speed <= Tuning.number("crowd.injured_speed", 2.3) + 0.01, "the hurt one limps (%.1f m/s)" % hurt._run_speed)
	Tuning.reload()


func test_calm_people_walk_the_pavement_not_the_road() -> void:
	Tuning.reload()
	var main: Main = load("res://scenes/main.tscn").instantiate()
	world().add_child(main)
	await ticks(3)
	main.player.intent_source = func() -> Dictionary: return {}
	main.player.global_position = City.START
	main.city.build_all_now()
	await ticks(60)
	var start := {}
	for c in main.get_tree().get_nodes_in_group("civilians"):
		start[c] = (c as Civilian).ragdoll.home.origin
	# Judge only people who stayed calm throughout: anyone startled (a car, an
	# event) may have run into the road and still be walking back.
	var startled := {}
	var busy := {}  # standing talking or window shopping (City life): not walkers
	for sec in 12:
		await ticks(60)
		for c: Variant in start:
			if is_instance_valid(c) and (c as Civilian).state != "calm":
				startled[c] = true
			if is_instance_valid(c) and (c as Civilian).activity != "":
				busy[c] = true
	var moved := 0
	var in_road := 0
	var judged := 0
	for cv: Variant in start:  # untyped: a freed key must not be assigned to a typed var
		if not is_instance_valid(cv):
			continue
		var c := cv as Civilian
		if not is_instance_valid(c.ragdoll) or c.state != "calm" or startled.has(c) or busy.has(c):
			continue
		var p := c.ragdoll.home.origin
		judged += 1
		if p.distance_to(start[c]) > 3.0:
			moved += 1
		var lx := fposmod(p.x, CityGen.CHUNK)
		var lz := fposmod(p.z, CityGen.CHUNK)
		var r := CityGen.ROAD * 0.5 - 0.3
		if lx < r or lx > CityGen.CHUNK - r or lz < r or lz > CityGen.CHUNK - r:
			in_road += 1
	note("%d of %d (never startled, not busy: %d busy) walked; %d in the road" % [moved, judged, busy.size(), in_road])
	check(judged == 0 or moved >= judged / 2, "people walk about")
	check(in_road == 0, "nobody strolls into the road")


## Reactions vary: of a crowd alarmed by the same thing, not everyone just
## runs: some dive, freeze, cower, shout or kneel.
func test_reactions_vary() -> void:
	Tuning.reload()
	var main: Main = load("res://scenes/main.tscn").instantiate()
	world().add_child(main)
	await ticks(3)
	main.player.intent_source = func() -> Dictionary: return {}
	main.player.global_position = City.START
	main.city.build_all_now()
	await ticks(3)
	var seen := {}
	var crowd: Array[Civilian] = []
	var prng := RandomNumberGenerator.new()
	prng.seed = 3
	for i in 30:
		var p := City.START + Vector3(prng.randf_range(-12, 12), 0.05, prng.randf_range(-12, 12))
		crowd.append(Civilian.spawn(main.city, Ragdoll.random_civilian(prng), Transform3D(Basis(), p)))
	await ticks(5)
	for c in crowd:
		c.bold = c.bold or prng.randf() < 0.15
		c.alarm(City.START + Vector3(prng.randf_range(-16, 16), 0, prng.randf_range(-16, 16)), 0.0)
		var what := c.reaction if c.reaction != "" else ("cower" if c.cowering > 0.0 else "run")
		seen[what] = int(seen.get(what, 0)) + 1
	note(str(seen))
	check(seen.size() >= 3, "at least three kinds of reaction (%s)" % str(seen))
