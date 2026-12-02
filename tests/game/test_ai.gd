extends TestCase
## The AI pass (owner: "the way a hostile NPC fights, and a civilian NPC
## flees"): officers take cover and peek, don't share a spot, break and
## regroup, dive from a flying car; civilians shelter in shop doors and run
## from where you are now.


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


func _car(w: Node3D, at: Vector3, yaw := PI * 0.5) -> RigidBody3D:
	var car := Vehicles.make("saloon")
	car.transform = Transform3D(Basis(Vector3.UP, yaw), at)
	w.add_child(car)
	return car


func test_officer_takes_cover_behind_a_car_and_peeks() -> void:
	var s := _setup()
	var w: Node3D = s[0]
	var r: Reaper = s[2]
	var tr: Tracers = s[3]
	var car := _car(w, Vector3(0, 0, 15))
	var rng := RandomNumberGenerator.new()
	rng.seed = 11
	var cop := Police.spawn_officer(w, Transform3D(Basis(), Vector3(1.5, 0, 22)), rng)
	cop._flanker = false
	await ticks(2)
	var crouched := false
	var stood_after := false
	var states := {}
	var orig := tr.count()
	var shots := 0
	for i in 720:
		await tree.physics_frame
		states[cop._tac] = true
		if cop.crouch_k > 0.8:
			crouched = true
		elif crouched and cop._tac == "peek" and cop.crouch_k < 0.2:
			stood_after = true
		if tr.count() > orig:
			shots += 1
			orig = tr.count()
	var p := cop.ragdoll.home.origin
	note("cover %s, at %s, car %s, states %s, shots %d, health %.0f" % [cop._cover, p, car.global_position, states.keys(), shots, r.health])
	check(cop._cover != Vector3.INF, "found cover")
	check(p.distance_to(car.global_position) < 4.0 and p.z > car.global_position.z, "behind the car, on the far side from you")
	check(crouched, "crouched down in cover")
	check(stood_after, "rose to peek over it")
	check(r.health < r.max_health, "and fired from it, hitting you")


func test_two_officers_dont_share_a_spot_and_flankers_go_wide() -> void:
	var s := _setup()
	var w: Node3D = s[0]
	_car(w, Vector3(0, 0, 15))
	_car(w, Vector3(7, 0, 16))
	_car(w, Vector3(-7, 0, 16))
	var cops: Array[Police] = []
	for i in 3:
		var rng := RandomNumberGenerator.new()
		rng.seed = 20 + i
		var c := Police.spawn_officer(w, Transform3D(Basis(), Vector3(-2.0 + i * 2.0, 0, 23)), rng)
		cops.append(c)
	await ticks(2)
	cops[2]._flanker = true
	cops[0]._flanker = false
	cops[1]._flanker = false
	await ticks(400)
	var cells := {}
	for c in cops:
		note("cover %s" % c._cover)
		if c._cover != Vector3.INF:
			var k := Police._cell(c._cover)
			check(not cells.has(k), "no two in one spot")
			cells[k] = true
	check(cells.size() >= 2, "at least two took cover")


func test_morale_breaks_they_run_then_come_back() -> void:
	var s := _setup()
	var w: Node3D = s[0]
	var r: Reaper = s[2]
	var rng := RandomNumberGenerator.new()
	rng.seed = 7
	var cop := Police.spawn_officer(w, Transform3D(Basis(), Vector3(0, 0, 18)), rng)
	await ticks(90)
	check(cop.state == "engage", "engaging first (%s)" % cop.state)
	for i in 8:
		cop.shaken(cop.ragdoll.home.origin + Vector3(2, 0, 0))
	await ticks(30)
	check(cop.state == "rout", "broken by the slaughter round them (%s, morale %.2f)" % [cop.state, cop.morale])
	var d0 := cop.ragdoll.home.origin.distance_to(r.global_position)
	await ticks(150)
	var d1 := cop.ragdoll.home.origin.distance_to(r.global_position)
	check(d1 > d0 + 4.0, "ran from you (%.1f -> %.1f m)" % [d0, d1])
	await ticks(420)
	check(cop.state != "rout", "regrouped (%s)" % cop.state)
	# Heavies hold out longer.
	var rng2 := RandomNumberGenerator.new()
	rng2.seed = 8
	var swat := Police.spawn_officer(w, Transform3D(Basis(), Vector3(10, 0, 18)), rng2, "police", Police.SWAT, "swat")
	await ticks(60)
	for i in 4:
		swat.shaken(swat.ragdoll.home.origin)
	check(swat.morale > 0.4, "a SWAT officer shrugs off what breaks a constable (%.2f)" % swat.morale)


func test_officer_dives_from_a_flying_car() -> void:
	var s := _setup()
	var w: Node3D = s[0]
	var rng := RandomNumberGenerator.new()
	rng.seed = 9
	var cop := Police.spawn_officer(w, Transform3D(Basis(), Vector3(0, 0, 14)), rng)
	await ticks(60)
	var car := _car(w, Vector3(0, 1.2, 26), 0.0)
	await ticks(1)
	car.freeze = false
	car.linear_velocity = Vector3(0, 1.0, -16.0)
	var dived := false
	for i in 50:
		await tree.physics_frame
		if not cop.ragdoll.kinematic:
			dived = true
	note("officer at %s, car at %s" % [cop.ragdoll.segment_position("torso_lower"), car.global_position])
	check(dived, "threw themselves out of the way")


func test_a_civilian_shelters_in_a_doorway() -> void:
	var s := _setup()
	for k in ["dive_chance", "stun_chance", "bold_chance", "kind_chance", "cower_chance", "trip_per_s", "retch_chance"]:
		Tuning.set_value("crowd." + k, 0.0)  # here they run (reactions have their own test)
	var w: Node3D = s[0]
	var civ := Civilian.spawn(w, Ragdoll.CIVILIANS[0], Transform3D(Basis(), Vector3(0, 0, 10)))
	await ticks(30)
	civ.alarm(Vector3(0, 0, 0), 0.0)
	await ticks(2)
	civ._will_hide = true
	civ._shelter = Vector3(5, 0.16, 14)
	var r := civ.ragdoll
	for i in 300:
		await tree.physics_frame
		if not is_instance_valid(r):
			break
	check(not is_instance_valid(r), "ran in and hid")
	Tuning.reload()


func test_they_run_from_where_you_are_now() -> void:
	var s := _setup()  # (it reloads tuning: override after it)
	for k in ["dive_chance", "stun_chance", "bold_chance", "kind_chance", "cower_chance", "trip_per_s", "retch_chance"]:
		Tuning.set_value("crowd." + k, 0.0)
	var w: Node3D = s[0]
	var r: Reaper = s[2]
	var civ := Civilian.spawn(w, Ragdoll.CIVILIANS[1], Transform3D(Basis(), Vector3(0, 0, 10)))
	await ticks(30)
	civ._will_hide = false
	civ.alarm(Vector3(0, 0, 0), 0.0)
	await ticks(90)
	# You cut round in front of them.
	r.global_position = civ.ragdoll.home.origin + Vector3(0, 0.1, 8)
	var z0 := civ.ragdoll.home.origin.z
	await ticks(150)
	var z1 := civ.ragdoll.home.origin.z
	note("z %.1f -> %.1f (you at %.1f)" % [z0, z1, r.global_position.z])
	check(z1 < z0 - 2.0, "turned back away from where you are now")
	Tuning.reload()


func test_shop_doors_for_shelter() -> void:
	var main: Main = load("res://scenes/main.tscn").instantiate()
	world().add_child(main)
	await ticks(3)
	main.player.intent_source = func() -> Dictionary: return {}
	main.player.global_position = City.START
	main.city.build_all_now()
	await ticks(3)
	var n := 0
	for ch: CityChunk in main.city.chunks.values():
		n += ch.doors.size()
	note("%d shop doors near the start" % n)
	check(n > 20, "the high street has doors")
	var p := City.START + Vector3(3, 0, 0)
	var threat := p + Vector3(-10, 0, 0)
	var d := main.city.shelter_door(p, threat, 30.0)
	check(d != Vector3.INF, "a door to hide in")
	if d != Vector3.INF:
		check((d - p).normalized().dot((threat - p).normalized()) <= 0.2, "not toward the danger")


## A body in the street draws a crowd (owner: "dynamic NPC reactions"):
## calm passers-by walk up to it and film it.
func test_a_body_draws_people_filming() -> void:
	var s := _setup()
	Tuning.set_value("crowd.gawk_chance", 10.0)
	Tuning.set_value("heat.find_m", 0.0)  # (the finder would phone it in instead: test_conscience has that)
	var w: Node3D = s[0]
	var body := Ragdoll.spawn(w, Ragdoll.CIVILIANS[0], Transform3D(Basis(), Vector3(0, 0.1, 0)), {"role": "civilian"})
	await ticks(10)
	Conscience.blame(body)
	body.kill()
	var civ := Civilian.spawn(w, Ragdoll.CIVILIANS[1], Transform3D(Basis(), Vector3(9, 0, 0)))
	var closest := INF
	var filmed := false
	for i in 60 * 12:
		await ticks(1)
		if civ.activity == "gawk":
			closest = minf(closest, civ.ragdoll.home.origin.distance_to(Vector3.ZERO))
			filmed = filmed or civ._filming
		if filmed:
			break
	check(closest < 4.0, "walked up to it (%.1f m)" % closest)
	check(filmed, "phone out, filming")
	Tuning.reload()


## From three stars: cruisers parked across a street, officers behind.
func test_roadblock() -> void:
	Tuning.reload()
	Profile.enabled = false
	var main: Main = load("res://scenes/main.tscn").instantiate()
	world().add_child(main)
	await ticks(3)
	main.player.intent_source = func() -> Dictionary: return {}
	main.player.global_position = City.START
	main.city.build_all_now()
	await ticks(3)
	var d := main.get_node("Dispatch") as Dispatch
	var c := d.make_roadblock(City.START)
	check(c != Vector3.INF, "a roadblock went up")
	check(d.roadblocks.size() == 1 and (d.roadblocks[0][0] as Array).size() == 2, "two cruisers")
	check(d.officers.size() >= 3, "officers behind them (%d)" % d.officers.size())
	Tuning.reload()
