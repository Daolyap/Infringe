extends TestCase
## Police respond to heat: they come for you, shoot, hurt you; walls block
## them; you regenerate; going down makes them stand down.


func _setup() -> Array:
	Tuning.reload()
	InputSetup.ensure()
	var w := world()
	var f := StaticBody3D.new()
	var cs := CollisionShape3D.new()
	var box := BoxShape3D.new()
	box.size = Vector3(400, 0.2, 400)
	cs.shape = box
	f.add_child(cs)
	f.position = Vector3(0, -0.1, 0)
	w.add_child(f)
	var con := Conscience.new()
	w.add_child(con)
	var tr := Tracers.new()
	w.add_child(tr)
	var r := Reaper.new()
	r.intent_source = func() -> Dictionary: return {}
	w.add_child(r)
	r.global_position = Vector3(0, 0.1, 0)
	return [w, con, r, tr]


func test_officer_closes_in_and_shoots() -> void:
	var s := _setup()
	var w: Node3D = s[0]
	var r: Reaper = s[2]
	var tr: Tracers = s[3]
	var rng := RandomNumberGenerator.new()
	rng.seed = 3
	var cop := Police.spawn_officer(w, Transform3D(Basis(), Vector3(0, 0, 50)), rng)
	await ticks(2)
	var shots := [0]
	var orig := tr.count()
	var start := cop.ragdoll.home.origin.distance_to(r.global_position)
	var h0 := r.health
	for i in 600:
		await tree.physics_frame
		if tr.count() > orig:
			shots[0] += 1
			orig = tr.count()
	var now := cop.ragdoll.home.origin.distance_to(r.global_position)
	note("distance %.1f -> %.1f m, health %.0f -> %.0f, state %s" % [start, now, h0, r.health, cop.state])
	check(now < Tuning.number("police.engage_m", 32.0) + 1.0, "closed to firing range")
	check(cop.state == "engage", "engaging")
	check(r.health < h0, "the Reaper got shot")
	check(not r.down, "but a few seconds of one officer doesn't put a Reaper down")


func test_walls_block_shots_and_health_regenerates() -> void:
	var s := _setup()
	var w: Node3D = s[0]
	var r: Reaper = s[2]
	var wall := StaticBody3D.new()
	var cs := CollisionShape3D.new()
	var box := BoxShape3D.new()
	box.size = Vector3(30, 8, 1)
	cs.shape = box
	wall.add_child(cs)
	wall.position = Vector3(0, 4, 8)
	w.add_child(wall)
	var rng := RandomNumberGenerator.new()
	rng.seed = 5
	var cop := Police.spawn_officer(w, Transform3D(Basis(), Vector3(0, 0, 14)), rng)
	await ticks(2)
	for i in 40:
		cop.fire(14.0)
	check(r.health == r.max_health, "no shot goes through a wall (%.0f)" % r.health)
	r.take_damage(100.0, Vector3.ZERO)
	var hurt := r.health
	await ticks(int(Tuning.number("player.regen_delay_s", 4.0) * 60.0) + 60)
	check(r.health > hurt, "regenerates after a quiet spell (%.0f -> %.0f)" % [hurt, r.health])


func test_down_makes_them_stand_down() -> void:
	var s := _setup()
	var w: Node3D = s[0]
	var r: Reaper = s[2]
	var rng := RandomNumberGenerator.new()
	rng.seed = 9
	var cop := Police.spawn_officer(w, Transform3D(Basis(), Vector3(0, 0, 15)), rng)
	await ticks(30)
	r.take_damage(r.max_health + 1.0, Vector3.ZERO)
	check(r.down, "down at zero health")
	await ticks(30)
	check(cop.state == "leave", "the officer stands down (%s)" % cop.state)
	r.revive()
	check(not r.down and r.health == r.max_health, "revived")


func test_dispatch_follows_heat() -> void:
	var s := _setup()
	var w: Node3D = s[0]
	var con: Conscience = s[1]
	var d := Dispatch.new()
	w.add_child(d)
	await ticks(2)
	check(d.wanted() == 0, "no heat, no police")
	con.heat.add(2.0)
	check(d.wanted() == 2 * int(Tuning.number("police.max_per_star", 4)), "two stars: %d wanted" % d.wanted())
	for i in 4:
		d.spawn_near()
	await ticks(5)
	check(d.alive() >= 4, "officers on the street (%d)" % d.alive())
	for p in d.officers:
		var dist := p.ragdoll.home.origin.distance_to(Vector3.ZERO)
		check(dist > 50.0 and dist < 100.0, "spawned at a distance (%.0f m)" % dist)
	con.heat.clear()
	await ticks(10)
	for p in d.officers:
		check(p.state == "leave", "heat gone: they leave")


func test_heavy_unit_from_three_stars() -> void:
	var s := _setup()
	var w: Node3D = s[0]
	var con: Conscience = s[1]
	var r: Reaper = s[2]
	var d := Dispatch.new()
	w.add_child(d)
	await ticks(2)
	con.heat.add(5.0)
	for i in 8:
		d.spawn_near()
	await ticks(3)
	var swat := 0
	for p: Variant in d.officers:
		if is_instance_valid(p) and (p as Police).heavy():
			swat += 1
	note("%d of %d heavy" % [swat, d.officers.size()])
	check(swat >= 5, "five stars: mostly the heavy unit")
	var rng := RandomNumberGenerator.new()
	rng.seed = 4
	for p: Variant in d.officers:  # the others (soldiers now, at five) would put you down first
		if is_instance_valid(p):
			(p as Police).ragdoll.queue_free()
	var hv := Police.spawn_officer(w, Transform3D(Basis(), Vector3(0, 0, 20)), rng, "police", Police.SWAT, "swat")
	await ticks(2)
	if r.down:
		r.revive()
	r.health = r.max_health
	var h0 := r.health
	var hits := 0
	for i in 30:
		if hv.fire(20.0):
			hits += 1
	check(hits > 0 and r.health < h0 - hits * Tuning.number("police.shot_damage", 7.0) * 1.2, "rifles hit harder (%d hits, %.0f damage)" % [hits, h0 - r.health])


## The disguise: the police stop shooting and the alert cools; an officer
## close by sees through it; acting breaks it.
func test_disguise() -> void:
	var s := _setup()
	var w: Node3D = s[0]
	var con: Conscience = s[1]
	var r: Reaper = s[2]
	var it := {"disguise": false}
	r.intent_source = func() -> Dictionary: return it
	con.heat.add(2.0)
	var rng := RandomNumberGenerator.new()
	rng.seed = 2
	var cop := Police.spawn_officer(w, Transform3D(Basis(), Vector3(0, 0, -20)), rng)
	await ticks(10)
	it["disguise"] = true
	await ticks(1)
	it["disguise"] = false
	check(r.disguised, "disguised")
	var h0 := r.health
	var heat0 := con.heat.value
	await ticks(180)
	check(r.health == h0, "they don't shoot you (%.0f -> %.0f)" % [h0, r.health])
	check(con.heat.value < heat0, "the alert cools (%.2f -> %.2f)" % [heat0, con.heat.value])
	# They search toward where you were; standing still, one finds you.
	for i in 1200:
		await ticks(1)
		if not r.disguised:
			break
	check(not r.disguised, "an officer searching close by sees through it")
	await ticks(int(Tuning.number("disguise.cooldown_s", 6.0) * 60.0) + 5)
	it["disguise"] = true
	await ticks(1)
	it["disguise"] = false
	cop.ragdoll.queue_free()
	await ticks(2)
	check(r.disguised, "on again after the cooldown")
	it["primary"] = true
	await ticks(2)
	check(not r.disguised, "acting breaks it")
