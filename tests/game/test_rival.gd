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
	var rd := main.get_node("RivalDirector") as RivalDirector
	var r := rd.send()
	check(r != null and r.rival_kind == "carrion", "a rival comes (%s)" % (r.rival_kind if r else "none"))
	await ticks(30)
	var d0 := r.ragdoll.home.origin.distance_to(main.player.global_position)
	await ticks(120)
	var d1 := r.ragdoll.home.origin.distance_to(main.player.global_position)
	note("distance %.0f -> %.0f m" % [d0, d1])
	check(d1 < d0 - 10.0, "it comes at you")
	# Blows wear the pool down without tearing it apart.
	r.ragdoll.take_hit("torso_upper", 12000.0, true, r.ragdoll.segment_position("torso_upper"), Vector3.FORWARD, Vector3.ZERO)
	check(r.ragdoll.is_alive() and r.health < r.max_health and r.ragdoll.damage.destroyed.is_empty(), "armoured: hurt, not torn (%.0f)" % r.health)
	for i in 3:
		r.ragdoll.take_hit("torso_upper", 12000.0, true, r.ragdoll.segment_position("torso_upper"), Vector3.FORWARD, Vector3.ZERO)
	check(r.broken, "the pool spent: broken")
	r.ragdoll.take_hit("head", 12000.0, true, r.ragdoll.segment_position("head"), Vector3.FORWARD, Vector3.ZERO)
	await ticks(5)
	check(not r.ragdoll.is_alive(), "and now it dies")
	main.player.global_position = r.ragdoll.segment_position("torso_upper") + Vector3(1.0, 0, 0)
	main.player.global_position.y = City.START.y
	await ticks(3)
	check(rd.can_absorb(main.player), "standing over it, you can absorb it")
	it["use"] = true
	await ticks(int(Tuning.number("rival.absorb_s", 1.6) * 60.0) + 10)
	it["use"] = false
	check(main.voyage.absorbed.has("carrion"), "Carrion's power is yours")
	check(rd.available_kind() == "paragon", "it won't come again; the other might")
	Tuning.reload()
	Augments.reset()
