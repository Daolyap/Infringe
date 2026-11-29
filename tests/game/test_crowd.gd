extends TestCase
## Civilians idle, then flee from violence; the dead and the far stay put.


func test_civilians_flee_from_a_killing() -> void:
	Tuning.reload()
	Tuning.set_value("crowd.cower_chance", 0.0)  # cowering has its own test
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
