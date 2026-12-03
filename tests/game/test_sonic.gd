extends TestCase
## Viltrumite-style flight (owner, 2026-12-03: GB27's flyers; "nobody too OP
## early"): the sound barrier is earned (skill tree), booms once as you cross
## it, knocks people flat without killing them, strains you; Meteor
## landings grow with speed; Paragon II dashes at the barrier (dodgeable).


func _flat_world() -> Array:
	Tuning.reload()
	InputSetup.ensure()
	var w := world()
	var f := StaticBody3D.new()
	var cs := CollisionShape3D.new()
	var box := BoxShape3D.new()
	box.size = Vector3(800, 0.2, 800)
	cs.shape = box
	f.add_child(cs)
	f.position = Vector3(0, -0.1, 0)
	w.add_child(f)
	w.add_child(Conscience.new())
	var sb := SonicBoom.new()
	w.add_child(sb)
	var it := {}
	var r := Reaper.new()
	r.intent_source = func() -> Dictionary: return it
	w.add_child(r)
	r.global_position = Vector3(0, 0.1, 300)
	return [w, r, it, sb]


func _fly_fast(r: Reaper, it: Dictionary, ticks_n: int) -> float:
	it["jump"] = true
	await ticks(2)
	it["jump"] = false
	await ticks(6)
	it["jump"] = true
	await ticks(2)
	it["jump"] = false
	it["jump"] = true
	await ticks(50)
	it["jump"] = false
	it["move"] = Vector2(0, 1)
	it["sprint"] = true
	var top := 0.0
	for i in ticks_n:
		await ticks(1)
		top = maxf(top, r.velocity.length())
	return top


func test_without_the_skill_there_is_no_barrier() -> void:
	var s := _flat_world()
	var r: Reaper = s[1]
	var sb: SonicBoom = s[3]
	await ticks(5)
	var top: float = await _fly_fast(r, s[2], 240)
	note("top speed %.0f m/s" % top)
	check(top < Tuning.number("flight.sonic_mps"), "boosting stays under the barrier (%.0f m/s)" % top)
	check(sb.booms == 0 and not r.supersonic, "no boom")
	Tuning.reload()


func test_the_barrier_booms_once_and_strains_you() -> void:
	var s := _flat_world()
	var r: Reaper = s[1]
	var sb: SonicBoom = s[3]
	Tuning.set_value("flight.sonic", 1.0)
	Tuning.set_value("sonic.max_s", 2.0)
	var barrier := [0]
	r.sound_barrier.connect(func(_at: Vector3) -> void: barrier[0] += 1)
	await ticks(5)
	var top: float = await _fly_fast(r, s[2], 150)
	note("top %.0f m/s, heat %.2f, booms %d" % [top, r.sonic_heat, sb.booms])
	check(top > Tuning.number("flight.sonic_mps"), "through the barrier (%.0f m/s)" % top)
	check(sb.booms == 1 and barrier[0] == 1, "one boom as you cross it (%d)" % sb.booms)
	check(r.sonic_heat > 0.3, "it strains you (%.2f)" % r.sonic_heat)
	for i in 240:
		await ticks(1)
	check(r._sonic_locked, "strained: held under the barrier")
	check(r.velocity.length() < Tuning.number("flight.sonic_mps") + 2.0, "back under it (%.0f m/s)" % r.velocity.length())
	Tuning.reload()


func test_a_boom_knocks_people_flat_but_doesnt_kill() -> void:
	var s := _flat_world()
	var w: Node = s[0]
	var sb: SonicBoom = s[3]
	var rng := RandomNumberGenerator.new()
	rng.seed = 7
	var near := Civilian.spawn(w, Ragdoll.random_civilian(rng), Transform3D(Basis(), Vector3(6, 0.05, 0)))
	var far := Civilian.spawn(w, Ragdoll.random_civilian(rng), Transform3D(Basis(), Vector3(60, 0.05, 0)))
	await ticks(20)
	sb.boom(Vector3(0, 1.5, 0), Vector3.RIGHT, null)
	await ticks(30)
	check(not near.ragdoll.kinematic, "the one near is knocked down")
	check(near.ragdoll.is_alive(), "and lives")
	check(far.ragdoll.kinematic, "the one 60 m off stays up")
	var x := near.ragdoll.segment_position("torso_upper").x
	check(x > 6.3, "thrown away from it (x %.1f)" % x)


func test_meteor_landings_grow_with_speed_and_level() -> void:
	Tuning.reload()
	check(is_equal_approx(Strength.meteor_k(120.0), 1.0), "no Meteor: a landing is a landing")
	Tuning.set_value("flight.meteor", 1.0)
	check(is_equal_approx(Strength.meteor_k(40.0), 1.0), "slow: no difference")
	var k1 := Strength.meteor_k(120.0)
	check(k1 > 1.5 and k1 <= 1.75 + 0.001, "fast at level 1: up to 1.75 (%.2f)" % k1)
	Tuning.set_value("flight.meteor", 2.0)
	check(Strength.meteor_k(120.0) > k1, "level 2 goes further (%.2f)" % Strength.meteor_k(120.0))
	Tuning.reload()


# --- The Paragon at the sound barrier -----------------------------------------

func _city() -> Main:
	Tuning.reload()
	Profile.enabled = false
	var main: Main = load("res://scenes/main.tscn").instantiate()
	world().add_child(main)
	await ticks(3)
	main.player.intent_source = func() -> Dictionary: return {}
	main.player.global_position = City.START
	main.city.build_all_now()
	Tuning.set_value("traffic.cars", 0)
	main.city.traffic.clear()
	await ticks(3)
	return main


## A Paragon of `tier` along the pavement from you, facing you.
func _paragon(main: Main, tier: int, d: float) -> Rival:
	var pl := main.player
	# Along the street: the first way with no building for d + 4 m.
	var along := Vector3.RIGHT
	var space := pl.get_world_3d().direct_space_state
	for cand: Vector3 in [Vector3.RIGHT, Vector3.LEFT, Vector3.FORWARD, Vector3.BACK]:
		var q := PhysicsRayQueryParameters3D.create(pl.global_position + Vector3.UP, pl.global_position + Vector3.UP + cand * (d + 4.0), 1)
		q.exclude = [pl.get_rid()]
		var hit := space.intersect_ray(q)
		if hit.is_empty() or not hit["collider"] is CityBuilding:
			along = cand
			break
	var at := pl.global_position + along * d
	at.y = pl.global_position.y
	var rd := main.get_node("RivalDirector") as RivalDirector
	rd.active = Rival.spawn_rival(main.city, at + Vector3.UP * 0.05, "paragon", tier)
	var r := rd.active
	r.ragdoll.home = Transform3D(Basis(Vector3.UP, atan2(-along.x, -along.z)), at)
	for i in 240:
		if r.ragdoll.kinematic and r.mode == "stalk":
			break
		await ticks(1)
	return r


func test_paragon_two_dashes_at_the_barrier_and_a_dodge_beats_it() -> void:
	var main := await _city()
	var pl := main.player
	var it := {}
	pl.intent_source = func() -> Dictionary: return it
	# Where there's room: the high street runs along x at the start.
	var r := await _paragon(main, 1, 16.0)
	check(r.title() == "THE PARAGON II", "a Paragon II (%s)" % r.title())
	var sb := main.get_node("SonicBoom") as SonicBoom
	var b0 := sb.booms
	r.force("sonic")
	var h0 := pl.health
	var told := false
	var hit := false
	var modes: Array = []
	for i in 150:
		await ticks(1)
		if i % 6 == 0:
			modes.append("%s:%s:%.1f" % [r.mode, r.attack, r.ragdoll.home.origin.distance_to(pl.global_position)])
		told = told or (r.mode == "tell" and r.attack == "sonic")
		if pl.health < h0 - 30.0:
			hit = true
			break
	note(str(modes))
	check(told, "it tells first (the glow goes white)")
	check(sb.booms > b0, "it breaks the barrier as it goes")
	check(hit, "stand there and it lands (%.0f -> %.0f)" % [h0, pl.health])
	# Again, dodging late in the tell: through it, and it's left open.
	pl.health = pl.max_health
	pl.velocity = Vector3.ZERO
	pl.global_position = City.START
	await ticks(30)
	r = await _paragon(main, 1, 16.0)
	r.force("sonic")
	h0 = pl.health
	var dodged := false
	var opened := false
	for i in 300:
		var late := r.mode == "tell" and r.attack == "sonic" and r._mode_t > Tuning.number("rival.sonic_tell_s") - 0.05
		if not dodged and late:
			dodged = true
			it["move"] = Vector2(1, 0)  # sideways out of its line
			it["dodge"] = true
			await ticks(1)
			it["dodge"] = false
			await ticks(8)
			it["move"] = Vector2.ZERO
		else:
			await ticks(1)
		opened = opened or r.is_open()
		if dodged and opened:
			break
	note("dodged %s, health %.0f -> %.0f, open %s" % [dodged, h0, pl.health, opened])
	check(dodged and pl.health >= h0 - 1.0, "dodged: it misses")
	check(opened, "and it's open after the overshoot")
	Tuning.reload()


func test_paragon_three_drops_from_the_sky() -> void:
	var main := await _city()
	var pl := main.player
	var r := await _paragon(main, 2, 14.0)
	r.force("meteor")
	var h0 := pl.health
	var top := 0.0
	var ring := false
	for i in 300:
		await ticks(1)
		top = maxf(top, r.ragdoll.home.origin.y - pl.global_position.y)
		ring = ring or (r._ring and r._ring.visible)
		if r.mode == "open":
			break
	note("rose %.0f m, ring %s, health %.0f -> %.0f, mode %s" % [top, ring, h0, pl.health, r.mode])
	check(top > 20.0, "up out of reach (%.0f m)" % top)
	check(ring, "a ring marks where it lands")
	check(pl.health < h0 - 30.0, "standing under it hurts")
	check(r.mode == "open", "and it's open after")
	Tuning.reload()
