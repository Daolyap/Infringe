extends TestCase
## Where a busy city's CPU time goes after a killing (owner: 40 fps with many
## dead; overlay: process 11 ms + physics 10 ms, GPU idle). PERF_CITY=1 to
## run. Cloud CPU: compare the lines with each other, not with the owner's PC.

var main: Main


## Medians: the cloud CPU spikes, and one spike wrecks an average.
func _avg(n: int) -> Array:
	var ps: Array[float] = []
	var fs: Array[float] = []
	for i in n:
		await ticks(1)
		ps.append(Performance.get_monitor(Performance.TIME_PROCESS) * 1000.0)
		fs.append(Performance.get_monitor(Performance.TIME_PHYSICS_PROCESS) * 1000.0)
	ps.sort()
	fs.sort()
	return [ps[n / 2], fs[n / 2]]


func _line(label: String) -> void:
	Prof.enabled = true
	Prof.reset()
	var r: Array = await _avg(120)
	note("%s: process %.2f, physics %.2f ms (median) | %s" % [label, r[0], r[1], Prof.report(120)])
	Prof.enabled = false


func test_city_after_a_killing() -> void:
	if OS.get_environment("PERF_CITY") == "":
		return
	main = load("res://scenes/main.tscn").instantiate()
	world().add_child(main)
	await ticks(3)
	main.player.intent_source = func() -> Dictionary: return {}
	main.player.global_position = City.START
	main.city.build_all_now()
	await ticks(120)
	await _line("city, people walking")
	# 30 dead around you, cut up.
	var segs := ["upperarm_l", "forearm_r", "thigh_l", "head", "torso_upper"]
	for i in 30:
		var p := City.START + Vector3(-12 + (i % 10) * 2.6, 0.2, -6 - (i / 10) * 3.0)
		var r := Ragdoll.spawn(main.city, Ragdoll.CIVILIANS[i % 8], Transform3D(Basis(), p), {"role": "civilian"})
		await ticks(1)
		var sg: String = segs[i % segs.size()]
		r.take_hit(sg, 9000.0, true, r.segment_position(sg), Vector3.FORWARD, Vector3.ZERO)
		r.kill()
	await ticks(60)
	await _line("just after (bodies falling)")
	await ticks(360)
	var stills := 0
	for r in main.get_tree().get_nodes_in_group("ragdolls"):
		if (r as Ragdoll).still_view:
			stills += 1
	note("ragdolls %d, still %d, nodes %d" % [main.get_tree().get_nodes_in_group("ragdolls").size(), stills,
		int(Performance.get_monitor(Performance.OBJECT_NODE_COUNT))])
	await _line("settled")
	var dead: Array[Ragdoll] = []
	for r in main.get_tree().get_nodes_in_group("ragdolls"):
		if not (r as Ragdoll).is_alive():
			dead.append(r)
	for r in dead:
		for b: RigidBody3D in r.bodies.values():
			b.collision_layer = 0
			b.collision_mask = 0
	await _line("  corpses without collision")
	for r in dead:
		r.queue_free()
	await ticks(5)
	await _line("  corpses gone")
	var gibs := main.get_node("Gibs") as Gibs
	note("gibs live %d" % gibs.live.size())
	for c in main.get_tree().get_nodes_in_group("civilians"):
		(c as Civilian).ragdoll.queue_free()
	await ticks(5)
	await _line("  living people gone too")
