extends TestCase
## A takedown from start to rank: the seed places the gang, killing them
## wins, the HUD tracks it; going down in a rampage ends it with a result.


func _main() -> Main:
	Tuning.reload()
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
		g.ragdoll.take_hit("head", 12000.0, true, g.ragdoll.segment_position("head"), Vector3.BACK, Vector3.ZERO)
	await ticks(5)
	check(s.state == "won", "all down: won (%s, %d left)" % [s.state, s.remaining()])
	note(main.scenario.result_text().replace("\n", " | "))
	check(main.scenario.result_text().contains("RANK"), "a rank was shown")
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
