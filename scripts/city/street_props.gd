class_name StreetProps
extends RefCounted
## The block's greenery and street furniture as geometry (owner: "lack of
## vegetation", "build out the world"): trees (faceted leafy canopies or
## stacked conifer tiers on a trunk), benches, bins, hydrants, bus shelters,
## traffic lights, planters, paths, ponds, a plaza monument, containers.
## Everything for a block goes into ONE mesh (vertex colours; water a second
## surface) and ONE static body of simple colliders: two draws a block.

const WOOD := Color(0.36, 0.24, 0.15)
const METAL := Color(0.16, 0.17, 0.18)
const STONE := Color(0.62, 0.6, 0.56)
const PAVING := Color(0.55, 0.52, 0.47)
const BARK := Color(0.26, 0.19, 0.13)
const LEAVES := [Color(0.2, 0.33, 0.14), Color(0.24, 0.37, 0.16), Color(0.17, 0.28, 0.12), Color(0.29, 0.36, 0.15)]
const NEEDLES := [Color(0.11, 0.22, 0.13), Color(0.13, 0.25, 0.15)]

static var _mat: StandardMaterial3D
static var _water: StandardMaterial3D


static func materials() -> Array[Material]:
	if _mat == null:
		_mat = StandardMaterial3D.new()
		_mat.vertex_color_use_as_albedo = true
		_mat.roughness = 0.85
		_water = StandardMaterial3D.new()
		_water.albedo_color = Color(0.09, 0.14, 0.13)
		_water.roughness = 0.05
		_water.metallic = 0.4
	return [_mat, _water]


## Build the block's mesh + colliders under `parent`. Returns the MeshInstance.
static func build(parent: Node3D, spec: Dictionary) -> MeshInstance3D:
	var mats := materials()
	var st := SurfaceTool.new()
	st.begin(Mesh.PRIMITIVE_TRIANGLES)
	var water := SurfaceTool.new()
	water.begin(Mesh.PRIMITIVE_TRIANGLES)
	var any_water := false
	var body := StaticBody3D.new()
	body.name = "PropBody"
	parent.add_child(body)
	for t: Dictionary in spec["trees"]:
		_tree(st, body, t)
	for p: Dictionary in spec["props"]:
		if p["type"] == "pond":
			# A rounded pond (a 14-sided disc) with a stone edge.
			var ps: Vector3 = p["size"]
			_prism(st, p["pos"] + Vector3(0, 0.14, 0), (ps.x + ps.z) * 0.25 + 0.5, (ps.x + ps.z) * 0.25 + 0.5, 0.1, 14, STONE * 0.85)
			_prism(water, p["pos"] + Vector3(0, 0.18, 0), (ps.x + ps.z) * 0.25, (ps.x + ps.z) * 0.25, 0.08, 14, Color.WHITE)
			any_water = true
		else:
			_prop(st, body, p)
	var mesh := ArrayMesh.new()
	st.generate_normals()
	st.commit(mesh)
	if any_water:
		water.generate_normals()
		water.commit(mesh)
	var mi := MeshInstance3D.new()
	mi.name = "StreetProps"
	mi.mesh = mesh
	mi.set_surface_override_material(0, mats[0])
	if any_water:
		mi.set_surface_override_material(1, mats[1])
	mi.visibility_range_end = 320.0
	parent.add_child(mi)
	return mi


static func _collider(body: StaticBody3D, c: Vector3, size: Vector3, yaw := 0.0) -> void:
	var cs := CollisionShape3D.new()
	var b := BoxShape3D.new()
	b.size = size
	cs.shape = b
	body.add_child(cs)
	cs.global_transform = Transform3D(Basis(Vector3.UP, yaw), c)


static func _tree(st: SurfaceTool, body: StaticBody3D, t: Dictionary) -> void:
	var p: Vector3 = t["pos"]
	var h: float = t["h"]
	var r: float = t["r"]
	var rng := RandomNumberGenerator.new()
	rng.seed = int(t["seed"])
	var trunk_h := h * (0.45 if t["kind"] == "leafy" else 0.3)
	_prism(st, p + Vector3(0, 0.15, 0), 0.16 + r * 0.03, 0.1, trunk_h, 6, BARK)
	_collider(body, p + Vector3(0, 0.15 + trunk_h * 0.5, 0), Vector3(0.35, trunk_h, 0.35))
	if t["kind"] == "conifer":
		var tiers := 4
		for i in tiers:
			var k := 1.0 - float(i) / tiers
			var y := 0.15 + trunk_h * 0.6 + i * (h - trunk_h) / tiers
			_prism(st, p + Vector3(0, y, 0), r * (0.45 + 0.55 * k), 0.05, (h - trunk_h) / tiers * 1.6, 7, NEEDLES[i % 2])
	else:
		var green: Color = LEAVES[rng.randi() % LEAVES.size()]
		for i in rng.randi_range(4, 6):
			var off := Vector3(rng.randf_range(-0.55, 0.55) * r, rng.randf_range(-0.25, 0.45) * r, rng.randf_range(-0.55, 0.55) * r)
			var c := p + Vector3(0, 0.15 + trunk_h + r * 0.55, 0) + off
			_lump(st, c, r * rng.randf_range(0.55, 0.8), green * rng.randf_range(0.85, 1.15), rng)


static func _prop(st: SurfaceTool, body: StaticBody3D, p: Dictionary) -> void:
	var at: Vector3 = (p["pos"] as Vector3) + Vector3(0, 0.15, 0)
	var yaw: float = p.get("yaw", 0.0)
	var b := Basis(Vector3.UP, yaw)
	match str(p["type"]):
		"bench":
			_box(st, at + b * Vector3(0, 0.45, 0), Vector3(1.8, 0.07, 0.45), yaw, WOOD)
			_box(st, at + b * Vector3(0, 0.75, -0.2), Vector3(1.8, 0.4, 0.06), yaw, WOOD)
			for x: float in [-0.75, 0.75]:
				_box(st, at + b * Vector3(x, 0.22, 0), Vector3(0.07, 0.45, 0.45), yaw, METAL)
			_collider(body, at + b * Vector3(0, 0.45, -0.05), Vector3(1.8, 0.9, 0.5), yaw)
		"bin":
			_prism(st, at, 0.28, 0.3, 0.95, 8, Color(0.12, 0.2, 0.14))
			_collider(body, at + Vector3(0, 0.47, 0), Vector3(0.56, 0.95, 0.56))
		"hydrant":
			_prism(st, at, 0.14, 0.12, 0.6, 8, Color(0.55, 0.08, 0.06))
			_prism(st, at + Vector3(0, 0.6, 0), 0.16, 0.05, 0.14, 8, Color(0.5, 0.07, 0.05))
			_collider(body, at + Vector3(0, 0.37, 0), Vector3(0.3, 0.74, 0.3))
		"shelter":
			_box(st, at + b * Vector3(0, 2.5, 0), Vector3(3.6, 0.1, 1.6), yaw, METAL)
			_box(st, at + b * Vector3(0, 1.3, -0.75), Vector3(3.4, 2.2, 0.05), yaw, Color(0.45, 0.52, 0.55))
			for x: float in [-1.7, 1.7]:
				_box(st, at + b * Vector3(x, 1.25, -0.75), Vector3(0.08, 2.5, 0.08), yaw, METAL)
			_box(st, at + b * Vector3(0, 0.45, -0.55), Vector3(2.4, 0.06, 0.35), yaw, METAL)
			_collider(body, at + b * Vector3(0, 1.3, -0.75), Vector3(3.6, 2.5, 0.2), yaw)
			_collider(body, at + b * Vector3(0, 2.5, 0), Vector3(3.6, 0.15, 1.6), yaw)
		"light":
			_prism(st, at, 0.09, 0.07, 3.3, 6, METAL)
			_box(st, at + Vector3(0, 3.6, 0), Vector3(0.32, 0.95, 0.3), yaw, Color(0.12, 0.12, 0.11))
			for i in 3:
				var lc: Color = [Color(0.55, 0.05, 0.04), Color(0.5, 0.36, 0.05), Color(0.06, 0.4, 0.12)][i]
				_box(st, at + Vector3(0, 3.9 - i * 0.3, 0) + b * Vector3(0, 0, 0.16), Vector3(0.18, 0.18, 0.04), yaw, lc)
			_collider(body, at + Vector3(0, 1.65, 0), Vector3(0.18, 3.3, 0.18))
		"planter":
			_box(st, at + Vector3(0, 0.3, 0), Vector3(1.6, 0.6, 1.6), yaw, STONE)
			_box(st, at + Vector3(0, 0.59, 0), Vector3(1.4, 0.02, 1.4), yaw, Color(0.22, 0.16, 0.1))
			_collider(body, at + Vector3(0, 0.3, 0), Vector3(1.6, 0.6, 1.6), yaw)
		"path":
			_box(st, at + Vector3(0, 0.005, 0), p["size"], yaw, PAVING)
		"monument":
			_box(st, at + Vector3(0, 0.6, 0), Vector3(3.2, 1.2, 3.2), yaw, STONE * 0.9)
			_box(st, at + Vector3(0, 3.7, 0), Vector3(1.1, 5.0, 1.1), yaw, STONE)
			_box(st, at + Vector3(0, 6.4, 0), Vector3(1.6, 0.4, 1.6), yaw, STONE * 0.85)
			_collider(body, at + Vector3(0, 0.6, 0), Vector3(3.2, 1.2, 3.2), yaw)
			_collider(body, at + Vector3(0, 3.7, 0), Vector3(1.1, 5.0, 1.1), yaw)
		"container":
			var cc: Color = [Color(0.45, 0.16, 0.1), Color(0.12, 0.25, 0.38), Color(0.35, 0.36, 0.3)][absi(hash(at)) % 3]
			_box(st, at + Vector3(0, 1.3, 0), Vector3(6.0, 2.6, 2.4), yaw, cc)
			_collider(body, at + Vector3(0, 1.3, 0), Vector3(6.0, 2.6, 2.4), yaw)


static func _box(st: SurfaceTool, c: Vector3, size: Vector3, yaw: float, col: Color) -> void:
	var b := Basis(Vector3.UP, yaw)
	var h := size * 0.5
	for axis in 3:
		for sgn: float in [-1.0, 1.0]:
			var n := Vector3.ZERO
			n[axis] = sgn
			var u := Vector3.ZERO
			var v := Vector3.ZERO
			u[(axis + 1) % 3] = 1.0
			v[(axis + 2) % 3] = 1.0
			var fc := n * h[axis]
			var hu := u * h[(axis + 1) % 3]
			var hv := v * h[(axis + 2) % 3]
			var q := [fc - hu - hv, fc + hu - hv, fc + hu + hv, fc - hu + hv]
			var tri := [0, 2, 1, 0, 3, 2] if sgn > 0.0 else [0, 1, 2, 0, 2, 3]
			for k: int in tri:
				st.set_color(col)
				st.add_vertex(c + b * (q[k] as Vector3))


## A tapered prism standing on `base` (a trunk, a pole, a conifer tier).
static func _prism(st: SurfaceTool, base: Vector3, r0: float, r1: float, h: float, sides: int, col: Color) -> void:
	for i in sides:
		var a0 := TAU * i / sides
		var a1 := TAU * (i + 1) / sides
		var p00 := base + Vector3(cos(a0) * r0, 0, sin(a0) * r0)
		var p01 := base + Vector3(cos(a1) * r0, 0, sin(a1) * r0)
		var p10 := base + Vector3(cos(a0) * r1, h, sin(a0) * r1)
		var p11 := base + Vector3(cos(a1) * r1, h, sin(a1) * r1)
		for q: Vector3 in [p00, p10, p11, p00, p11, p01]:
			st.set_color(col)
			st.add_vertex(q)
		var top := base + Vector3(0, h, 0)
		for q: Vector3 in [top, p11, p10]:
			st.set_color(col * 0.9)
			st.add_vertex(q)


## A faceted, irregular ball of leaves (a jittered low-poly sphere).
static func _lump(st: SurfaceTool, c: Vector3, r: float, col: Color, rng: RandomNumberGenerator) -> void:
	var rings := 4
	var segs := 7
	var pts: Array = []
	for i in rings + 1:
		var row: Array = []
		var phi := PI * i / rings
		for j in segs:
			var th := TAU * j / segs
			var rr := r * (rng.randf_range(0.82, 1.12) if i > 0 and i < rings else 1.0)
			row.append(c + Vector3(sin(phi) * cos(th), cos(phi) * 0.85, sin(phi) * sin(th)) * rr)
		pts.append(row)
	for i in rings:
		for j in segs:
			var a: Vector3 = pts[i][j]
			var b2: Vector3 = pts[i][(j + 1) % segs]
			var c2: Vector3 = pts[i + 1][j]
			var d: Vector3 = pts[i + 1][(j + 1) % segs]
			var shade := col * (0.88 + 0.24 * float(rings - i) / rings)
			for q: Vector3 in [a, c2, d, a, d, b2]:
				st.set_color(shade)
				st.add_vertex(q)
