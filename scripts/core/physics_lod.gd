class_name PhysicsLod
extends Node
## Physics level of detail (PLAN D5, CLAUDE.md efficiency rules): only what
## is moving simulates.
##
##   ACTIVE  simulated by Jolt. When every body of the item has been nearly
##           still for `settle_s` (or has stopped travelling after
##           `fallback_s`), it freezes.
##   FROZEN  every body frozen static: no simulation cost, still collides,
##           can be woken (wake_sphere) by a new impact.
##   BAKED   bodies and nodes are gone; its meshes are instances in a shared
##           MultiMesh (MeshBatcher) and, if it keeps collision, its shapes
##           move to one static body. Nearly free to draw and simulate.
##
## Budgets per kind (data/tuning.json "lod"): too many ACTIVE freezes the
## slowest of those that have simulated for a while and have briefly been
## nearly still (never mid-flight or mid-slide, never something just
## released); moving items over budget stay active; too many FROZEN
## bakes the oldest; too many BAKED removes the oldest. With `enabled` off,
## items are only tracked (for counts): nothing freezes, bakes or is removed.
## That is the "naive" side of the M1 benchmark (Jolt's own sleeping still
## applies there, as in any Godot game).
##
## Items are checked a slice at a time (`checks_per_tick`), never all in one
## tick.

enum State { ACTIVE, FROZEN, BAKED }

class Item:
	var id: int
	var kind: String
	var root: Node3D
	var bodies: Array[RigidBody3D] = []
	var state := State.ACTIVE
	var born_ms := 0
	var still_s := 0.0
	var active_s := 0.0
	var last_pos := Vector3.ZERO
	var last_pos_s := 0.0
	var keep_collision := true
	var baked_ids: Array[int] = []
	var baked_body: StaticBody3D

signal state_changed(item_id: int, state: int)

var enabled := true
var batcher: MeshBatcher
var _items: Dictionary = {}  # id -> Item
var _order: Array[int] = []  # round-robin check order
var _cursor := 0
var _next_id := 1
var _budget_t := 0.0
var _transitions_left := 0  # freezes/bakes still allowed this tick


func _ready() -> void:
	add_to_group("physics_lod")
	batcher = MeshBatcher.new()
	batcher.name = "Baked"
	add_child(batcher)


## Track a group of rigid bodies as one item (a ragdoll, a car, a chunk).
## `root` is freed when the item bakes or is removed.
func track(kind: String, root: Node3D, bodies: Array[RigidBody3D], keep_collision := true) -> int:
	var it := Item.new()
	it.id = _next_id
	_next_id += 1
	it.kind = kind
	it.root = root
	it.bodies = bodies
	it.keep_collision = keep_collision
	it.born_ms = Time.get_ticks_msec()
	it.last_pos = _centre(it)
	_items[it.id] = it
	_order.append(it.id)
	return it.id


func state_of(id: int) -> int:
	return (_items[id] as Item).state if _items.has(id) else -1


## Counts by kind and state: {"ragdoll": {"active": n, "frozen": n, "baked": n}, ...}
func census() -> Dictionary:
	var out := {}
	for id: int in _items:
		var it: Item = _items[id]
		if not out.has(it.kind):
			out[it.kind] = {"active": 0, "frozen": 0, "baked": 0}
		var key: String = ["active", "frozen", "baked"][it.state]
		out[it.kind][key] += 1
	return out


## Rigid bodies Jolt is actually simulating among tracked items (not frozen,
## not asleep). Jolt doesn't fill Godot's PHYSICS_3D_ACTIVE_OBJECTS monitor.
func active_bodies() -> int:
	var n := 0
	for id: int in _items:
		var it: Item = _items[id]
		if it.state != State.ACTIVE:
			continue
		for b in it.bodies:
			if is_instance_valid(b) and not b.freeze and not b.sleeping:
				n += 1
	return n


func total(state: int) -> int:
	var n := 0
	for id: int in _items:
		if (_items[id] as Item).state == state:
			n += 1
	return n


## Wake every frozen item with a body inside the sphere (an explosion, a
## slam, a car landing on a frozen pile).
func wake_sphere(centre: Vector3, radius: float) -> int:
	var n := 0
	for id: int in _items:
		var it: Item = _items[id]
		if it.state != State.FROZEN:
			continue
		for b in it.bodies:
			if is_instance_valid(b) and b.global_position.distance_to(centre) <= radius:
				_set_frozen(it, false)
				n += 1
				break
	return n


## Freeze (or bake) now, for tests and the debug menu.
func force_freeze_all() -> void:
	for id: int in _items:
		var it: Item = _items[id]
		if it.state == State.ACTIVE:
			_set_frozen(it, true)


func clear() -> void:
	for id: int in _items:
		_drop(_items[id])
	_items.clear()
	_order.clear()
	batcher.clear()


func _physics_process(dt: float) -> void:
	var _pt := Prof.t0()
	_prof_physics_process(dt)
	Prof.add("lod", _pt)


func _prof_physics_process(dt: float) -> void:
	if _order.is_empty():
		return
	var n := mini(_order.size(), int(Tuning.number("lod.checks_per_tick", 400)))
	# Each item is visited every (size / n) ticks; scale its clock to match.
	var step := dt * float(_order.size()) / float(n)
	# Changing a body's motion type is not free in Jolt: spread big waves of
	# freezes and bakes over several ticks instead of one spike.
	_transitions_left = int(Tuning.number("lod.transitions_per_tick", 40))
	for k in n:
		if _cursor >= _order.size():
			_cursor = 0
		var id := _order[_cursor]
		_cursor += 1
		if _items.has(id):
			_check(_items[id], step)
	_budget_t -= dt
	if _budget_t <= 0.0:
		_budget_t = 0.1
		_prune_order()
		if enabled:
			_enforce_budgets()


func _check(it: Item, step: float) -> void:
	if it.state != State.ACTIVE:
		return
	var lin_max := 0.0
	var ang_max := 0.0
	var alive := false
	for b in it.bodies:
		if not is_instance_valid(b):
			continue
		alive = true
		lin_max = maxf(lin_max, b.linear_velocity.length())
		ang_max = maxf(ang_max, b.angular_velocity.length())
	if not alive:
		_drop(it)
		_items.erase(it.id)
		return
	it.active_s += step
	if lin_max < Tuning.number("lod.settle_lin", 0.2) and ang_max < Tuning.number("lod.settle_ang", 0.5):
		it.still_s += step
	else:
		it.still_s = 0.0
	if not enabled or _transitions_left <= 0:
		return
	if it.still_s >= Tuning.number("lod.settle_s", 0.5):
		_set_frozen(it, true)
		return
	# Fallback: a buzzing limb can keep one body from ever being still. If the
	# item as a whole has stopped travelling, freeze it anyway.
	it.last_pos_s += step
	if it.last_pos_s >= 1.0:
		var c := _centre(it)
		var travelled := c.distance_to(it.last_pos)
		it.last_pos = c
		it.last_pos_s = 0.0
		if it.active_s >= Tuning.number("lod.fallback_s", 5.0) and travelled < 0.25:
			_set_frozen(it, true)


func _enforce_budgets() -> void:
	var by_kind := {}
	for id: int in _order:
		if not _items.has(id):
			continue
		var it: Item = _items[id]
		if not by_kind.has(it.kind):
			by_kind[it.kind] = [[], [], []]
		by_kind[it.kind][it.state].append(it)
	for kind: String in by_kind:
		var lists: Array = by_kind[kind]
		# Too many simulating: freeze the slow ones, slowest first.
		var over: int = (lists[State.ACTIVE] as Array).size() - int(Tuning.number("lod.budget.%s.active" % kind, 9999))
		if over > 0:
			# Slow is not the same as resting: something just released (a building
			# whose ground floor went) starts at zero speed. Only evict items that
			# have been simulating for a while and are still slow.
			var slow: Array = lists[State.ACTIVE].filter(func(x: Item) -> bool:
				return x.active_s >= Tuning.number("lod.evict_min_active_s", 1.0) \
						and x.still_s >= Tuning.number("lod.evict_min_still_s", 0.15) \
						and _max_speed(x) < Tuning.number("lod.evict_speed", 2.0))
			slow.sort_custom(func(a: Item, b: Item) -> bool: return _max_speed(a) < _max_speed(b))
			for i in mini(mini(over, slow.size()), maxi(_transitions_left, 0)):
				_set_frozen(slow[i], true)
		# Too many frozen: bake the oldest.
		over = (lists[State.FROZEN] as Array).size() - int(Tuning.number("lod.budget.%s.frozen" % kind, 9999))
		if over > 0:
			var frozen: Array = lists[State.FROZEN]
			frozen.sort_custom(func(a: Item, b: Item) -> bool: return a.id < b.id)
			for i in mini(over, maxi(_transitions_left, 0)):
				_bake(frozen[i])
		# Too many baked: remove the oldest.
		over = (lists[State.BAKED] as Array).size() - int(Tuning.number("lod.budget.%s.baked" % kind, 9999))
		if over > 0:
			var baked: Array = lists[State.BAKED]
			baked.sort_custom(func(a: Item, b: Item) -> bool: return a.id < b.id)
			for i in over:
				_drop(baked[i])
				_items.erase((baked[i] as Item).id)


func _set_frozen(it: Item, frozen: bool) -> void:
	if frozen:
		_transitions_left -= 1
	for b in it.bodies:
		if is_instance_valid(b):
			b.freeze_mode = RigidBody3D.FREEZE_MODE_STATIC
			b.freeze = frozen
			if not frozen:
				b.sleeping = false
	it.state = State.FROZEN if frozen else State.ACTIVE
	it.still_s = 0.0
	it.active_s = 0.0
	state_changed.emit(it.id, it.state)


## Moves the item's meshes into the batcher and its shapes (optionally) into
## one static body, then frees all of its nodes.
func _bake(it: Item) -> void:
	_transitions_left -= 1
	if it.keep_collision:
		it.baked_body = StaticBody3D.new()
		it.baked_body.name = "Baked%d" % it.id
		add_child(it.baked_body)
	for b in it.bodies:
		if not is_instance_valid(b):
			continue
		for c in b.get_children():
			if c is MeshInstance3D:
				var mi := c as MeshInstance3D
				var mat := mi.material_override if mi.material_override else mi.get_active_material(0)
				it.baked_ids.append(batcher.add(mi.mesh, mat, mi.global_transform,
						mi.cast_shadow != GeometryInstance3D.SHADOW_CASTING_SETTING_OFF))
			elif c is CollisionShape3D and it.keep_collision:
				var cs := CollisionShape3D.new()
				cs.shape = (c as CollisionShape3D).shape
				it.baked_body.add_child(cs)
				cs.global_transform = (c as CollisionShape3D).global_transform
	if is_instance_valid(it.root):
		it.root.queue_free()
	it.bodies.clear()
	it.state = State.BAKED
	state_changed.emit(it.id, it.state)


func _drop(it: Item) -> void:
	for bid in it.baked_ids:
		batcher.remove(bid)
	it.baked_ids.clear()
	if is_instance_valid(it.baked_body):
		it.baked_body.queue_free()
	if is_instance_valid(it.root):
		it.root.queue_free()


func _prune_order() -> void:
	if _order.size() > _items.size() * 2 + 64:
		_order = _order.filter(func(id: int) -> bool: return _items.has(id))
		_cursor = 0


func _max_speed(it: Item) -> float:
	var m := 0.0
	for b in it.bodies:
		if is_instance_valid(b):
			m = maxf(m, b.linear_velocity.length())
	return m


func _centre(it: Item) -> Vector3:
	var c := Vector3.ZERO
	var n := 0
	for b in it.bodies:
		if is_instance_valid(b):
			c += b.global_position
			n += 1
	return c / maxf(n, 1)
