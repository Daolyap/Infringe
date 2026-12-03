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
	g.use_plan = false  # the random districts (the plan has its own test)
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
	g.use_plan = false
	var heights := {}
	var n := 0
	# Round the town centre (heights fall away from it).
	for cx in range(8, 13):
		for cz in range(-2, 3):
			for b: Dictionary in g.chunk(cx, cz)["buildings"]:
				heights[int(b["floors"])] = true
				n += 1
	note("%d buildings, %d different heights" % [n, heights.size()])
	check(n > 60, "a city's worth of buildings")
	check(heights.size() > 8, "a varied skyline")


func test_districts_parks_and_greenery() -> void:
	var g := CityGen.new(11)
	g.use_plan = false
	var kinds := {}
	var trees := 0
	var props := 0
	for cx in range(-6, 7):
		for cz in range(-6, 7):
			var c := g.chunk(cx, cz)
			kinds[c["kind"]] = int(kinds.get(c["kind"], 0)) + 1
			trees += c["trees"].size()
			props += c["props"].size()
			if c["kind"] == "park" or c["kind"] == "plaza":
				check(c["buildings"].is_empty(), "%s %d,%d has no buildings" % [c["kind"], cx, cz])
			# Trees are never in the road.
			var o: Vector3 = c["origin"]
			for t: Dictionary in c["trees"]:
				var p: Vector3 = (t["pos"] as Vector3) - o
				check(p.x > CityGen.ROAD * 0.5 and p.z > CityGen.ROAD * 0.5 and p.x < CityGen.CHUNK - CityGen.ROAD * 0.5 and p.z < CityGen.CHUNK - CityGen.ROAD * 0.5,
					"tree off the road in %d,%d" % [cx, cz])
	note("kinds %s, trees %d, props %d over 169 blocks" % [str(kinds), trees, props])
	for k in ["downtown", "residential", "park", "plaza"]:
		check(kinds.has(k), "has %s blocks" % k)
	check(trees > 169 * 6, "a green city")
	var a := g.chunk(2, 3)
	var g2 := CityGen.new(11)
	g2.use_plan = false
	var b := g2.chunk(2, 3)
	check(a["trees"].size() == b["trees"].size() and a["kind"] == b["kind"], "deterministic")


## The town plan (data/map/town.json): the start is on the high street, and
## the plan's landmarks and river are where it says.
func test_town_plan_districts() -> void:
	var g := CityGen.new(1337)
	var start := Vector2i(floori(City.START.x / CityGen.CHUNK), floori(City.START.z / CityGen.CHUNK))
	check(g.kind_at(start.x, start.y) == "downtown", "the start is on the high street (%s)" % g.kind_at(start.x, start.y))
	var counts := {}
	var o: Array = CityGen.plan()["origin_chunk"]
	var rows: Array = CityGen.plan()["rows"]
	for r in rows.size():
		for c in String(rows[r]).length():
			var k := g.kind_at(int(o[0]) + c, int(o[1]) + r)
			counts[k] = int(counts.get(k, 0)) + 1
	note(str(counts))
	for k: String in ["downtown", "residential", "estate", "offices", "park", "plaza", "industrial", "water", "mall", "station"]:
		check(int(counts.get(k, 0)) > 0, "the plan has %s" % k)
	check(g.kind_at(-50, -50) == "fields", "outside the plan: fields")
	# A mall block makes the shopping centre, with its name.
	for r in rows.size():
		var c2 := String(rows[r]).find("M")
		if c2 >= 0:
			var ch := g.chunk(int(o[0]) + c2, int(o[1]) + r)
			check(ch["buildings"].size() == 1 and (ch["buildings"][0] as Dictionary).get("landmark", "") == "mall", "the shopping centre stands in its block")
			break


## Behind the rows (owner: "what's with all this empty space?"): gardens
## behind houses, service yards and a car park behind shops; inside the
## block, clear of the buildings.
func test_yards_fill_the_middle_of_terraced_blocks() -> void:
	var g := CityGen.new(1337)
	var o: Array = CityGen.plan()["origin_chunk"]
	var rows: Array = CityGen.plan()["rows"]
	var seen := {"residential": 0, "downtown": 0}
	var types := {}
	for r in rows.size():
		for c in String(rows[r]).length():
			var k := g.kind_at(int(o[0]) + c, int(o[1]) + r)
			if not seen.has(k) or int(seen[k]) >= 40:
				continue
			seen[k] = int(seen[k]) + 1
			var ch := g.chunk(int(o[0]) + c, int(o[1]) + r)
			var org: Vector3 = ch["origin"]
			var yard := 0
			for p: Dictionary in ch["props"]:
				var t := str(p["type"])
				if p.has("size"):
					var sz: Vector3 = p["size"]
					check(sz.x >= 0.0 and sz.y >= 0.0 and sz.z >= 0.0, "%s %s has a real size %s" % [k, t, sz])
				if t in ["lawn", "tarmac", "fence", "wall", "shed", "biffa", "bay", "plot", "garages", "washing", "skip", "bags", "pallets"]:
					yard += 1
					types[t] = true
					var lp: Vector3 = (p["pos"] as Vector3) - org
					check(lp.x > CityGen.ROAD * 0.5 + CityGen.PAVEMENT and lp.x < CityGen.CHUNK - CityGen.ROAD * 0.5 - CityGen.PAVEMENT
						and lp.z > CityGen.ROAD * 0.5 + CityGen.PAVEMENT and lp.z < CityGen.CHUNK - CityGen.ROAD * 0.5 - CityGen.PAVEMENT,
						"%s %s inside the lot" % [k, t])
					# Never inside a row building.
					for b: Dictionary in ch["buildings"]:
						if not b.has("row"):
							continue
						var bp: Vector3 = b["pos"]
						var bs: Vector3 = b["size"]
						var inside: bool = absf((p["pos"] as Vector3).x - bp.x) < bs.x * 0.5 - 0.3 and absf((p["pos"] as Vector3).z - bp.z) < bs.z * 0.5 - 0.3
						check(not inside, "%s %s not inside a building" % [k, t])
			check(yard > 30, "%s block %d,%d has a filled yard (%d pieces)" % [k, c, r, yard])
	note(str(types.keys()))
	for t: String in ["lawn", "fence", "tarmac", "biffa", "wall"]:
		check(types.has(t), "yards have %s" % t)
	var a := CityGen.new(1337).chunk(int(o[0]) + 10, int(o[1]) + 20)
	var b2 := CityGen.new(1337).chunk(int(o[0]) + 10, int(o[1]) + 20)
	check(a["props"].size() == b2["props"].size(), "deterministic")


## The coast and the quarters (owner: "uneven edges, different vibes and
## cultures, a defined coastline"): sea to the horizon, a beach under the
## prom with a pier, a harbour, roads only where there's land.
func test_coast_and_cultural_quarters() -> void:
	var g := CityGen.new(1337)
	var counts := {}
	var o: Array = CityGen.plan()["origin_chunk"]
	var rows: Array = CityGen.plan()["rows"]
	for r in rows.size():
		for c in String(rows[r]).length():
			var k := g.kind_at(int(o[0]) + c, int(o[1]) + r)
			counts[k] = int(counts.get(k, 0)) + 1
	for k: String in ["sea", "beach", "pier", "harbour", "seafront", "curry", "chinatown", "caribbean", "georgian", "student"]:
		check(int(counts.get(k, 0)) > 0, "the plan has %s" % k)
	check(g.kind_at(10, 60) == "sea", "south of the plan the sea goes on")
	check(g.sea_z() < INF, "open sea starts at z %.0f" % g.sea_z())
	var sea := g.chunk(10, 20)
	check(sea["buildings"].is_empty() and sea["cars"].is_empty() and sea["lamps"].is_empty() and sea["spawns"].is_empty(), "nothing stands on the sea")
	# Roads: the prom road above the beach, none across the sand or by the sea.
	check(g.road_at(Vector3(950, 0, 500)), "the prom road between seafront and beach")
	check(not g.road_at(Vector3(1200, 0, 550)), "no road between two beach blocks")
	check(not g.road_at(Vector3(800, 0, 550)), "no road between beach and sea")
	check(not g.road_at(Vector3(850, 0, 600)), "no road along the water's edge")
	check(g.road_at(Vector3(1000, 0, 50)), "the high street has its roads")
	var types := func(ch: Dictionary) -> Dictionary:
		var t := {}
		for p: Dictionary in ch["props"]:
			t[p["type"]] = true
		return t
	var beach := g.chunk(11, 5)
	check(beach["kind"] == "beach" and beach["buildings"].is_empty(), "a beach block")
	var bt: Dictionary = types.call(beach)
	check(bt.has("beachhut") and bt.has("railing") and bt.has("groyne"), "huts under the prom, railings, groynes (%s)" % str(bt.keys()))
	var pier := g.chunk(10, 5)
	check((types.call(pier) as Dictionary).has("pier"), "the pier block has its pier")
	check((types.call(g.chunk(15, -1)) as Dictionary).has("lanterns"), "Chinatown hangs lanterns")
	check((types.call(g.chunk(8, -2)) as Dictionary).has("festoon"), "the curry mile strings lights")
	var hb := g.chunk(17, 4)
	check(hb["kind"] == "harbour" and (types.call(hb) as Dictionary).has("boat"), "boats in the harbour")
	check(g.district_name(8, -2) == "The Curry Mile" and g.district_name(10, 5) == "Peyleofshire Pier", "districts have names (%s, %s)" % [g.district_name(8, -2), g.district_name(10, 5)])
	var land := g.chunk(6, 3)
	check((land.get("coast", []) as Array).has(1), "a block above the sea gets a sea wall on that side (%s)" % str(land.get("coast", [])))
