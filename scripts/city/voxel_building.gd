class_name VoxelBuilding
extends Node3D
## A broken city building as voxels (owner's option 3: "buildings, props and
## cars made of voxel chunks that break into blocks; people stay realistic").
## The intact CityBuilding is one box; the first hard hit builds this in its
## place: a hollow shell on a grid of ~0.5 m blocks (outer walls one block
## thick, a floor slab every storey, a roof, a few interior columns). Outer
## faces wear the same world-space facade, so the swap doesn't show; faces a
## blow opens show raw concrete, plaster and floorboards inside.
##
## The CityBuilding stays the static body: every block's collision is a box
## shape on it (greedy-merged per sub-chunk), so anything that already knows
## how to hit a CityBuilding (punches, rams, beams, rivals, clashes) carves
## this through `CityBuilding.damage`.
##
## Blows carve a rough sphere (`smash_at`); the blocks fly as a voxel spray and
## rubble (`shattered`, which CityBuilding turns into Rubble + dust). After a
## carve, a flood fill from the ground over 1 m cells finds what is no longer
## held up; each unsupported island breaks into rigid pieces (one per 4 m
## sub-chunk it spans) that fall and shatter where they land, so a building
## missing its ground floor comes down storey on storey. A storey that has
## lost most of its walls gives way outright (`voxel.storey_fail`).
##
## Built a few sub-chunks per frame (`voxel.mesh_ms`); `done` when the whole
## shell exists and the proxy can go.

signal done
signal shattered(at: Vector3, size: Vector3, push: Vector3)

const DENSITY := 2400.0
const SUB := 8  # voxels per sub-chunk edge (mesh + collision unit)
const CELL := 2  # voxels per connectivity cell edge
const STOREY := 3.5
# Face codes: what a block face shows.
const FACADE := 1
const PLASTER := 2
const FLOOR := 3
const BROKEN := 4
# Block types.
const WALL := 1
const SLAB := 2
const COLUMN := 3

var building: CityBuilding
var size := Vector3(20, 35, 20)
var tint := Color(0.6, 0.58, 0.54)
var material: Material
var style := 0

var n := Vector3i.ONE  # grid size in voxels
var vs := Vector3(0.5, 0.5, 0.5)  # one voxel's size
var org := Vector3.ZERO  # local position of voxel (0,0,0)'s corner
var grid := PackedByteArray()
var orig := PackedByteArray()
var spv := 7  # voxels per storey

## Loose pieces still falling or lying about (rigid bodies, children of this).
var pieces: Array[RigidBody3D] = []

var _cn := Vector3i.ONE
var _cells := PackedInt32Array()  # solid voxels per cell
var _sn := Vector3i.ONE
var _meshes := {}  # sub index -> MeshInstance3D
var _shapes := {}  # sub index -> Array[CollisionShape3D]
var _dirty := {}  # sub index -> true
var _built := false
var _solid := 0
var _lost := 0
var _bear := PackedInt32Array()  # wall/column blocks per storey now
var _bear0 := PackedInt32Array()  # ... as built
var _cc_due := false
var _cc_wait := 0.0
var _loose := {}
var _last_v := {}
var _still_t := {}
var _lod: PhysicsLod
## Islands found by _check, broken off a few per tick (`voxel.piece_ms`):
## one check making every piece of a collapse took 65-105 ms here. Their
## blocks are claimed so the next check doesn't take them twice.
var _piece_queue: Array[PackedInt32Array] = []
var _claimed := PackedByteArray()


func _ready() -> void:
	_lod = get_tree().get_first_node_in_group("physics_lod") as PhysicsLod
	var cs := get_tree().get_first_node_in_group("conscience")
	if cs:
		shattered.connect(func(at: Vector3, _s: Vector3, _p: Vector3) -> void: cs.on_shattered(self, at))
	visible = false
	var _pf := Prof.t0()
	_fill()
	Prof.add("vox.fill", _pf)


func is_done() -> bool:
	return _built


func piece_count() -> int:
	return _solid


func loose_count() -> int:
	return _lost


## Blocks left standing.
func solid_count() -> int:
	return _solid


## Height of the highest block still standing (local, metres), -1 if none.
func standing_top() -> float:
	var sy := n.x * n.z
	for iy in range(n.y - 1, -1, -1):
		for i in range(iy * sy, (iy + 1) * sy):
			if grid[i] != 0:
				return (iy + 1) * vs.y
	return -1.0


func _idx(x: int, y: int, z: int) -> int:
	return x + n.x * (z + n.z * y)


func _fill() -> void:
	var b := Tuning.number("voxel.size", 0.5)
	n = Vector3i(maxi(3, roundi(size.x / b)), maxi(2, roundi(size.y / b)), maxi(3, roundi(size.z / b)))
	vs = Vector3(size.x / n.x, size.y / n.y, size.z / n.z)
	org = Vector3(-size.x * 0.5, 0.0, -size.z * 0.5)
	spv = maxi(2, roundi(STOREY / vs.y))
	# Layers built as rows and appended (a per-voxel loop costs ~20 ms).
	var edge_row := PackedByteArray()
	edge_row.resize(n.x)
	edge_row.fill(WALL)
	var mid_row := PackedByteArray()
	mid_row.resize(n.x)
	mid_row.fill(0)
	mid_row[0] = WALL
	mid_row[n.x - 1] = WALL
	var col_row := mid_row.duplicate()
	var every := maxi(6, roundi(6.0 / vs.x))
	for ix in range(every, n.x - 3, every):
		col_row[ix] = COLUMN
	var slab_row := PackedByteArray()
	slab_row.resize(n.x)
	slab_row.fill(SLAB)
	slab_row[0] = WALL
	slab_row[n.x - 1] = WALL
	var wall_layer := PackedByteArray()
	var slab_layer := PackedByteArray()
	var every_z := maxi(6, roundi(6.0 / vs.z))
	for iz in n.z:
		if iz == 0 or iz == n.z - 1:
			wall_layer.append_array(edge_row)
			slab_layer.append_array(edge_row)
		else:
			wall_layer.append_array(col_row if (iz % every_z == 0 and iz < n.z - 3) else mid_row)
			slab_layer.append_array(slab_row)
	grid = PackedByteArray()
	var storeys := maxi(1, int(ceil(float(n.y) / spv)))
	_bear.resize(storeys)
	_bear.fill(0)
	var wall_count := wall_layer.count(WALL) + wall_layer.count(COLUMN)
	var slab_bear := slab_layer.count(WALL)
	for iy in n.y:
		var slab := (iy + 1) % spv == 0 or iy == n.y - 1
		grid.append_array(slab_layer if slab else wall_layer)
		_bear[iy / spv] += slab_bear if slab else wall_count
	_bear0 = _bear.duplicate()
	orig = grid.duplicate()
	_claimed.resize(grid.size())
	_claimed.fill(0)
	_solid = grid.size() - grid.count(0)
	_cn = Vector3i(int(ceil(n.x / float(CELL))), int(ceil(n.y / float(CELL))), int(ceil(n.z / float(CELL))))
	_cells.resize(_cn.x * _cn.y * _cn.z)
	_cells.fill(0)
	for y in n.y:
		for z in n.z:
			var row := _idx(0, y, z)
			for x in n.x:
				if grid[row + x] != 0:
					_cells[x / CELL + _cn.x * (z / CELL + _cn.z * (y / CELL))] += 1
	_sn = Vector3i(int(ceil(n.x / float(SUB))), int(ceil(n.y / float(SUB))), int(ceil(n.z / float(SUB))))
	for s in _sn.x * _sn.y * _sn.z:
		_dirty[s] = true


func _process(_dt: float) -> void:
	if _dirty.is_empty():
		return
	var _pp := Prof.t0()
	_mesh_step()
	Prof.add("vox.mesh", _pp)


## Time left this frame/tick for all buildings together (several falling at
## once each spent their own budget: 3 x 4 ms meshing + 3 x 3 ms pieces).
static var _frame_key := -1
static var _left_us := 0
static var _tick_key := -1
static var _tick_left_us := 0


static func _frame_budget(ms: float) -> int:
	var f := Engine.get_process_frames()
	if f != _frame_key:
		_frame_key = f
		_left_us = int(ms * 1000.0)
	return _left_us


static func _tick_budget(ms: float) -> int:
	var f := Engine.get_physics_frames()
	if f != _tick_key:
		_tick_key = f
		_tick_left_us = int(ms * 1000.0)
	return _tick_left_us


func _mesh_step() -> void:
	var budget := _frame_budget(Tuning.number("voxel.mesh_ms", 4.0) * 2.0)
	if _built:
		budget = mini(budget, int(Tuning.number("voxel.mesh_ms", 4.0) * 1000.0))
	var t0 := Time.get_ticks_usec()
	for s: int in _dirty.keys():
		if budget <= 0:
			break  # other buildings used this frame's time
		_dirty.erase(s)
		_rebuild_sub(s)
		if Time.get_ticks_usec() - t0 > budget:
			break
	_left_us -= Time.get_ticks_usec() - t0
	if not _built and _dirty.is_empty():
		_built = true
		visible = true
		done.emit()


## Mesh and collision for one sub-chunk, replacing the old.
func _rebuild_sub(s: int) -> void:
	var sx := s % _sn.x
	var sz := (s / _sn.x) % _sn.z
	var sy := s / (_sn.x * _sn.z)
	var lo := Vector3i(sx * SUB, sy * SUB, sz * SUB)
	var hi := Vector3i(mini(lo.x + SUB, n.x), mini(lo.y + SUB, n.y), mini(lo.z + SUB, n.z))
	var mesh := build_mesh(grid, n, lo, hi, orig, n, Vector3i.ZERO, vs, org)
	var mi: MeshInstance3D = _meshes.get(s)
	if mesh == null:
		if mi:
			mi.queue_free()
			_meshes.erase(s)
	else:
		if mi == null:
			mi = MeshInstance3D.new()
			mi.material_override = material
			mi.set_instance_shader_parameter("tint", tint)
			mi.set_instance_shader_parameter("style", float(style))
			add_child(mi)
			_meshes[s] = mi
		mi.mesh = mesh
	for cs: CollisionShape3D in _shapes.get(s, []):
		if is_instance_valid(cs):
			cs.queue_free()
	var made: Array[CollisionShape3D] = []
	if building and is_instance_valid(building):
		for bx: Array in boxes(grid, n, lo, hi):
			var cs := CollisionShape3D.new()
			var box := BoxShape3D.new()
			box.size = Vector3(bx[1]) * vs
			cs.shape = box
			cs.position = org + (Vector3(bx[0]) + Vector3(bx[1]) * 0.5) * vs
			cs.set_meta("vox", true)
			building.add_child(cs)
			made.append(cs)
	_shapes[s] = made


## Greedy-meshed faces of the solid voxels of `cur` (size `cn`) inside
## [lo, hi). A face is drawn where its neighbour in `cur` is empty; what it
## shows comes from the original building grid `og` (size `on`, `off` = where
## cur's (0,0,0) sits in it): facade on the outside, broken concrete where a
## block was torn away, plaster or floor inside. Null if nothing shows.
static func build_mesh(cur: PackedByteArray, cn: Vector3i, lo: Vector3i, hi: Vector3i,
		og: PackedByteArray, on: Vector3i, off: Vector3i, vsz: Vector3, base: Vector3) -> ArrayMesh:
	var verts := PackedVector3Array()
	var norms := PackedVector3Array()
	var cols := PackedColorArray()
	var idx := PackedInt32Array()
	var stride := [1, cn.x * cn.z, cn.x]  # x, y, z
	var ostride := [1, on.x * on.z, on.x]
	var code_col := [Color.WHITE, Color.WHITE, Color(0, 1, 0), Color(0, 0.5, 0), Color(0, 0, 0)]
	for a in 3:
		var u := (a + 1) % 3
		var v := (a + 2) % 3
		var nu: int = hi[u] - lo[u]
		var nv: int = hi[v] - lo[v]
		var mask := PackedInt32Array()
		mask.resize(nu * nv)
		for sg in [-1, 1]:
			var sgn: int = sg
			var nrm := Vector3.ZERO
			nrm[a] = sgn
			for d in range(lo[a], hi[a]):
				mask.fill(0)
				var any := false
				var qd := d + sgn
				var q_in := qd >= 0 and qd < cn[a]
				var gqd: int = qd + off[a]
				var g_in := gqd >= 0 and gqd < on[a]
				for iu in nu:
					for iv in nv:
						var pu: int = lo[u] + iu
						var pv: int = lo[v] + iv
						var i: int = d * stride[a] + pu * stride[u] + pv * stride[v]
						var t := cur[i]
						if t == 0:
							continue
						if q_in and cur[i + sgn * stride[a]] != 0:
							continue
						var code := FACADE
						if g_in:
							var gu: int = pu + off[u]
							var gv: int = pv + off[v]
							if gu < 0 or gv < 0 or gu >= on[u] or gv >= on[v]:
								code = FACADE
							elif og[gqd * ostride[a] + gu * ostride[u] + gv * ostride[v]] != 0:
								code = BROKEN
							elif t == SLAB and a == 1 and sgn > 0:
								code = FLOOR
							else:
								code = PLASTER
						mask[iu * nv + iv] = code
						any = true
				if not any:
					continue
				var plane: float = (d + (1 if sgn > 0 else 0)) * vsz[a] + base[a]
				for iu in nu:
					var iv := 0
					while iv < nv:
						var c := mask[iu * nv + iv]
						if c == 0:
							iv += 1
							continue
						var h := 1
						while iv + h < nv and mask[iu * nv + iv + h] == c:
							h += 1
						var w := 1
						var grow := true
						while grow and iu + w < nu:
							for k in h:
								if mask[(iu + w) * nv + iv + k] != c:
									grow = false
									break
							if grow:
								w += 1
						for wu in w:
							for k in h:
								mask[(iu + wu) * nv + iv + k] = 0
						var u0: float = (lo[u] + iu) * vsz[u] + base[u]
						var u1: float = (lo[u] + iu + w) * vsz[u] + base[u]
						var v0: float = (lo[v] + iv) * vsz[v] + base[v]
						var v1: float = (lo[v] + iv + h) * vsz[v] + base[v]
						var c0 := Vector3.ZERO
						c0[a] = plane; c0[u] = u0; c0[v] = v0
						var c1 := c0
						c1[u] = u1
						var c2 := c1
						c2[v] = v1
						var c3 := c0
						c3[v] = v1
						var b0 := verts.size()
						verts.append_array([c0, c1, c2, c3])
						norms.append_array([nrm, nrm, nrm, nrm])
						var cc: Color = code_col[c]
						cols.append_array([cc, cc, cc, cc])
						if sgn > 0:
							idx.append_array([b0, b0 + 2, b0 + 1, b0, b0 + 3, b0 + 2])
						else:
							idx.append_array([b0, b0 + 1, b0 + 2, b0, b0 + 2, b0 + 3])
						iv += h
	if verts.is_empty():
		return null
	var arr := []
	arr.resize(Mesh.ARRAY_MAX)
	arr[Mesh.ARRAY_VERTEX] = verts
	arr[Mesh.ARRAY_NORMAL] = norms
	arr[Mesh.ARRAY_COLOR] = cols
	arr[Mesh.ARRAY_INDEX] = idx
	var m := ArrayMesh.new()
	m.add_surface_from_arrays(Mesh.PRIMITIVE_TRIANGLES, arr)
	return m


## Solid voxels of [lo, hi) as few boxes: [Vector3i start, Vector3i size].
static func boxes(cur: PackedByteArray, cn: Vector3i, lo: Vector3i, hi: Vector3i) -> Array:
	var d := hi - lo
	var used := PackedByteArray()
	used.resize(d.x * d.y * d.z)
	used.fill(0)
	var out := []
	for y in d.y:
		for z in d.z:
			for x in d.x:
				var li := x + d.x * (z + d.z * y)
				if used[li] != 0 or cur[(lo.x + x) + cn.x * ((lo.z + z) + cn.z * (lo.y + y))] == 0:
					continue
				var w := 1
				while x + w < d.x and used[li + w] == 0 and cur[(lo.x + x + w) + cn.x * ((lo.z + z) + cn.z * (lo.y + y))] != 0:
					w += 1
				var dz := 1
				var ok := true
				while ok and z + dz < d.z:
					for k in w:
						if used[x + k + d.x * (z + dz + d.z * y)] != 0 or cur[(lo.x + x + k) + cn.x * ((lo.z + z + dz) + cn.z * (lo.y + y))] == 0:
							ok = false
							break
					if ok:
						dz += 1
				var dy := 1
				ok = true
				while ok and y + dy < d.y:
					for kz in dz:
						for k in w:
							if used[x + k + d.x * (z + kz + d.z * (y + dy))] != 0 or cur[(lo.x + x + k) + cn.x * ((lo.z + z + kz) + cn.z * (lo.y + y + dy))] == 0:
								ok = false
								break
						if not ok:
							break
					if ok:
						dy += 1
				for ky in dy:
					for kz in dz:
						for k in w:
							used[x + k + d.x * (z + kz + d.z * (y + ky))] = 1
				out.append([lo + Vector3i(x, y, z), Vector3i(w, dy, dz)])
	return out


func _sub_of(x: int, y: int, z: int) -> int:
	return x / SUB + _sn.x * (z / SUB + _sn.z * (y / SUB))


## Take one block out (bookkeeping: cells, storey bearing, dirty meshes).
func _remove(i: int) -> void:
	var t := grid[i]
	if t == 0:
		return
	grid[i] = 0
	_solid -= 1
	_lost += 1
	var x := i % n.x
	var z := (i / n.x) % n.z
	var y := i / (n.x * n.z)
	_cells[x / CELL + _cn.x * (z / CELL + _cn.z * (y / CELL))] -= 1
	if t != SLAB:
		_bear[y / spv] -= 1
	_dirty[_sub_of(x, y, z)] = true
	# Faces of the neighbours across a sub-chunk border show now.
	if x % SUB == 0 and x > 0: _dirty[_sub_of(x - 1, y, z)] = true
	if x % SUB == SUB - 1 and x < n.x - 1: _dirty[_sub_of(x + 1, y, z)] = true
	if y % SUB == 0 and y > 0: _dirty[_sub_of(x, y - 1, z)] = true
	if y % SUB == SUB - 1 and y < n.y - 1: _dirty[_sub_of(x, y + 1, z)] = true
	if z % SUB == 0 and z > 0: _dirty[_sub_of(x, y, z - 1)] = true
	if z % SUB == SUB - 1 and z < n.z - 1: _dirty[_sub_of(x, y, z + 1)] = true


func _local(p: Vector3) -> Vector3:
	return to_local(p) - org


func _voxel_centre(x: int, y: int, z: int) -> Vector3:
	return to_global(org + (Vector3(x, y, z) + Vector3(0.5, 0.5, 0.5)) * vs)


## Blocks within a rough sphere (`rough` 0 = round) as indices.
func _ball(at: Vector3, radius: float, rough := 0.5) -> PackedInt32Array:
	var out := PackedInt32Array()
	var lp := _local(at)
	var r := radius * (1.0 + rough * 0.5)
	var a := Vector3i(floori((lp.x - r) / vs.x), floori((lp.y - r) / vs.y), floori((lp.z - r) / vs.z)).clamp(Vector3i.ZERO, n - Vector3i.ONE)
	var b := Vector3i(floori((lp.x + r) / vs.x), floori((lp.y + r) / vs.y), floori((lp.z + r) / vs.z)).clamp(Vector3i.ZERO, n - Vector3i.ONE)
	for y in range(a.y, b.y + 1):
		for z in range(a.z, b.z + 1):
			for x in range(a.x, b.x + 1):
				var i := _idx(x, y, z)
				if grid[i] == 0:
					continue
				var c := (Vector3(x, y, z) + Vector3(0.5, 0.5, 0.5)) * vs
				var h := float(((x * 73856093) ^ (y * 19349663) ^ (z * 83492791)) & 1023) / 1023.0
				if c.distance_to(lp) <= radius * (1.0 - rough * 0.25 + rough * 0.5 * h):
					out.append(i)
	return out


## Smash the blocks round `at` (a punch, a thrown car, a slam). Returns how
## many went.
func smash_at(at: Vector3, radius: float, push: Vector3) -> int:
	radius = minf(radius, Tuning.number("voxel.max_carve_m", 5.0))
	var hit := _ball(at, radius)
	if hit.is_empty():
		return 0
	var lo := Vector3(INF, INF, INF)
	var hi := -lo
	for i in hit:
		var c := _voxel_centre(i % n.x, i / (n.x * n.z), (i / n.x) % n.z)
		lo = lo.min(c)
		hi = hi.max(c)
		_remove(i)
	var box := AABB(lo, hi - lo).grow(vs.x * 0.5)
	_spray(box, push, hit.size())
	if _lod:
		_lod.wake_sphere(box.get_center(), box.size.length() * 0.5 + 1.5)
	if building and is_instance_valid(building):
		building.drop_trim(box.grow(0.4))
	_cc_due = true
	return hit.size()


## The blocks that went: a spray of cubes and rubble (CityBuilding listens).
func _spray(box: AABB, push: Vector3, count: int) -> void:
	var s := box.size
	# Rubble and the voxel spray scale with volume: hand them the volume the
	# blocks filled, not the hollow box round them.
	var vol := count * vs.x * vs.y * vs.z
	var k := clampf(pow(vol / maxf(s.x * s.y * s.z, 0.01), 1.0 / 3.0), 0.2, 1.0)
	shattered.emit(box.get_center(), s * k, push)
	Sfx.at(self, "shatter", box.get_center())


## Tear a lump out of a wall to hold (grab on a building). Null if nothing.
func rip(at: Vector3) -> RigidBody3D:
	var hit := _ball(at, Tuning.number("voxel.rip_m", 0.65), 0.3)
	if hit.size() < 2:
		return null
	var p := _make_piece(hit)
	_cc_due = true
	if p and _lod:
		_lod.wake_sphere(p.global_position, 2.0)
	return p


## Knock out the whole ground storey (a demolition charge, a lobby slam).
func demolish_ground_floor(push := 8.0) -> void:
	var gone := PackedInt32Array()
	for y in mini(spv - 1, n.y):
		for z in n.z:
			for x in n.x:
				var i := _idx(x, y, z)
				if grid[i] != 0:
					gone.append(i)
	for i in gone:
		_remove(i)
	_spray(AABB(to_global(org), Vector3(size.x, (spv - 1) * vs.y, size.z)), Vector3(0, -1, 0) * push * 0.2, gone.size())
	_check()


func _physics_process(dt: float) -> void:
	_cc_wait -= dt
	if _cc_due and _cc_wait <= 0.0 and _built:
		_cc_due = false
		_cc_wait = Tuning.number("voxel.check_every_s", 0.12)
		var _pc := Prof.t0()
		_check()
		Prof.add("vox.check", _pc)
	if not _piece_queue.is_empty():
		var _pq := Prof.t0()
		_break_off(Tuning.number("voxel.piece_ms", 3.0))
		Prof.add("vox.pieces", _pq)
	var _pl := Prof.t0()
	_loose_step(dt)
	Prof.add("vox.loose", _pl)


## What still stands on the ground? Storeys missing most of their walls give
## way first; then a flood fill over 1 m cells from the ground floor, and
## every island it doesn't reach comes away.
func _check() -> void:
	var ratio := Tuning.number("voxel.storey_fail", 0.4)
	for s in _bear.size():
		if _bear[s] > 0 and _bear[s] < _bear0[s] * ratio:
			_fail_storey(s)
	var total := _cells.size()
	var seen := PackedByteArray()
	seen.resize(total)
	seen.fill(0)
	var q := PackedInt32Array()
	var layer := _cn.x * _cn.z
	for c in layer:
		if _cells[c] > 0:
			seen[c] = 1
			q.append(c)
	var head := 0
	while head < q.size():
		var c := q[head]
		head += 1
		var cx := c % _cn.x
		var cz := (c / _cn.x) % _cn.z
		var cy := c / layer
		if cx > 0 and seen[c - 1] == 0 and _cells[c - 1] > 0: seen[c - 1] = 1; q.append(c - 1)
		if cx < _cn.x - 1 and seen[c + 1] == 0 and _cells[c + 1] > 0: seen[c + 1] = 1; q.append(c + 1)
		if cz > 0 and seen[c - _cn.x] == 0 and _cells[c - _cn.x] > 0: seen[c - _cn.x] = 1; q.append(c - _cn.x)
		if cz < _cn.z - 1 and seen[c + _cn.x] == 0 and _cells[c + _cn.x] > 0: seen[c + _cn.x] = 1; q.append(c + _cn.x)
		if cy > 0 and seen[c - layer] == 0 and _cells[c - layer] > 0: seen[c - layer] = 1; q.append(c - layer)
		if cy < _cn.y - 1 and seen[c + layer] == 0 and _cells[c + layer] > 0: seen[c + layer] = 1; q.append(c + layer)
	if q.size() == total - _cells.count(0):
		return  # everything is held
	# The unreached: break them off, by 4 m sub-chunk (cells are 1 m).
	var per := SUB / CELL
	var groups := {}  # sub index -> PackedInt32Array of voxel indices
	for c in total:
		if _cells[c] <= 0 or seen[c] != 0:
			continue
		var cx := c % _cn.x
		var cz := (c / _cn.x) % _cn.z
		var cy := c / layer
		var key := (cx / per) + _sn.x * ((cz / per) + _sn.z * (cy / per))
		var list: PackedInt32Array = groups.get(key, PackedInt32Array())
		for y in range(cy * CELL, mini(cy * CELL + CELL, n.y)):
			for z in range(cz * CELL, mini(cz * CELL + CELL, n.z)):
				for x in range(cx * CELL, mini(cx * CELL + CELL, n.x)):
					var i := _idx(x, y, z)
					if grid[i] != 0 and _claimed[i] == 0:
						list.append(i)
		groups[key] = list
	var small := int(Tuning.number("voxel.crumble_below", 10))
	for key: int in groups:
		var list: PackedInt32Array = groups[key]
		if list.is_empty():
			continue
		if list.size() < small:
			var lo := Vector3(INF, INF, INF)
			var hi := -lo
			for i in list:
				var c := _voxel_centre(i % n.x, i / (n.x * n.z), (i / n.x) % n.z)
				lo = lo.min(c)
				hi = hi.max(c)
				_remove(i)
			_spray(AABB(lo, hi - lo).grow(vs.x * 0.5), Vector3.DOWN, list.size())
			continue
		for i in list:
			_claimed[i] = 1
		_piece_queue.append(list)
	_break_off(Tuning.number("voxel.piece_ms", 3.0))


## Makes queued pieces until `budget_ms` has gone (at least one); 0 = all.
func _break_off(budget_ms: float) -> void:
	if _piece_queue.is_empty():
		return
	if budget_ms > 0.0:
		budget_ms = _tick_budget(budget_ms) / 1000.0
		if budget_ms <= 0.0:
			return  # other buildings spent this tick's time
	var t0 := Time.get_ticks_usec()
	var box := AABB()
	var first := true
	while not _piece_queue.is_empty():
		var list: PackedInt32Array = _piece_queue.pop_front()
		var live := PackedInt32Array()
		for i in list:
			_claimed[i] = 0
			if grid[i] != 0:
				live.append(i)  # (a carve may have taken some meanwhile)
		var p := _make_piece(live) if not live.is_empty() else null
		if p:
			_release(p)
			var pb := AABB(p.global_position - p.get_meta("half", Vector3.ONE), p.get_meta("half", Vector3.ONE) * 2.0)
			box = pb if first else box.merge(pb)
			first = false
		if budget_ms > 0.0 and Time.get_ticks_usec() - t0 > budget_ms * 1000.0:
			break
	if budget_ms > 0.0:
		_tick_left_us -= Time.get_ticks_usec() - t0
	if not first:
		if _lod:
			_lod.wake_sphere(box.get_center(), box.size.length() * 0.5 + 1.5)
		if building and is_instance_valid(building):
			# A roof or a sign on what came away goes with it.
			building.drop_trim(box.grow(0.4).expand(box.end + Vector3.UP * 8.0))


## A storey that has lost too much of its walls crumbles where it stands.
func _fail_storey(s: int) -> void:
	var y0 := s * spv
	var y1 := mini(y0 + spv - 1, n.y)  # the slab on top stays (it falls)
	var gone := 0
	for y in range(y0, y1):
		for z in n.z:
			for x in n.x:
				var i := _idx(x, y, z)
				if grid[i] != 0 and grid[i] != SLAB:
					_remove(i)
					gone += 1
	if gone > 0:
		_spray(AABB(to_global(org + Vector3(0, y0 * vs.y, 0)), Vector3(size.x, (y1 - y0) * vs.y, size.z)), Vector3.DOWN, gone)


## The blocks `list` come out of the building as one rigid body (placed
## before it enters the tree).
func _make_piece(list: PackedInt32Array) -> RigidBody3D:
	var lo := n
	var hi := Vector3i.ZERO
	for i in list:
		var p := Vector3i(i % n.x, i / (n.x * n.z), (i / n.x) % n.z)
		lo = lo.min(p)
		hi = hi.max(p + Vector3i.ONE)
	var d := hi - lo
	var g := PackedByteArray()
	g.resize(d.x * d.y * d.z)
	g.fill(0)
	for i in list:
		var p := Vector3i(i % n.x, i / (n.x * n.z), (i / n.x) % n.z) - lo
		g[p.x + d.x * (p.z + d.z * p.y)] = grid[i]
	for i in list:
		_remove(i)
	_lost -= list.size()  # it hasn't gone yet: it falls
	var half := Vector3(d) * vs * 0.5
	var base := -half
	var mesh := build_mesh(g, d, Vector3i.ZERO, d, orig, n, lo, vs, base)
	if mesh == null:
		return null
	var rb := RigidBody3D.new()
	rb.mass = list.size() * vs.x * vs.y * vs.z * DENSITY
	rb.set_meta("half", half)
	rb.set_meta("blocks", list.size())
	var mi := MeshInstance3D.new()
	mi.mesh = mesh
	mi.material_override = material
	mi.set_instance_shader_parameter("tint", tint)
	mi.set_instance_shader_parameter("style", float(style))
	for bx: Array in boxes(g, d, Vector3i.ZERO, d):
		var cs := CollisionShape3D.new()
		var box := BoxShape3D.new()
		box.size = Vector3(bx[1]) * vs - Vector3(0.02, 0.02, 0.02)
		cs.shape = box
		cs.position = base + (Vector3(bx[0]) + Vector3(bx[1]) * 0.5) * vs
		rb.add_child(cs)
	rb.add_child(mi)
	rb.transform = Transform3D(Basis(), org + Vector3(lo) * vs + half)  # (this sits at the building's origin, unrotated)
	add_child(rb)
	pieces.append(rb)
	if _lod:
		var one: Array[RigidBody3D] = [rb]
		_lod.track("chunk", rb, one, true)
	return rb


## Falling: watched for a hard landing (it shatters) or a perch.
func _release(p: RigidBody3D) -> void:
	_loose[p] = true
	p.linear_velocity = Vector3(randf_range(-0.3, 0.3), 0.0, randf_range(-0.3, 0.3))
	p.angular_velocity = Vector3(randf_range(-0.3, 0.3), randf_range(-0.3, 0.3), randf_range(-0.3, 0.3))


func _loose_step(dt: float) -> void:
	if _loose.is_empty():
		return
	var dv_max := Tuning.number("destruction.shatter_dv", 6.0)
	var smash: Array[RigidBody3D] = []
	for pv: Variant in _loose.keys():
		if not is_instance_valid(pv):
			_loose.erase(pv)
			_last_v.erase(pv)
			_still_t.erase(pv)
			continue
		var p := pv as RigidBody3D
		var v := p.linear_velocity
		var last: Vector3 = _last_v.get(p, v)
		_last_v[p] = v
		if (v - last).length() > dv_max:
			smash.append(p)
			continue
		# Tonnes of wall don't sit on a lump of rubble a storey up.
		if v.length() < 0.3:
			var t: float = _still_t.get(p, 0.0) + dt
			_still_t[p] = t
			if t > Tuning.number("destruction.perch_s", 0.4):
				if p.global_position.y - global_position.y > Tuning.number("destruction.perch_m", 1.6):
					smash.append(p)
				else:
					_loose.erase(p)  # down: it lies there (PhysicsLod has it)
					_last_v.erase(p)
					_still_t.erase(p)
		else:
			_still_t.erase(p)
	for p in smash:
		shatter(p, _last_v.get(p, Vector3.ZERO) * 0.3)


## A loose piece breaks up: cubes, rubble, dust; what lay on it falls.
func shatter(p: RigidBody3D, push := Vector3.ZERO) -> void:
	if not is_instance_valid(p):
		return
	var half: Vector3 = p.get_meta("half", Vector3.ONE)
	var blocks: int = p.get_meta("blocks", 8)
	_lost += blocks
	_spray(AABB(p.global_position - half, half * 2.0), push, blocks)
	if _lod:
		_lod.wake_sphere(p.global_position, half.length() + 1.5)
	pieces.erase(p)
	_loose.erase(p)
	_last_v.erase(p)
	_still_t.erase(p)
	p.queue_free()
