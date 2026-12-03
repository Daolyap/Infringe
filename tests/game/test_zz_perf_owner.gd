extends TestCase
## The owner's 2026-11-30 overlay: 50 fps, GPU 33 %, CPU process 18.7 ms +
## physics 19.1 ms with only 2 bodies simulating, 34k nodes, night + rain,
## a rival, 46 people, 24 corpses frozen, 32 baked. Rebuild that and find
## whose script time it is: switch off one class of per-frame script at a
## time (A/B, repeated, medians) and note what the frame loses.
## PERF_OWNER=1 to run. Cloud CPU: compare lines with each other.

var main: Main


func _sample(n: int) -> float:
	# Wall clock per frame (headless: no drawing, so it is all CPU).
	var v: Array[float] = []
	var last := Time.get_ticks_usec()
	for i in n:
		await ticks(1)
		var now := Time.get_ticks_usec()
		v.append((now - last) / 1000.0)
		last = now
	v.sort()
	return v[n / 2]


func _nodes_of(cls: String) -> Array[Node]:
	var out: Array[Node] = []
	var stack: Array[Node] = [main.get_tree().root]
	while not stack.is_empty():
		var n: Node = stack.pop_back()
		var s: Script = n.get_script()
		if s and s.get_global_name() == cls:
			out.append(n)
		for c in n.get_children():
			stack.append(c)
	return out


func _toggle(nodes: Array[Node], on: bool) -> void:
	for n in nodes:
		if is_instance_valid(n):
			n.set_process(on)
			n.set_physics_process(on)


func test_owner_scene_breakdown() -> void:
	if OS.get_environment("PERF_OWNER") == "":
		return
	main = load("res://scenes/main.tscn").instantiate()
	world().add_child(main)
	await ticks(3)
	main.player.intent_source = func() -> Dictionary: return {}
	main.player.global_position = City.START
	main.city.build_all_now()
	var dl := main.get_tree().get_first_node_in_group("daylight")
	if dl:
		dl.set("hour", 23.0)
		dl.call("apply")
	var w := main.get_tree().get_first_node_in_group("weather")
	if w:
		w.call("set_raining", true)
	(main.get_node("RivalDirector") as RivalDirector).send()
	# 56 dead, cut up, round you; the city keeps its own living crowd.
	var segs := ["upperarm_l", "forearm_r", "thigh_l", "head", "torso_upper"]
	for i in 56:
		var p := City.START + Vector3(-14 + (i % 14) * 2.2, 0.2, -6 - (i / 14) * 3.0)
		var r := Ragdoll.spawn(main.city, Ragdoll.CIVILIANS[i % 8], Transform3D(Basis(), p), {"role": "civilian"})
		await ticks(1)
		var sg: String = segs[i % segs.size()]
		Conscience.blame(r)
		r.take_hit(sg, 9000.0, true, r.segment_position(sg), Vector3.FORWARD, Vector3.ZERO)
		r.kill()
	await ticks(600)
	var classes := {}
	var stack: Array[Node] = [main.get_tree().root]
	while not stack.is_empty():
		var n: Node = stack.pop_back()
		var s: Script = n.get_script()
		if s and (n.is_processing() or n.is_physics_processing()):
			var g := s.get_global_name()
			if g != "" and g != "TestCase":
				classes[g] = int(classes.get(g, 0)) + 1
		for c in n.get_children():
			stack.append(c)
	note("nodes %d, ragdolls %d, processing scripts: %s" % [int(Performance.get_monitor(Performance.OBJECT_NODE_COUNT)),
		main.get_tree().get_nodes_in_group("ragdolls").size(), str(classes)])
	var all_nodes: Array[Node] = []
	var st: Array[Node] = [main]
	while not st.is_empty():
		var n: Node = st.pop_back()
		if n.get_script() and (n.is_processing() or n.is_physics_processing()):
			all_nodes.append(n)
		for c in n.get_children():
			st.append(c)
	Prof.enabled = true
	var res := {"on": 0.0, "no_physics": 0.0, "no_scripts": 0.0, "neither": 0.0}
	for rep in 4:
		for k: String in res:
			PhysicsServer3D.set_active(k == "on" or k == "no_scripts")
			_toggle(all_nodes, k == "on" or k == "no_physics")
			await ticks(5)
			Prof.reset()
			res[k] = float(res[k]) + await _sample(30) / 4.0
			if k == "on" and rep == 3:
				note("Prof (on): " + Prof.report(30))
	PhysicsServer3D.set_active(true)
	_toggle(all_nodes, true)
	Prof.enabled = false
	note("median ms (process+physics): " + str(res))
