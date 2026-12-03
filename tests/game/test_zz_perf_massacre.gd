extends TestCase
## Where the massacre's physics time goes (cloud CPU: compare runs, not
## absolutes). PERF_MASSACRE=1 to run; skipped otherwise (slow).


func _run(label: String, setup: Callable) -> void:
	var main: Main = load("res://scenes/main.tscn").instantiate()
	world().add_child(main)
	await ticks(5)
	setup.call(main)
	main.bench.spawn("massacre")
	await ticks(90)  # spawned and torn apart
	var total := 0.0
	var worst := 0.0
	var n := 180
	for i in n:
		await ticks(1)
		var ms := Performance.get_monitor(Performance.TIME_PHYSICS_PROCESS) * 1000.0
		total += ms
		worst = maxf(worst, ms)
	var g := main.get_node("Gibs") as Gibs
	note("%s: physics %.1f ms avg, %.1f worst | lod active bodies %d, gibs %d, drops %d" % [label, total / n, worst,
		main.lod.active_bodies(), g.live.size(), (main.get_node("BloodSystem") as BloodSystem).drops.size()])
	main.bench.clear()
	main.queue_free()
	await ticks(5)


func test_massacre_breakdown() -> void:
	if OS.get_environment("PERF_MASSACRE") == "":
		return
	await _run("all on", func(_m: Main) -> void: pass)
	await _run("no gibs", func(m: Main) -> void: Tuning.set_value("gore.gibs_off", 1.0))
	Tuning.reload()
	await _run("no guts", func(m: Main) -> void: m.get_node("Viscera").set("process_mode", Node.PROCESS_MODE_DISABLED); Tuning.set_value("gore.gut_spill_j", 1e12))
	Tuning.reload()
	await _run("no blood drops", func(m: Main) -> void: m.get_node("BloodSystem").set_physics_process(false))
	Tuning.reload()
