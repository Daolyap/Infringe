extends TestCase
## A rival super: comes for you, shrugs off blows until its pool is spent,
## breaks, dies like anyone, and its power can be absorbed for good.


func test_rival_breaks_dies_and_is_absorbed() -> void:
	Tuning.reload()
	Profile.enabled = false
	var main: Main = load("res://scenes/main.tscn").instantiate()
	world().add_child(main)
	await ticks(3)
	var it := {"use": false}
	main.player.intent_source = func() -> Dictionary: return it
	main.player.global_position = City.START
	main.city.build_all_now()
	await ticks(3)
	Tuning.set_value("rival.health_j", 30000.0)
	# No traffic: a body landing on a passing car roof rides away (fine in play, noise here).
	Tuning.set_value("traffic.cars", 0)
	main.city.traffic.clear()
	var rd := main.get_node("RivalDirector") as RivalDirector
	var r := rd.send()
	check(r != null and r.rival_kind == "carrion", "a rival comes (%s)" % (r.rival_kind if r else "none"))
	var log: Array = []
	r.ragdoll.armoured_hit.connect(func(sg: String, e: float, _p: Vector3) -> void: log.append("%s %.0f" % [sg, e]))
	r.ragdoll.died.connect(func() -> void: log.append("DIED"))
	await ticks(30)
	var d0 := r.ragdoll.home.origin.distance_to(main.player.global_position)
	var closest := d0
	for i in 240:
		await ticks(1)
		closest = minf(closest, r.ragdoll.home.origin.distance_to(main.player.global_position))
	note("distance %.0f -> closest %.0f m; before the test's blows: %s" % [d0, closest, str(log)])
	check(closest < d0 - 12.0, "it comes at you")
	# Blows wear the pool down without tearing it apart.
	r.ragdoll.take_hit("torso_upper", 12000.0, true, r.ragdoll.segment_position("torso_upper"), Vector3.FORWARD, Vector3.ZERO)
	check(r.ragdoll.is_alive() and r.health < r.max_health and r.ragdoll.damage.destroyed.is_empty(), "armoured: hurt, not torn (%.0f)" % r.health)
	for i in 3:
		r.ragdoll.take_hit("torso_upper", 12000.0, true, r.ragdoll.segment_position("torso_upper"), Vector3.FORWARD, Vector3.ZERO)
	check(r.broken, "the pool spent: broken")
	r.ragdoll.take_hit("head", 12000.0, true, r.ragdoll.segment_position("head"), Vector3.FORWARD, Vector3.ZERO)
	await ticks(5)
	check(not r.ragdoll.is_alive(), "and now it dies")
	await ticks(150)  # let the body come to rest
	# It has been beating you meanwhile: back on your feet, standing still.
	if main.player.down:
		main.player.revive()
	main.player.velocity = Vector3.ZERO
	# Beside it wherever it came to rest, in a clear spot (not inside the car
	# or the wall it fell against, or the capsule is shoved out every tick).
	var torso := r.ragdoll.segment_position("torso_upper")
	var space := main.player.get_world_3d().direct_space_state
	var spot := torso + Vector3(0.8, 0.2, 0)
	for k in 12:
		var a := TAU * k / 12.0
		var c := torso + Vector3(cos(a) * 1.6, 0.2, sin(a) * 1.6)
		if Civilian.spot_is_clear(space, c + Vector3.DOWN * 1.2):
			spot = c
			break
	main.player.global_position = spot
	await ticks(3)
	check(rd.can_absorb(main.player), "standing over it, you can absorb it")
	it["use"] = true
	var trace := []
	for i in int(Tuning.number("rival.absorb_s", 1.6) * 60.0) + 40:
		# Stay beside it (a body on a car roof or a ledge is a poor footing).
		main.player.global_position = spot
		main.player.velocity = Vector3.ZERO
		await ticks(1)
		if i % 20 == 0:
			trace.append("%.2f/%s/%s/%.1f" % [rd.absorb_progress(), rd.can_absorb(main.player), main.player.down, main.player.global_position.distance_to(r.ragdoll.segment_position("torso_upper"))])
	note("absorb trace " + str(trace))
	it["use"] = false
	check(main.voyage.absorbed.has("carrion"), "Carrion's power is yours")
	check(rd.tier_of("carrion") == 1, "the next Carrion is a tier up")
	main.voyage.rival_beaten.erase("carrion")
	main.voyage.absorbed.erase("carrion")
	var r2 := rd.send() if not is_instance_valid(rd.active) or not rd.active.ragdoll.is_alive() else null
	if r2:
		note("next: %s" % r2.title())
	Tuning.reload()
	Augments.reset()


## They keep coming: a kind you've absorbed returns a tier higher.
func test_rivals_return_a_tier_higher() -> void:
	Tuning.reload()
	var r0 := Rival.spawn_rival(world(), Vector3(0, 0.1, 0), "carrion", 0)
	var r2 := Rival.spawn_rival(world(), Vector3(6, 0.1, 0), "carrion", 2)
	await ticks(2)
	check(r2.max_health > r0.max_health * 1.9, "tier II is much tougher (%.0f vs %.0f)" % [r2.max_health, r0.max_health])
	check(r2.title().ends_with("III"), "and named for it (%s)" % r2.title())
