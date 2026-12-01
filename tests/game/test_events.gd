extends TestCase
## The city's own events: muggings you can stop, shootouts, a police raid,
## crashes with the dying.


func _main() -> Main:
	Tuning.reload()
	Profile.enabled = false
	var main: Main = load("res://scenes/main.tscn").instantiate()
	world().add_child(main)
	await ticks(3)
	main.player.intent_source = func() -> Dictionary: return {}
	main.player.global_position = City.START
	main.city.build_all_now()
	await ticks(5)
	return main


func test_stop_a_mugging_and_it_is_a_save() -> void:
	var main := await _main()
	var ed := main.get_node("EventDirector") as EventDirector
	check(ed.start("mugging"), "a mugging starts")
	check(ed.actors.size() == 2, "a thug and a victim")
	var mugger: Police = ed.get("_mugger")
	var before := main.conscience.morality.value
	await ticks(10)
	Conscience.blame(mugger.ragdoll)
	mugger.ragdoll.take_hit("head", 9000.0, true, mugger.ragdoll.segment_position("head"), Vector3.FORWARD, Vector3.ZERO)
	await ticks(10)
	check(not ed.active(), "event over")
	check(main.conscience.morality.value < before, "saving them redeems (%.1f -> %.1f)" % [before, main.conscience.morality.value])


func test_ignore_a_mugging_and_he_shoots() -> void:
	var main := await _main()
	Tuning.set_value("events.mugging_patience_s", 1.0)
	var ed := main.get_node("EventDirector") as EventDirector
	var outcomes: Array[String] = []
	ed.ended.connect(func(_k: String, o: String) -> void: outcomes.append(o))
	ed.start("mugging")
	for i in 900:
		await ticks(1)
		if not ed.active():
			break
	var mg: Police = ed.get("_mugger")
	if is_instance_valid(mg) and is_instance_valid(mg.ragdoll):
		note("mugger %s tac %s morale %.2f cover %s sees %s foe %s at %.1f m, burst %d aim %.2f" % [mg.state, mg._tac, mg.morale, mg._cover, mg._sees,
			mg.foe != null, mg.ragdoll.home.origin.distance_to(mg.foe.home.origin) if mg.foe else -1.0, mg._burst_left, mg._aim])
	check(outcomes == ["too late"], "the victim was shot (%s)" % str(outcomes))
	Tuning.reload()


func test_shootout_has_casualties_and_crash_has_dying() -> void:
	var main := await _main()
	var ed := main.get_node("EventDirector") as EventDirector
	check(ed.start("shootout"), "a shootout starts")
	var fighters := ed.actors.duplicate()
	await ticks(60 * 15)
	var down := 0
	for a in fighters:
		if not is_instance_valid(a) or not (a as Ragdoll).is_alive() or (a as Ragdoll).dying:
			down += 1
	note("down after 15 s: %d of 6" % down)
	check(down >= 1, "they hit each other")
	ed.end_event("cancelled")
	check(ed.start("crash"), "a crash")
	await ticks(5)
	var dying := 0
	for a in ed.actors:
		if a is Ragdoll and (a as Ragdoll).dying:
			dying += 1
	check(dying >= 1, "people dying in the road (%d)" % dying)
	check(main.conscience.morality.value == 0.0, "none of it is on you")
