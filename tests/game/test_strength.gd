extends TestCase
## Super strength driven through the Reaper's intents, like a player.

var _it := {}
var _r: Reaper
var _w: Node3D


func _setup() -> void:
	Tuning.reload()
	InputSetup.ensure()
	_it = {"move": Vector2.ZERO, "look": Vector2.ZERO, "jump": false, "sprint": false, "crouch": false, "primary": false, "secondary": false}
	_w = world()
	var ground := StaticBody3D.new()
	var cs := CollisionShape3D.new()
	var box := BoxShape3D.new()
	box.size = Vector3(200, 1, 200)
	cs.shape = box
	ground.add_child(cs)
	ground.position.y = -0.5
	_w.add_child(ground)
	var lod := PhysicsLod.new()
	_w.add_child(lod)
	_r = Reaper.new()
	_r.intent_source = func() -> Dictionary: return _it
	_w.add_child(_r)
	_r.global_position = Vector3(0, 0.05, 2.0)
	await ticks(5)


func _aim(p: Vector3) -> void:
	var eye := _r.camera.global_position
	var d := p - eye
	_r.rotation.y = atan2(-d.x, -d.z)
	_r.head.rotation.x = atan2(d.y, Vector2(d.x, d.z).length())


func _press(key: String, hold_ticks: int) -> void:
	_it[key] = true
	await ticks(hold_ticks)
	_it[key] = false
	await ticks(2)


func test_jab_tears_off_a_forearm() -> void:
	await _setup()
	var p := Ragdoll.spawn(_w, Ragdoll.DEFAULT_VARIANT, Transform3D(Basis(Vector3.UP, PI), Vector3(0, 0, 0)))
	await ticks(20)
	_aim(p.segment_position("forearm_l"))
	await _press("primary", 2)
	await ticks(10)
	note("severed %s destroyed %s" % [str(p.damage.severed.keys()), str(p.damage.destroyed.keys())])
	check(not p.damage.severed.is_empty() or not p.damage.broken.is_empty(), "the jab broke or tore something")


func test_haymaker_bursts_a_chest() -> void:
	await _setup()
	var p := Ragdoll.spawn(_w, Ragdoll.DEFAULT_VARIANT, Transform3D(Basis(Vector3.UP, PI), Vector3(0, 0, 0)))
	await ticks(20)
	_aim(p.segment_position("torso_upper"))
	await _press("primary", 45)  # past the full 0.6 s charge
	await ticks(5)
	check(p.damage.destroyed.has("torso_upper"), "chest burst (destroyed: %s)" % str(p.damage.destroyed.keys()))
	check(not p.is_alive(), "dead")


func test_punch_sends_a_car_flying() -> void:
	await _setup()
	var car := RigidBody3D.new()
	car.mass = 1400.0
	var cs := CollisionShape3D.new()
	var box := BoxShape3D.new()
	box.size = Vector3(1.8, 1.4, 4.4)
	cs.shape = box
	car.add_child(cs)
	_w.add_child(car)
	car.global_position = Vector3(0, 0.71, -0.8)
	await ticks(20)
	_aim(car.global_position)
	await _press("primary", 45)
	await ticks(10)
	note("car speed %.1f m/s" % car.linear_velocity.length())
	check(car.linear_velocity.length() > 8.0, "a haymaker throws a 1.4 t car")


func test_grab_and_throw_a_body() -> void:
	await _setup()
	var p := Ragdoll.spawn(_w, Ragdoll.DEFAULT_VARIANT, Transform3D(Basis(Vector3.UP, PI), Vector3(0, 0, 0)))
	await ticks(20)
	p.kill()
	await ticks(120)
	_aim(p.segment_position("torso_upper"))
	_it["secondary"] = true
	await ticks(40)
	var s := _r.get_node("Strength") as Strength
	check(s.held != null, "grabbed something")
	var lifted := p.segment_position("torso_upper").y
	note("held at %.2f m" % lifted)
	check(lifted > 0.8, "lifted off the floor")
	_r.head.rotation.x = deg_to_rad(10.0)
	_it["secondary"] = false
	await ticks(30)
	var flown := Vector2(p.segment_position("torso_upper").x, p.segment_position("torso_upper").z).distance_to(Vector2(0, 2))
	note("thrown %.1f m in 0.5 s" % flown)
	check(flown > 8.0, "thrown far")


func test_slam_shockwave_tears_through_a_crowd() -> void:
	await _setup()
	var people: Array[Ragdoll] = []
	for i in 6:
		var a := TAU * i / 6.0
		people.append(Ragdoll.spawn(_w, Ragdoll.DEFAULT_VARIANT, Transform3D(Basis(), Vector3(cos(a), 0, sin(a)) * 2.5 + Vector3(0, 0, 2))))
	await ticks(20)
	_r.global_position = Vector3(0, 30, 2)
	await ticks(15)
	await _press("crouch", 2)
	for i in 120:
		await ticks(1)
		if _r.is_on_floor():
			break
	await ticks(10)
	var dead := 0
	for p in people:
		if not p.is_alive():
			dead += 1
	note("%d of 6 killed" % dead)
	check(dead >= 4, "a full slam kills most of the ring")


func test_bursting_someone_up_close_bloodies_the_view() -> void:
	await _setup()
	var screen := ScreenBlood.new()
	_w.add_child(screen)
	var blood := BloodSystem.new()
	_w.add_child(blood)
	var p := Ragdoll.spawn(_w, Ragdoll.DEFAULT_VARIANT, Transform3D(Basis(Vector3.UP, PI), Vector3(0, 0, 0)))
	await ticks(20)
	_aim(p.segment_position("torso_upper"))
	_r.camera.make_current()
	await _press("primary", 45)
	await ticks(5)
	note("screen splats %d" % screen.count())
	check(screen.count() > 0, "blood on the view")


func test_grabbed_living_person_hangs_limp() -> void:
	await _setup()
	var p := Ragdoll.spawn(_w, Ragdoll.DEFAULT_VARIANT, Transform3D(Basis(Vector3.UP, PI), Vector3(0, 0, 0)))
	await ticks(30)
	_aim(p.segment_position("torso_upper"))
	_it["secondary"] = true
	await ticks(60)
	check(p.is_alive(), "still alive")
	# Limp: the feet hang below the held chest instead of being held out in a pose.
	var chest := p.segment_position("torso_upper")
	var foot := p.segment_position("foot_l")
	note("chest %.2f, foot %.2f" % [chest.y, foot.y])
	check(chest.y - foot.y > 0.8, "legs hang down under the hold")
	check(foot.y > 0.3, "lifted clear of the ground")
	_it["secondary"] = false
	await ticks(5)


func test_body_thrown_into_a_wall_leaves_blood_and_breaks() -> void:
	await _setup()
	var blood := BloodSystem.new()
	_w.add_child(blood)
	var wall := StaticBody3D.new()
	var cs := CollisionShape3D.new()
	var box := BoxShape3D.new()
	box.size = Vector3(10, 4, 0.3)
	cs.shape = box
	wall.add_child(cs)
	wall.position = Vector3(0, 2, -6.15)
	_w.add_child(wall)
	var canvas := BloodCanvas.new()
	_w.add_child(canvas)
	canvas.setup(Vector3(-5, 4, -6.0), Vector3.RIGHT, Vector3.DOWN, Vector2(10, 4), 16.0)
	var p := Ragdoll.spawn(_w, Ragdoll.DEFAULT_VARIANT, Transform3D(Basis(Vector3.UP, PI), Vector3(0, 0, 0)))
	await ticks(30)
	_aim(p.segment_position("torso_upper"))
	_it["secondary"] = true
	await ticks(30)
	_r.rotation.y = 0.0
	_r.head.rotation.x = 0.0
	_it["secondary"] = false
	var hits := [0]
	p.impacted.connect(func(_s: String, e: float, _pt: Vector3, _n: Vector3, sp: float) -> void:
		hits[0] += 1)
	await ticks(60)
	note("wall splats %d, broken %s, severed %s, destroyed %s" % [canvas.splat_log.size(), str(p.damage.broken.keys()), str(p.damage.severed.keys()), str(p.damage.destroyed.keys())])
	check(canvas.splat_log.size() > 0, "blood on the wall")
	check(not p.is_alive(), "a 28 m/s wall impact kills")
	check(p.damage.broken.size() + p.damage.severed.size() >= 2, "bones break / parts come off")


## The harvest: someone living in your grip, hold E: they die (the head goes)
## and it counts as yours.
func test_harvest_someone_in_your_grip() -> void:
	await _setup()
	var cs := Conscience.new()
	_w.add_child(cs)
	var p := Ragdoll.spawn(_w, Ragdoll.DEFAULT_VARIANT, Transform3D(Basis(Vector3.UP, PI), Vector3(0, 0, 0)), {"role": "civilian"})
	await ticks(30)
	_aim(p.segment_position("torso_upper"))
	_it["secondary"] = true
	await ticks(20)
	var st := _r.get_node("Strength") as Strength
	check(st.held_alive() == p, "grabbed them alive")
	var got := [false]
	st.extracted.connect(func(_r2: Ragdoll) -> void: got[0] = true)
	_it["use"] = true
	for i in 120:
		await ticks(1)
		if got[0]:
			break
	await ticks(3)
	check(got[0] and not p.is_alive() and p.damage.destroyed.has("head"), "harvested: the head gave way")
	check(int(cs.morality.counts.get("innocent_kill", 0)) == 1, "on you")
	_it["use"] = false
	_it["secondary"] = false
