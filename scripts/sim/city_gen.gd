class_name CityGen
extends RefCounted
## The endless city as data (M3): seed + chunk coordinate -> a block spec.
## Same seed, same city, every time; no nodes, so tests run it headless.
##
## A chunk is one city block, CHUNK m square: a road ring (half a road on
## each side, so neighbouring chunks join into full streets), pavements, and
## a lot cut into buildings of varied footprint and height.

const CHUNK := 100.0
const ROAD := 14.0       ## full road width (half on each side of the chunk edge)
const PAVEMENT := 4.0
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
	# Downtown is taller near the city's centre, lower further out (varied skyline).
	var dist_k := clampf(1.0 - Vector2(cx, cz).length() / 25.0, 0.25, 1.0)
	# District (its own random stream, so the rest of the block's layout is
	# unchanged by adding kinds): parks and plazas anywhere, homes and
	# industry further out, towers downtown (owner: "build out the world").
	var kr := GameRng.new(seed_value).fork("kind:%d,%d" % [cx, cz])
	var roll := kr.randf()
	var kind := "downtown"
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
	if kind == "park" or kind == "plaza":
		_open_space(out, origin, inner, lot, kind, deco)

	# Split the lot into a grid of 1-3 x 1-3 parcels, each a building (or a gap).
	var nx := rng.randi_range(1, 3)
	var nz := rng.randi_range(1, 3)
	if kind == "industrial":
		nx = mini(nx, 2)
		nz = mini(nz, 2)
	if kind == "park" or kind == "plaza":
		nx = 0
	var gap := 2.0
	var pw := (lot - gap * (nx - 1)) / nx
	var pd := (lot - gap * (nz - 1)) / nz
	for ix in nx:
		for iz in nz:
			if rng.chance(0.08):
				continue  # an empty plot
			var w := pw * rng.randf_range(0.75, 1.0)
			var d := pd * rng.randf_range(0.75, 1.0)
			var floors := int(round(lerpf(2.0, 24.0, pow(rng.randf(), 1.6) * dist_k)))
			floors = maxi(floors, 2)
			var style := -1  # the building picks
			if kind == "residential":
				floors = clampi(floors, 2, 7)
				style = 3 if deco.randf() < 0.6 else 0
			elif kind == "industrial":
				floors = clampi(floors / 4, 1, 3)
				style = 0
			var px := inner + ix * (pw + gap) + pw * 0.5
			var pz := inner + iz * (pd + gap) + pd * 0.5
			out["buildings"].append({
				"pos": origin + Vector3(px, 0.0, pz),
				"size": Vector3(w, floors * FLOOR_H, d),
				"floors": floors,
				"tint": TINTS[rng.randi_range(0, TINTS.size() - 1)],
				"style": style,
			})
	# Street lamps along the pavement, every ~25 m on two sides of the block.
	for i in 4:
		var t := (i + 0.5) / 4.0 * CHUNK
		out["lamps"].append(origin + Vector3(t, 0.0, ROAD * 0.5 + 0.6))
		out["lamps"].append(origin + Vector3(ROAD * 0.5 + 0.6, 0.0, t))
	# Parked cars by the kerb.
	for i in rng.randi_range(1, 4):
		var t := rng.randf_range(10.0, CHUNK - 10.0)
		if rng.chance(0.5):
			out["cars"].append({"pos": origin + Vector3(t, 0.0, ROAD * 0.5 - 1.4), "yaw": PI * 0.5})
		else:
			out["cars"].append({"pos": origin + Vector3(ROAD * 0.5 - 1.4, 0.0, t), "yaw": 0.0})
	_street_life(out, origin, kind, deco)
	# More street furniture from its own stream (layouts above unchanged).
	_street_more(out, origin, kind, GameRng.new(seed_value).fork("more:%d,%d" % [cx, cz]))
	# Where people stand: on the pavement.
	for i in 6:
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
		if kind in ["downtown", "residential", "plaza"] and r.chance(0.55):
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
	if r.chance(0.18):
		# Roadworks: a coned-off strip of gutter with a barrier (clear of the
		# lanes, so traffic neither drives through nor queues behind it).
		var w := r.randf_range(25.0, 70.0)
		var gutter := ROAD * 0.5 - 0.6
		for k in 5:
			out["props"].append({"type": "cone", "pos": origin + Vector3(w + k * 1.6, 0.0, gutter), "yaw": 0.0})
		out["props"].append({"type": "barrier", "pos": origin + Vector3(w + 3.2, 0.0, gutter - 0.5), "yaw": 0.0})


func _tree(p: Vector3, r: GameRng, size_k := 1.0, kind := "") -> Dictionary:
	var k := kind if kind != "" else ("conifer" if r.chance(0.25) else "leafy")
	return {"pos": p, "h": r.randf_range(6.0, 11.0) * size_k, "r": r.randf_range(2.2, 3.6) * size_k, "kind": k, "seed": r.randi_range(0, 1 << 30)}


## Pavement life: street trees (more in homes and parks, few downtown),
## benches, bins, hydrants, a bus shelter, traffic lights at the corner.
func _street_life(out: Dictionary, origin: Vector3, kind: String, r: GameRng) -> void:
	var kerb := ROAD * 0.5 + 1.1
	var back := ROAD * 0.5 + PAVEMENT - 0.7
	var tree_gap := {"downtown": 22.0, "residential": 12.0, "industrial": 0.0, "park": 11.0, "plaza": 14.0}[kind] as float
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
