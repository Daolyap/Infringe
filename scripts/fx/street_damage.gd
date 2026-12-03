class_name StreetDamage
extends Node3D
## More voxel destruction (owner, 2026-12-03): the street gives way under
## heavy blows. A slam, a hard landing or a body driven into the ground
## presses a crater into the road (a pooled decal, cracks radiating out)
## and tears chunks of asphalt or paving out of it: block pieces flung up
## and out, plus a spray of grit. Only the ground breaks this way: buildings
## and props have their own (VoxelBuilding, PropBody). Group "street_damage",
## child of Main; "street" tuning.

var _craters: Array[Decal] = []
var _rng := RandomNumberGenerator.new()


func _ready() -> void:
	add_to_group("street_damage")
	_rng.seed = 5150


## A blow of `speed` m/s at `at` (radius scales the crater). Returns false
## if nothing under it is ground.
func crater(at: Vector3, radius: float, speed: float) -> bool:
	if speed < Tuning.number("street.crater_min_mps", 12.0):
		return false
	var space := get_world_3d().direct_space_state
	var q := PhysicsRayQueryParameters3D.create(at + Vector3.UP * 1.0, at + Vector3.DOWN * 2.5, 1)
	var hit := space.intersect_ray(q)
	if hit.is_empty() or not _is_ground(hit["collider"]):
		return false
	var p: Vector3 = hit["position"]
	var k := clampf((speed - Tuning.number("street.crater_min_mps", 12.0)) / 30.0, 0.0, 1.0)
	_decal(p, radius * lerpf(0.8, 1.4, k))
	# Asphalt on the road, paving on the raised pavement (it sits 0.15 up).
	var paving := p.y - (get_parent() as Node3D).global_position.y > 0.08 if get_parent() is Node3D else false
	var col := Color(0.42, 0.41, 0.39) if paving else Color(0.075, 0.075, 0.08)
	var n := clampi(int(lerpf(2.0, float(Tuning.number("street.max_chunks", 6)), k)), 1, 8)
	var parent := get_tree().current_scene if get_tree().current_scene else get_parent()
	for i in n:
		var a := _rng.randf() * TAU
		var out := Vector3(cos(a), 0, sin(a))
		var size := Vector3(_rng.randf_range(0.35, 0.8), _rng.randf_range(0.12, 0.22), _rng.randf_range(0.3, 0.7)) * lerpf(0.8, 1.25, k)
		var c := p + out * radius * _rng.randf_range(0.2, 0.55) + Vector3.UP * (size.y * 0.5 + 0.08)
		var vel := out * _rng.randf_range(2.0, 5.0) * (0.6 + k) + Vector3.UP * _rng.randf_range(3.0, 7.0) * (0.6 + k)
		var pc := Blocks.piece(parent, Transform3D(Basis(Vector3.UP, _rng.randf() * TAU).rotated(out.cross(Vector3.UP).normalized(), _rng.randf_range(-0.6, 0.6)), c),
			size, 0.1, col.lerp(Color(0.2, 0.19, 0.18), _rng.randf() * 0.3), size.x * size.y * size.z * 2300.0, vel, _rng, 0.35, 0.0)
		pc.collision_layer = 4  # debris: never shoves the bodies it spawns among
		pc.collision_mask = 1 | 4 | 64
		pc.add_to_group("street_chunks")
	var vx := get_tree().get_first_node_in_group("voxels") as Voxels
	if vx:
		vx.burst(p + Vector3.UP * 0.2, Vector3(radius * 0.5, 0.1, radius * 0.5), col.lerp(Color(0.35, 0.33, 0.3), 0.5), int(30 + 50 * k), Vector3.UP * (4.0 + 6.0 * k), 0.07)
	return true


## The street, the pavement, a park lot: city ground (and the gore pad's and
## range's floors), not a building, a prop or a car.
static func _is_ground(o: Object) -> bool:
	if o is CityBuilding or o is PropBody or o is RigidBody3D:
		return false
	var n := o as Node
	return n != null and (n.name == "Ground" or n is StaticBody3D)


## A crater: a dark cracked ring pressed into the ground (pooled).
func _decal(at: Vector3, radius: float) -> void:
	var d: Decal
	if _craters.size() >= int(Tuning.number("street.max_craters", 12)):
		d = _craters.pop_front()
	else:
		d = Decal.new()
		d.texture_albedo = Clash._crater_tex()
		d.cull_mask = 1
		add_child(d)
	d.size = Vector3(radius * 2.0, 3.0, radius * 2.0)
	d.global_position = at
	d.rotation.y = _rng.randf() * TAU
	_craters.append(d)


func craters() -> int:
	return _craters.size()


func clear() -> void:
	for d in _craters:
		d.queue_free()
	_craters.clear()
	for c in get_tree().get_nodes_in_group("street_chunks"):
		c.queue_free()
