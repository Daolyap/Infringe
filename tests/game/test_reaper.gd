extends TestCase
## The Reaper's movement numbers (brief 15.1: snappy, never floaty).

var _it := {}
var _r: Reaper


func before_each() -> void:
	Tuning.reload()
	InputSetup.ensure()
	_it = {"move": Vector2.ZERO, "look": Vector2.ZERO, "jump": false, "sprint": false, "crouch": false}


func _setup() -> void:
	var w := world()
	var ground := StaticBody3D.new()
	var cs := CollisionShape3D.new()
	var box := BoxShape3D.new()
	box.size = Vector3(2000, 1, 2000)
	cs.shape = box
	ground.add_child(cs)
	ground.position.y = -0.5
	w.add_child(ground)
	_r = Reaper.new()
	_r.intent_source = func() -> Dictionary: return _it
	w.add_child(_r)
	_r.global_position = Vector3(0, 0.05, 0)
	await ticks(10)


func test_reaches_walk_speed_fast() -> void:
	await _setup()
	_it["move"] = Vector2(0, 1)
	await ticks(6)  # 0.1 s
	var v := Vector2(_r.velocity.x, _r.velocity.z).length()
	note("after 0.1 s %.2f m/s" % v)
	check(v >= Tuning.number("player.walk_speed") * 0.95, "walk speed within 0.1 s (snappy)")
	_it["move"] = Vector2.ZERO
	await ticks(6)
	check(Vector2(_r.velocity.x, _r.velocity.z).length() < 0.5, "stops within 0.1 s")


func test_sprint_is_faster() -> void:
	await _setup()
	_it["move"] = Vector2(0, 1)
	_it["sprint"] = true
	await ticks(30)
	near(Vector2(_r.velocity.x, _r.velocity.z).length(), Tuning.number("player.sprint_speed"), 0.3, "sprint")


func test_jump_is_instant() -> void:
	await _setup()
	_it["jump"] = true
	await ticks(1)
	check(_r.velocity.y > 5.0, "upward on the very tick jump is pressed (vy %.2f)" % _r.velocity.y)


func test_jump_buffered_before_landing() -> void:
	await _setup()
	_r.global_position.y = 1.0
	await ticks(1)
	var fired := false
	for i in 60:
		# Press 3 ticks (50 ms) before touching down.
		if not _it["jump"] and _r.global_position.y < 0.35 and _r.velocity.y < 0.0:
			_it["jump"] = true
		await ticks(1)
		if _it["jump"] and _r.velocity.y > 5.0:
			fired = true
			break
	check(fired, "a press just before landing still jumps")


func test_hop_height() -> void:
	await _setup()
	_it["jump"] = true
	await ticks(2)
	_it["jump"] = false
	var top := 0.0
	for i in 90:
		await ticks(1)
		top = maxf(top, _r.global_position.y)
	var v := Tuning.number("player.jump_speed")
	var g := 9.81 * Tuning.number("player.gravity_scale")
	near(top, v * v / (2.0 * g), 0.25, "hop apex")
	check(_r.is_on_floor(), "back on the ground")


func test_charged_leap_goes_high_and_far() -> void:
	await _setup()
	_r.head.rotation.x = deg_to_rad(30.0)
	_it["crouch"] = true
	await ticks(int(60 * Tuning.number("player.leap_charge_s")) + 4)
	check(_r.leap_charge() > 0.99, "fully charged")
	_it["jump"] = true
	await ticks(1)
	_it["jump"] = false
	var top := 0.0
	for i in 400:
		await ticks(1)
		top = maxf(top, _r.global_position.y)
		if i > 20 and _r.is_on_floor():
			break
	var dist := Vector2(_r.global_position.x, _r.global_position.z).length()
	note("apex %.1f m, landed %.1f m away" % [top, dist])
	check(top > 15.0, "full leap clears a 15 m building")
	check(dist > 20.0, "full leap covers ground")


func test_slam_from_the_air() -> void:
	await _setup()
	var hits: Array[float] = []
	_r.slammed.connect(func(s: float) -> void: hits.append(s))
	_r.global_position.y = 30.0
	await ticks(15)
	_it["crouch"] = true
	for i in 120:
		await ticks(1)
		if not hits.is_empty():
			break
	check(hits.size() == 1, "slam lands once")
	if not hits.is_empty():
		note("slam %.1f m/s" % hits[0])
		check(hits[0] >= Tuning.number("player.slam_speed") * 0.9, "slam is fast")


func test_leap_looking_straight_up_goes_straight_up() -> void:
	await _setup()
	_r.head.rotation.x = deg_to_rad(89.0)
	_it["crouch"] = true
	await ticks(54)
	_it["jump"] = true
	await ticks(1)
	_it["jump"] = false
	_it["crouch"] = false
	var top := 0.0
	for i in 300:
		await ticks(1)
		top = maxf(top, _r.global_position.y)
		if i > 20 and _r.is_on_floor():
			break
	var drift := Vector2(_r.global_position.x, _r.global_position.z).length()
	note("apex %.1f m, drift %.1f m" % [top, drift])
	check(top > 25.0, "straight up, high")
	check(drift < 3.0, "lands near where it took off")
