extends TestCase
## A takedown from start to rank: the seed places the gang, killing them
## wins, the HUD tracks it; going down in a rampage ends it with a result.


func _main() -> Main:
	Tuning.reload()
	Profile.enabled = false
	OS.set_environment("INF_RANGE", "1")
	var main: Main = load("res://scenes/main.tscn").instantiate()
	tree.root.add_child(main)
	_worlds.append(main)
	main.player.intent_source = func() -> Dictionary: return {}
	return main


func test_takedown_win() -> void:
	var main := _main()
	await ticks(5)
	var s := main.scenario.start("takedown", 1234)
	check(main.scenario.gang.size() == s.targets, "gang of %d spawned" % s.targets)
	var first := main.scenario.site
	check(first != Vector3.INF, "a site was picked")
	await ticks(2)
	check(main.hud.objective.begins_with("TAKEDOWN"), "HUD line: %s" % main.hud.objective)
	check(main.hud.marker != Vector3.INF, "marker on the gang")
	for g in main.scenario.gang:
		Conscience.blame(g.ragdoll)
		g.ragdoll.take_hit("head", 12000.0, true, g.ragdoll.segment_position("head"), Vector3.BACK, Vector3.ZERO)
	await ticks(5)
	check(s.state == "won", "all down: won (%s, %d left)" % [s.state, s.remaining()])
	note(main.scenario.result_text().replace("\n", " | "))
	check(main.scenario.result_text().contains("RANK"), "a rank was shown")
	check(not main.scenario.result_text().contains("NEW BEST"), "tests don't touch the profile")
	check(main.hud.objective == "", "HUD line cleared")
	# Same seed, same site.
	var s2 := main.scenario.start("takedown", 1234)
	check(main.scenario.site.distance_to(first) < 0.01 and s2.targets == s.targets, "seeded")
	Engine.time_scale = 1.0


func test_rampage_ends_when_down() -> void:
	var main := _main()
	await ticks(5)
	var s := main.scenario.start("rampage", 7)
	check(main.conscience.heat.stars() >= 1, "starts with heat")
	main.player.take_damage(10000.0, Vector3.ZERO)
	await ticks(3)
	check(s.state == "over", "down ends it (%s)" % s.state)
	check(main.scenario.result_text() != "", "result shown")


func test_ship_terminal_starts_a_seeded_assignment() -> void:
	var main := _main()
	await ticks(3)
	var v := main.voyage
	v.board(true)
	await ticks(2)
	check(v.aboard and main.player.restrained, "aboard, restrained")
	check(not main.city.visible and not main.city.streaming, "the city sleeps")
	v.terminal.open()
	check(v.terminal.visible and main.player.input_locked, "terminal open, movement locked")
	v.terminal.select("takedown")
	v.terminal.get("_seed").text = "4242"
	v.terminal._accept_pressed()
	check(not v.terminal.visible and not main.player.input_locked, "accepted: terminal closed")
	check(str(v.pending.get("id", "")) == "takedown", "the pad is armed for it")
	v.descend(str(v.pending["id"]), int(v.pending["seed"]), true)
	await ticks(3)
	check(not v.aboard and main.city.visible and not main.player.restrained, "down in the city")
	check(main.scenario.running() and main.scenario.current.seed_value == 4242, "takedown with the typed seed")
	main.scenario.abandon()
	check(not main.scenario.running() and main.scenario.gang.is_empty(), "abandoned and cleaned up")
	tree.paused = false


## The terminal is a pane over the holo-table: the view glides in to frame
## it, clicks land on the UI where the pane is, and closing hands the
## player's eyes back.
func test_terminal_is_a_pane_on_the_table() -> void:
	var main := _main()
	await ticks(3)
	var v := main.voyage
	v.board(true)
	await ticks(2)
	var t := v.terminal
	t.open()
	check(t.diegetic, "diegetic in the ink look")
	await ticks(45)
	var cam := main.get_viewport().get_camera_3d()
	check(cam != main.player.camera, "the terminal's camera frames the pane")
	var mid := t.pane_point(main.get_viewport().get_visible_rect().size * 0.5)
	near(mid.x, t.get("_sub").size.x * 0.5, 4.0, "the view's centre is the UI's centre (x)")
	near(mid.y, t.get("_sub").size.y * 0.5, 4.0, "the view's centre is the UI's centre (y)")
	t.close()
	await ticks(45)
	check(main.get_viewport().get_camera_3d() == main.player.camera, "eyes handed back")
	tree.paused = false


## Specimen: the marked person, held, is beamed up after the lock time;
## killed, the assignment fails.
func test_specimen_abducted_when_held() -> void:
	var main := _main()
	await ticks(3)
	main.player.global_position = City.START
	main.city.build_all_now()
	await ticks(2)
	Tuning.set_value("assign.specimen_lock_s", 0.5)
	main.scenario.start("specimen", 21)
	var sp := main.scenario.specimen
	check(is_instance_valid(sp) and sp.ragdoll.is_alive(), "a specimen walks the street")
	await ticks(5)
	check(main.hud.marker != Vector3.INF, "marked")
	var st := main.player.get_node("Strength") as Strength
	main.player.power = "strength"
	st.held = sp.ragdoll.bodies["torso_upper"]
	sp.ragdoll.go_physical()
	sp.ragdoll.knock_out(5.0)
	check(main.scenario.specimen_held(), "held")
	await ticks(50)
	check(main.scenario.current.state == "won", "abducted: won (%s, lock %.2f)" % [main.scenario.current.state, main.scenario.lock])
	check(not is_instance_valid(sp) or sp.is_queued_for_deletion() or not is_instance_valid(sp.ragdoll), "gone up the beam")
	Tuning.reload()


func test_specimen_killed_fails() -> void:
	var main := _main()
	await ticks(3)
	main.player.global_position = City.START
	main.city.build_all_now()
	await ticks(2)
	main.scenario.start("specimen", 22)
	var sp := main.scenario.specimen
	Conscience.blame(sp.ragdoll)
	sp.ragdoll.take_hit("head", 20000.0, true, sp.ragdoll.segment_position("head"), Vector3.FORWARD, Vector3.ZERO)
	await ticks(5)
	check(main.scenario.current.state == "failed", "dead specimen: failed (%s)" % main.scenario.current.state)


## Panic: people who break and run count, once each.
func test_panic_counts_people_who_run() -> void:
	var main := _main()
	await ticks(3)
	main.player.global_position = City.START
	main.city.build_all_now()
	await ticks(2)
	main.scenario.start("panic", 4)
	var prng := RandomNumberGenerator.new()
	prng.seed = 8
	var people: Array[Civilian] = []
	for i in 4:
		people.append(Civilian.spawn(main.city, Ragdoll.random_civilian(prng), Transform3D(Basis(), City.START + Vector3(i * 2.0 - 3.0, 0.05, -6))))
	await ticks(3)
	for c in people:
		c.alarm(City.START, 0.0)
	for c in people:
		c.state = "calm"
		c.alarm(City.START, 0.0)  # a second scare doesn't count twice
	await ticks(2)
	check(int(main.scenario.current.counts.get("terrify", 0)) == 4, "four terrified (%d)" % int(main.scenario.current.counts.get("terrify", 0)))
