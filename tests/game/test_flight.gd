extends TestCase
## Flight: double-tap jump to fly, go where you look, boost, ram, land.


func _setup() -> Array:
	Tuning.reload()
	InputSetup.ensure()
	var w := world()
	var f := StaticBody3D.new()
	var cs := CollisionShape3D.new()
	var box := BoxShape3D.new()
	box.size = Vector3(600, 0.2, 600)
	cs.shape = box
	f.add_child(cs)
	f.position = Vector3(0, -0.1, 0)
	w.add_child(f)
	var con := Conscience.new()
	w.add_child(con)
	var it := {}
	var r := Reaper.new()
	r.intent_source = func() -> Dictionary: return it
	w.add_child(r)
	r.global_position = Vector3(0, 0.1, 0)
	return [w, r, it]


func _double_tap(it: Dictionary) -> void:
	it["jump"] = true
	await ticks(2)
	it["jump"] = false
	await ticks(6)
	it["jump"] = true
	await ticks(2)
	it["jump"] = false


func test_take_off_fly_and_land() -> void:
	var s := _setup()
	var r: Reaper = s[1]
	var it: Dictionary = s[2]
	await ticks(5)
	await _double_tap(it)
	check(r.flying, "double-tap jump: flying")
	# Up, then hold height with no input (no gravity).
	it["jump"] = true
	await ticks(60)
	it["jump"] = false
	var h0 := r.global_position.y
	await ticks(30)
	var h := r.global_position.y
	check(h - h0 < 4.0, "stops climbing quickly, not floaty (%.1f m after letting go)" % (h - h0))
	await ticks(60)
	check(h > 8.0, "climbed (%.1f m)" % h)
	near(r.global_position.y, h, 1.0, "hovering height")
	# Boost along the view.
	it["move"] = Vector2(0, 1)
	it["sprint"] = true
	await ticks(120)
	note("boost speed %.1f m/s" % r.velocity.length())
	check(r.velocity.length() > Tuning.number("flight.boost_speed", 80.0) * 0.6, "boosting")
	# Momentum: turning around at speed is an arc, not a snap.
	var v0 := r.velocity.normalized()
	r.rotate_y(PI)
	await ticks(10)
	check(r.velocity.normalized().dot(v0) > 0.3, "at speed you can't reverse on the spot (carving)")
	# S brakes hard: not floaty.
	it["move"] = Vector2(0, -1)
	it["sprint"] = false
	await ticks(60)
	check(r.velocity.length() < 12.0, "braked (%.1f m/s)" % r.velocity.length())
	it["move"] = Vector2.ZERO
	it["sprint"] = false
	# Descend to the ground: flight ends.
	it["crouch"] = true
	for i in 400:
		await ticks(1)
		if not r.flying:
			break
	it["crouch"] = false
	check(not r.flying and r.is_on_floor(), "touched down and landed")


func test_ram_knocks_people_flying() -> void:
	var s := _setup()
	var w: Node3D = s[0]
	var r: Reaper = s[1]
	var it: Dictionary = s[2]
	var c := Civilian.spawn(w, Ragdoll.CIVILIANS[0], Transform3D(Basis(), Vector3(0, 0, -60)))
	await ticks(5)
	r.set_flying(true)
	r.global_position = Vector3(0, 0.3, 0)
	r.head.rotation.x = 0.0
	r.velocity = Vector3(0, 0, -60)
	it["move"] = Vector2(0, 1)
	it["sprint"] = true
	var hit := [false]
	r.rammed.connect(func(_t: Object, _e: float, _a: Vector3) -> void: hit[0] = true)
	for i in 240:
		await ticks(1)
		if hit[0]:
			break
	check(hit[0], "rammed")
	check(c.ragdoll.damage.destroyed.is_empty(), "knocked back, not burst")
	await ticks(30)
	var away := c.ragdoll.segment_position("torso_lower").z
	check(away < -64.0, "thrown well clear (z %.1f)" % away)
