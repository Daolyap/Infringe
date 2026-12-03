extends TestCase
## Heat vision cuts: held on a limb it severs it (damage builds up), it's
## blamed on you, and it overheats and locks.


func test_heat_vision_cuts_and_overheats() -> void:
	Tuning.reload()
	Profile.enabled = false
	Engine.time_scale = 1.0  # a hit pause left over from another test would slow the heat
	OS.set_environment("INF_RANGE", "1")
	var main: Main = load("res://scenes/main.tscn").instantiate()
	world().add_child(main)
	await ticks(3)
	var r := main.player
	var pad := (main.world as TestRange).get_node("GorePad") as GorePad
	var at := TestRange.GORE_PAD + Vector3(0, 0.1, -6)
	var who := pad.spawn_person(Transform3D(Basis(), at))
	who.set_meta("role", "civilian")
	await ticks(20)
	r.global_position = at + Vector3(0, 0, 8)
	r.rotation.y = 0.0
	var aim := who.segment_position("upperarm_l") if who.bodies.has("upperarm_l") else who.segment_position("torso_upper")
	var eye := r.camera.global_position
	r.head.rotation.x = atan2(aim.y - eye.y, Vector2(aim.x - eye.x, aim.z - eye.z).length())
	r.rotation.y = atan2(-(aim.x - eye.x), -(aim.z - eye.z))
	r.power = "laser"
	var it := {"primary": true}
	r.intent_source = func() -> Dictionary: return it
	var hv := r.get_node("HeatVision") as HeatVision
	var hits := {}
	who.hit_taken.connect(func(sg: String, e: float, _p: Vector3, _d: Vector3) -> void: hits[sg] = float(hits.get(sg, 0.0)) + e)
	for i in 150:
		# Track the arm like a player would (they move, and they fall).
		var seg := "upperarm_l" if who.bodies.has("upperarm_l") and not who.damage.severed.has("upperarm_l") else "torso_upper"
		var a2 := who.segment_position(seg)
		var e2 := r.camera.global_position
		r.rotation.y = atan2(-(a2.x - e2.x), -(a2.z - e2.z))
		r.head.rotation.x = atan2(a2.y - e2.y, Vector2(a2.x - e2.x, a2.z - e2.z).length())
		await ticks(1)
		if not who.damage.severed.is_empty() or not who.is_alive():
			break
	note("severed %s, alive %s, heat %.2f, hits %s, taken %s" % [str(who.damage.severed.keys()), who.is_alive(), hv.heat, str(hits), str(who.damage.taken)])
	check(not who.damage.severed.is_empty() or not who.is_alive(), "the beam cut them")
	for i in int(Tuning.number("laser.max_s", 4.0) * 60.0 * 2.0):
		await ticks(1)
		if hv.locked:
			break
	check(hv.locked, "held too long, it locks")
	it["primary"] = false
	await ticks(int(Tuning.number("laser.cool_s", 2.5) * 60.0) + 10)
	check(not hv.locked, "and cools")
