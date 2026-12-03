class_name VoxelFlesh
extends RefCounted
## Voxel people (owner, 2026-12-03: "pixel art and gore ... for performance
## and a greater scope", over a filter on realistic bodies). Each of a
## Ragdoll's 15 segments is a grid of `body.voxel_m` cells in the segment's
## own frame, made once per variant from the body's meshes and textures
## (`generate`, saved as assets/bodies/<v>/<v>.vox by tools/voxel_bodies):
## the surface keeps the texture's colours (skin, clothes, shoes, hair,
## eyes), and the inside is real layers: fat under the skin, muscle, bone
## along the limb, a skull and brain in the head, lungs and heart in the
## chest, guts in the belly.
##
## A segment draws as ONE rigid mesh on its SegmentBody (no skinning, no
## wound shader; identical intact segments of a variant share a mesh, so
## Forward+ instances them). Clothes, shoes, hair and skin take the person's
## look through instance uniforms (`shaders/voxel_body.gdshader`). Wounds
## carve: cells within the wound go, a spray of cubes flies, the cells
## round the hole darken with blood, and what's beneath shows. A burst
## throws the segment out as chunks of blocks (`Blocks`). Rebuilds are
## time-sliced across all bodies (`body.voxel_rebuild_ms` per frame).

enum { SKIN, CLOTH, SHOES, HAIR, FIXED, FLESH, FAT, BONE, ORGAN, EMPTY = 255 }
const FILE := "res://assets/bodies/%s/%s.vox"
const VERSION := 3

static var _data := {}  # variant -> {"m": voxel size, "segs": {seg: {n, org, cls, col}}}
static var _shared := {}  # variant -> {seg: ArrayMesh}
static var _mat: ShaderMaterial
static var _budget_frame := -1
static var _budget_used := 0.0

var r: Ragdoll
var d: Dictionary  # this variant's data
var cells := {}  # seg -> PackedByteArray (own copy once carved)
var cols := {}   # seg -> PackedColorArray (own copy once carved)
var mis := {}    # seg -> MeshInstance3D
var _dirty := {}  # seg -> true
var _look := {}


static func enabled() -> bool:
	if OS.has_environment("VOXEL"):
		return OS.get_environment("VOXEL") == "1"  # shots: A/B
	for a in OS.get_cmdline_user_args():
		if a.begins_with("voxel_people="):
			return a.ends_with("1")  # the perf run's A/B
	return Tuning.number("body.voxel", 1.0) > 0.5


static func material() -> ShaderMaterial:
	if _mat == null:
		_mat = ShaderMaterial.new()
		_mat.shader = preload("res://shaders/voxel_body.gdshader")
	return _mat


## This variant's voxel data: from its .vox file, else generated now (slow:
## run tools/voxel_bodies so the game never does this).
static func data_for(variant: String) -> Dictionary:
	if _data.has(variant):
		return _data[variant]
	var m := Tuning.number("body.voxel_m", 0.025)
	var dd := {}
	var path := FILE % [variant, variant]
	if FileAccess.file_exists(path):
		var f := FileAccess.open(path, FileAccess.READ)
		var v: Variant = f.get_var()
		f.close()
		if v is Dictionary and int((v as Dictionary).get("version", 0)) == VERSION and is_equal_approx(float((v as Dictionary).get("m", 0.0)), m):
			dd = v
	if dd.is_empty():
		push_warning("VoxelFlesh: generating %s at runtime (run tools/voxel_bodies)" % variant)
		dd = generate(variant, m)
	_data[variant] = dd
	return dd


static func save(variant: String, m: float) -> String:
	var dd := generate(variant, m)
	var path := FILE % [variant, variant]
	var f := FileAccess.open(path, FileAccess.WRITE)
	f.store_var(dd)
	f.close()
	_data[variant] = dd
	return path


# --- Generation --------------------------------------------------------------

## Voxelise a variant: rasterise every skin and garment triangle of each
## segment into its grid (colour sampled from the texture; garments over
## skin, hair and eyes over both), fill the inside, then layer it.
static func generate(variant: String, m: float) -> Dictionary:
	var plan := BodyPlan.load_variant(variant)
	var root: Node3D = Ragdoll.scene_for(variant).instantiate()
	var images := {}
	var surf := {}  # seg -> {Vector3i: [prio, cls, Color sum, n]}
	for seg in plan.order:
		surf[seg] = {}
	for node in root.find_children("*", "MeshInstance3D", true, false):
		var mi := node as MeshInstance3D
		if mi.mesh == null:
			continue
		var info := _mesh_info(plan, String(mi.name))
		var seg: String = info[0]
		var kind: String = info[1]
		if seg == "" or kind in ["cap", "stub", "shell"]:
			continue
		var src := mi.mesh.surface_get_material(0) as BaseMaterial3D
		var mname := String(src.resource_name) if src else ""
		var cls := SKIN
		if mname.begins_with("cloth"):
			cls = CLOTH
		elif mname.begins_with("shoes"):
			cls = SHOES
		elif mname.begins_with("hair") or mname.begins_with("brow"):
			cls = HAIR
		elif mname.begins_with("lash"):
			continue  # thinner than a cell
		elif mname.begins_with("eye") or mname.begins_with("teeth"):
			cls = FIXED
		var prio := {SKIN: 0, CLOTH: 1, SHOES: 2, HAIR: 3, FIXED: 4}[cls] as int
		var img: Image = null
		var tint := Color.WHITE
		if src:
			tint = src.albedo_color
			if src.albedo_texture:
				var tex := src.albedo_texture
				if not images.has(tex):
					var im := tex.get_image()
					if im and im.is_compressed():
						im.decompress()
					if im:
						im.convert(Image.FORMAT_RGBA8)
					images[tex] = im
				img = images[tex]
		var to_seg := Ragdoll.rest_transform_for(plan, seg).affine_inverse() * _xf_in(root, mi)
		var arr := mi.mesh.surface_get_arrays(0)
		var vs: PackedVector3Array = arr[Mesh.ARRAY_VERTEX]
		var uvs: PackedVector2Array = arr[Mesh.ARRAY_TEX_UV] if arr[Mesh.ARRAY_TEX_UV] != null else PackedVector2Array()
		var idx: PackedInt32Array = arr[Mesh.ARRAY_INDEX] if arr[Mesh.ARRAY_INDEX] != null else PackedInt32Array()
		if idx.is_empty():
			idx.resize(vs.size())
			for i in vs.size():
				idx[i] = i
		var grid: Dictionary = surf[seg]
		var iw := img.get_width() if img else 1
		var ih := img.get_height() if img else 1
		for t in range(0, idx.size() - 2, 3):
			var a := to_seg * vs[idx[t]]
			var b := to_seg * vs[idx[t + 1]]
			var c := to_seg * vs[idx[t + 2]]
			var ua := uvs[idx[t]] if not uvs.is_empty() else Vector2.ZERO
			var ub := uvs[idx[t + 1]] if not uvs.is_empty() else Vector2.ZERO
			var uc := uvs[idx[t + 2]] if not uvs.is_empty() else Vector2.ZERO
			var longest := maxf(a.distance_to(b), maxf(b.distance_to(c), c.distance_to(a)))
			var steps := clampi(int(ceil(longest / (m * 0.5))), 1, 24)
			for i in steps + 1:
				for j in steps + 1 - i:
					var u := float(i) / steps
					var v := float(j) / steps
					var w := 1.0 - u - v
					var p := a * w + b * u + c * v
					var key := Vector3i(floori(p.x / m), floori(p.y / m), floori(p.z / m))
					var col := tint
					if img:
						var uv := ua * w + ub * u + uc * v
						col = img.get_pixel(clampi(int(fposmod(uv.x, 1.0) * iw), 0, iw - 1), clampi(int(fposmod(uv.y, 1.0) * ih), 0, ih - 1)) * tint
						if col.a < 0.4:
							continue  # hair cards' gaps
					var e: Variant = grid.get(key)
					if e == null or int(e[0]) < prio:
						grid[key] = [prio, cls, col, 1]
					elif int(e[0]) == prio:
						e[2] = (e[2] as Color) + col
						e[3] = int(e[3]) + 1
	root.free()
	var segs := {}
	for seg in plan.order:
		segs[seg] = _layer(plan, seg, surf[seg], m)
	return {"version": VERSION, "m": m, "segs": segs}


static func _xf_in(root: Node3D, n: Node3D) -> Transform3D:
	var xf := Transform3D.IDENTITY
	var cur: Node = n
	while cur and cur != root:
		if cur is Node3D:
			xf = (cur as Node3D).transform * xf
		cur = cur.get_parent()
	return xf


static func _mesh_info(plan: BodyPlan, n: String) -> Array:
	var seg := ""
	for s in plan.order:
		if n.begins_with(s + "_") and s.length() > seg.length():
			seg = s
	if seg == "":
		return ["", ""]
	var rest := n.substr(seg.length() + 1)
	for kind in ["cap_", "stub_"]:
		if rest.begins_with(kind):
			return [seg, kind.trim_suffix("_")]
	if rest == "skin" or rest == "shell":
		return [seg, rest]
	return [seg, "garment"]


## Shell -> solid grid with layers.
static func _layer(plan: BodyPlan, seg: String, grid: Dictionary, m: float) -> Dictionary:
	if grid.is_empty():
		return {"n": Vector3i.ONE, "org": Vector3.ZERO, "cls": PackedByteArray([EMPTY]), "col": PackedColorArray([Color.BLACK])}
	var lo := Vector3i(1 << 20, 1 << 20, 1 << 20)
	var hi := -lo
	for k: Vector3i in grid:
		lo = Vector3i(mini(lo.x, k.x), mini(lo.y, k.y), mini(lo.z, k.z))
		hi = Vector3i(maxi(hi.x, k.x), maxi(hi.y, k.y), maxi(hi.z, k.z))
	var n := hi - lo + Vector3i.ONE
	var total := n.x * n.y * n.z
	var cls := PackedByteArray()
	cls.resize(total)
	cls.fill(EMPTY)
	var col := PackedColorArray()
	col.resize(total)
	for k: Vector3i in grid:
		var e: Array = grid[k]
		var i := _i(k - lo, n)
		cls[i] = int(e[1])
		var c: Color = (e[2] as Color) / float(e[3])
		c.a = 1.0
		col[i] = c
	# Inside: between the first and last shell cell along at least two axes.
	var votes := PackedByteArray()
	votes.resize(total)
	for ax in 3:
		var u := (ax + 1) % 3
		var v := (ax + 2) % 3
		for a in n[u]:
			for b in n[v]:
				var first := -1
				var last := -1
				for c in n[ax]:
					var q := Vector3i.ZERO
					q[ax] = c
					q[u] = a
					q[v] = b
					if cls[_i(q, n)] != EMPTY:
						if first < 0:
							first = c
						last = c
				for c in range(first + 1, last):
					var q := Vector3i.ZERO
					q[ax] = c
					q[u] = a
					q[v] = b
					votes[_i(q, n)] += 1
	# Depth from the outside (BFS from empty cells and the grid's border).
	var depth := PackedInt32Array()
	depth.resize(total)
	depth.fill(1 << 20)
	var queue := PackedInt32Array()
	for i in total:
		if cls[i] == EMPTY and votes[i] < 2:
			depth[i] = 0
			queue.append(i)
	# Solid cells on the grid's border touch the outside (or a neighbour's cut).
	for i in total:
		if depth[i] != 0 and (cls[i] != EMPTY or votes[i] >= 2):
			var c0 := Vector3i(i % n.x, i / (n.x * n.z), (i / n.x) % n.z)
			if c0.x == 0 or c0.y == 0 or c0.z == 0 or c0.x == n.x - 1 or c0.y == n.y - 1 or c0.z == n.z - 1:
				depth[i] = 1
				queue.append(i)
	var head := 0
	while head < queue.size():
		var i := queue[head]
		head += 1
		var c := Vector3i(i % n.x, i / (n.x * n.z), (i / n.x) % n.z)
		for dv: Vector3i in [Vector3i(1, 0, 0), Vector3i(-1, 0, 0), Vector3i(0, 1, 0), Vector3i(0, -1, 0), Vector3i(0, 0, 1), Vector3i(0, 0, -1)]:
			var q := c + dv
			if q.x < 0 or q.y < 0 or q.z < 0 or q.x >= n.x or q.y >= n.y or q.z >= n.z:
				continue
			var j := _i(q, n)
			if depth[j] > depth[i] + 1:
				depth[j] = depth[i] + 1
				queue.append(j)
	var org := Vector3(lo) * m
	var bone_r := maxf(float(plan.segments[seg].get("bone_radius", 0.015)) * 1.6, m * 0.75)
	for i in total:
		var inside := cls[i] != EMPTY or votes[i] >= 2
		if not inside:
			cls[i] = EMPTY
			continue
		if cls[i] != EMPTY and depth[i] <= 1:
			continue  # the surface keeps its texture
		var c := Vector3i(i % n.x, i / (n.x * n.z), (i / n.x) % n.z)
		var p := org + (Vector3(c) + Vector3(0.5, 0.5, 0.5)) * m  # segment frame: +y along the limb
		var k := FLESH
		var dep := depth[i]
		if seg == "head":
			k = BONE if dep <= 2 else ORGAN  # skull, then brain
		elif seg == "torso_upper":
			k = FAT if dep <= 2 else (BONE if (dep == 3 and posmod(c.y, 3) == 0) else ORGAN)  # ribs over lungs and heart
		elif seg == "torso_lower":
			k = FAT if dep <= 2 else ORGAN  # guts
		else:
			k = FAT if dep <= 2 and seg.begins_with("thigh") else FLESH
			if Vector2(p.x, p.z).length() < bone_r:
				k = BONE
		cls[i] = k
		col[i] = interior_colour(k, seg, p, dep)
	return {"n": n, "org": org, "cls": cls, "col": col}


static func interior_colour(k: int, seg: String, p: Vector3, dep: int) -> Color:
	var h := fposmod(sin(p.dot(Vector3(127.1, 311.7, 74.7))) * 43758.5453, 1.0)
	match k:
		FAT:
			return Color(0.86, 0.72, 0.48).darkened(h * 0.12)
		BONE:
			return Color(0.9, 0.86, 0.76).darkened(h * 0.1)
		ORGAN:
			if seg == "head":
				return Color(0.82, 0.6, 0.6).darkened(h * 0.15)  # brain
			if seg == "torso_upper":
				return (Color(0.45, 0.05, 0.07) if p.x > 0.0 and dep > 4 else Color(0.85, 0.48, 0.5)).darkened(h * 0.15)  # heart, lungs
			return Color(0.7, 0.42, 0.36).darkened(h * 0.18)  # guts
	return Color(0.55, 0.07, 0.07).darkened(h * 0.2)  # muscle


static func _i(c: Vector3i, n: Vector3i) -> int:
	return c.x + n.x * (c.z + n.z * c.y)


# --- Meshes --------------------------------------------------------------------

## Exposed faces only; vertex colour, UV.x = class (for the look tints).
static var _faces: Array = []  # per face [axis, sgn, PackedVector3Array corners (unit), normal]


static func _face_table() -> Array:
	if _faces.is_empty():
		for a in 3:
			for sgn: int in [-1, 1]:
				var u := (a + 1) % 3
				var v := (a + 2) % 3
				var o := Vector3.ZERO
				if sgn > 0:
					o[a] = 1.0
				var du := Vector3.ZERO
				du[u] = 1.0
				var dv := Vector3.ZERO
				dv[v] = 1.0
				var nrm := Vector3.ZERO
				nrm[a] = sgn
				_faces.append([a, sgn, PackedVector3Array([o, o + du, o + du + dv, o + dv]), nrm])
	return _faces


## Exposed faces of the solid cells, one quad each. No allocations per cell
## (the old version built small Arrays per block: ~5 ms for a torso here).
static func build_mesh(n: Vector3i, org: Vector3, m: float, cls: PackedByteArray, col: PackedColorArray) -> ArrayMesh:
	return _to_mesh(mesh_arrays(n, org, m, cls, col))


static func _to_mesh(arr: Array) -> ArrayMesh:
	var mesh := ArrayMesh.new()
	if not arr.is_empty():
		mesh.add_surface_from_arrays(Mesh.PRIMITIVE_TRIANGLES, arr)
	return mesh


## The surface arrays (empty if nothing is solid). Pure: safe on a worker
## thread.
static func mesh_arrays(n: Vector3i, org: Vector3, m: float, cls: PackedByteArray, col: PackedColorArray) -> Array:
	var verts := PackedVector3Array()
	var norms := PackedVector3Array()
	var colors := PackedColorArray()
	var uvs := PackedVector2Array()
	var idx := PackedInt32Array()
	var faces := _face_table()
	var nx := n.x
	var ny := n.y
	var nz := n.z
	var sxz := nx * nz
	var pos_idx := PackedInt32Array([0, 2, 1, 0, 3, 2])
	var neg_idx := PackedInt32Array([0, 1, 2, 0, 2, 3])
	for i in cls.size():
		var k := cls[i]
		if k == EMPTY:
			continue
		var x := i % nx
		var y := i / sxz
		var z := (i / nx) % nz
		var lo := org + Vector3(x, y, z) * m
		var cc := col[i]
		var uv := Vector2(k, 0)
		for f: Array in faces:
			var a: int = f[0]
			var sgn: int = f[1]
			# Covered by a solid neighbour?
			if a == 0:
				if (sgn < 0 and x > 0 and cls[i - 1] != EMPTY) or (sgn > 0 and x < nx - 1 and cls[i + 1] != EMPTY):
					continue
			elif a == 1:
				if (sgn < 0 and y > 0 and cls[i - sxz] != EMPTY) or (sgn > 0 and y < ny - 1 and cls[i + sxz] != EMPTY):
					continue
			else:
				if (sgn < 0 and z > 0 and cls[i - nx] != EMPTY) or (sgn > 0 and z < nz - 1 and cls[i + nx] != EMPTY):
					continue
			var b0 := verts.size()
			var cs: PackedVector3Array = f[2]
			var nrm: Vector3 = f[3]
			for t in 4:
				verts.append(lo + cs[t] * m)
				norms.append(nrm)
				colors.append(cc)
				uvs.append(uv)
			for t: int in (pos_idx if sgn > 0 else neg_idx):
				idx.append(b0 + t)
	if verts.is_empty():
		return []
	var arr := []
	arr.resize(Mesh.ARRAY_MAX)
	arr[Mesh.ARRAY_VERTEX] = verts
	arr[Mesh.ARRAY_NORMAL] = norms
	arr[Mesh.ARRAY_COLOR] = colors
	arr[Mesh.ARRAY_TEX_UV] = uvs
	arr[Mesh.ARRAY_INDEX] = idx
	return arr


## Everything a person's first spawn would build (block meshes per segment,
## the bare scene), for every body type, at boot: otherwise the first of
## each kind to appear costs a hitch.
static func prewarm() -> void:
	if not enabled():
		return
	for v: String in Ragdoll.CIVILIANS + [Ragdoll.DEFAULT_VARIANT, "rival_paragon", "rival_carrion"]:
		var dd := data_for(v)
		for seg: String in (dd["segs"] as Dictionary):
			shared_mesh(v, seg)
		Ragdoll.bare_scene_for(v)


static func shared_mesh(variant: String, seg: String) -> ArrayMesh:
	if not _shared.has(variant):
		_shared[variant] = {}
	var sv: Dictionary = _shared[variant]
	if not sv.has(seg):
		var dd := data_for(variant)
		var s: Dictionary = dd["segs"][seg]
		sv[seg] = build_mesh(s["n"], s["org"], float(dd["m"]), s["cls"], s["col"])
	return sv[seg]


# --- Per body ------------------------------------------------------------------

func _init(p_r: Ragdoll) -> void:
	r = p_r
	d = data_for(r.variant)


## One mesh per segment body, the person's look on it.
func attach(look: Dictionary) -> void:
	_look = look
	for seg: String in r.bodies:
		var mi := MeshInstance3D.new()
		mi.name = "Vox"
		mi.mesh = shared_mesh(r.variant, seg)
		mi.material_override = material()
		(r.bodies[seg] as Node3D).add_child(mi)
		mis[seg] = mi
		_tint(mi)


func _tint(mi: MeshInstance3D) -> void:
	var lk := _look
	mi.set_instance_shader_parameter("cloth_tint", lk.get("cloth", Color.WHITE))
	mi.set_instance_shader_parameter("shoes_tint", lk.get("shoes", Color.WHITE))
	mi.set_instance_shader_parameter("hair_tint", lk.get("hair", Color.WHITE))
	mi.set_instance_shader_parameter("skin_tint", lk.get("skin", Color.WHITE))
	mi.set_instance_shader_parameter("condition", r.condition)


func set_condition(c: Vector4) -> void:
	for mi: MeshInstance3D in mis.values():
		if is_instance_valid(mi):
			mi.set_instance_shader_parameter("condition", c)


func _own(seg: String) -> bool:
	if not cells.has(seg):
		var s: Dictionary = d["segs"].get(seg, {})
		if s.is_empty():
			return false
		cells[seg] = (s["cls"] as PackedByteArray).duplicate()
		cols[seg] = (s["col"] as PackedColorArray).duplicate()
	return true


## A wound at world `point`: cells within `radius` go (rough edge), the rim
## darkens with blood, a spray of cubes flies along `dir`. Returns how many
## cells went.
func carve(seg: String, point: Vector3, dir: Vector3, radius: float) -> int:
	if not r.bodies.has(seg) or not _own(seg):
		return 0
	var s: Dictionary = d["segs"][seg]
	var n: Vector3i = s["n"]
	var org: Vector3 = s["org"]
	var m := float(d["m"])
	var body := r.bodies[seg] as Node3D
	var lp := body.global_transform.affine_inverse() * point
	var ldir := (body.global_transform.basis.inverse() * dir).normalized() if dir.length() > 0.01 else Vector3.ZERO
	var cl: PackedByteArray = cells[seg]
	var co: PackedColorArray = cols[seg]
	var rad := maxf(radius, m * 1.2)
	# The hole runs a little along the blow.
	var centre := lp + ldir * rad * 0.4
	var lo := Vector3i(((centre - org) / m).floor()) - Vector3i.ONE * int(ceil(rad * 1.7 / m))
	var hi := Vector3i(((centre - org) / m).floor()) + Vector3i.ONE * int(ceil(rad * 1.7 / m))
	lo = Vector3i(maxi(lo.x, 0), maxi(lo.y, 0), maxi(lo.z, 0))
	hi = Vector3i(mini(hi.x, n.x - 1), mini(hi.y, n.y - 1), mini(hi.z, n.z - 1))
	var gone := 0
	var spray := Color(0, 0, 0, 0)
	for y in range(lo.y, hi.y + 1):
		for z in range(lo.z, hi.z + 1):
			for x in range(lo.x, hi.x + 1):
				var i := x + n.x * (z + n.z * y)
				if cl[i] == EMPTY:
					continue
				var p := org + (Vector3(x, y, z) + Vector3(0.5, 0.5, 0.5)) * m
				var dd := p.distance_to(centre)
				var jag := fposmod(sin(p.dot(Vector3(91.7, 47.3, 13.1))) * 43758.5453, 1.0)
				if dd < rad * (0.75 + 0.4 * jag):
					if cl[i] == BONE and dd > rad * 0.5 and jag > 0.4:
						continue  # bone holds a moment longer: splinters stick out
					spray += co[i]
					cl[i] = EMPTY
					gone += 1
				elif dd < rad * 1.6:
					co[i] = co[i].lerp(Color(0.32, 0.02, 0.03), 0.55 * (1.0 - (dd - rad) / (rad * 0.6)))
	_dirty[seg] = true
	if gone > 0:
		var vx := r.get_tree().get_first_node_in_group("voxels") as Voxels if r.is_inside_tree() else null
		if vx:
			var c := spray / float(gone)
			c.a = 1.0
			vx.burst(point, Vector3.ONE * rad * 0.6, c.lerp(Color(0.5, 0.03, 0.04), 0.5), clampi(gone, 4, 60), (dir if dir.length() > 0.01 else Vector3.UP) * 4.0 + Vector3.UP * 1.5, m)
	return gone


## The whole segment comes apart: its mesh goes and it flies out as a few
## chunks of blocks in its own colours, plus a spray of cubes.
func burst(seg: String, dir: Vector3, energy: float) -> void:
	if not mis.has(seg):
		return
	var mi: MeshInstance3D = mis[seg]
	if not is_instance_valid(mi):
		return
	var body := r.bodies[seg] as Node3D
	var s: Dictionary = d["segs"][seg]
	var n: Vector3i = s["n"]
	var org: Vector3 = s["org"]
	var m := float(d["m"])
	var cl: PackedByteArray = cells[seg] if cells.has(seg) else s["cls"]
	var co: PackedColorArray = cols[seg] if cols.has(seg) else s["col"]
	mi.visible = false
	if not r.is_inside_tree():
		return
	# Chunks: split the grid into a few boxes; each box that still has cells
	# becomes a piece of blocks coloured by its cells.
	var rng := RandomNumberGenerator.new()
	rng.seed = r.get_instance_id() + seg.hash()
	var parts := clampi(int(r.plan.segment_mass(seg) / 3.0) + 2, 2, 6)
	var size := Vector3(n) * m
	var axis := size.max_axis_index()
	var bx := size
	bx[axis] /= parts
	var push := sqrt(maxf(energy, 0.0)) * Tuning.number("gore.burst_push", 0.12)
	var parent := r.get_parent()
	var spray := Color(0.5, 0.05, 0.05)
	for k in parts:
		var c := org + size * 0.5
		c[axis] = org[axis] + bx[axis] * (k + 0.5)
		var sum := Color(0, 0, 0, 0)
		var cnt := 0
		for i in range(0, cl.size(), 3):
			if cl[i] == EMPTY:
				continue
			var cc := Vector3i(i % n.x, i / (n.x * n.z), (i / n.x) % n.z)
			var pos := float(cc[axis]) * m + org[axis]
			if pos >= org[axis] + bx[axis] * k and pos < org[axis] + bx[axis] * (k + 1):
				sum += co[i]
				cnt += 1
		if cnt < 3:
			continue
		var avg := sum / float(cnt)
		avg.a = 1.0
		spray = avg
		var wp := body.global_transform * c
		var vel := (wp - body.global_position).normalized() * push * rng.randf_range(0.5, 1.2) + dir * push * 0.6 + Vector3.UP * rng.randf_range(1.0, 3.0)
		var pc := Blocks.piece(parent, Transform3D(body.global_transform.basis, wp), bx * rng.randf_range(0.6, 0.9), m * 1.5, avg.lerp(Color(0.5, 0.04, 0.05), 0.35),
			r.plan.segment_mass(seg) / parts, vel, rng, 0.45, 0.0)
		# Gore, not scenery: the gib layer, and not against bodies (spawned
		# inside one, it shoved the body through the floor).
		pc.collision_layer = 4
		pc.collision_mask = 1 | 4 | 64
	var vx := r.get_tree().get_first_node_in_group("voxels") as Voxels
	if vx:
		vx.burst(body.global_position, size * 0.5, spray.lerp(Color(0.5, 0.03, 0.04), 0.6), clampi(int(cl.size() / 40), 20, 90), dir * push + Vector3.UP * 3.0, m * 1.2)


## A severed joint: a ragged hole at the cut on both sides.
func tear(seg: String, at: Vector3, radius: float) -> void:
	carve(seg, at, Vector3.ZERO, radius * 0.7)


## Rebuild what's been carved, within the frame's shared budget.
func step(sync := false) -> void:
	_poll_jobs()
	if _dirty.is_empty():
		return
	var threaded := not sync and Tuning.number("body.voxel_threads", 1.0) > 0.5
	var f := Engine.get_process_frames()
	if f != _budget_frame:
		_budget_frame = f
		_budget_used = 0.0
	var budget := Tuning.number("body.voxel_rebuild_ms", 3.0)
	for seg: String in _dirty.keys():
		if not threaded and _budget_used >= budget:
			return
		var t0 := Time.get_ticks_usec()
		_dirty.erase(seg)
		var mi: MeshInstance3D = mis.get(seg)
		if mi == null or not is_instance_valid(mi) or not mi.visible:
			continue
		var s: Dictionary = d["segs"][seg]
		if threaded:
			_submit(mi, s["n"], s["org"], float(d["m"]), (cells[seg] as PackedByteArray).duplicate(), (cols[seg] as PackedColorArray).duplicate())
			continue
		mi.set_meta("vox_ver", int(mi.get_meta("vox_ver", 0)) + 1)  # a pending job is stale now
		mi.mesh = build_mesh(s["n"], s["org"], float(d["m"]), cells[seg], cols[seg])
		_budget_used += (Time.get_ticks_usec() - t0) / 1000.0


# Carved segments re-mesh on worker threads (a torso is ~4-5 ms of
# GDScript here; a massacre carves dozens at once). Each job: [task id,
# result holder, the MeshInstance (weak), its version, frame submitted].
static var _jobs: Array = []
static var _poll_frame := -1


static func _submit(mi: MeshInstance3D, n: Vector3i, org: Vector3, m: float, cls: PackedByteArray, col: PackedColorArray) -> void:
	var ver := int(mi.get_meta("vox_ver", 0)) + 1
	mi.set_meta("vox_ver", ver)
	var holder: Array = [null]
	var id := WorkerThreadPool.add_task(func() -> void: holder[0] = VoxelFlesh.mesh_arrays(n, org, m, cls, col))
	_jobs.append([id, holder, weakref(mi), ver, Engine.get_process_frames()])


## Hands finished meshes over (once a frame). A job two frames old is waited
## for, so a carve never shows late by more than that.
static func _poll_jobs() -> void:
	var f := Engine.get_process_frames()
	if f == _poll_frame or _jobs.is_empty():
		return
	_poll_frame = f
	var keep: Array = []
	for j: Array in _jobs:
		var id: int = j[0]
		if not WorkerThreadPool.is_task_completed(id) and f - int(j[4]) < 2:
			keep.append(j)
			continue
		WorkerThreadPool.wait_for_task_completion(id)
		var mi := (j[2] as WeakRef).get_ref() as MeshInstance3D
		if mi and is_instance_valid(mi) and int(mi.get_meta("vox_ver", 0)) == int(j[3]):
			mi.mesh = _to_mesh((j[1] as Array)[0])
	_jobs = keep


## Every pending job finished and handed over now (tests, restore).
static func finish_jobs() -> void:
	_poll_frame = -1
	for j: Array in _jobs:
		j[4] = -100
	_poll_jobs()


func rebuild_now() -> void:
	_budget_frame = -1
	_budget_used = -1000000.0
	step(true)


## The carved state, for Ragdoll.capture()/restore().
func capture() -> Dictionary:
	var out := {}
	for seg: String in cells:
		out[seg] = [(cells[seg] as PackedByteArray).duplicate(), (cols[seg] as PackedColorArray).duplicate()]
	return out


func restore(state: Dictionary) -> void:
	for seg: String in state:
		cells[seg] = state[seg][0]
		cols[seg] = state[seg][1]
		_dirty[seg] = true
	rebuild_now()


## The body as it lies, as ONE static mesh in `space` (CorpseKeeper bakes and
## ice statues).
func posed_mesh(space: Transform3D) -> MeshInstance3D:
	var st := SurfaceTool.new()
	st.begin(Mesh.PRIMITIVE_TRIANGLES)
	var any := false
	var inv := space.affine_inverse()
	for seg: String in mis:
		var mi: MeshInstance3D = mis[seg]
		if not is_instance_valid(mi) or not mi.visible or mi.mesh == null or mi.mesh.get_surface_count() == 0:
			continue
		st.append_from(mi.mesh, 0, inv * mi.global_transform)
		any = true
	if not any:
		return null
	var out := MeshInstance3D.new()
	out.name = "Mesh"
	out.mesh = st.commit()
	out.material_override = material()
	var lk := _look
	out.set_instance_shader_parameter("cloth_tint", lk.get("cloth", Color.WHITE))
	out.set_instance_shader_parameter("shoes_tint", lk.get("shoes", Color.WHITE))
	out.set_instance_shader_parameter("hair_tint", lk.get("hair", Color.WHITE))
	out.set_instance_shader_parameter("skin_tint", lk.get("skin", Color.WHITE))
	out.set_instance_shader_parameter("condition", r.condition)
	return out
