class_name BenchBuilding
extends Node3D
## A chunked concrete building for the M1 bench (PLAN: "chunked + collapse").
## Columns, floor-slab tiles and wall panels are separate rigid bodies, all
## frozen static until something breaks: a standing building costs no
## simulation. Each piece knows what holds it up (a support graph). When a
## piece breaks loose, every piece that no longer has a path down to the
## ground breaks loose too, so knocking out the ground floor brings the
## whole thing down. Loose pieces are handed to PhysicsLod as "chunk" items.
## A loose piece that is stopped hard (velocity change above
## destruction.shatter_dv, ~ a fall of one storey) shatters into rubble, so
## falling floors pancake the ones below: a progressive collapse.
##
## Concrete: 2,400 kg/m^3. Storeys 3.5 m.

const DENSITY := 2400.0
const STOREY := 3.5
const BAY := 4.0

@export var storeys := 6
@export var bays := Vector2i(5, 3)  ## Columns are (bays + 1) in each direction.

## A piece was smashed to rubble at `at` (centre), `size` its box: whoever
## owns the debris (the bench, later the destruction system) spawns it.
signal shattered(at: Vector3, size: Vector3, push: Vector3)

var pieces: Array[RigidBody3D] = []
var _supports: Dictionary = {}   # piece -> Array[RigidBody3D] it rests on (empty = ground)
var _loose: Dictionary = {}      # piece -> true
var _last_v: Dictionary = {}     # loose piece -> velocity last tick
var _mat: StandardMaterial3D
var _lod: PhysicsLod
var _rng := RandomNumberGenerator.new()
## Bearing capacity per storey as built (column 1, wall panel 0.5): a storey
## left with less than `destruction.storey_fail` of it gives way (owner:
## "buildings float when you destroy all supports": hidden interior columns
## held up a building whose whole visible ground floor was gone).
var _capacity: Dictionary = {}


func _ready() -> void:
	_rng.seed = 77
	_lod = get_tree().get_first_node_in_group("physics_lod") as PhysicsLod
	_mat = StandardMaterial3D.new()
	_mat.albedo_color = Color(0.62, 0.6, 0.56)
	_mat.roughness = 0.9
	_build()


func piece_count() -> int:
	return pieces.size()


func loose_count() -> int:
	return _loose.size()


## Smash the ground-floor columns and walls to rubble (a demolition charge,
## a super-strength punch through the lobby). Pushing them out doesn't work:
## each column carries tens of tonnes and friction pins it in place.
func demolish_ground_floor(push := 8.0) -> void:
	var centre := global_position + Vector3(bays.x * BAY * 0.5, 0, bays.y * BAY * 0.5)
	var hit: Array[RigidBody3D] = []
	for p in pieces:
		if p.get_meta("storey") == 0 and p.get_meta("kind") != "slab":
			hit.append(p)
	for p in hit:
		var away := p.global_position - centre
		away.y = 0.0
		shatter(p, away.normalized() * push)
	_cascade()


## Destroy one piece outright: it is removed and `shattered` is emitted so
## rubble can be spawned in its place. Pieces it held up fall.
func shatter(p: RigidBody3D, push := Vector3.ZERO) -> void:
	if not pieces.has(p):
		return
	var size := ((p.get_child(0) as CollisionShape3D).shape as BoxShape3D).size
	shattered.emit(p.global_position, size, push)
	Sfx.at(self, "shatter", p.global_position)
	# Anything frozen that rested on or against it must fall now.
	if _lod:
		_lod.wake_sphere(p.global_position, size.length() * 0.5 + 1.5)
	pieces.erase(p)
	_supports.erase(p)
	_loose.erase(p)
	_last_v.erase(p)
	_still_t.erase(p)
	for q: RigidBody3D in _supports:
		(_supports[q] as Array).erase(p)
	p.queue_free()


## Frees one piece (with a velocity), then everything left unsupported.
func break_loose(p: RigidBody3D, vel := Vector3.ZERO) -> void:
	if _loose.has(p):
		return
	_release(p, vel)
	_cascade()


## Forget loose pieces that have been freed (Clear, eviction).
func _prune_loose() -> void:
	for k: Variant in _loose.keys():
		if not is_instance_valid(k):
			_loose.erase(k)
	for k: Variant in _last_v.keys():
		if not is_instance_valid(k):
			_last_v.erase(k)


func _physics_process(_dt: float) -> void:
	if _loose.is_empty():
		return
	_keep_rubble_awake()
	var dv_max := Tuning.number("destruction.shatter_dv", 6.0)
	# A floor slab (tens of tonnes) breaks on a shorter drop than a column or
	# a panel: landing on rubble it must still break and pancake on, not sit
	# a storey up on a few lumps.
	var dv_slab := Tuning.number("destruction.slab_shatter_dv", 4.0)
	var smash: Array[RigidBody3D] = []
	var gone := 0
	for pv: Variant in _loose:  # untyped: Clear and eviction free loose pieces
		if not is_instance_valid(pv):
			gone += 1
			continue
		var p := pv as RigidBody3D
		var v := p.linear_velocity
		var last: Vector3 = _last_v.get(p, v)
		_last_v[p] = v
		if (v - last).length() > (dv_slab if p.get_meta("kind") == "slab" else dv_max):
			smash.append(p)
		elif p.get_meta("kind") == "slab" and _perched(p, v):
			smash.append(p)  # crushed onto what it came to rest on
	if gone > 0:
		_prune_loose()
	if smash.is_empty():
		return
	# Pancaking: a floor slab that smashes on landing takes the columns and
	# panels of the storey above it with it (the falling mass crushes them),
	# so each storey's fall sets up the next.
	var crushed: Array[RigidBody3D] = []
	for p in smash:
		if p.get_meta("kind") == "slab":
			var s := int(p.get_meta("storey")) + 1
			var reach: float = ((p.get_child(0) as CollisionShape3D).shape as BoxShape3D).size.x * 0.75
			for q in pieces:
				if is_instance_valid(q) and int(q.get_meta("storey")) == s and q.get_meta("kind") != "slab":
					var dx := Vector2(q.global_position.x - p.global_position.x, q.global_position.z - p.global_position.z)
					if dx.length() < reach:
						crushed.append(q)
	for p in smash:
		shatter(p, _last_v.get(p, Vector3.ZERO) * 0.3)
	for q in crushed:
		if pieces.has(q):
			shatter(q, Vector3.DOWN * 2.0)
	_cascade()


func _release(p: RigidBody3D, vel: Vector3) -> void:
	_loose[p] = true
	p.freeze = false
	p.sleeping = false
	p.linear_velocity = vel
	p.angular_velocity = Vector3(_rng.randf_range(-0.5, 0.5), _rng.randf_range(-0.5, 0.5), _rng.randf_range(-0.5, 0.5))
	if _lod:
		var one: Array[RigidBody3D] = [p]
		_lod.track("chunk", p, one, true)


func _bearing(kind: String) -> float:
	return 1.0 if kind == "column" else (0.5 if kind == "wall" else 0.0)


## Storeys that lost too much of their bearing capacity fail outright: all
## their columns and walls come loose (and the cascade brings down what
## stood on them). Returns true if any failed.
func _fail_weak_storeys() -> bool:
	var left := {}
	for p in pieces:
		if is_instance_valid(p) and not _loose.has(p):
			var st := int(p.get_meta("storey"))
			left[st] = float(left.get(st, 0.0)) + _bearing(str(p.get_meta("kind")))
	var ratio := Tuning.number("destruction.storey_fail", 0.55)
	var failed := false
	for st: int in _capacity:
		var cap: float = _capacity[st]
		if cap <= 0.0 or float(left.get(st, 0.0)) >= cap * ratio:
			continue
		if float(left.get(st, 0.0)) <= 0.0:
			continue  # already all gone
		failed = true
		for p in pieces.duplicate():
			if is_instance_valid(p) and not _loose.has(p) and int(p.get_meta("storey")) == st and p.get_meta("kind") != "slab":
				_release(p, Vector3(_rng.randf_range(-0.5, 0.5), -0.5, _rng.randf_range(-0.5, 0.5)))
	return failed


var _wake_ticks := 0
var _still_t: Dictionary = {}  # loose slab -> seconds at rest


## A loose floor slab come to rest well above the ground (on a few rubble
## lumps, on the storey below's wreckage): tens of tonnes don't sit on a
## lump, they crush it. After a short rest it breaks, and through the
## pancake rule takes the storey above with it.
func _perched(p: RigidBody3D, v: Vector3) -> bool:
	if v.length() > 0.3:
		_still_t.erase(p)
		return false
	var t: float = _still_t.get(p, 0.0) + get_physics_process_delta_time()
	_still_t[p] = t
	return t > Tuning.number("destruction.perch_s", 0.4) \
			and p.global_position.y - global_position.y > Tuning.number("destruction.perch_m", 1.6)


## While the collapse is still moving, keep what froze in the footprint
## physical. Rubble from the ground floor spawns at rest and freezes within
## half a second, before the storeys above land; frozen, it is solid ground
## and the building hangs a storey up on it (seen once the yards changed the
## ordering: the whole terrace stopped 2 m down).
func _keep_rubble_awake() -> void:
	_wake_ticks -= 1
	if _wake_ticks > 0 or _lod == null:
		return
	_wake_ticks = 10
	var falling := false
	for pv: Variant in _loose:
		if is_instance_valid(pv) and (pv as RigidBody3D).linear_velocity.length() > 1.5:
			falling = true
			break
	if falling:
		var span := Vector2(bays.x * BAY, bays.y * BAY)
		_lod.wake_sphere(global_position + Vector3(span.x * 0.5, 1.0, span.y * 0.5), span.length() * 0.5 + 2.0)


## Breadth-first from the ground: anything not reached is unsupported.
func _cascade() -> void:
	_fail_weak_storeys()
	var held := {}
	var changed := true
	while changed:
		changed = false
		for p in pieces:
			if held.has(p) or _loose.has(p):
				continue
			var sup: Array = _supports[p]
			var ok: bool = p.get_meta("grounded", false)
			for s in sup:
				if held.has(s):
					ok = true
					break
			if ok:
				held[p] = true
				changed = true
	for p in pieces:
		if not held.has(p) and not _loose.has(p):
			_release(p, Vector3(_rng.randf_range(-0.3, 0.3), 0.0, _rng.randf_range(-0.3, 0.3)))


func _build() -> void:
	var cols := {}   # Vector3i(x, storey, z) -> column
	var slabs := {}  # Vector3i(bx, storey, bz) -> slab tile (floor above storey)
	var span := Vector2(bays.x * BAY, bays.y * BAY)
	for s in storeys:
		var y0 := s * STOREY
		for x in bays.x + 1:
			for z in bays.y + 1:
				var c := _piece("column", s, Vector3(x * BAY, y0 + (STOREY - 0.25) * 0.5, z * BAY), Vector3(0.5, STOREY - 0.25, 0.5))
				cols[Vector3i(x, s, z)] = c
				# A column stands on the slab tiles around its foot (or the ground).
				var sup: Array[RigidBody3D] = []
				if s > 0:
					sup.append(cols[Vector3i(x, s - 1, z)])
				_supports[c] = sup
		for bx in bays.x:
			for bz in bays.y:
				var t := _piece("slab", s, Vector3((bx + 0.5) * BAY, y0 + STOREY - 0.125, (bz + 0.5) * BAY), Vector3(BAY - 0.02, 0.25, BAY - 0.02))
				slabs[Vector3i(bx, s, bz)] = t
				var sup: Array[RigidBody3D] = []
				for cx in [bx, bx + 1]:
					for cz in [bz, bz + 1]:
						sup.append(cols[Vector3i(cx, s, cz)])
				_supports[t] = sup
		# Wall panels on the outside, 2 m wide, resting on the slab below (or the ground)
		# and tied to the columns beside them.
		for side in 4:
			var along := span.x if side < 2 else span.y
			for i in int(along / 2.0):
				var u := i * 2.0 + 1.0
				var pos: Vector3
				var size: Vector3
				match side:
					# Outside the column line (columns are 0.5 m square), so nothing overlaps.
					0: pos = Vector3(u, 0, -0.36); size = Vector3(1.98, STOREY - 0.25, 0.2)
					1: pos = Vector3(u, 0, span.y + 0.36); size = Vector3(1.98, STOREY - 0.25, 0.2)
					2: pos = Vector3(-0.36, 0, u); size = Vector3(0.2, STOREY - 0.25, 1.98)
					_: pos = Vector3(span.x + 0.36, 0, u); size = Vector3(0.2, STOREY - 0.25, 1.98)
				pos.y = y0 + (STOREY - 0.25) * 0.5
				var w := _piece("wall", s, pos, size)
				var sup: Array[RigidBody3D] = []
				var bay_i := mini(int(u / BAY), (bays.x if side < 2 else bays.y) - 1)
				if s > 0:
					var below := Vector3i(bay_i, s - 1, 0 if side == 0 else bays.y - 1) if side < 2 else Vector3i(0 if side == 2 else bays.x - 1, s - 1, bay_i)
					sup.append(slabs[below])
				var cx0 := bay_i if side < 2 else (0 if side == 2 else bays.x)
				var cz0 := (0 if side == 0 else bays.y) if side < 2 else bay_i
				sup.append(cols[Vector3i(cx0, s, cz0)])
				sup.append(cols[Vector3i(cx0 + (1 if side < 2 else 0), s, cz0 + (0 if side < 2 else 1))])
				# A ground-floor wall with both columns gone is still standing on the ground.
				if s == 0:
					sup.clear()
				_supports[w] = sup


func _piece(kind: String, storey: int, pos: Vector3, size: Vector3) -> RigidBody3D:
	var b := RigidBody3D.new()
	b.name = "%s_%d_%d" % [kind, storey, pieces.size()]
	b.mass = size.x * size.y * size.z * DENSITY
	b.position = pos
	b.freeze_mode = RigidBody3D.FREEZE_MODE_STATIC
	b.freeze = true
	b.set_meta("kind", kind)
	b.set_meta("storey", storey)
	b.set_meta("grounded", storey == 0 and kind != "slab")
	_capacity[storey] = float(_capacity.get(storey, 0.0)) + _bearing(kind)
	var cs := CollisionShape3D.new()
	var box := BoxShape3D.new()
	box.size = size
	cs.shape = box
	b.add_child(cs)
	var mi := MeshInstance3D.new()
	var bm := BoxMesh.new()
	bm.size = size
	mi.mesh = bm
	mi.material_override = _mat
	b.add_child(mi)
	add_child(b)
	pieces.append(b)
	return b
