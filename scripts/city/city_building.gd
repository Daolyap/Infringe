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
## Cornice, parapet, ledges, shopfront, rooftop plant (BuildingTrim boxes);
## drawn by the block's merged trim mesh, the solid ones collide here.
var trim: Array = []
## Facade style for the shader: 0 punched windows, 1 tall, 2 ribbon, 3 brick.
var style := 0
## The district's choice of facade (-1: the building picks from its seed).
var spec_style := -1
## The generator's spec (rows: front, roof, shops, houses: BuildingTrim._row).
var spec: Dictionary = {}
## Walk-in ground floor rooms (shops marked `inside`), or null.
var interior: Interior
var _main_cs: CollisionShape3D
var _occ: OccluderInstance3D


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
	_main_cs = cs
	var mi := MeshInstance3D.new()
	mi.name = "Mesh"
	mi.mesh = _mesh
	mi.scale = size
	mi.position.y = size.y * 0.5
	mi.material_override = material
	mi.set_instance_shader_parameter("tint", tint)
	mi.set_instance_shader_parameter("style", float(style))
	add_child(mi)
	var oc := OccluderInstance3D.new()
	var bo := BoxOccluder3D.new()
	bo.size = size * 0.98
	oc.occluder = bo
	oc.position.y = size.y * 0.5
	add_child(oc)
	_occ = oc


## Gone for any reason (a test, a script): the block stops drawing its trim.
func _exit_tree() -> void:
	if not trim.is_empty():
		trim.clear()
		var chunk := get_parent()
		if chunk and chunk.has_method("rebuild_trim") and not chunk.is_queued_for_deletion():
			chunk.call_deferred("rebuild_trim")


## Build the trim once the building is placed (deterministic from where it stands).
func make_trim() -> void:
	var sd := absi(hash(Vector2i(roundi(global_position.x), roundi(global_position.z))))
	if spec_style < 0:
		style = sd % 4
	else:
		style = spec_style
	var mi := get_node_or_null("Mesh") as MeshInstance3D
	if mi:
		mi.set_instance_shader_parameter("style", float(style))
	trim = BuildingTrim.boxes(global_position, size, tint, sd, style, spec)
	for b: Dictionary in trim:
		if not bool(b.get("solid", false)):
			continue
		if b.has("roof"):
			# A pitched roof you can stand on: its own prism, not a box.
			var rs := CollisionShape3D.new()
			var cv := ConvexPolygonShape3D.new()
			var pts := PackedVector3Array()
			for p: Vector3 in BuildingTrim.roof_points(Vector3.ZERO, (b["s"] as Vector3) * 0.5, str(b["roof"])):
				pts.append(p)
			cv.points = pts
			rs.shape = cv
			add_child(rs)
			rs.global_position = b["c"]
			continue
		var cs := CollisionShape3D.new()
		var box := BoxShape3D.new()
		box.size = b["s"]
		cs.shape = box
		add_child(cs)
		cs.global_position = b["c"]
	if interior == null:
		interior = Interior.make(self, _main_cs, _occ)


## Break it up and smash around `at`. Safe to call repeatedly while it builds.
func damage(at: Vector3, radius: float, push: Vector3) -> void:
	Sfx.at(self, "glass", at)
	_pending.append([at, radius, push])
	if chunked == null:
		chunked = ChunkedBuilding.new()
		chunked.size = size
		chunked.tint = tint
		chunked.material = material
		chunked.style = style
		chunked.name = "Chunked"
		get_parent().add_child(chunked)
		chunked.global_position = global_position
		chunked.shattered.connect(func(p: Vector3, s: Vector3, pu: Vector3) -> void:
			var rubble := get_tree().get_first_node_in_group("rubble") as Rubble
			if rubble:
				rubble.burst(p, s, pu, tint, material, style)
			var dust := get_tree().get_first_node_in_group("dust") as Dust
			if dust:
				dust.plume(p, s.length()))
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
	# Its cornice, awnings and rooftop plant go with it (the block redraws its trim).
	trim.clear()
	var chunk := get_parent()
	if chunk and chunk.has_method("rebuild_trim"):
		chunk.call("rebuild_trim")
	var dust := get_tree().get_first_node_in_group("dust") as Dust
	if dust:
		dust.plume(global_position + Vector3(0, size.y * 0.5, 0), size.length() * 0.5)
	_flush()


func _flush() -> void:
	for p: Array in _pending:
		chunked.smash_at(p[0], p[1], p[2])
	_pending.clear()
