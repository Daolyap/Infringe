extends TestCase
## Takedowns (owner: "quick time events ... slamming each other into the
## ground"): E on an open rival starts a Clash; hitting each prompt strikes,
## leaps and drives it into the street (a crater, a big bite of its pool,
## it's down); missing gets you shrugged off; the rival's pound can be
## reversed with one prompt or it slams you.

const ACT := {"LMB": "primary", "RMB": "secondary", "SPACE": "jump", "E": "use"}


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
	Tuning.set_value("rival.stalk_min_s", 30.0)  # it waits: we start the clashes
	Tuning.set_value("rival.stalk_max_s", 30.0)
	main.city.traffic.clear()
	await ticks(3)
	# The middle of the street in front of the start (open sky for the leap).
	var pl := main.player
	pl.global_position = Vector3(City.START.x + 30.0, 0.1, round(City.START.z / CityGen.CHUNK) * CityGen.CHUNK)
	pl.rotation.y = -PI * 0.5  # facing +x along the road
	pl.velocity = Vector3.ZERO
	var rd := main.get_node("RivalDirector") as RivalDirector
	rd.active = Rival.spawn_rival(main.city, pl.global_position + Vector3(2.5, 0.05, 0), "carrion")
	var r := rd.active
	r.ragdoll.home = Transform3D(Basis(Vector3.UP, -PI * 0.5), pl.global_position + Vector3(2.5, 0.0, 0))
	for i in 120:
		await ticks(1)
		if r.ragdoll.kinematic:
			break
	return [main, it, r]


## Answer every prompt (or none) until the clash ends.
func _play(cl: Clash, it: Dictionary, answer: bool, max_ticks := 600) -> Array[String]:
	var asked: Array[String] = []
	var last := ""
	for i in max_ticks:
		for k: String in ACT:
			it[ACT[k]] = false
		if cl.prompt_key != "" and cl.prompt_key != last:
			asked.append(cl.prompt_key)
			last = cl.prompt_key
			if answer:
				await ticks(2)
				it[ACT[cl.prompt_key]] = true
		elif cl.prompt_key == "":
			last = ""
		await ticks(1)
		if not cl.active():
			break
	for k: String in ACT:
		it[ACT[k]] = false
	return asked


func test_piledriver_when_it_is_open() -> void:
	var s: Array = await _setup()
	var main: Main = s[0]
	var it: Dictionary = s[1]
	var r: Rival = s[2]
	var cl := main.get_node("Clash") as Clash
	check(cl.target(main.player) == null, "not while it's guarded")
	r.open_for(3.0)
	check(cl.target(main.player) == r, "open and in reach: a takedown is offered")
	var h0 := r.health
	it["use"] = true
	await ticks(2)
	it["use"] = false
	check(cl.active() and cl.kind == "piledriver", "E starts it")
	check(main.player.carried, "you're committed to it")
	var asked := await _play(cl, it, true)
	note("prompts %s, pool %.0f -> %.0f" % [str(asked), h0, r.health])
	check(str(asked) == str(["LMB", "SPACE", "RMB"]), "strike, leap, drive it down")
	check(not cl.active() and not main.player.carried, "over, you're free")
	check(h0 - r.health >= Tuning.number("clash.slam_j", 28000.0), "a big bite of its pool")
	check(not r.ragdoll.kinematic, "it's down in the crater")
	check(cl._craters.size() == 1, "a crater")
	check(main.player.health >= main.player.max_health - 1.0, "you came out of it clean")
	await ticks(120)
	var took := h0 - r.health
	check(took <= Tuning.number("clash.slam_j", 28000.0) + Tuning.number("clash.strike_j", 4000.0) + 3000.0, "its own landing doesn't count twice (%.0f taken)" % took)
	Tuning.reload()


func test_miss_a_prompt_and_it_throws_you() -> void:
	var s: Array = await _setup()
	var main: Main = s[0]
	var it: Dictionary = s[1]
	var r: Rival = s[2]
	var cl := main.get_node("Clash") as Clash
	r.open_for(3.0)
	var hp0 := main.player.health
	cl.begin_piledriver(r)
	var asked := await _play(cl, it, false)
	check(str(asked) == str(["LMB"]), "one prompt, missed (%s)" % str(asked))
	check(not cl.active(), "it's over")
	check(main.player.health < hp0, "it threw you (%.0f -> %.0f)" % [hp0, main.player.health])
	Tuning.reload()


func test_its_pound_reversed_or_not() -> void:
	var s: Array = await _setup()
	var main: Main = s[0]
	var it: Dictionary = s[1]
	var r: Rival = s[2]
	var cl := main.get_node("Clash") as Clash
	var hp0 := main.player.health
	cl.begin_pound(r)
	var top := 0.0
	var asked: Array[String] = []
	for i in 400:
		top = maxf(top, main.player.global_position.y)
		if cl.prompt_key != "" and asked.is_empty():
			asked.append(cl.prompt_key)
		await ticks(1)
		if not cl.active():
			break
	check(top > 8.0, "it leapt with you (%.1f m)" % top)
	check(str(asked) == str(["RMB"]), "one chance to reverse (%s)" % str(asked))
	check(main.player.health < hp0 - 20.0, "slammed into the street (%.0f -> %.0f)" % [hp0, main.player.health])
	# Again, answering: you turn it round.
	await ticks(60)
	r.hold_for_clash(false)
	for i in 120:
		await ticks(1)
		if r.ragdoll.kinematic:
			break
	var h1 := r.health
	var hp1 := main.player.health
	cl.begin_pound(r)
	await _play(cl, it, true)
	check(h1 - r.health > 10000.0, "reversed: it went into the street (%.0f -> %.0f)" % [h1, r.health])
	check(main.player.health >= hp1 - 1.0, "and you didn't")
	Tuning.reload()


## Up in the air (owner: "flying and ground states"): strike, then straight
## down from where you are, no leap.
func test_air_takedown_drives_it_down_from_where_you_are() -> void:
	var s: Array = await _setup()
	var main: Main = s[0]
	var it: Dictionary = s[1]
	var r: Rival = s[2]
	var cl := main.get_node("Clash") as Clash
	var pl := main.player
	pl.set_flying(true)
	pl.global_position += Vector3.UP * 20.0
	r.ragdoll.home.origin += Vector3.UP * 20.0
	r.open_for(3.0)
	await ticks(2)
	check(cl.target(pl) == r, "in reach up there")
	var h0 := r.health
	cl.begin_piledriver(r)
	var asked := await _play(cl, it, true)
	check(str(asked) == str(["LMB", "RMB"]), "strike, then down (%s)" % str(asked))
	check(h0 - r.health >= Tuning.number("clash.slam_j", 28000.0), "it went into the street")
	check(r.ragdoll.home.origin.y < 3.0 or not r.ragdoll.kinematic, "down at street level")
	Tuning.reload()
