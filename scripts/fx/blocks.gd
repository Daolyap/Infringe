class_name Blocks
## Rigid pieces made of blocks (option 3: buildings, props and cars break into
## blocks; people and gore stay realistic). Torn car panels on an explosion
## and street furniture that shatters under a hard blow. One mesh per piece
## (only the exposed cube faces, vertex coloured), one box collider, handed
## to PhysicsLod as "debris".

static var _mat: StandardMaterial3D


static func material() -> StandardMaterial3D:
	if _mat == null:
		_mat = StandardMaterial3D.new()
		_mat.vertex_color_use_as_albedo = true
		_mat.roughness = 0.62
		_mat.metallic = 0.15
		_mat.cull_mode = BaseMaterial3D.CULL_DISABLED
	return _mat


## Which cells of an `n` grid are solid: all, minus a `ragged` share of the
## cells on the border of the two widest axes (torn edges); never empty.
static func cells(n: Vector3i, ragged: float, rng: RandomNumberGenerator) -> PackedByteArray:
	var g := PackedByteArray()
	g.resize(n.x * n.y * n.z)
	g.fill(1)
	var axes := [0, 1, 2]
	axes.sort_custom(func(a: int, b: int) -> bool: return n[a] > n[b])
	var a0: int = axes[0]
	var a1: int = axes[1]
	var left := g.size()
	for i in g.size():
		var c := Vector3i(i % n.x, (i / (n.x * n.z)), (i / n.x) % n.z)
		var edge := c[a0] == 0 or c[a0] == n[a0] - 1 or c[a1] == 0 or c[a1] == n[a1] - 1
		if edge and left > 1 and rng.randf() < ragged:
			g[i] = 0
			left -= 1
	return g


## The mesh of a block grid centred on the origin.
static func mesh(n: Vector3i, g: PackedByteArray, block: Vector3, col: Color, burnt: float, rng: RandomNumberGenerator) -> ArrayMesh:
	var verts := PackedVector3Array()
	var norms := PackedVector3Array()
	var cols := PackedColorArray()
	var idx := PackedInt32Array()
	var half := Vector3(n) * block * 0.5
	var dirs := [Vector3i(1, 0, 0), Vector3i(-1, 0, 0), Vector3i(0, 1, 0), Vector3i(0, -1, 0), Vector3i(0, 0, 1), Vector3i(0, 0, -1)]
	for i in g.size():
		if g[i] == 0:
			continue
		var c := Vector3i(i % n.x, (i / (n.x * n.z)), (i / n.x) % n.z)
		var lo := Vector3(c) * block - half
		var bc := col.darkened(rng.randf() * 0.18)
		if rng.randf() < burnt:
			bc = Color(0.05, 0.045, 0.04).lerp(bc, rng.randf() * 0.25)
		for d: Vector3i in dirs:
			var q := c + d
			if q.x >= 0 and q.y >= 0 and q.z >= 0 and q.x < n.x and q.y < n.y and q.z < n.z \
					and g[q.x + n.x * (q.z + n.z * q.y)] != 0:
				continue
			var nrm := Vector3(d)
			var a := 0 if d.x != 0 else (1 if d.y != 0 else 2)
			var u := (a + 1) % 3
			var v := (a + 2) % 3
			var o := lo
			if d[a] > 0:
				o[a] += block[a]
			var du := Vector3.ZERO
			du[u] = block[u]
			var dv := Vector3.ZERO
			dv[v] = block[v]
			var b0 := verts.size()
			verts.append_array(PackedVector3Array([o, o + du, o + du + dv, o + dv]))
			for k in 4:
				norms.append(nrm)
				cols.append(bc)
			if d[a] > 0:
				idx.append_array(PackedInt32Array([b0, b0 + 2, b0 + 1, b0, b0 + 3, b0 + 2]))
			else:
				idx.append_array(PackedInt32Array([b0, b0 + 1, b0 + 2, b0, b0 + 2, b0 + 3]))
	var arr := []
	arr.resize(Mesh.ARRAY_MAX)
	arr[Mesh.ARRAY_VERTEX] = verts
	arr[Mesh.ARRAY_NORMAL] = norms
	arr[Mesh.ARRAY_COLOR] = cols
	arr[Mesh.ARRAY_INDEX] = idx
	var m := ArrayMesh.new()
	if not verts.is_empty():
		m.add_surface_from_arrays(Mesh.PRIMITIVE_TRIANGLES, arr)
	return m


## A loose piece `size` metres across in blocks of about `block`, placed at
## `xf` (world) under `parent`, moving at `vel`.
static func piece(parent: Node, xf: Transform3D, size: Vector3, block: float, col: Color, mass: float,
		vel: Vector3, rng: RandomNumberGenerator, ragged := 0.3, burnt := 0.0) -> RigidBody3D:
	var n := Vector3i(maxi(1, roundi(size.x / block)), maxi(1, roundi(size.y / block)), maxi(1, roundi(size.z / block)))
	var bs := Vector3(size.x / n.x, size.y / n.y, size.z / n.z)
	var g := cells(n, ragged, rng)
	var rb := RigidBody3D.new()
	rb.name = "Blocks"
	rb.mass = maxf(mass, 2.0)
	rb.add_to_group("blocks")
	var mi := MeshInstance3D.new()
	mi.mesh = mesh(n, g, bs, col, burnt, rng)
	mi.material_override = material()
	rb.add_child(mi)
	var cs := CollisionShape3D.new()
	var box := BoxShape3D.new()
	box.size = Vector3(maxf(size.x, 0.06), maxf(size.y, 0.06), maxf(size.z, 0.06))
	cs.shape = box
	rb.add_child(cs)
	# Placed before add_child (CLAUDE.md: frozen kinematic bodies; harmless here).
	var local := xf
	if parent is Node3D:
		local = (parent as Node3D).global_transform.affine_inverse() * xf
	rb.transform = local
	parent.add_child(rb)
	rb.linear_velocity = vel
	rb.angular_velocity = Vector3(rng.randf_range(-1, 1), rng.randf_range(-1, 1), rng.randf_range(-1, 1)) * 6.0
	var lod: PhysicsLod = null
	if parent.is_inside_tree():
		lod = parent.get_tree().get_first_node_in_group("physics_lod") as PhysicsLod
	if lod:
		var one: Array[RigidBody3D] = [rb]
		lod.track("debris", rb, one, true)
	return rb


## A car's outer panels in its own space: [centre, size] for bonnet, boot,
## roof and four doors, from its box collider (`lo`/`hi` corners; -Z front).
static func car_panels(lo: Vector3, hi: Vector3) -> Array:
	var s := hi - lo
	var c := (lo + hi) * 0.5
	var y_belt := lo.y + s.y * 0.58
	var out := [
		[Vector3(c.x, y_belt, lo.z + s.z * 0.16), Vector3(s.x * 0.88, 0.08, s.z * 0.26)],  # bonnet
		[Vector3(c.x, y_belt, hi.z - s.z * 0.1), Vector3(s.x * 0.84, 0.08, s.z * 0.16)],  # boot
		[Vector3(c.x, hi.y - 0.04, c.z + s.z * 0.04), Vector3(s.x * 0.78, 0.07, s.z * 0.34)],  # roof
	]
	for side in [-1.0, 1.0]:
		for f in [-0.13, 0.13]:
			out.append([Vector3(c.x + side * (s.x * 0.5 - 0.04), lo.y + s.y * 0.42, c.z + f * s.z), Vector3(0.07, s.y * 0.42, s.z * 0.24)])
	return out
