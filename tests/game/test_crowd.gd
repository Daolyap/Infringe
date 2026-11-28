extends TestCase
## Civilians idle, then flee from violence; the dead and the far stay put.


func test_civilians_flee_from_a_killing() -> void:
	Tuning.reload()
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
