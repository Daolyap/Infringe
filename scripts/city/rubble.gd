class_name Rubble
extends Node3D
## Concrete rubble from smashed building pieces (M3): a burst of chunks sized
## by the piece's volume, handed to PhysicsLod ("debris": rests, bakes into
## MultiMesh, budgeted). Fewer pieces far from the camera.
## Chunks are irregular, faceted lumps (jittered subdivided boxes with
## convex colliders), not boxes; about half are wall fragments wearing the
## building's own facade (render or brick, bits of window), so the debris
## reads as that building broken up (owner: "looks like Turbo Dismount").

var _meshes: Array[ArrayMesh] = []
var _shapes: Array[Shape3D] = []
var _mat: Material
var _rng := RandomNumberGenerator.new()


func _ready() -> void:
	add_to_group("rubble")
	_rng.seed = 4242
	for i in 8:
		var size := Vector3(0.22 + i * 0.1, 0.14 + i * 0.06, 0.26 + i * 0.09) * _rng.randf_range(0.85, 1.25)
		var m := _lump(size)
		_meshes.append(m)
		# A box collider: lumps only need to tumble and pile; convex hulls on
		# hundreds of them were a big part of collapse lag (owner).
		var bx := BoxShape3D.new()
		bx.size = m.get_aabb().size * 0.85
		_shapes.append(bx)
	var mat := StandardMaterial3D.new()
	mat.albedo_color = Color(0.5, 0.48, 0.45)
	mat.roughness = 0.95
	_mat = mat


## A rough lump about `size`: a 2x2x2-subdivided box with every vertex pushed
## about, faceted (flat normals per face).
func _lump(size: Vector3) -> ArrayMesh:
	var bm := BoxMesh.new()
	bm.size = size
	bm.subdivide_width = 1
	bm.subdivide_height = 1
	bm.subdivide_depth = 1
	var arr := bm.get_mesh_arrays()
	var verts: PackedVector3Array = arr[Mesh.ARRAY_VERTEX]
	# Shared corners must move together or the lump cracks open.
	var moved := {}
	for i in verts.size():
		var key := Vector3i(roundi(verts[i].x * 1000.0), roundi(verts[i].y * 1000.0), roundi(verts[i].z * 1000.0))
		if not moved.has(key):
			var j := Vector3(_rng.randf_range(-1, 1), _rng.randf_range(-1, 1), _rng.randf_range(-1, 1)) * size * 0.22
			moved[key] = verts[i] + j
		verts[i] = moved[key]
	var st := SurfaceTool.new()
	st.begin(Mesh.PRIMITIVE_TRIANGLES)
	var idx: PackedInt32Array = arr[Mesh.ARRAY_INDEX]
	var uv: PackedVector2Array = arr[Mesh.ARRAY_TEX_UV]
	for k in idx:
		st.set_uv(uv[k])
		st.add_vertex(verts[k])
	st.generate_normals()
	return st.commit()


## Smash a piece `size` at `at` into chunks thrown along `push`. With a
## `facade` material (the city's), half the chunks wear the building's look.
var _queue: Array = []  # bursts waiting for this frame's spawn budget


func burst(at: Vector3, size: Vector3, push: Vector3, tint := Color(0.6, 0.58, 0.54), facade: Material = null, style := 0) -> void:
	# The spray of cubes (Voxels): the building's colour, by the piece's size.
	var vx := get_tree().get_first_node_in_group("voxels") as Voxels
	if vx:
		var vol := size.x * size.y * size.z
		var vc := tint * 0.85
		vc.a = 1.0
		vx.burst(at, size * 0.45, vc, int(vol * Tuning.number("voxels.per_m3", 22.0)) + 6, push, 0.16 + minf(vol, 6.0) * 0.015)
	var n := clampi(int(size.x * size.y * size.z * Tuning.number("destruction.rubble_per_m3", 0.8)), 1, int(Tuning.number("destruction.rubble_max", 5)))
	var cam := get_viewport().get_camera_3d()
	if cam and cam.global_position.distance_to(at) > Tuning.number("destruction.rubble_far_m", 45.0):
		n = 1
	for i in n:
		_queue.append([at, size, push, tint, facade, style])


## A collapse shatters hundreds of pieces in a few frames: spawn the rubble a
## few lumps per frame (destruction.rubble_per_frame), not all at once.
func _physics_process(_dt: float) -> void:
	var budget := int(Tuning.number("destruction.rubble_per_frame", 12))
	while budget > 0 and not _queue.is_empty():
		var q: Array = _queue.pop_front()
		_spawn(q[0], q[1], q[2], q[3], q[4], q[5])
		budget -= 1
	# A huge backlog is stale by now: drop the oldest.
	if _queue.size() > 400:
		_queue = _queue.slice(_queue.size() - 400)


func clear() -> void:
	_queue.clear()


func _spawn(at: Vector3, size: Vector3, push: Vector3, tint: Color, facade: Material, style: int) -> void:
	var lod := get_tree().get_first_node_in_group("physics_lod") as PhysicsLod
	for i in 1:
		var d := RigidBody3D.new()
		var k := _rng.randi() % _meshes.size()
		var m := _meshes[k]
		var aabb := m.get_aabb()
		d.mass = aabb.size.x * aabb.size.y * aabb.size.z * 2400.0 * 0.6
		var cs := CollisionShape3D.new()
		cs.shape = _shapes[k]
		d.add_child(cs)
		var mi := MeshInstance3D.new()
		mi.mesh = m
		if facade and _rng.randf() < 0.5:
			mi.material_override = facade
			mi.set_instance_shader_parameter("tint", tint)
			mi.set_instance_shader_parameter("style", float(style))
		else:
			mi.material_override = _mat
		d.add_child(mi)
		add_child(d)
		d.global_position = at + Vector3(_rng.randf_range(-0.5, 0.5) * size.x, _rng.randf_range(-0.5, 0.5) * size.y, _rng.randf_range(-0.5, 0.5) * size.z)
		d.rotation = Vector3(_rng.randf_range(-PI, PI), _rng.randf_range(-PI, PI), _rng.randf_range(-PI, PI))
		d.linear_velocity = push + Vector3(_rng.randf_range(-2, 2), _rng.randf_range(0, 3), _rng.randf_range(-2, 2))
		d.angular_velocity = Vector3(_rng.randf_range(-4, 4), _rng.randf_range(-4, 4), _rng.randf_range(-4, 4))
		if lod:
			var one: Array[RigidBody3D] = [d]
			lod.track("debris", d, one, false)
