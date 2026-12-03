extends TestCase
## What a city block costs to build (walking stutter: one block a frame).
## PERF_BLOCKS=1 to run. Cloud CPU: compare lines, not absolutes.


func test_block_build_cost() -> void:
	if OS.get_environment("PERF_BLOCKS") == "":
		return
	var city := City.new()
	city.streaming = false
	world().add_child(city)
	await ticks(2)
	Prof.enabled = true
	Prof.reset()
	var n := 0
	var worst := 0.0
	for dx in range(-3, 4):
		for dz in range(-3, 4):
			var c := CityGen.coord_of(City.START) + Vector2i(dx, dz)
			if City.reserved(c) or city.chunks.has(c):
				continue
			var t := Time.get_ticks_usec()
			city.call("_build", c)
			worst = maxf(worst, (Time.get_ticks_usec() - t) / 1000.0)
			n += 1
	note("%d blocks, worst %.1f ms | %s" % [n, worst, Prof.report(n)])
	Prof.enabled = false
	check(n > 0, "built")


## A walk-in room hollowed and furnished on approach (one a frame).
func test_interior_build_cost() -> void:
	if OS.get_environment("PERF_BLOCKS") == "":
		return
	var city := City.new()
	city.streaming = false
	world().add_child(city)
	await ticks(2)
	for dx in range(-1, 2):
		for dz in range(-1, 2):
			var c := CityGen.coord_of(City.START) + Vector2i(dx, dz)
			if not City.reserved(c) and not city.chunks.has(c):
				city.call("_build", c)
	var times: Array[float] = []
	var rooms := 0
	for n in tree.get_nodes_in_group("interiors"):
		var it := n as Interior
		if it.built:
			continue
		var t := Time.get_ticks_usec()
		it.ensure_built()
		times.append((Time.get_ticks_usec() - t) / 1000.0)
		rooms += it.rooms.size()
	times.sort()
	if times.is_empty():
		check(false, "interiors to build")
		return
	note("%d buildings, %d rooms: median %.1f, p95 %.1f, worst %.1f ms" % [times.size(), rooms, times[times.size() / 2],
		times[int(times.size() * 0.95)], times[-1]])
	check(true, "measured")


func test_staged_block_build_slices() -> void:
	if OS.get_environment("PERF_BLOCKS") == "":
		return
	var city := City.new()
	city.streaming = false
	world().add_child(city)
	await ticks(2)
	var slices: Array[float] = []
	var frames := 0
	for dx in range(-3, 4):
		for dz in range(-3, 4):
			var c := CityGen.coord_of(City.START) + Vector2i(dx, dz)
			if City.reserved(c) or city.chunks.has(c):
				continue
			var t := Time.get_ticks_usec()
			var ch: CityChunk = city.call("_build", c, 4.0)
			slices.append((Time.get_ticks_usec() - t) / 1000.0)
			frames += 1
			while not ch.built:
				t = Time.get_ticks_usec()
				ch.step.emit()
				slices.append((Time.get_ticks_usec() - t) / 1000.0)
				frames += 1
	slices.sort()
	note("%d slices over %d blocks; median %.1f, p95 %.1f, worst %.1f ms" % [frames, city.chunks.size(), slices[slices.size() / 2],
		slices[int(slices.size() * 0.95)], slices[-1]])
	var all_built := true
	for c: Vector2i in city.chunks:
		all_built = all_built and (city.chunks[c] as CityChunk).built
	check(all_built, "every block finished")


## The first blow on a building (it becomes blocks) and its fall: the worst
## frames and what ran in them.
func test_building_blow_and_collapse_frames() -> void:
	if OS.get_environment("PERF_BLOCKS") == "":
		return
	var main: Main = load("res://scenes/main.tscn").instantiate()
	world().add_child(main)
	await ticks(3)
	main.player.intent_source = func() -> Dictionary: return {}
	main.player.global_position = City.START
	main.city.build_all_now()
	await ticks(30)
	var near: Array = []
	for b in tree.get_nodes_in_group("city_buildings"):
		var cb := b as CityBuilding
		if cb and cb.global_position.distance_to(City.START) < 60.0:
			near.append([cb.global_position.distance_to(City.START), cb])
	near.sort_custom(func(a: Array, b: Array) -> bool: return float(a[0]) < float(b[0]))
	var cb: CityBuilding = near[0][1]
	Prof.enabled = true
	var frames: Array = []
	var run := func(label: String, n: int) -> void:
		for i in n:
			var before: Dictionary = Prof.totals.duplicate()
			var t := Time.get_ticks_usec()
			await ticks(1)
			var ms := (Time.get_ticks_usec() - t) / 1000.0
			var parts := PackedStringArray()
			for k: String in Prof.totals:
				var d := (float(Prof.totals[k]) - float(before.get(k, 0.0))) / 1000.0
				if d >= 1.0:
					parts.append("%s %.0f" % [k, d])
			frames.append([ms, "%s f%d %.1f ms: %s" % [label, i, ms, ", ".join(parts)]])
	var t0 := Time.get_ticks_usec()
	cb.damage(cb.global_position + Vector3(0, 2, cb.size.z * 0.5), 1.5, Vector3.FORWARD * 5.0)
	note("damage() itself %.1f ms" % ((Time.get_ticks_usec() - t0) / 1000.0))
	await run.call("blow", 60)
	t0 = Time.get_ticks_usec()
	cb.chunked.demolish_ground_floor()
	note("demolish_ground_floor() itself %.1f ms" % ((Time.get_ticks_usec() - t0) / 1000.0))
	await run.call("fall", 240)
	Prof.enabled = false
	frames.sort_custom(func(a: Array, b: Array) -> bool: return float(a[0]) > float(b[0]))
	for f: Array in frames.slice(0, 8):
		note(f[1])
	check(cb.chunked.is_done(), "voxelised")


## What one person costs to spawn (Civilian.spawn), by part.
func test_person_spawn_cost() -> void:
	if OS.get_environment("PERF_BLOCKS") == "":
		return
	var main: Main = load("res://scenes/main.tscn").instantiate()
	world().add_child(main)
	await ticks(3)
	main.player.intent_source = func() -> Dictionary: return {}
	main.player.global_position = City.START
	main.city.build_all_now()
	await ticks(10)
	var t0 := Time.get_ticks_usec()
	VoxelFlesh.prewarm()
	note("prewarm (again) %.1f ms" % ((Time.get_ticks_usec() - t0) / 1000.0))
	var rng := RandomNumberGenerator.new()
	Prof.enabled = true
	Prof.reset()
	var worst := 0.0
	var total := 0.0
	for i in 20:
		var t := Time.get_ticks_usec()
		var p := City.START + Vector3(-20 + i * 2.0, 0.2, -8)
		Prof.add("x", Prof.t0())
		var _ps := Prof.t0()
		Civilian.spawn(main.city, Ragdoll.random_civilian(rng), Transform3D(Basis(), p))
		Prof.add("civilian.spawn", _ps)
		var ms := (Time.get_ticks_usec() - t) / 1000.0
		worst = maxf(worst, ms)
		total += ms
		await ticks(1)
	var per := PackedStringArray()
	for k: String in Prof.totals:
		if k.begins_with("rd.") or k.ends_with("spawn"):
			per.append("%s %.2f x%d" % [k, float(Prof.totals[k]) / 1000.0 / maxi(int(Prof.counts[k]), 1), int(Prof.counts[k])])
	note("20 people: avg %.1f, worst %.1f ms | per call: %s" % [total / 20.0, worst, ", ".join(per)])
	Prof.enabled = false
