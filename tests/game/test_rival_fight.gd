extends TestCase
## The rival fight (owner: "impactful, not basic ... dodgeable and dynamic";
## "he should grab you and push you through buildings ... a quick-time to
## escape"). The dodge's untouchable moment; attacks that tell before they
## land and miss if you dodge them (leaving it open); the grab that drives
## you through a building, broken by mashing E or ending in a hurl.


func _setup() -> Array:
	Tuning.reload()
	Profile.enabled = false
	var main: Main = load("res://scenes/main.tscn").instantiate()
	world().add_child(main)
	await ticks(3)
	var it := {}
	main.player.intent_source = func() -> Dictionary: return it
	main.player.global_position = City.START
	main.city.build_all_now()
	Tuning.set_value("traffic.cars", 0)
	Tuning.set_value("rival.pound_chance", 0.0)  # the grab ends in a hurl here (test_clash has the pound)
	main.city.traffic.clear()
	await ticks(3)
	return [main, it]


func _press(it: Dictionary, key: String) -> void:
	it[key] = true
	await ticks(1)
	it[key] = false


## Put the rival `d` m in front of the player, facing it.
func _face_off(main: Main, d: float) -> Rival:
	var pl := main.player
	var fwd := -pl.global_basis.z
	fwd.y = 0.0
	fwd = fwd.normalized()
	var at := pl.global_position + fwd * d
	at.y = pl.global_position.y
	return _place(main, at, -fwd)


## The rival, standing at `at` facing `face` (spawned there the first time;
## a body teleported across the city can tumble into a building).
func _place(main: Main, at: Vector3, face: Vector3) -> Rival:
	var rd := main.get_node("RivalDirector") as RivalDirector
	# A fresh one if it's gone or dead (between attacks it can fetch a car
	# and be killed by its own throw or the wreck's blast).
	if is_instance_valid(rd.active) and (not is_instance_valid(rd.active.ragdoll) or not rd.active.ragdoll.is_alive()):
		rd.active.queue_free()
		rd.active = null
	if not is_instance_valid(rd.active):
		rd.active = Rival.spawn_rival(main.city, at + Vector3.UP * 0.05, "carrion")
	var r := rd.active
	r.ragdoll.home = Transform3D(Basis(Vector3.UP, atan2(face.x, face.z)), at)
	return r


## Until it stands (a teleported body tumbles first) and is near its spot.
func _settled(r: Rival) -> void:
	for i in 240:
		if r.ragdoll.kinematic and r.mode == "stalk":
			break
		await ticks(1)


func test_dodge_is_a_dash_you_cant_be_hit_in() -> void:
	var s: Array = await _setup()
	var main: Main = s[0]
	var it: Dictionary = s[1]
	var pl := main.player
	await ticks(20)
	var h0 := pl.health
	await _press(it, "dodge")
	var flat := Vector2(pl.velocity.x, pl.velocity.z).length()
	check(flat > 18.0, "a dash (%.1f m/s)" % flat)
	var back := pl.velocity.dot(pl.global_basis.z)
	check(back > 10.0, "no keys held: it goes backward (%.1f)" % back)
	check(pl.dodging(), "untouchable for a moment")
	var evaded := [0]
	pl.evaded.connect(func(_a: float, _f: Vector3) -> void: evaded[0] += 1)
	pl.take_damage(80.0, pl.global_position + Vector3.FORWARD)
	check(is_equal_approx(pl.health, h0) and evaded[0] == 1, "a blow in it misses (%.0f -> %.0f)" % [h0, pl.health])
	await ticks(90)  # (the near miss slowed time: the moment lasts longer)
	check(not pl.dodging(), "the moment passes")
	pl.take_damage(80.0, pl.global_position + Vector3.FORWARD)
	check(pl.health < h0 - 50.0, "then blows land (%.0f)" % pl.health)


func test_haymaker_tells_lands_or_misses_and_opens() -> void:
	var s: Array = await _setup()
	var main: Main = s[0]
	var it: Dictionary = s[1]
	var pl := main.player
	var r := _face_off(main, 2.0)
	await _settled(r)
	r = _face_off(main, 2.0)
	r.force("haymaker")
	# Standing there: nothing for the tell, then it lands hard.
	var h0 := pl.health
	var hit_at := -1
	var told := false
	var modes: Array = []
	for i in 90:
		await ticks(1)
		if i % 10 == 0:
			modes.append("%s:%s:%.1f:%s" % [r.mode, r.attack, r.ragdoll.home.origin.distance_to(pl.global_position), r.ragdoll.kinematic])
		told = told or r.mode == "tell"
		if pl.health < h0 - 20.0 and hit_at < 0:
			hit_at = i
	note("haymaker landed after %d ticks (tell %.2f s) %s" % [hit_at, Tuning.number("rival.haymaker_tell_s", 0.6), str(modes)])
	check(told, "it winds up first")
	check(hit_at >= int(Tuning.number("rival.haymaker_tell_s", 0.6) * 60.0) - 2, "not before the tell is done")
	check(hit_at > 0, "stand there and it lands")
	# Again, and dodge back as it swings: it misses and is left open.
	pl.health = pl.max_health
	pl.velocity = Vector3.ZERO
	await ticks(60)
	r = _face_off(main, 2.0)
	await _settled(r)
	r = _face_off(main, 2.0)
	r.force("haymaker")
	h0 = pl.health
	var dodged := false
	var opened := false
	var modes2: Array = []
	# Room for it to finish recovering from the first swing before the
	# forced one starts (force waits for the stalk).
	for i in 240:
		# Late in the wind-up, or (if a tick slipped past it) as the swing
		# starts: the dodge's i-frames cover the first moments of the strike.
		var late_tell := r.mode == "tell" and r._mode_t > Tuning.number("rival.haymaker_tell_s", 0.6) - 0.2
		var swing_start := r.mode == "strike" and r._mode_t < 0.05
		if not dodged and r.attack == "haymaker" and (late_tell or swing_start):
			dodged = true
			await _press(it, "dodge")
		else:
			await ticks(1)
		opened = opened or r.is_open()
		if i % 20 == 0:
			modes2.append("%s:%s:%.1f:%s:alive %s" % [r.mode, r.attack, r.ragdoll.home.origin.distance_to(pl.global_position), r.ragdoll.kinematic, r.ragdoll.is_alive()])
		if dodged and r.attack != "haymaker":
			break
	note("dodged %s, health %.0f -> %.0f, open %s %s" % [dodged, h0, pl.health, opened, str(modes2)])
	check(dodged and pl.health >= h0 - 1.0, "dodged: it misses")
	check(opened, "and it's open after swinging at nothing")


## A street spot `out` m off the face of the building nearest the start.
func _by_a_building(main: Main, out: float) -> Array:
	var best: CityBuilding = null
	var bd := INF
	for n in main.get_tree().get_nodes_in_group("city_buildings"):
		var b := n as CityBuilding
		var d := b.global_position.distance_to(City.START)
		if b.chunked == null and d < bd:
			bd = d
			best = b
	var away := City.START - best.global_position
	away.y = 0.0
	away = away.normalized()
	var half := maxf(best.size.x, best.size.z) * 0.5
	var p := main.city.nearest_street(best.global_position + away * (half + out))
	return [best, p]


func _grab_setup(main: Main) -> Rival:
	# The terraced row nearest the start: you on its pavement 1.5 m from the
	# shopfront, the rival across the road (a British street, ~15.6 m wide).
	var pl := main.player
	var best: CityBuilding = null
	var bd := INF
	for n in main.get_tree().get_nodes_in_group("city_buildings"):
		var b := n as CityBuilding
		if b.chunked != null or not bool(b.spec.get("row", false)):
			continue
		var d := b.global_position.distance_to(City.START)
		if d < bd:
			bd = d
			best = b
	var front: Vector3 = best.spec["front"]
	var half := (best.size.z if absf(front.z) > 0.5 else best.size.x) * 0.5
	var p := best.global_position + front * (half + 1.5)
	p.y = best.global_position.y
	pl.global_position = p + Vector3.UP * 0.1
	pl.velocity = Vector3.ZERO
	var at := p + front * 7.0
	pl.look_at_from_position(pl.global_position, Vector3(at.x, pl.global_position.y, at.z))
	return _place(main, at, -front)


func _chunked(main: Main) -> int:
	var n := 0
	for b in main.get_tree().get_nodes_in_group("city_buildings"):
		if (b as CityBuilding).chunked != null:
			n += 1
	return n


func test_grab_drives_you_through_a_building_and_mash_breaks_it() -> void:
	var s: Array = await _setup()
	var main: Main = s[0]
	var it: Dictionary = s[1]
	var pl := main.player
	var r := _grab_setup(main)
	await _settled(r)
	r = _grab_setup(main)
	r.force("grab")
	var c0 := _chunked(main)
	var caught := -1
	var freed := -1
	var trace: Array = []
	for i in 360:
		if caught >= 0 and _chunked(main) > c0:
			it["use"] = i % 2 == 0  # mashing E, once it has run you into a wall
		await ticks(1)
		if caught < 0 and pl.carried:
			caught = i
		if caught >= 0 and freed < 0 and not pl.carried:
			freed = i
			break
		if i % 20 == 0:
			trace.append("%s/%.1f/%.0f" % [r.mode, r.qte_progress(), pl.health])
	it["use"] = false
	note("caught %d, freed %d, buildings broken %d -> %d; %s" % [caught, freed, c0, _chunked(main), str(trace)])
	check(caught >= 0, "the charge catches you")
	check(_chunked(main) > c0, "and drives you into a building, which breaks open")
	check(freed > caught and r.mode == "open", "mashing E breaks free: it staggers, open")
	check(pl.health < pl.max_health, "it hurt")


func test_grab_without_mash_ends_in_a_hurl() -> void:
	var s: Array = await _setup()
	var main: Main = s[0]
	var pl := main.player
	var r := _grab_setup(main)
	await _settled(r)
	r = _grab_setup(main)
	r.force("grab")
	var caught := -1
	var let_go := -1
	var vmax := 0.0
	var modes: Array = []
	for i in 400:
		await ticks(1)
		if i % 20 == 0:
			modes.append("%s:%s:%.1f:%s" % [r.mode, r.attack, r.ragdoll.home.origin.distance_to(pl.global_position), r.ragdoll.kinematic])
		if caught < 0 and pl.carried:
			caught = i
		if caught >= 0 and let_go < 0 and not pl.carried:
			let_go = i
		if let_go >= 0:
			vmax = maxf(vmax, pl.velocity.length())
			if i > let_go + 5:
				break
	note("caught %d, let go %d (%.1f s carried), thrown at %.1f m/s, health %.0f %s" % [caught, let_go, (let_go - caught) / 60.0, vmax, pl.health, str(modes)])
	check(caught >= 0 and let_go > caught, "caught, then let go")
	check(vmax > 15.0, "hurled")
	check(pl.health < pl.max_health - 40.0, "it hurt")


func test_a_hard_hit_staggers_then_it_stands_again() -> void:
	var s: Array = await _setup()
	var main: Main = s[0]
	var r := _face_off(main, 4.0)
	await _settled(r)
	r = _face_off(main, 4.0)
	await ticks(20)
	var dir := (r.ragdoll.home.origin - main.player.global_position).normalized()
	r.ragdoll.take_hit("torso_upper", 14000.0, true, r.ragdoll.segment_position("torso_upper"), dir, dir * 900.0)
	await ticks(2)
	check(not r.ragdoll.kinematic, "a heavy blow knocks it loose")
	var back := -1
	var tr: Array = []
	for i in 300:
		await ticks(1)
		if i % 30 == 0:
			var pv: RigidBody3D = r.ragdoll.bodies["torso_lower"]
			tr.append("%.2f/%.2f/%.2f/%.2f/%s" % [pv.global_position.y - r.ragdoll.home.origin.y, pv.linear_velocity.length(), r.ragdoll.strength, r.ragdoll._down_t, r.ragdoll.pose_params.has("anim")])
		if r.ragdoll.kinematic:
			back = i
			break
	var up := r.ragdoll.segment_position("head").y - r.ragdoll.home.origin.y
	note("back on its animation after %d ticks, head %.2f m up; pelvis dy/v/strength/down_t/anim %s" % [back, up, str(tr)])
	check(back >= 0 and back < 240, "it stands and fights again (not stuck stooped)")


func test_it_flies_after_you_and_lands_when_you_do() -> void:
	var s: Array = await _setup()
	var main: Main = s[0]
	var it: Dictionary = s[1]
	var pl := main.player
	var r := _face_off(main, 12.0)
	await _settled(r)
	var ground := r.ragdoll.home.origin.y
	# Up you go: hold yourself 20 m up, flying.
	pl.set_flying(true)
	var top := ground
	var flew := false
	for i in 240:
		pl.global_position = Vector3(pl.global_position.x, ground + 20.0, pl.global_position.z)
		pl.velocity = Vector3.ZERO
		await ticks(1)
		flew = flew or r.mode == "fly"
		top = maxf(top, r.ragdoll.home.origin.y)
	note("flew %s, rose to %.1f m above the street" % [flew, top - ground])
	check(flew and top - ground > 8.0, "it takes to the air after you")
	pl.set_flying(false)
	pl.global_position = Vector3(pl.global_position.x, ground + 0.2, pl.global_position.z)
	var landed := false
	for i in 300:
		await ticks(1)
		if r.mode != "fly" and r.mode != "leap" and absf(r.ragdoll.home.origin.y - ground) < 1.0:
			landed = true
			break
	check(landed, "and comes down when you do")
	it.clear()
