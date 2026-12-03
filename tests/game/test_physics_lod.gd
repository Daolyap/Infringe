extends TestCase
## Physics LOD (PLAN D5): settle -> freeze, budgets -> bake, wake, and the
## "off" mode that only counts.

var _lod: PhysicsLod
var _w: Node3D
var _mesh: BoxMesh


func _setup() -> void:
	Tuning.reload()
	_w = world()
	var ground := StaticBody3D.new()
	var cs := CollisionShape3D.new()
	var box := BoxShape3D.new()
	box.size = Vector3(400, 1, 400)
	cs.shape = box
	ground.add_child(cs)
	ground.position.y = -0.5
	_w.add_child(ground)
	_lod = PhysicsLod.new()
	_w.add_child(_lod)


func _box(at: Vector3, kind := "debris") -> int:
	var b := RigidBody3D.new()
	b.mass = 20.0
	var cs := CollisionShape3D.new()
	var box := BoxShape3D.new()
	box.size = Vector3(0.5, 0.5, 0.5)
	cs.shape = box
	b.add_child(cs)
	var mi := MeshInstance3D.new()
	if _mesh == null:
		_mesh = BoxMesh.new()
		_mesh.size = box.size
	mi.mesh = _mesh
	b.add_child(mi)
	_w.add_child(b)
	b.global_position = at
	var one: Array[RigidBody3D] = [b]
	return _lod.track(kind, b, one, false)


func test_dropped_box_settles_and_freezes() -> void:
	await _setup()
	var id := _box(Vector3(0, 3, 0))
	await ticks(30)
	check(_lod.state_of(id) == PhysicsLod.State.ACTIVE, "still falling")
	var t := 0
	while _lod.state_of(id) == PhysicsLod.State.ACTIVE and t < 300:
		await ticks(1)
		t += 1
	note("froze after %.2f s" % ((30 + t) / 60.0))
	check(_lod.state_of(id) == PhysicsLod.State.FROZEN, "frozen once at rest")


func test_off_never_freezes() -> void:
	await _setup()
	_lod.enabled = false
	var id := _box(Vector3(0, 1, 0))
	await ticks(240)
	check(_lod.state_of(id) == PhysicsLod.State.ACTIVE, "LOD off leaves it simulating")


func test_frozen_budget_bakes_oldest_into_multimesh() -> void:
	await _setup()
	Tuning.set_value("lod.budget.debris.frozen", 5)
	var ids: Array[int] = []
	for i in 20:
		ids.append(_box(Vector3(i * 1.0 - 10.0, 0.26, 0)))
	await ticks(120)
	var c: Dictionary = _lod.census().get("debris", {})
	note("census %s" % str(c))
	check(int(c.get("frozen", 0)) <= 5, "frozen within budget")
	check(int(c.get("baked", 0)) == 15, "the rest baked")
	check(_lod.batcher.count() == 15, "15 instances in the batcher")
	check(_lod.batcher.batch_count() == 1, "one draw batch for one mesh")
	check(_lod.state_of(ids[0]) == PhysicsLod.State.BAKED, "oldest baked first")
	Tuning.reload()


func test_baked_budget_removes_oldest() -> void:
	await _setup()
	Tuning.set_value("lod.budget.debris.frozen", 0)
	Tuning.set_value("lod.budget.debris.baked", 4)
	for i in 10:
		_box(Vector3(i * 1.0, 0.26, 3))
	await ticks(120)
	check(_lod.total(PhysicsLod.State.BAKED) == 4, "baked capped at 4 (%d)" % _lod.total(PhysicsLod.State.BAKED))
	check(_lod.batcher.count() == 4, "batcher holds 4")
	Tuning.reload()


func test_wake_sphere_unfreezes_nearby_only() -> void:
	await _setup()
	var near_id := _box(Vector3(0, 0.26, 0))
	var far_id := _box(Vector3(30, 0.26, 0))
	await ticks(90)
	check(_lod.state_of(near_id) == PhysicsLod.State.FROZEN and _lod.state_of(far_id) == PhysicsLod.State.FROZEN, "both frozen")
	var n := _lod.wake_sphere(Vector3.ZERO, 3.0)
	check(n == 1, "one woken")
	check(_lod.state_of(near_id) == PhysicsLod.State.ACTIVE, "near is active again")
	check(_lod.state_of(far_id) == PhysicsLod.State.FROZEN, "far stays frozen")


func test_active_budget_freezes_only_slow_items() -> void:
	await _setup()
	Tuning.set_value("lod.budget.debris.active", 2)
	Tuning.set_value("lod.settle_s", 100.0)  # only the budget may freeze here
	Tuning.set_value("lod.fallback_s", 100.0)
	var resting: Array[int] = []
	for i in 4:
		resting.append(_box(Vector3(i * 2.0, 0.26, 6)))
	var flying := _box(Vector3(0, 40, -6))
	await ticks(90)
	check(_lod.state_of(flying) == PhysicsLod.State.ACTIVE, "never frozen mid-flight")
	var frozen := 0
	for id in resting:
		if _lod.state_of(id) == PhysicsLod.State.FROZEN:
			frozen += 1
	check(frozen >= 3, "slow ones frozen to meet the budget (%d)" % frozen)
	# A box released at rest (slow, but about to fall) is never evicted at once.
	var released := _box(Vector3(10, 30, 0))
	(_lod.get("_items")[released].bodies[0] as RigidBody3D).linear_velocity = Vector3.ZERO
	await ticks(20)
	check(_lod.state_of(released) == PhysicsLod.State.ACTIVE, "just-released item is not evicted")
	Tuning.reload()
