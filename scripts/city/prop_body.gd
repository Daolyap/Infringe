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
		if StreetProps.type_of(h[1], h[2]) != "tree" and push.length() >= Tuning.number("props.shatter_push", 7.0):
			_cubes(rb, push)
			_shatter(rb, push)
			Sfx.at(chunk, "impact_heavy", (h[2]["pos"] as Vector3) + Vector3.UP, {"volume_db": -4.0})
			if StreetProps.type_of(h[1], h[2]) == "hydrant":
				WaterJet.spawn(chunk, (h[2]["pos"] as Vector3) + Vector3(0, 0.15, 0))
			continue
		if lod:
			var one: Array[RigidBody3D] = [rb]
			lod.track("debris", rb, one, true)
		Sfx.at(chunk, "impact_heavy", (h[2]["pos"] as Vector3) + Vector3.UP, {"volume_db": -4.0})
		_cubes(rb, push)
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


## A hard blow (`props.shatter_push`) breaks the item itself into pieces
## made of blocks (option 3) instead of knocking it loose whole: two to four
## along its longest side, in its own colour, thrown with the blow.
func _shatter(rb: RigidBody3D, push: Vector3) -> void:
	var mi := _mesh_of(rb)
	if mi == null:
		return
	var box := mi.get_aabb()
	box.position += mi.position + rb.global_position
	var col := _colour(mi)
	var axis := box.size.max_axis_index()
	var k := clampi(int(box.size[axis] / 0.45), 2, 4)
	var rng := RandomNumberGenerator.new()
	rng.seed = rb.get_instance_id()
	var size := box.size
	size[axis] /= k
	for i in k:
		var c := box.position + box.size * 0.5
		c[axis] = box.position[axis] + size[axis] * (i + 0.5)
		var vel := push * (60.0 / maxf(rb.mass / k, 10.0)) * rng.randf_range(0.6, 1.2) + Vector3.UP * rng.randf_range(1.5, 4.0)
		last_debris = Blocks.piece(chunk, Transform3D(Basis(), c), size, 0.14, col, rb.mass / k, vel, rng, 0.25)
	rb.queue_free()


func _mesh_of(rb: RigidBody3D) -> MeshInstance3D:
	if rb == null:
		return null
	for c in rb.get_children():
		if c is MeshInstance3D and (c as MeshInstance3D).mesh and (c as MeshInstance3D).mesh.get_surface_count() > 0:
			return c
	return null


## A prop's average vertex colour.
static func _colour(mi: MeshInstance3D) -> Color:
	var cols: PackedColorArray = mi.mesh.surface_get_arrays(0)[Mesh.ARRAY_COLOR]
	var col := Color(0.5, 0.5, 0.5)
	if not cols.is_empty():
		var sum := Color(0, 0, 0, 0)
		var step := maxi(1, cols.size() / 64)
		var n := 0
		for i in range(0, cols.size(), step):
			sum += cols[i]
			n += 1
		col = sum / float(n)
		col.a = 1.0
	return col


## The break throws blocks in the prop's own colours (option 3: things
## break into blocks), from its mesh's vertex colours.
func _cubes(rb: RigidBody3D, push: Vector3) -> void:
	var vx := get_tree().get_first_node_in_group("voxels") as Voxels
	var mi := _mesh_of(rb)
	if vx == null or mi == null:
		return
	var box := mi.get_aabb()
	var col := _colour(mi)
	var vol := box.size.x * box.size.y * box.size.z
	vx.burst(rb.global_position + box.get_center() + mi.position, box.size * 0.45, col, int(clampf(vol * 30.0, 8.0, 60.0)), push * 0.5 + Vector3.UP * 2.0, 0.12)
