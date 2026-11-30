extends SceneTree
## Smoke test: boots the real main scene under a (virtual) display, adds the
## dev menu like the autoload would, drives the Reaper through walk, sprint,
## hop, charged leap and slam with scripted intents, exercises every dev menu
## entry, opens the overlays, and fails on any problem.

var _fails: PackedStringArray = []


func _initialize() -> void:
	Profile.enabled = false  # never touch a real profile
	_run.call_deferred()


func _check(cond: bool, msg: String) -> void:
	print(("ok   " if cond else "FAIL ") + msg)
	if not cond:
		_fails.append(msg)


func _frames(n: int) -> void:
	for i in n:
		await physics_frame


func _run() -> void:
	print("renderer=%s adapter=%s" % [RenderingServer.get_current_rendering_driver_name(), RenderingServer.get_video_adapter_name()])
	# The Debug autoload is loaded under --script too; add one only if it isn't.
	var dm := root.get_node_or_null(^"Debug") as DebugMenu
	if dm == null:
		dm = DebugMenu.new()
		dm.name = "Debug"
		root.add_child(dm)
	var main: Main = load("res://scenes/main.tscn").instantiate()
	root.add_child(main)
	await _frames(10)
	# The game wakes aboard the ship (PLAN D25).
	var voy := main.voyage
	_check(voy.aboard and main.player.restrained, "wakes aboard the ship")
	_check(voy.ship.visible and voy.ship.specimens.size() > 0, "the bridge and its tanks (%d specimens)" % voy.ship.specimens.size())
	voy.terminal.open()
	await _frames(5)
	_check(voy.terminal.visible, "assignment terminal opens")
	voy.terminal.close()
	voy.accept("harvest")
	_check(not voy.pending.is_empty(), "assignment accepted")
	voy.descend("", -1, true)
	await _frames(10)
	_check(not voy.aboard and main.city.visible, "descends to the city")
	var r := main.player
	var it := {"move": Vector2.ZERO, "look": Vector2.ZERO, "jump": false, "sprint": false, "crouch": false}
	r.intent_source = func() -> Dictionary: return it
	var start := r.global_position
	it["move"] = Vector2(0, 1)
	await _frames(60)
	_check(r.global_position.distance_to(start) > 4.0, "walks (%.1f m in 1 s)" % r.global_position.distance_to(start))
	it["sprint"] = true
	await _frames(60)
	it["move"] = Vector2.ZERO
	it["sprint"] = false
	await _frames(20)
	it["jump"] = true
	await _frames(2)
	it["jump"] = false
	await _frames(5)
	_check(not r.is_on_floor(), "hops")
	await _frames(60)
	it["crouch"] = true
	await _frames(55)
	it["jump"] = true
	await _frames(1)
	it["jump"] = false
	it["crouch"] = false
	var top := 0.0
	for i in 240:
		await _frames(1)
		top = maxf(top, r.global_position.y)
	_check(top > 10.0, "charged leap (apex %.1f m)" % top)
	var slams := [0]
	r.slammed.connect(func(_s: float) -> void: slams[0] += 1)
	r.global_position.y = 25.0
	await _frames(15)
	it["crouch"] = true
	await _frames(90)
	it["crouch"] = false
	_check(slams[0] == 1, "slams")
	await _frames(10)
	_check(r.global_position.y > -0.2 and r.is_on_floor(), "standing on the ground after the slam (y %.2f)" % r.global_position.y)
	# Overlays.
	main.perf.visible = true
	await _frames(15)
	var c := main.perf.counts()
	_check(int(c["draw_calls"]) > 0, "perf overlay counts draws (%d)" % int(c["draw_calls"]))
	# Every debug menu row (lean by design: each is needed for testing).
	var n := 0
	for row: Dictionary in dm.rows():
		print("debug row: %s > %s" % [row["section"], row["label"]])
		match row["kind"]:
			"button":
				(row["fn"] as Callable).call()
			"toggle":
				var v := bool((row["get"] as Callable).call())
				(row["set"] as Callable).call(not v)
				await process_frame
				(row["set"] as Callable).call(v)
			"pick":
				var opts: Variant = row["options"]
				if opts is Callable:
					opts = (opts as Callable).call()
				for i in (opts as Array).size():
					(row["fn"] as Callable).call(i)
		n += 1
		await _frames(2)
	_check(n >= 2, "debug menu rows exercised (%d)" % n)
	dm.set_open(true)
	await _frames(5)
	_check(dm.is_open(), "debug menu opens")
	dm.set_open(false)
	Engine.time_scale = 1.0
	await _frames(5)
	print("\nsmoke: %s" % ("PASSED" if _fails.is_empty() else "FAILED: " + ", ".join(_fails)))
	quit(0 if _fails.is_empty() else 1)
