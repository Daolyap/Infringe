class_name CityGen
extends RefCounted
## The endless city as data (M3): seed + chunk coordinate -> a block spec.
## Same seed, same city, every time; no nodes, so tests run it headless.
##
## A chunk is one city block, CHUNK m square: a road ring (half a road on
## each side, so neighbouring chunks join into full streets), pavements, and
## a lot cut into buildings of varied footprint and height.

const CHUNK := 100.0
## A British town (owner: "why are the streets so wide?"): a 9.6 m road (a
## lane each way plus a parked car at the kerb) and 3 m pavements, so ~15.6 m
## between shopfronts (it was 22 m, an American avenue).
const ROAD := 9.6        ## full road width (half on each side of the chunk edge)
const PAVEMENT := 3.0
const FLOOR_H := 3.5
## Grounded facade palette (multiplied over the facade shader).
# A warm, varied city (owner: "dry"; GTA / Spider-Man streets): cream,
# terracotta, sandstone, brick, slate blue, sea green, ochre, white stone.
# Eight entries: the count feeds the random stream, so layouts don't change.
const TINTS := [Color(0.84, 0.76, 0.62), Color(0.74, 0.43, 0.3), Color(0.8, 0.66, 0.46), Color(0.62, 0.31, 0.24),
	Color(0.43, 0.52, 0.63), Color(0.47, 0.64, 0.58), Color(0.82, 0.62, 0.33), Color(0.88, 0.86, 0.81)]

var seed_value: int


func _init(p_seed: int = 1) -> void:
	seed_value = p_seed


## {coord, origin (chunk corner, world), kind (downtown, residential,
##  industrial, park, plaza), buildings: [{pos (centre on ground), size,
##  floors, tint, style}], lamps: [Vector3], cars: [{pos, yaw}],
##  spawns: [Vector3] (pavement and path points for people),
##  trees: [{pos, h (height m), r (canopy radius), kind ("leafy"|"conifer"), seed}],
##  props: [{type, pos, yaw}] (bench, bin, hydrant, shelter, light, planter, path, pond, monument, container, fence)}
func chunk(cx: int, cz: int) -> Dictionary:
	var rng := GameRng.new(seed_value).fork("chunk:%d,%d" % [cx, cz])
	var origin := Vector3(cx * CHUNK, 0.0, cz * CHUNK)
	var inner := ROAD * 0.5 + PAVEMENT  # lot starts here from the chunk edge
	var lot := CHUNK - inner * 2.0
	var out := {"coord": Vector2i(cx, cz), "origin": origin, "buildings": [], "lamps": [], "cars": [], "spawns": [],
		"trees": [], "props": [], "kind": "downtown"}
	# Taller near the town centre (the start), lower further out.
	var centre_c := Vector2(10.0, 0.0)
	var dist_k := clampf(1.0 - Vector2(cx, cz).distance_to(centre_c) / 18.0, 0.25, 1.0)
	# The district comes from the town plan (data/map/town.json, a letter
	# per block); outside the plan, fields. Without a plan (tests that build
	# their own generator), the old random districts.
	var kind := kind_at(cx, cz)
	if kind == "":
		var kr := GameRng.new(seed_value).fork("kind:%d,%d" % [cx, cz])
		var roll := kr.randf()
		kind = "downtown"
		if roll < 0.1:
			kind = "park"
		elif roll < 0.16:
			kind = "plaza"
		elif dist_k < 0.5 and roll > 0.75:
			kind = "industrial"
		elif dist_k < 0.8 and roll > 0.4:
			kind = "residential"
	out["kind"] = kind
	var deco := GameRng.new(seed_value).fork("deco:%d,%d" % [cx, cz])
	match kind:
		"park", "plaza":
			_open_space(out, origin, inner, lot, kind, deco)
		"industrial":
			_warehouses(out, origin, inner, lot, rng)
		"downtown", "residential":
			_terraces(out, origin, inner, lot, kind, dist_k, rng, deco)
		"curry", "chinatown", "caribbean", "georgian", "student", "seafront":
			_terraces(out, origin, inner, lot, kind, dist_k, rng, deco)
		"sea", "beach", "pier", "harbour":
			pass  # dressed below (own streams)
		"offices":
			_towers(out, origin, inner, lot, dist_k, rng, deco)
		"estate":
			_estate(out, origin, inner, lot, rng, deco)
		"mall":
			_mall(out, origin, inner, lot, cx, cz, rng)
		"station":
			_station(out, origin, inner, lot, rng)
		"fields":
			_fields(out, origin, inner, lot, deco)
		"water":
			pass  # CityChunk: water between embankments; the roads cross on bridges
	# Street lamps along the pavement, every ~25 m on two sides of the block.
	for i in 4:
		var t := (i + 0.5) / 4.0 * CHUNK
		out["lamps"].append(origin + Vector3(t, 0.0, ROAD * 0.5 + 0.6))
		out["lamps"].append(origin + Vector3(ROAD * 0.5 + 0.6, 0.0, t))
	# Parked cars by the kerb (clear of the lane: Traffic drives `lane_m` out).
	for i in rng.randi_range(1, 4):
		var t := rng.randf_range(10.0, CHUNK - 10.0)
		if rng.chance(0.5):
			out["cars"].append({"pos": origin + Vector3(t, 0.0, ROAD * 0.5 - 0.95), "yaw": PI * 0.5})
		else:
			out["cars"].append({"pos": origin + Vector3(ROAD * 0.5 - 0.95, 0.0, t), "yaw": 0.0})
	_street_life(out, origin, kind, deco)
	# More street furniture from its own stream (layouts above unchanged).
	_street_more(out, origin, kind, GameRng.new(seed_value).fork("more:%d,%d" % [cx, cz]))
	# Coast and cultures: their own streams, appended after everything else.
	var cr := GameRng.new(seed_value).fork("culture:%d,%d" % [cx, cz])
	match kind:
		"sea":
			out["lamps"].clear()
			out["cars"].clear()
			out["spawns"].clear()
			out["props"].clear()
			out["trees"].clear()
		"beach", "pier":
			_beach(out, origin, kind == "pier", cr)
		"harbour":
			_harbour(out, origin, cr)
	if kind in CULTURES:
		_culture(out, origin, kind, cr)
	# Some shops you can walk into (Interior): their own stream.
	var ir := GameRng.new(seed_value).fork("inside:%d,%d" % [cx, cz])
	for b: Dictionary in out["buildings"]:
		if not b.has("row"):
			continue
		for sh: Dictionary in b.get("shops", []):
			var cat: String = INSIDE.get(str(sh["type"]), "")
			if cat != "" and float(sh["w"]) >= 4.0 and ir.chance(INSIDE_SHARE.get(cat, 0.6)):
				sh["inside"] = true
	# Edges that face the sea get a sea wall and railings (CityChunk).
	if use_plan and kind != "sea":
		var coast: Array[int] = []
		var nb := [Vector2i(cx, cz - 1), Vector2i(cx, cz + 1), Vector2i(cx - 1, cz), Vector2i(cx + 1, cz)]
		for i in 4:
			if kind_at(nb[i].x, nb[i].y) == "sea":
				coast.append(i)
		out["coast"] = coast
	# Behind the rows: gardens, service yards, alleys, the middle filled.
	if out.has("yard"):
		var y: Dictionary = out["yard"]
		out.erase("yard")
		_yards(out, origin, inner, float(y["depth"]), bool(y["home"]), y["tower"], GameRng.new(seed_value).fork("yard:%d,%d" % [cx, cz]))
	# Where people stand: on the pavement (not on the sea; the beach has its own).
	for i in (0 if kind in ["sea", "beach", "pier"] else 6):
		var t := rng.randf_range(6.0, CHUNK - 6.0)
		var along_x := rng.chance(0.5)
		var off := ROAD * 0.5 + PAVEMENT * 0.5
		out["spawns"].append(origin + (Vector3(t, 0.0, off) if along_x else Vector3(off, 0.0, t)))
	return out


## A park (grass, paths, trees, benches, maybe a pond) or a paved plaza
## (planted trees, benches, a monument) filling the lot.
func _open_space(out: Dictionary, origin: Vector3, inner: float, lot: float, kind: String, r: GameRng) -> void:
	var c := origin + Vector3(CHUNK * 0.5, 0.0, CHUNK * 0.5)
	var half := lot * 0.5
	if kind == "park":
		# Two paths crossing the park, a pond off to one side.
		out["props"].append({"type": "path", "pos": c, "yaw": 0.0, "size": Vector3(3.0, 0.04, lot)})
		out["props"].append({"type": "path", "pos": c, "yaw": 0.0, "size": Vector3(lot, 0.04, 3.0)})
		var pond := Vector3.INF
		if r.chance(0.5):
			pond = c + Vector3(r.randf_range(-1, 1) * half * 0.5, 0.0, r.randf_range(-1, 1) * half * 0.5)
			pond.x += signf(pond.x - c.x) * 8.0 if absf(pond.x - c.x) < 8.0 else 0.0
			pond.z += signf(pond.z - c.z) * 8.0 if absf(pond.z - c.z) < 8.0 else 0.0
			out["props"].append({"type": "pond", "pos": pond, "yaw": 0.0, "size": Vector3(r.randf_range(10, 16), 0.05, r.randf_range(8, 13))})
		for i in r.randi_range(16, 28):
			var p := c + Vector3(r.randf_range(-half + 2.0, half - 2.0), 0.0, r.randf_range(-half + 2.0, half - 2.0))
			if absf(p.x - c.x) < 3.5 or absf(p.z - c.z) < 3.5:
				continue  # off the paths
			if pond != Vector3.INF and Vector2(p.x - pond.x, p.z - pond.z).length() < 9.0:
				continue
			out["trees"].append(_tree(p, r, 0.75))
		for i in 6:
			var along := r.randf_range(-half + 4.0, half - 4.0)
			var on_x := i % 2 == 0
			var p := c + (Vector3(along, 0, 2.4) if on_x else Vector3(2.4, 0, along))
			out["props"].append({"type": "bench", "pos": p, "yaw": (PI if on_x else -PI * 0.5)})
			out["spawns"].append(c + (Vector3(along, 0, 0) if on_x else Vector3(0, 0, along)))
	else:
		# A plaza: paving, planted trees in a ring, benches, a monument.
		out["props"].append({"type": "monument", "pos": c, "yaw": r.randf() * TAU})
		var n := r.randi_range(6, 10)
		for i in n:
			var a := TAU * i / n
			var p := c + Vector3(cos(a), 0, sin(a)) * half * 0.62
			out["props"].append({"type": "planter", "pos": p, "yaw": a})
			out["trees"].append(_tree(p + Vector3(0, 0.45, 0), r, 0.6, "leafy"))
			var bp := c + Vector3(cos(a + PI / n), 0, sin(a + PI / n)) * half * 0.45
			out["props"].append({"type": "bench", "pos": bp, "yaw": -a - PI * 0.5})
			out["spawns"].append(c + Vector3(cos(a), 0, sin(a)) * half * 0.3)


## Owner: "the world should feel alive" (GTA, Spider-Man streets): café
## tables outside shops, newsboxes and mailboxes at the kerb, a street-name
## sign and bollards at the corner, a newsstand kiosk, manholes in the road
## (some steam: CityChunk), now and then roadworks with cones and barriers.
func _street_more(out: Dictionary, origin: Vector3, kind: String, r: GameRng) -> void:
	var kerb := ROAD * 0.5 + 1.0
	var back := ROAD * 0.5 + PAVEMENT - 0.9
	for along_x in [true, false]:
		var yaw := PI if along_x else -PI * 0.5
		if kind in ["downtown", "plaza"] and r.chance(0.35):
			var u := r.randf_range(15.0, CHUNK - 25.0)
			for k in r.randi_range(2, 4):
				var p := origin + (Vector3(u + k * 2.4, 0.0, back) if along_x else Vector3(back, 0.0, u + k * 2.4))
				out["props"].append({"type": "cafe", "pos": p, "yaw": yaw})
		for k in r.randi_range(0, 2):
			var typ: String = ["newsbox", "mailbox", "newsbox"][r.randi_range(0, 2)]
			var u2 := r.randf_range(10.0, CHUNK - 10.0)
			out["props"].append({"type": typ, "pos": origin + (Vector3(u2, 0.0, kerb + 0.2) if along_x else Vector3(kerb + 0.2, 0.0, u2)), "yaw": yaw})
		var m := r.randf_range(20.0, CHUNK - 20.0)
		var lane := ROAD * 0.25 * (1.0 if r.chance(0.5) else -1.0)
		out["props"].append({"type": "manhole", "pos": origin + (Vector3(m, 0.0, lane) if along_x else Vector3(lane, 0.0, m)), "yaw": 0.0,
			"steam": r.chance(0.3)})
	# The corner: a street sign and bollards.
	var corner := origin + Vector3(ROAD * 0.5 + 1.2, 0.0, ROAD * 0.5 + 1.2)
	out["props"].append({"type": "sign", "pos": corner + Vector3(1.0, 0, 0), "yaw": 0.0})
	for k in 3:
		out["props"].append({"type": "bollard", "pos": corner + Vector3(2.5 + k * 1.4, 0, -0.4), "yaw": 0.0})
	if kind == "plaza" or (kind == "downtown" and r.chance(0.3)):
		out["props"].append({"type": "kiosk", "pos": origin + Vector3(r.randf_range(30.0, 70.0), 0.0, back - 0.6), "yaw": PI})
	# British streets: a zebra crossing with Belisha beacons near a corner,
	# double yellow lines along the kerb, a red phone box, wheelie bins out
	# in front of houses, a burger van at the kerb now and then.
	if r.chance(0.45):
		var zx := r.randf_range(14.0, 22.0)
		out["props"].append({"type": "zebra", "pos": origin + Vector3(zx, 0.0, 0.0), "yaw": 0.0, "size": Vector3(2.8, 0.02, ROAD - 0.6)})
		for sz: float in [-1.0, 1.0]:
			out["props"].append({"type": "beacon", "pos": origin + Vector3(zx + 1.8, 0.0, sz * (ROAD * 0.5 + 0.45)), "yaw": 0.0})
	for along_x2 in [true, false]:
		if r.chance(0.6):
			var u3 := r.randf_range(8.0, 30.0)
			var len3 := r.randf_range(15.0, 40.0)
			var mid := u3 + len3 * 0.5
			out["props"].append({"type": "yellow", "pos": origin + (Vector3(mid, 0.0, ROAD * 0.5 - 0.3) if along_x2 else Vector3(ROAD * 0.5 - 0.3, 0.0, mid)),
				"yaw": 0.0 if along_x2 else PI * 0.5, "size": Vector3(len3, 0.02, 0.3)})
	if kind != "park" and r.chance(0.3):
		out["props"].append({"type": "phonebox", "pos": origin + Vector3(ROAD * 0.5 + PAVEMENT - 0.9, 0.0, r.randf_range(14.0, 30.0)), "yaw": -PI * 0.5})
	if kind == "residential":
		for k in r.randi_range(3, 7):
			var u4 := r.randf_range(10.0, CHUNK - 10.0)
			var along := r.chance(0.5)
			var back2 := ROAD * 0.5 + PAVEMENT - 0.45
			for j in r.randi_range(1, 3):
				var p4 := origin + (Vector3(u4 + j * 0.7, 0.0, back2) if along else Vector3(back2, 0.0, u4 + j * 0.7))
				out["props"].append({"type": "wheelie", "pos": p4, "yaw": 0.0 if along else PI * 0.5})
	if (kind == "downtown" or kind == "plaza") and r.chance(0.22):
		out["props"].append({"type": "foodvan", "pos": origin + Vector3(r.randf_range(25.0, 70.0), 0.0, ROAD * 0.5 - 1.25), "yaw": PI * 0.5})
	if r.chance(0.18):
		# Roadworks: a coned-off strip of gutter with a barrier (clear of the
		# lanes, so traffic neither drives through nor queues behind it).
		var w := r.randf_range(25.0, 70.0)
		var gutter := ROAD * 0.5 - 0.6
		for k in 5:
			out["props"].append({"type": "cone", "pos": origin + Vector3(w + k * 1.6, 0.0, gutter), "yaw": 0.0})
		out["props"].append({"type": "barrier", "pos": origin + Vector3(w + 3.2, 0.0, gutter - 0.5), "yaw": 0.0})


## Industry: a couple of big sheds in their yard.
func _warehouses(out: Dictionary, origin: Vector3, inner: float, lot: float, rng: GameRng) -> void:
	var n := rng.randi_range(1, 2)
	var pw := (lot - 6.0 * (n - 1)) / n
	for i in n:
		var w := pw * rng.randf_range(0.7, 0.95)
		var d := lot * rng.randf_range(0.45, 0.8)
		var floors := rng.randi_range(2, 4)
		out["buildings"].append({"pos": origin + Vector3(inner + i * (pw + 6.0) + pw * 0.5, 0.0, inner + d * 0.5 + 2.0),
			"size": Vector3(w, floors * FLOOR_H, d), "floors": floors,
			"tint": TINTS[rng.randi_range(0, TINTS.size() - 1)], "style": 0})


static var _shops: Dictionary = {}


static func shop_types() -> Dictionary:
	if _shops.is_empty():
		var d: Variant = JSON.parse_string(FileAccess.get_file_as_string("res://data/shops.json"))
		_shops = (d as Dictionary).get("types", {}) if d is Dictionary else {}
	return _shops


func _pick_shop(kind: String, r: GameRng) -> String:
	var types := shop_types()
	var total := 0.0
	for k: String in types:
		total += float((types[k]["weight"] as Dictionary).get(kind, 0.5))
	var x := r.randf() * total
	for k: String in types:
		x -= float((types[k]["weight"] as Dictionary).get(kind, 0.5))
		if x <= 0.0:
			return k
	return "corner"


## A British block: terraced rows round the edge, fronts on the pavement,
## backs on a yard. Each row is a few buildings (2-5 storeys; towns taller
## in the middle of the city), and each building's ground floor is shop
## units (the town centre) or houses with a shop on the corner (homes).
## Some central blocks have a taller block in the yard. Building spec adds
## "row": true, "front" (outward normal), "roof" (pitched|flat), "shops":
## [{off, w, type, name}] (off along the front from the centre), "houses".
func _terraces(out: Dictionary, origin: Vector3, inner: float, lot: float, kind: String, dist_k: float, rng: GameRng, deco: GameRng) -> void:
	var home := kind == "residential" or kind == "georgian"
	var depth := rng.randf_range(10.0, 13.0) if home else rng.randf_range(11.0, 15.0)
	var lo := inner
	var hi := CHUNK - inner
	# Sides: [front normal, along-axis is x?, fixed coordinate, from, to]
	var sides := [
		[Vector3(0, 0, -1), true, lo + depth * 0.5, lo, hi],
		[Vector3(0, 0, 1), true, hi - depth * 0.5, lo, hi],
		[Vector3(-1, 0, 0), false, lo + depth * 0.5, lo + depth, hi - depth],
		[Vector3(1, 0, 0), false, hi - depth * 0.5, lo + depth, hi - depth],
	]
	var types := shop_types()
	for sd: Array in sides:
		var front: Vector3 = sd[0]
		var along_x: bool = sd[1]
		var t: float = sd[3]
		var end: float = sd[4]
		var first := true
		while end - t > 5.0:
			var seg := minf(rng.randf_range(16.0, 30.0) if home else rng.randf_range(12.0, 26.0), end - t)
			if end - t - seg < 6.0:
				seg = end - t  # no sliver left at the end
			var floors := rng.randi_range(2, 3) if home else rng.randi_range(3, 4) + int(round(dist_k * rng.randf_range(0.0, 2.5)))
			var c_along := t + seg * 0.5
			var pos := origin + (Vector3(c_along, 0.0, sd[2]) if along_x else Vector3(sd[2], 0.0, c_along))
			var size := Vector3(seg, floors * FLOOR_H, depth) if along_x else Vector3(depth, floors * FLOOR_H, seg)
			var style: int = (3 if deco.randf() < 0.75 else 0) if home else [0, 1, 2, 3, 3][deco.randi_range(0, 4)]
			# Ground floor units along the front.
			var shops: Array = []
			var houses := 0
			var u := -seg * 0.5
			var last := t + seg >= end - 0.01
			while seg * 0.5 - u > 3.5:
				var w := minf(rng.randf_range(5.0, 7.5), seg * 0.5 - u)
				var corner_unit := (first and u == -seg * 0.5) or (last and seg * 0.5 - u - w < 3.5)
				var is_shop := not home or (corner_unit and rng.chance(0.6))
				if is_shop:
					var ty := _pick_shop(kind, rng)
					if bool((types[ty] as Dictionary).get("wide", false)) and seg * 0.5 - u > 11.0:
						w = minf(rng.randf_range(10.0, 14.0), seg * 0.5 - u)
					var names: Array = types[ty]["names"]
					shops.append({"off": u + w * 0.5, "w": w, "type": ty, "name": names[rng.randi_range(0, names.size() - 1)]})
				else:
					houses += 1
				u += w
			out["buildings"].append({"pos": pos, "size": size, "floors": floors,
				"tint": TINTS[rng.randi_range(0, TINTS.size() - 1)], "style": style,
				"row": true, "front": front, "roof": "pitched" if home or (floors <= 3 and deco.chance(0.4)) else "flat",
				"shops": shops, "houses": houses})
			t += seg
			first = false
			if rng.chance(0.12) and end - t > 10.0:
				t += rng.randf_range(1.5, 2.5)  # an alley between rows
	out["yard"] = {"depth": depth, "home": home, "tower": Vector3.ZERO}
	# A taller block in the yard of some central blocks (the skyline).
	if not home and dist_k > 0.6 and rng.chance(0.5):
		var yard := lot - depth * 2.0 - 6.0
		if yard > 14.0:
			var w2 := rng.randf_range(14.0, minf(yard, 30.0))
			var d2 := rng.randf_range(14.0, minf(yard, 30.0))
			var floors2 := int(round(lerpf(7.0, 22.0, pow(rng.randf(), 1.3) * dist_k)))
			out["buildings"].append({"pos": origin + Vector3(CHUNK * 0.5, 0.0, CHUNK * 0.5), "size": Vector3(w2, floors2 * FLOOR_H, d2),
				"floors": floors2, "tint": TINTS[rng.randi_range(0, TINTS.size() - 1)], "style": [0, 1, 2][deco.randi_range(0, 2)]})
			out["yard"]["tower"] = Vector3(w2, 0.0, d2)


static var _plan: Dictionary = {}
const PLAN_KINDS := {"H": "downtown", "R": "residential", "E": "estate", "O": "offices", "S": "plaza", "P": "park",
	"I": "industrial", "~": "water", "M": "mall", "T": "station", ".": "fields",
	"W": "sea", "B": "beach", "J": "pier", "A": "seafront", "Q": "harbour",
	"C": "curry", "N": "chinatown", "K": "caribbean", "G": "georgian", "U": "student"}
## Terraced districts with their own shops, colours and street dressing.
const CULTURES := ["curry", "chinatown", "caribbean", "georgian", "student", "seafront"]
const CULTURE_TINTS := {
	"curry": [Color(0.72, 0.38, 0.26), Color(0.66, 0.3, 0.22), Color(0.82, 0.62, 0.4), Color(0.58, 0.28, 0.22)],
	"chinatown": [Color(0.8, 0.74, 0.62), Color(0.62, 0.22, 0.18), Color(0.86, 0.82, 0.72), Color(0.7, 0.3, 0.22)],
	"caribbean": [Color(0.95, 0.75, 0.25), Color(0.3, 0.68, 0.5), Color(0.9, 0.45, 0.3), Color(0.4, 0.6, 0.85), Color(0.85, 0.4, 0.55)],
	"georgian": [Color(0.92, 0.89, 0.8), Color(0.88, 0.84, 0.74), Color(0.95, 0.93, 0.88)],
	"student": [Color(0.6, 0.34, 0.26), Color(0.5, 0.5, 0.52), Color(0.7, 0.45, 0.3), Color(0.42, 0.44, 0.5)],
	"seafront": [Color(0.95, 0.82, 0.85), Color(0.75, 0.88, 0.92), Color(0.98, 0.93, 0.7), Color(0.78, 0.92, 0.8), Color(0.98, 0.97, 0.95)],
}
## Shop types you can walk into, and what kind of room (Interior).
const INSIDE := {
	"pub": "bar", "studentbar": "bar", "rumbar": "bar", "winebar": "bar",
	"chippy": "takeaway", "kebab": "takeaway", "chicken": "takeaway", "curry": "takeaway", "chinese": "takeaway",
	"pizza": "takeaway", "jerk": "takeaway", "patty": "takeaway", "dimsum": "takeaway", "icecream": "takeaway",
	"bakery": "takeaway", "bubbletea": "takeaway",
	"cafe": "cafe", "bistro": "cafe", "deli": "cafe",
	"corner": "shop", "bossman": "shop", "pound": "shop", "grocer": "shop", "asiamart": "shop", "halal": "shop",
	"chemist": "shop", "sweets": "shop", "supermarket": "shop",
	"charity": "rails", "vintage": "rails", "rock": "rails", "sari": "rails", "surf": "rails", "records": "rails",
	"phone": "counter", "vape": "counter", "pawn": "counter", "print": "counter", "herbal": "counter", "antiques": "counter",
	"estate": "office", "bnb": "office", "florist": "florist",
	"bookies": "bookies", "launderette": "launderette", "barber": "barber", "braids": "barber", "nails": "barber",
	"tattoo": "barber", "arcade": "arcade", "karaoke": "arcade",
}
## How many shops of a room kind are open to walk in (owner: "most shops
## are just plain walls"). The rest are too narrow (< 4 m) or shuttered.
const INSIDE_SHARE := {"bar": 0.9, "takeaway": 0.85, "cafe": 0.8, "shop": 0.75}
## Blocks with no roads round them (water to the horizon).
const ROADLESS := ["sea"]
## Off for generators that want the old random districts (some tests).
var use_plan := true


static func plan() -> Dictionary:
	if _plan.is_empty():
		var d: Variant = JSON.parse_string(FileAccess.get_file_as_string("res://data/map/town.json"))
		_plan = d if d is Dictionary else {"rows": []}
	return _plan


## The district of block (cx, cz) from the town plan; "fields" outside it;
## "" if there is no plan.
func kind_at(cx: int, cz: int) -> String:
	if not use_plan:
		return ""
	var p := plan()
	var rows: Array = p.get("rows", [])
	if rows.is_empty():
		return ""
	var o: Array = p.get("origin_chunk", [0, 0])
	var c := cx - int(o[0])
	var r := cz - int(o[1])
	if r < 0 or r >= rows.size() or c < 0 or c >= String(rows[r]).length():
		# Beyond the plan: the sea goes on to the horizon; anything else is fields.
		var rr := clampi(r, 0, rows.size() - 1)
		var cc := clampi(c, 0, String(rows[rr]).length() - 1)
		return "sea" if String(rows[rr])[cc] == "W" else "fields"
	return String(PLAN_KINDS.get(String(rows[r])[c], "residential"))


## The world z where open sea begins (the first plan row that is all sea),
## or INF. The skyline and the far ground stop there.
func sea_z() -> float:
	if not use_plan:
		return INF
	var p := plan()
	var rows: Array = p.get("rows", [])
	var o: Array = p.get("origin_chunk", [0, 0])
	for r in rows.size():
		if String(rows[r]).replace("W", "") == "":
			return float(int(o[1]) + r) * CHUNK
	return INF


## The district's name for the card you see entering it ("" for none).
func district_name(cx: int, cz: int) -> String:
	var k := kind_at(cx, cz)
	if k == "":
		return ""
	return str((plan().get("names", {}) as Dictionary).get(k, ""))


## Is there a road along the block edge through `p` (a point on a grid line)?
## Not if a block beside it is sea, nor between two beach blocks (sand).
func road_at(p: Vector3) -> bool:
	if not use_plan:
		return true
	var fx := p.x / CHUNK
	var fz := p.z / CHUNK
	var on_x := absf(fz - roundf(fz)) < absf(fx - roundf(fx))  # a road running along x (fixed z)
	var a := Vector2i(floori(fx), roundi(fz) - 1) if on_x else Vector2i(roundi(fx) - 1, floori(fz))
	var b := Vector2i(floori(fx), roundi(fz)) if on_x else Vector2i(roundi(fx), floori(fz))
	var ka := kind_at(a.x, a.y)
	var kb := kind_at(b.x, b.y)
	if ka in ROADLESS or kb in ROADLESS:
		return false
	var sandy := ["beach", "pier"]
	return not (ka in sandy and kb in sandy)


## Offices: glass and stone towers on a plaza-like lot.
func _towers(out: Dictionary, origin: Vector3, inner: float, lot: float, dist_k: float, rng: GameRng, deco: GameRng) -> void:
	var n := rng.randi_range(1, 2)
	var pw := lot / n
	for i in n:
		for j in n:
			if rng.chance(0.15):
				continue
			var w := pw * rng.randf_range(0.55, 0.85)
			var d := pw * rng.randf_range(0.55, 0.85)
			var floors := int(round(lerpf(8.0, 30.0, pow(rng.randf(), 1.2) * dist_k)))
			out["buildings"].append({"pos": origin + Vector3(inner + pw * (i + 0.5), 0.0, inner + pw * (j + 0.5)),
				"size": Vector3(w, floors * FLOOR_H, d), "floors": floors,
				"tint": TINTS[rng.randi_range(0, TINTS.size() - 1)], "style": [1, 2, 2, 0][deco.randi_range(0, 3)]})
	out["kind_ground"] = "plaza"


## A tower-block estate: two or three slab blocks in grass, trees between.
func _estate(out: Dictionary, origin: Vector3, inner: float, lot: float, rng: GameRng, deco: GameRng) -> void:
	var n := rng.randi_range(2, 3)
	for i in n:
		var along_x := rng.chance(0.5)
		var floors := rng.randi_range(10, 17)
		var size := Vector3(rng.randf_range(26.0, 36.0), floors * FLOOR_H, rng.randf_range(11.0, 14.0))
		if not along_x:
			size = Vector3(size.z, size.y, size.x)
		var p := origin + Vector3(inner + lot * (0.25 + 0.5 * float(i % 2)), 0.0, inner + lot * (0.22 + 0.56 * float(i / 2) + (0.25 if n == 2 and i == 1 else 0.0)))
		out["buildings"].append({"pos": p, "size": size, "floors": floors,
			"tint": [Color(0.72, 0.7, 0.66), Color(0.62, 0.5, 0.42), Color(0.8, 0.78, 0.74)][rng.randi_range(0, 2)], "style": 0})
	for i in rng.randi_range(5, 10):
		out["trees"].append(_tree(origin + Vector3(inner + deco.randf_range(4.0, lot - 4.0), 0.0, inner + deco.randf_range(4.0, lot - 4.0)), deco, 0.8, "leafy"))
	out["kind_ground"] = "park"


## The shopping centre: one big low building with glazed entrances and its
## name in lights; two blocks of the plan make two halves (named once).
func _mall(out: Dictionary, origin: Vector3, inner: float, lot: float, cx: int, cz: int, rng: GameRng) -> void:
	var names: Array = (shop_types().get("mall", {}) as Dictionary).get("names", ["Kingsgate Shopping Centre"])
	out["buildings"].append({"pos": origin + Vector3(CHUNK * 0.5, 0.0, CHUNK * 0.5), "size": Vector3(lot - 2.0, 3 * FLOOR_H + 2.0, lot - 2.0),
		"floors": 3, "tint": Color(0.86, 0.84, 0.8), "style": 2, "landmark": "mall",
		"name": names[absi(cx * 7 + cz * 13) % names.size()]})


## The railway station: a long hall with a clock and its name, platforms
## and a canopy behind, rails along the block.
func _station(out: Dictionary, origin: Vector3, inner: float, lot: float, rng: GameRng) -> void:
	var names: Array = (shop_types().get("station", {}) as Dictionary).get("names", ["Central Station"])
	out["buildings"].append({"pos": origin + Vector3(CHUNK * 0.5, 0.0, inner + 9.0), "size": Vector3(lot - 10.0, 9.0, 16.0),
		"floors": 2, "tint": Color(0.66, 0.34, 0.26), "style": 3, "landmark": "station", "name": names[0],
		"front": Vector3(0, 0, -1)})
	out["props"].append({"type": "platforms", "pos": origin + Vector3(CHUNK * 0.5, 0.0, inner + 30.0), "yaw": 0.0, "size": Vector3(lot, 1.0, 30.0)})


## Fields past the edge of town: grass, hedges, a few trees.
func _fields(out: Dictionary, origin: Vector3, inner: float, lot: float, deco: GameRng) -> void:
	for i in deco.randi_range(2, 6):
		out["trees"].append(_tree(origin + Vector3(inner + deco.randf_range(3.0, lot - 3.0), 0.0, inner + deco.randf_range(3.0, lot - 3.0)), deco, 0.9))
	out["kind_ground"] = "park"


func _tree(p: Vector3, r: GameRng, size_k := 1.0, kind := "") -> Dictionary:
	var k := kind if kind != "" else ("conifer" if r.chance(0.25) else "leafy")
	return {"pos": p, "h": r.randf_range(6.0, 11.0) * size_k, "r": r.randf_range(2.2, 3.6) * size_k, "kind": k, "seed": r.randi_range(0, 1 << 30)}


## Pavement life: street trees (more in homes and parks, few downtown),
## benches, bins, hydrants, a bus shelter, traffic lights at the corner.
func _street_life(out: Dictionary, origin: Vector3, kind: String, r: GameRng) -> void:
	var kerb := ROAD * 0.5 + 1.1
	var back := ROAD * 0.5 + PAVEMENT - 0.7
	var tree_gap := float({"downtown": 22.0, "residential": 12.0, "industrial": 0.0, "park": 11.0, "plaza": 14.0,
		"estate": 12.0, "offices": 18.0, "mall": 16.0, "station": 0.0, "fields": 0.0, "water": 16.0}.get(kind, 14.0))
	for along_x in [true, false]:
		var t := 9.0
		while tree_gap > 0.0 and t < CHUNK - 9.0:
			# Not on a lamp (they stand at 12.5, 37.5, ...).
			if absf(fposmod(t - 12.5, 25.0)) > 3.0 and absf(fposmod(t - 12.5, 25.0)) < 22.0:
				var p := origin + (Vector3(t, 0.0, kerb) if along_x else Vector3(kerb, 0.0, t))
				out["trees"].append(_tree(p, r, 0.8 if kind == "downtown" else 0.9, "leafy"))
			t += tree_gap * r.randf_range(0.85, 1.15)
		for i in r.randi_range(1, 3):
			var u := r.randf_range(8.0, CHUNK - 8.0)
			var typ: String = ["bench", "bin", "bin", "hydrant"][r.randi_range(0, 3)]
			var off := back if typ == "bench" else kerb + 0.3
			var p := origin + (Vector3(u, 0.0, off) if along_x else Vector3(off, 0.0, u))
			var yaw := PI if along_x else -PI * 0.5
			out["props"].append({"type": typ, "pos": p, "yaw": yaw})
	if r.chance(0.4) and kind != "industrial":
		var u := r.randf_range(20.0, CHUNK - 20.0)
		out["props"].append({"type": "shelter", "pos": origin + Vector3(u, 0.0, back - 0.3), "yaw": PI})
	if kind == "industrial":
		for i in r.randi_range(2, 6):
			var p := origin + Vector3(r.randf_range(22.0, CHUNK - 22.0), 0.0, r.randf_range(22.0, CHUNK - 22.0))
			out["props"].append({"type": "container", "pos": p, "yaw": r.randf() * PI})
	# Traffic lights on this block's corner of the junction.
	out["props"].append({"type": "light", "pos": origin + Vector3(ROAD * 0.5 + 0.5, 0.0, ROAD * 0.5 + 0.5), "yaw": PI * 0.25})


## Chunk coordinate containing world point `p`.
static func coord_of(p: Vector3) -> Vector2i:
	return Vector2i(floori(p.x / CHUNK), floori(p.z / CHUNK))



## Behind the rows (owner: "what's with all this empty space?"). Homes: a
## back garden behind every house (fences between, a lawn, maybe a shed, a
## washing line, a tree; a back fence or wall with a gate), a back alley
## inside them, and the middle as allotments, lock-up garages or a green.
## Shops: walled service yards (big bins, rubbish bags, pallets, a skip),
## a service road, and a car park (or the tall block) in the middle. From
## its own stream and appended after everything else, so older layouts and
## saved damage (prop and tree indices) stay where they were.
func _yards(out: Dictionary, origin: Vector3, inner: float, depth: float, home: bool, tower: Vector3, r: GameRng) -> void:
	var a := inner + depth
	var b := CHUNK - inner - depth
	if b - a < 24.0:
		return
	var g := r.randf_range(10.0, 13.0) if home else r.randf_range(7.0, 9.0)
	var lane := 3.0 if home else 4.0
	var props: Array = out["props"]
	# [row back (fixed coordinate), inward sign, along x?, from, to]
	var sides := [[a, 1.0, true, a, b], [b, -1.0, true, a, b], [a, 1.0, false, a + g, b - g], [b, -1.0, false, a + g, b - g]]
	for sd: Array in sides:
		var back: float = sd[0]
		var sg: float = sd[1]
		var ax: bool = sd[2]
		var far := back + sg * g
		var yaw_div := PI * 0.5 if ax else 0.0  # dividers run across the band
		var yaw_row := 0.0 if ax else PI * 0.5  # the back fence runs along the row
		var t: float = sd[3]
		var t1: float = sd[4]
		while t1 - t > 2.5:
			var w := minf(r.randf_range(4.8, 6.2) if home else r.randf_range(6.0, 9.0), t1 - t)
			if t1 - t - w < 2.5:
				w = t1 - t
			var c := t + w * 0.5
			# Divider at the start of the plot (the corner plots close on the walls).
			if t > float(sd[3]) + 0.1:
				props.append({"type": "fence" if home else "wall", "pos": _yat(origin, ax, t, back + sg * g * 0.5),
					"yaw": yaw_div, "size": Vector3(g, 1.8 if home else 2.2, 0.1)})
			# The back boundary with a gate (a wider one for the shops' yards).
			var gate := 1.0 if home else 2.6
			if w - gate < 1.0:
				gate = 0.0  # too narrow for a gate: a closed back
			var wall_home := home and r.chance(0.35)
			props.append({"type": "wall" if (wall_home or not home) else "fence", "pos": _yat(origin, ax, t + (w - gate) * 0.5, far),
				"yaw": yaw_row, "size": Vector3(w - gate, 1.8 if home else 2.2, 0.1)})
			if home:
				var lawn_d := g - 2.2
				if r.chance(0.78):
					props.append({"type": "lawn", "pos": _yat(origin, ax, c, back + sg * (1.6 + lawn_d * 0.5)),
						"size": Vector3(w - 0.3, 0.02, lawn_d) if ax else Vector3(lawn_d, 0.02, w - 0.3)})
				if r.chance(0.4):
					props.append({"type": "shed", "pos": _yat(origin, ax, c + (w * 0.5 - 1.5) * (1.0 if r.chance(0.5) else -1.0), far - sg * 1.3),
						"yaw": yaw_row + (0.0 if sg > 0.0 else PI)})
				elif r.chance(0.15):
					out["trees"].append(_tree(_yat(origin, ax, c, far - sg * 2.2), r, 0.7))
				if r.chance(0.3):
					props.append({"type": "washing", "pos": _yat(origin, ax, c, back + sg * g * 0.45), "yaw": yaw_div, "size": Vector3(g * 0.5, 0, 0)})
			else:
				var n_bins := r.randi_range(0, 2)
				for k in n_bins:
					props.append({"type": "biffa", "pos": _yat(origin, ax, t + 1.0 + k * 1.5, back + sg * 1.1), "yaw": yaw_row})
				if r.chance(0.55):
					props.append({"type": "bags", "pos": _yat(origin, ax, c + 0.8, back + sg * 1.0), "yaw": r.randf_range(0.0, TAU)})
				if r.chance(0.3):
					props.append({"type": "pallets", "pos": _yat(origin, ax, t + w - 1.2, back + sg * (g * 0.5)), "yaw": yaw_row})
				if w > 6.5 and r.chance(0.14):
					props.append({"type": "skip", "pos": _yat(origin, ax, c, far - sg * 2.0), "yaw": yaw_row})
			t += w
		# The back alley / service road just inside the gardens or yards.
		var l0 := a + g if ax else a + g + lane
		var l1 := b - g if ax else b - g - lane
		props.append({"type": "tarmac", "pos": _yat(origin, ax, (l0 + l1) * 0.5, far + sg * lane * 0.5),
			"size": Vector3(l1 - l0, 0.02, lane) if ax else Vector3(lane, 0.02, l1 - l0)})
	# The middle.
	var m0 := a + g + lane
	var m1 := b - g - lane
	var ms := m1 - m0
	if ms < 8.0:
		return
	var mc := origin + Vector3((m0 + m1) * 0.5, 0.0, (m0 + m1) * 0.5)
	if not home:
		props.append({"type": "tarmac", "pos": mc, "size": Vector3(ms, 0.02, ms)})
		if tower != Vector3.ZERO:
			for k in r.randi_range(1, 3):
				props.append({"type": "skip" if r.chance(0.4) else "biffa", "pos": mc + Vector3(tower.x * 0.5 + 2.5, 0, (k - 1) * 3.0), "yaw": PI * 0.5})
			return
		# A car park: rows of bays facing a central aisle, cars in some.
		var bay_w := 2.5
		var bay_d := 5.0
		var rows := maxi(1, int((ms - 1.0) / (bay_d * 2.0 + 6.0)))
		for row in rows:
			var zc := m0 + 0.5 + row * (bay_d * 2.0 + 6.0)
			for side_i in 2:
				var bz := zc + (bay_d * 0.5 if side_i == 0 else bay_d * 1.5 + 6.0)
				var nb := int((ms - 2.0) / bay_w)
				for k in nb + 1:
					var bx := m0 + 1.0 + k * bay_w
					props.append({"type": "bay", "pos": origin + Vector3(bx, 0, bz), "size": Vector3(0.1, 0.02, bay_d)})
					if k < nb and r.chance(0.35):
						out["cars"].append({"pos": origin + Vector3(bx + bay_w * 0.5, 0.15, bz), "yaw": 0.0 if side_i == 0 else PI})
		props.append({"type": "paydisplay", "pos": mc + Vector3(-ms * 0.5 + 0.6, 0, 0), "yaw": PI * 0.5})
		return
	var roll := r.randf()
	if roll < 0.35:
		# Allotments: soil plots in a grid, sheds, a greenhouse or two, water butts.
		var px := 5.0
		var pz := 8.0
		var nx := int(ms / (px + 1.0))
		var nz := int(ms / (pz + 1.0))
		for i in nx:
			for j in nz:
				var pc := origin + Vector3(m0 + (i + 0.5) * (ms / nx), 0, m0 + (j + 0.5) * (ms / nz))
				props.append({"type": "plot", "pos": pc, "size": Vector3(px, 0.05, pz), "seed": r.randi_range(0, 1 << 20)})
				var extra := r.randf()
				if extra < 0.22:
					props.append({"type": "shed", "pos": pc + Vector3(0, 0, pz * 0.5 - 0.6), "yaw": PI})
				elif extra < 0.32:
					props.append({"type": "greenhouse", "pos": pc + Vector3(0, 0, pz * 0.5 - 0.9), "yaw": 0.0})
				elif extra < 0.45:
					props.append({"type": "bin", "pos": pc + Vector3(px * 0.5 - 0.3, 0, -pz * 0.5 + 0.3)})
	elif roll < 0.7:
		# Lock-up garages in two rows across a tarmac court.
		props.append({"type": "tarmac", "pos": mc, "size": Vector3(ms, 0.02, ms)})
		for sgn: float in [-1.0, 1.0]:
			props.append({"type": "garages", "pos": mc + Vector3(0, 0, sgn * (ms * 0.5 - 3.0)), "yaw": 0.0 if sgn < 0.0 else PI,
				"size": Vector3(minf(ms - 2.0, 36.0), 2.5, 5.6)})
		for k in r.randi_range(0, 2):
			out["cars"].append({"pos": mc + Vector3(r.randf_range(-ms * 0.3, ms * 0.3), 0.15, r.randf_range(-2.0, 2.0)), "yaw": PI * 0.5})
	else:
		# A green: grass, trees, benches.
		props.append({"type": "lawn", "pos": mc, "size": Vector3(ms, 0.02, ms)})
		for k in r.randi_range(3, 6):
			out["trees"].append(_tree(mc + Vector3(r.randf_range(-ms * 0.4, ms * 0.4), 0, r.randf_range(-ms * 0.4, ms * 0.4)), r))
		for k in 2:
			props.append({"type": "bench", "pos": mc + Vector3((k * 2 - 1) * ms * 0.2, 0, 0), "yaw": float(k) * PI})


func _yat(origin: Vector3, along_x: bool, along: float, across: float) -> Vector3:
	return origin + (Vector3(along, 0.0, across) if along_x else Vector3(across, 0.0, along))



## A cultural quarter's look: its palette on every building, and its street
## dressing across the roads (owner: "different vibes and cultures").
##   curry      festoon lights strung across the street, warm brick
##   chinatown  red lanterns across the street, a paifang gate on one road
##   caribbean  carnival bunting, bright paintwork
##   georgian   cream stucco, iron railings, bay trees in tubs
##   student    bike racks, flyposted boards, bins overflowing
##   seafront   pastel paint, bunting, benches facing the sea
func _culture(out: Dictionary, origin: Vector3, kind: String, r: GameRng) -> void:
	var tints: Array = CULTURE_TINTS[kind]
	for b: Dictionary in out["buildings"]:
		b["tint"] = tints[r.randi_range(0, tints.size() - 1)]
		if kind == "georgian":
			b["style"] = 1
			b["roof"] = "flat"
		elif kind == "seafront":
			b["style"] = r.randi_range(0, 1)
	var props: Array = out["props"]
	var span := ROAD + PAVEMENT * 2.0
	for i in 4:
		var t := 14.0 + i * 24.0 + r.randf_range(-3.0, 3.0)
		match kind:
			"curry", "seafront", "caribbean", "chinatown":
				var what: String = {"curry": "festoon", "seafront": "bunting", "caribbean": "bunting", "chinatown": "lanterns"}[kind]
				props.append({"type": what, "pos": origin + Vector3(t, 0, 0), "yaw": PI * 0.5, "size": Vector3(span, 0, 0)})
				props.append({"type": what, "pos": origin + Vector3(0, 0, t), "yaw": 0.0, "size": Vector3(span, 0, 0)})
			"georgian":
				props.append({"type": "baytree", "pos": origin + Vector3(t, 0, ROAD * 0.5 + PAVEMENT - 0.5)})
				props.append({"type": "railing", "pos": origin + Vector3(t + 6.0, 0, ROAD * 0.5 + PAVEMENT - 0.2), "yaw": 0.0, "size": Vector3(10.0, 1.0, 0.05)})
			"student":
				props.append({"type": "bikes", "pos": origin + Vector3(t, 0, ROAD * 0.5 + 1.2), "yaw": 0.0})
				props.append({"type": "flyposts", "pos": origin + Vector3(ROAD * 0.5 + PAVEMENT - 0.3, 0, t), "yaw": PI * 0.5})
	if kind == "chinatown" and r.chance(0.6):
		# The gate across the street on the block's west edge.
		props.append({"type": "gate", "pos": origin + Vector3(0, 0, 50.0), "yaw": 0.0, "size": Vector3(ROAD + 2.4, 0, 0)})


## A beach below the promenade: road and prom on the north side, a sea wall,
## sand to the water with groynes, beach huts at the foot of the wall,
## deckchairs and windbreaks, a lifeguard chair; with `pier`, the pier runs
## from the prom out over the sand and 140 m into the sea.
const PROM_D := 12.0      ## promenade depth (m) beyond the road
const SAND_Y := -1.1      ## sand surface below the prom


func _beach(out: Dictionary, origin: Vector3, pier: bool, r: GameRng) -> void:
	out["kind_ground"] = "beach"
	out["buildings"].clear()
	out["trees"].clear()
	# Only the north road (the prom road); people stand on the prom.
	out["lamps"] = [origin + Vector3(12.5, 0, ROAD * 0.5 + 0.6), origin + Vector3(37.5, 0, ROAD * 0.5 + 0.6), origin + Vector3(62.5, 0, ROAD * 0.5 + 0.6), origin + Vector3(87.5, 0, ROAD * 0.5 + 0.6)]
	var keep: Array = []
	for c: Dictionary in out["cars"]:
		if absf((c["pos"] as Vector3).z - origin.z - (ROAD * 0.5 - 0.95)) < 0.5:
			keep.append(c)
	out["cars"] = keep
	var prom_z := ROAD * 0.5 + PROM_D
	out["spawns"] = []
	for i in 6:
		out["spawns"].append(origin + Vector3(8.0 + i * 16.0, 0.0, ROAD * 0.5 + 4.0))
	var props: Array = out["props"]
	props.clear()
	props.append({"type": "railing", "pos": origin + Vector3(50.0, 0, prom_z - 0.2), "yaw": 0.0, "size": Vector3(100.0, 1.05, 0.05)})
	for i in 5:
		props.append({"type": "bench", "pos": origin + Vector3(10.0 + i * 20.0, 0, prom_z - 1.2), "yaw": PI})
		props.append({"type": "bin", "pos": origin + Vector3(16.0 + i * 20.0, 0, prom_z - 0.8)})
	if r.chance(0.6):
		props.append({"type": "foodvan", "pos": origin + Vector3(r.randf_range(20, 80), 0, ROAD * 0.5 + 3.0), "yaw": PI * 0.5})
	# Beach huts under the wall: a row of colours.
	var hx := 4.0
	while hx < 96.0:
		if not (pier and absf(hx - 50.0) < 6.0):
			props.append({"type": "beachhut", "pos": origin + Vector3(hx, SAND_Y, prom_z + 1.6), "yaw": PI, "seed": r.randi_range(0, 99)})
		hx += 3.2
	# Groynes into the sea, deckchairs and windbreaks between them.
	for gx: float in [18.0, 82.0]:
		props.append({"type": "groyne", "pos": origin + Vector3(gx, SAND_Y, prom_z + 5.0), "yaw": PI * 0.5, "size": Vector3(CHUNK - prom_z - 5.0 + 30.0, 0, 0)})
	for i in r.randi_range(6, 12):
		var p := origin + Vector3(r.randf_range(6.0, 94.0), SAND_Y, r.randf_range(prom_z + 6.0, CHUNK - 18.0))
		if pier and absf(p.x - origin.x - 50.0) < 6.0:
			continue
		props.append({"type": "deckchair" if r.chance(0.7) else "windbreak", "pos": p, "yaw": r.randf_range(2.6, 3.7), "seed": r.randi_range(0, 99)})
	if r.chance(0.5):
		props.append({"type": "lifeguard", "pos": origin + Vector3(r.randf_range(30, 70), SAND_Y, CHUNK - 30.0), "yaw": PI})
	if pier:
		props.append({"type": "pier", "pos": origin + Vector3(50.0, 0, prom_z), "yaw": 0.0, "size": Vector3(8.0, 0, CHUNK - prom_z + 140.0)})


## A fishing harbour: the water inside quay walls (built like the river),
## fishing boats moored along the quays, bollards, crates, nets, pots.
func _harbour(out: Dictionary, origin: Vector3, r: GameRng) -> void:
	out["kind_ground"] = "water"
	out["buildings"].clear()
	out["trees"].clear()
	var props: Array = out["props"]
	var inner := ROAD * 0.5 + PAVEMENT
	for i in r.randi_range(4, 7):
		var side := r.randi_range(0, 3)
		var t := r.randf_range(inner + 10.0, CHUNK - inner - 10.0)
		var off := inner + 4.5
		var pos := [Vector3(t, 0, off), Vector3(t, 0, CHUNK - off), Vector3(off, 0, t), Vector3(CHUNK - off, 0, t)][side] as Vector3
		var yaw := [PI * 0.5, PI * 0.5, 0.0, 0.0][side] as float
		props.append({"type": "boat", "pos": origin + pos + Vector3(0, -1.6, 0), "yaw": yaw + (PI if r.chance(0.5) else 0.0), "seed": r.randi_range(0, 99)})
	for i in 10:
		var a := r.randi_range(0, 3)
		var t2 := r.randf_range(inner + 4.0, CHUNK - inner - 4.0)
		var q := inner - 1.2
		var pos2 := [Vector3(t2, 0, q), Vector3(t2, 0, CHUNK - q), Vector3(q, 0, t2), Vector3(CHUNK - q, 0, t2)][a] as Vector3
		props.append({"type": ["bollard", "crates", "pots", "nets"][r.randi_range(0, 3)], "pos": origin + pos2, "yaw": r.randf_range(0, TAU)})
