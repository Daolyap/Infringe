class_name CityBuilding
extends StaticBody3D
## An intact city building (M3): one box collider, one shared-material box
## mesh (batches across the city), one occluder. Costs almost nothing
## standing. The first hard hit builds a VoxelBuilding in its place over a few
## frames (a child: its blocks' collision boxes live on this body, so every
## caller that hits a CityBuilding carves it), then the proxy's box, mesh and
## occluder go and the queued damage lands.

static var _mesh: BoxMesh

var size := Vector3(20, 35, 20)
var tint := Color(0.6, 0.58, 0.54)
var material: Material
var chunked: VoxelBuilding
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
			b["cs"] = rs
			continue
		var cs := CollisionShape3D.new()
		var box := BoxShape3D.new()
		box.size = b["s"]
		cs.shape = box
		add_child(cs)
		cs.global_position = b["c"]
		b["cs"] = cs
	if interior == null:
		interior = Interior.make(self, _main_cs, _occ)


## Break it up and smash around `at`. Safe to call repeatedly while it builds.
func damage(at: Vector3, radius: float, push: Vector3) -> void:
	Sfx.at(self, "glass", at)
	_pending.append([at, radius, push])
	if chunked == null:
		_voxelise()
	elif chunked.is_done():
		_flush()


## Tear a lump out of the wall at `at` to hold and throw (grab). Null while
## the blocks are still being built (the grab starts it).
func rip(at: Vector3) -> RigidBody3D:
	if chunked == null:
		_voxelise()
	if not chunked.is_done():
		return null
	return chunked.rip(at)


func _voxelise() -> void:
	chunked = VoxelBuilding.new()
	chunked.building = self
	chunked.size = size
	chunked.tint = tint
	chunked.material = material
	chunked.style = style
	chunked.name = "Voxels"
	add_child(chunked)
	chunked.shattered.connect(func(p: Vector3, s: Vector3, pu: Vector3) -> void:
		var rubble := get_tree().get_first_node_in_group("rubble") as Rubble
		if rubble:
			rubble.burst(p, s, pu, tint, material, style)
		var dust := get_tree().get_first_node_in_group("dust") as Dust
		if dust:
			dust.plume(p, s.length()))
	chunked.done.connect(_on_chunked_done)


## Trim (cornice, signs, awnings, a pitched roof) touching `box` goes with
## the wall it hung on; the block redraws its trim (at most a few times a
## second).
func drop_trim(box: AABB) -> void:
	var kept: Array = []
	var gone := false
	for b: Dictionary in trim:
		var c: Vector3 = b.get("c", Vector3.ZERO)
		var s: Vector3 = b.get("s", Vector3.ZERO)
		if AABB(c - s * 0.5, s).intersects(box):
			var cs: Variant = b.get("cs")
			if cs is Node and is_instance_valid(cs):
				(cs as Node).queue_free()
			gone = true
		else:
			kept.append(b)
	if not gone:
		return
	trim = kept
	if not _trim_queued:
		_trim_queued = true
		get_tree().create_timer(0.25).timeout.connect(_redraw_trim)


var _trim_queued := false


func _redraw_trim() -> void:
	_trim_queued = false
	if not is_inside_tree():
		return
	var chunk := get_parent()
	if chunk and chunk.has_method("rebuild_trim"):
		chunk.call("rebuild_trim")


func _on_chunked_done() -> void:
	# The blocks take over: the proxy's box, mesh, occluder and any interior
	# go (a hidden OccluderInstance3D still occludes, and every block sits
	# inside its box). Trim colliders and the blocks' own boxes stay.
	var keep := {}
	for b: Dictionary in trim:
		if b.get("cs") is Node:
			keep[b["cs"]] = true
	for c in get_children():
		if c == chunked or keep.has(c) or c.has_meta("vox"):
			continue
		c.queue_free()
	interior = null
	_main_cs = null
	_occ = null
	_flush()


func _flush() -> void:
	for p: Array in _pending:
		chunked.smash_at(p[0], p[1], p[2])
	_pending.clear()
