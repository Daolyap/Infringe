class_name ChunkedBuilding
extends BenchBuilding
## A city building broken into structure (M3): columns, floor slabs and one
## wall panel per bay per side, all frozen static until something breaks
## (inherits the support graph, shattering, cascade and pancake collapse
## from BenchBuilding). Sized from the intact building it replaces, wearing
## the same world-space facade, so the swap doesn't show. Built a few storeys
## per frame from the bottom up (`done` when finished).

signal done

var size := Vector3(20, 35, 20)
var tint := Color(0.6, 0.58, 0.54)
var material: Material
var style := 0
var _bay := Vector2(5, 5)
var _built := 0
var _cols := {}
var _slabs := {}


func _ready() -> void:
	_rng.seed = hash(global_position)
	_lod = get_tree().get_first_node_in_group("physics_lod") as PhysicsLod
	bays = Vector2i(clampi(roundi(size.x / 6.0), 1, 5), clampi(roundi(size.z / 6.0), 1, 5))
	_bay = Vector2(size.x / bays.x, size.z / bays.y)
	storeys = maxi(1, roundi(size.y / STOREY))
	var cs := get_tree().get_first_node_in_group("conscience")
	if cs:
		shattered.connect(func(at: Vector3, _s: Vector3, _p: Vector3) -> void: cs.on_shattered(self, at))
	_build()


func is_done() -> bool:
	return _built >= storeys


func _build() -> void:
	pass  # storey by storey in _process


func _process(_dt: float) -> void:
	if _built >= storeys:
		return
	var per := int(Tuning.number("city.storeys_per_frame", 4))
	for i in per:
		if _built >= storeys:
			break
		_build_storey(_built)
		_built += 1
	if _built >= storeys:
		done.emit()


## Origin is the building's centre on the ground; local x/z from -size/2.
func _build_storey(s: int) -> void:
	var y0 := s * STOREY
	var hx := size.x * 0.5
	var hz := size.z * 0.5
	for ix in bays.x + 1:
		for iz in bays.y + 1:
			var px := clampf(-hx + ix * _bay.x, -hx + 0.6, hx - 0.6)
			var pz := clampf(-hz + iz * _bay.y, -hz + 0.6, hz - 0.6)
			var c := _piece("column", s, Vector3(px, y0 + (STOREY - 0.25) * 0.5, pz), Vector3(0.6, STOREY - 0.25, 0.6))
			_cols[Vector3i(ix, s, iz)] = c
			var sup: Array[RigidBody3D] = []
			if s > 0:
				sup.append(_cols[Vector3i(ix, s - 1, iz)])
			_supports[c] = sup
	for bx in bays.x:
		for bz in bays.y:
			var t := _piece("slab", s, Vector3(-hx + (bx + 0.5) * _bay.x, y0 + STOREY - 0.125, -hz + (bz + 0.5) * _bay.y),
					Vector3(_bay.x - 0.02, 0.25, _bay.y - 0.02))
			_slabs[Vector3i(bx, s, bz)] = t
			var sup: Array[RigidBody3D] = []
			for cx in [bx, bx + 1]:
				for cz in [bz, bz + 1]:
					sup.append(_cols[Vector3i(cx, s, cz)])
			_supports[t] = sup
	# Facade panels: the building's skin, one per bay per side, on its faces.
	for side in 4:
		var n := bays.x if side < 2 else bays.y
		for i in n:
			var pos: Vector3
			var psize: Vector3
			var along := -hx + (i + 0.5) * _bay.x if side < 2 else -hz + (i + 0.5) * _bay.y
			var wy := y0 + STOREY * 0.5
			match side:
				0: pos = Vector3(along, wy, -hz + 0.15); psize = Vector3(_bay.x - 0.02, STOREY - 0.02, 0.3)
				1: pos = Vector3(along, wy, hz - 0.15); psize = Vector3(_bay.x - 0.02, STOREY - 0.02, 0.3)
				2: pos = Vector3(-hx + 0.15, wy, along); psize = Vector3(0.3, STOREY - 0.02, _bay.y - 0.02)
				_: pos = Vector3(hx - 0.15, wy, along); psize = Vector3(0.3, STOREY - 0.02, _bay.y - 0.02)
			var w := _piece("wall", s, pos, psize)
			var sup: Array[RigidBody3D] = []
			if s > 0:
				var below := Vector3i(i, s - 1, 0 if side == 0 else bays.y - 1) if side < 2 else Vector3i(0 if side == 2 else bays.x - 1, s - 1, i)
				sup.append(_slabs[below])
			var cx0 := i if side < 2 else (0 if side == 2 else bays.x)
			var cz0 := (0 if side == 0 else bays.y) if side < 2 else i
			sup.append(_cols[Vector3i(cx0, s, cz0)])
			sup.append(_cols[Vector3i(cx0 + (1 if side < 2 else 0), s, cz0 + (0 if side < 2 else 1))])
			if s == 0:
				sup.clear()
			_supports[w] = sup


func _piece(kind: String, storey: int, pos: Vector3, psize: Vector3) -> RigidBody3D:
	var b := super._piece(kind, storey, pos, psize)
	var mi := b.get_child(1) as MeshInstance3D
	mi.material_override = material
	mi.set_instance_shader_parameter("tint", tint)
	mi.set_instance_shader_parameter("style", float(style))
	# Interior structure never shows its own facade: only the skin wears windows.
	if kind != "wall":
		mi.set_instance_shader_parameter("tint", tint * 0.7)
	return b


## Facade panels that come loose mostly crumble where they are (rubble and
## dust) instead of falling as whole flat slabs, the look of a real facade
## giving way rather than a stack of boxes (destruction.panel_crumble).
func _release(p: RigidBody3D, vel: Vector3) -> void:
	if p.get_meta("kind") == "wall" and _rng.randf() < Tuning.number("destruction.panel_crumble", 0.55):
		_loose[p] = true  # out of the support graph now; shattered after this pass
		shatter.call_deferred(p, vel + Vector3(_rng.randf_range(-1, 1), -1.0, _rng.randf_range(-1, 1)))
		return
	super._release(p, vel)


## Smash the pieces within `radius` of `at` (a punch, a thrown car, a slam).
func smash_at(at: Vector3, radius: float, push: Vector3) -> int:
	var hit: Array[RigidBody3D] = []
	for p in pieces:
		if is_instance_valid(p) and p.global_position.distance_to(at) <= radius + p.get_child(0).shape.size.length() * 0.3:
			hit.append(p)
	for p in hit:
		shatter(p, push)
	if not hit.is_empty():
		_cascade()
	return hit.size()
