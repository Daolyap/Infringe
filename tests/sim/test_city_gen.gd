extends TestCase
## The city as data: deterministic, sane, varied.


func test_same_seed_same_block() -> void:
	var a := CityGen.new(77).chunk(3, -2)
	var b := CityGen.new(77).chunk(3, -2)
	check(a["buildings"].size() == b["buildings"].size(), "same building count")
	for i in a["buildings"].size():
		check((a["buildings"][i]["pos"] as Vector3).is_equal_approx(b["buildings"][i]["pos"]), "building %d same place" % i)
		check((a["buildings"][i]["size"] as Vector3).is_equal_approx(b["buildings"][i]["size"]), "building %d same size" % i)


func test_buildings_stay_inside_their_block_off_the_road() -> void:
	var g := CityGen.new(5)
	for cx in range(-3, 4):
		for cz in range(-3, 4):
			var c := g.chunk(cx, cz)
			var o: Vector3 = c["origin"]
			var lo := CityGen.ROAD * 0.5 + CityGen.PAVEMENT - 0.01
			var hi := CityGen.CHUNK - lo
			for b: Dictionary in c["buildings"]:
				var p: Vector3 = b["pos"] - o
				var s: Vector3 = b["size"]
				check(p.x - s.x * 0.5 >= lo and p.x + s.x * 0.5 <= hi and p.z - s.z * 0.5 >= lo and p.z + s.z * 0.5 <= hi,
						"chunk %d,%d building inside its lot" % [cx, cz])


func test_skyline_varies() -> void:
	var g := CityGen.new(9)
	var heights := {}
	var n := 0
	for cx in range(-2, 3):
		for cz in range(-2, 3):
			for b: Dictionary in g.chunk(cx, cz)["buildings"]:
				heights[int(b["floors"])] = true
				n += 1
	note("%d buildings, %d different heights" % [n, heights.size()])
	check(n > 60, "a city's worth of buildings")
	check(heights.size() > 8, "a varied skyline")
