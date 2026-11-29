class_name CityBuilding
extends StaticBody3D
## An intact city building (M3): one box collider, one shared-material box
## mesh (batches across the city), one occluder. Costs almost nothing
## standing. The first hard hit `activate`s it: a ChunkedBuilding is built in
## its place over a few frames, then this proxy goes and the queued damage
## lands. (No cap yet on how many buildings are broken up at once: each is a
## few hundred frozen bodies until it collapses. Watch this in play.)

static var _mesh: BoxMesh

var size := Vector3(20, 35, 20)
var tint := Color(0.6, 0.58, 0.54)
var material: Material
var chunked: ChunkedBuilding
var _pending: Array = []  # [at, radius, push] to apply once chunked


func _ready() -> void:
	add_to_group("city_buildings")
	collision_layer = 1
	if _mesh == null:
		_mesh = BoxMesh.new()
	var cs := CollisionShape3D.new()
	var box := BoxShape3D.new()
	box.size = size
	cs.shape = box
	cs.position.y = size.y * 0.5
	add_child(cs)
	var mi := MeshInstance3D.new()
	mi.name = "Mesh"
	mi.mesh = _mesh
	mi.scale = size
	mi.position.y = size.y * 0.5
	mi.material_override = material
	mi.set_instance_shader_parameter("tint", tint)
	add_child(mi)
	var oc := OccluderInstance3D.new()
	var bo := BoxOccluder3D.new()
	bo.size = size * 0.98
	oc.occluder = bo
	oc.position.y = size.y * 0.5
	add_child(oc)


## Break it up and smash around `at`. Safe to call repeatedly while it builds.
func damage(at: Vector3, radius: float, push: Vector3) -> void:
	Sfx.at(self, "glass", at)
	_pending.append([at, radius, push])
	if chunked == null:
		chunked = ChunkedBuilding.new()
		chunked.size = size
		chunked.tint = tint
		chunked.material = material
		chunked.name = "Chunked"
		get_parent().add_child(chunked)
		chunked.global_position = global_position
		chunked.shattered.connect(func(p: Vector3, s: Vector3, pu: Vector3) -> void:
			var rubble := get_tree().get_first_node_in_group("rubble") as Rubble
			if rubble:
				rubble.burst(p, s, pu))
		chunked.done.connect(_on_chunked_done)
	elif chunked.is_done():
		_flush()


func _on_chunked_done() -> void:
	# The broken-up building takes over: the proxy goes, damage lands.
	# Free the proxy's parts outright: a hidden OccluderInstance3D still
	# occludes, and every chunk sits inside its box (the building vanished).
	collision_layer = 0
	for c in get_children():
		c.queue_free()
	_flush()


func _flush() -> void:
	for p: Array in _pending:
		chunked.smash_at(p[0], p[1], p[2])
	_pending.clear()
