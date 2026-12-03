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
