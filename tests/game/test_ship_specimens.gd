extends TestCase
## The ship's tanks (owner, 2026-12-02): a person, a dog, an unknown
## species, a dolphin, an octopus and a nuke. The nuke's panel takes 1337
## and ends it all (NukeEnding); anything else is refused.


func _main() -> Main:
	var main: Main = load("res://scenes/main.tscn").instantiate()
	world().add_child(main)
	main.player.intent_source = func() -> Dictionary: return {}
	return main


func test_exhibits_and_the_nuke() -> void:
	var main := _main()
	await ticks(3)
	var v := main.voyage
	v.board(true)
	await ticks(2)
	var ship := v.ship
	for kind: String in ["dog", "unknown", "dolphin", "octopus", "nuke"]:
		check(ship.specimens_node.get_node_or_null("Exhibit_" + kind) != null, "a %s floats in its tank" % kind)
	# At the panel: the prompt, then E opens it.
	main.player.global_position = ship.nuke_at()
	await ticks(2)
	check(ship.near_nuke(main.player.global_position), "standing at the arming panel")
	ship.nuke_pad.open()
	check(ship.nuke_pad.visible and main.player.input_locked, "the panel is open")
	for k in ["1", "2", "3", "4"]:
		ship.nuke_pad.press(k)
	check(tree.get_first_node_in_group("nuke_ending") == null, "a wrong code does nothing")
	check(ship.nuke_pad.visible, "and the panel stays open")
	var armed := [false]
	ship.nuke_pad.armed.connect(func() -> void: armed[0] = true)
	for k in ["1", "3", "3", "7"]:
		ship.nuke_pad.press(k)
	await ticks(2)
	check(armed[0], "1337 arms it")
	var e := tree.get_first_node_in_group("nuke_ending") as NukeEnding
	check(e != null, "the ending plays")
	var done := [false]
	if e:
		e.finished.connect(func() -> void: done[0] = true)
		await ticks(int(NukeEnding.T_END * 60.0) + 30)
	check(done[0], "it runs to the end (you die)")
	tree.paused = false
