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
const TINTS := [Color(0.62, 0.58, 0.52), Color(0.48, 0.47, 0.46), Color(0.66, 0.6, 0.5), Color(0.55, 0.42, 0.36),
	Color(0.38, 0.4, 0.43), Color(0.7, 0.68, 0.64), Color(0.45, 0.36, 0.3), Color(0.58, 0.6, 0.62)]

var seed_value: int


func _init(p_seed: int = 1) -> void:
	seed_value = p_seed


## {coord, origin (chunk corner, world), buildings: [{pos (centre on ground), size, floors, tint}],
##  lamps: [Vector3], cars: [{pos, yaw}], spawns: [Vector3] (pavement points for people)}
func chunk(cx: int, cz: int) -> Dictionary:
	var rng := GameRng.new(seed_value).fork("chunk:%d,%d" % [cx, cz])
	var origin := Vector3(cx * CHUNK, 0.0, cz * CHUNK)
	var inner := ROAD * 0.5 + PAVEMENT  # lot starts here from the chunk edge
	var lot := CHUNK - inner * 2.0
	var out := {"coord": Vector2i(cx, cz), "origin": origin, "buildings": [], "lamps": [], "cars": [], "spawns": []}
	# Downtown is taller near the city's centre, lower further out (varied skyline).
	var dist_k := clampf(1.0 - Vector2(cx, cz).length() / 25.0, 0.25, 1.0)
	# Split the lot into a grid of 1-3 x 1-3 parcels, each a building (or a gap).
	var nx := rng.randi_range(1, 3)
	var nz := rng.randi_range(1, 3)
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
			var px := inner + ix * (pw + gap) + pw * 0.5
			var pz := inner + iz * (pd + gap) + pd * 0.5
			out["buildings"].append({
				"pos": origin + Vector3(px, 0.0, pz),
				"size": Vector3(w, floors * FLOOR_H, d),
				"floors": floors,
				"tint": TINTS[rng.randi_range(0, TINTS.size() - 1)],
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
	# Where people stand: on the pavement.
	for i in 6:
		var t := rng.randf_range(6.0, CHUNK - 6.0)
		var along_x := rng.chance(0.5)
		var off := ROAD * 0.5 + PAVEMENT * 0.5
		out["spawns"].append(origin + (Vector3(t, 0.0, off) if along_x else Vector3(off, 0.0, t)))
	return out


## Chunk coordinate containing world point `p`.
static func coord_of(p: Vector3) -> Vector2i:
	return Vector2i(floori(p.x / CHUNK), floori(p.z / CHUNK))
