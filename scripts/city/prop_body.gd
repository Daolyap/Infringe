class_name PropBody
extends StaticBody3D
## A block's street furniture and trees as one static body (StreetProps).
## A heavy enough blow (punch, slam, ram) breaks what it reaches: the item
## leaves the block's merged mesh (the block rebuilds its props) and comes
## loose as a rigid body (trees topple), handed to PhysicsLod as debris.

var chunk: CityChunk
var last_debris: RigidBody3D


## Break up to `max_items` items within `radius` of `at` (on the ground
## plane), pushed by `push` (m/s-ish). Returns how many broke.
func smash(at: Vector3, radius: float, push: Vector3, max_items := 3) -> int:
	if chunk == null:
		return 0
	var spec := chunk.spec
	var broken: Dictionary = spec.get("broken", {})
	var hits: Array = []
	for list_key: String in ["trees", "props"]:
		var list: Array = spec[list_key]
		for i in list.size():
			var key := ("t%d" if list_key == "trees" else "p%d") % i
			if broken.has(key):
				continue
			var it: Dictionary = list[i]
			var typ := StreetProps.type_of(key, it)
			if float(StreetProps.MASS.get(typ, 0.0)) <= 0.0:
				continue  # flat things (lawns, lines, bays, manholes) don't break off
			var p: Vector3 = it["pos"]
			var d := Vector2(p.x - at.x, p.z - at.z).length() - float(StreetProps.REACH.get(typ, 0.5))
			if d < radius and absf(at.y - p.y) < 8.0:
				hits.append([d, key, it])
	if hits.is_empty():
		return 0
	hits.sort_custom(func(a: Array, b: Array) -> bool: return float(a[0]) < float(b[0]))
	hits = hits.slice(0, max_items)
	for h: Array in hits:
		broken[h[1]] = true
	spec["broken"] = broken
	var lod := get_tree().get_first_node_in_group("physics_lod") as PhysicsLod
	for h: Array in hits:
		var rb := StreetProps.debris(chunk, h[1], h[2], push)
		last_debris = rb
		if lod:
			var one: Array[RigidBody3D] = [rb]
			lod.track("debris", rb, one, true)
		Sfx.at(chunk, "impact_heavy", (h[2]["pos"] as Vector3) + Vector3.UP, {"volume_db": -4.0})
		if StreetProps.type_of(h[1], h[2]) == "hydrant":
			WaterJet.spawn(chunk, (h[2]["pos"] as Vector3) + Vector3(0, 0.15, 0))  # the stump gushes
	if lod:
		lod.wake_sphere(at, radius + 4.0)
	chunk.rebuild_props.call_deferred()
	return hits.size()


## Tear out the one item nearest `at` (a grab): returns its body, or null.
func rip(at: Vector3) -> RigidBody3D:
	last_debris = null
	if smash(at, 1.2, Vector3.ZERO, 1) > 0:
		return last_debris
	return null
