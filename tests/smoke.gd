extends SceneTree
## Smoke test: boots the real main scene under a (virtual) display, adds the
## dev menu like the autoload would, drives the Reaper through walk, sprint,
## hop, charged leap and slam with scripted intents, exercises every dev menu
## entry, opens the overlays, and fails on any problem.

var _fails: PackedStringArray = []


func _initialize() -> void:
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
	# The DevMenu autoload is loaded under --script too; add one only if it isn't.
	var dm: Node = root.get_node_or_null(^"DevMenu")
	if dm == null:
		dm = load("res://scripts/dev/dev_menu.gd").new()
		dm.name = "DevMenu"
		root.add_child(dm)
	var main: Main = load("res://scenes/main.tscn").instantiate()
	root.add_child(main)
	await _frames(10)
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
	it["jump"] = true
	await _frames(70)
	it["jump"] = false
	var top := 0.0
	for i in 240:
		await _frames(1)
		top = maxf(top, r.global_position.y)
	_check(top > 10.0, "charged leap (apex %.1f m)" % top)
	var slams := [0]
	r.slammed.connect(func(_s: float) -> void: slams[0] += 1)
	r.global_position.y = 25.0
	await _frames(2)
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
	# Every dev menu entry, like the in-game dev_smoke.
	var n := 0
	for e: Dictionary in dm.get("_entries").duplicate():
		if not dm.call("_alive", e):
			continue
		var label: String = e["label"]
		if label.contains("Reload") or label.contains("Quit"):
			continue
		match e["kind"]:
			"action":
				(e["fn"] as Callable).call()
			"toggle":
				var v := bool((e["get"] as Callable).call())
				(e["set"] as Callable).call(not v)
				await process_frame
				(e["set"] as Callable).call(v)
			"slider":
				var v := float((e["get"] as Callable).call())
				(e["set"] as Callable).call(float(e["min"]))
				(e["set"] as Callable).call(float(e["max"]))
				await process_frame
				(e["set"] as Callable).call(v)
			"choice":
				var opts: Variant = e["options"]
				if opts is Callable:
					opts = (opts as Callable).call()
				for i in (opts as Array).size():
					(e["fn"] as Callable).call(i)
		n += 1
		await process_frame
	_check(n >= 10, "dev menu entries exercised (%d)" % n)
	dm.call("open")
	await _frames(5)
	_check(dm.call("is_open"), "dev menu opens")
	dm.call("close")
	Engine.time_scale = 1.0
	await _frames(5)
	print("\nsmoke: %s" % ("PASSED" if _fails.is_empty() else "FAILED: " + ", ".join(_fails)))
	quit(0 if _fails.is_empty() else 1)
