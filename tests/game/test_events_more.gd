extends TestCase
## The new dynamic events (owner, 2026-12-02): each starts in the city, its
## people do their thing, and nothing errors.


func _main() -> Main:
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


func test_brawl_and_robbery() -> void:
	var main := await _main()
	var ed := main.get_node("EventDirector") as EventDirector
	var outs: Array[String] = []
	ed.ended.connect(func(k: String, o: String) -> void: outs.append("%s:%s@%.1f" % [k, o, ed._age]))
	check(ed.start("brawl"), "a brawl starts")
	note("brawlers %d crowd %d states %s" % [ed._brawlers.size(), ed._crowd.size(), str(ed._brawlers.map(func(b: Array) -> String: return (b[0] as Civilian).state))])
	check(ed._crowd.size() >= 3, "a ring watches (%d)" % ed._crowd.size())
	var hurt := 0.0
	var bodies: Array[Ragdoll] = []
	for b: Array in ed._brawlers:
		bodies.append((b[0] as Civilian).ragdoll)
	var trace: Array[String] = []
	for i in 60 * 6:
		await ticks(1)
		if i % 20 == 0 and i < 160:
			var row := ""
			for r in bodies:
				row += "%s%.0f " % ["+" if is_instance_valid(r) and r.is_alive() else "x", r.damage.total if is_instance_valid(r) else -1.0]
			trace.append(row)
	note(str(trace))
	var blows := 0
	for k in ed._brawl_hits:
		blows += int(ed._brawl_hits[k])
	check(blows > 3 or outs.size() > 0, "they trade blows (%d)" % blows)
	note("ended %s, blows %s" % [str(outs), str(ed._brawl_hits)])
	var dead := 0
	var how: Array[String] = []
	for r in bodies:
		if is_instance_valid(r) and (not r.is_alive() or r.dying):
			dead += 1  # (a freed one ran into a shop to hide)
			how.append("%s %.0fJ %s" % ["dying" if r.is_alive() else "dead", r.damage.total, str(r.damage.taken.keys()) if "taken" in r.damage else ""])
	if dead > 0:
		note("dead: %s" % str(how))
	check(dead == 0, "a brawl, not a massacre (%d dead or dying)" % dead)
	ed.end_event("cancelled")
	check(ed.start("robbery"), "a robbery starts")
	await ticks(int(Tuning.number("events.robbery_police_s", 7.0) * 60.0) + 30)
	check((ed._sides[1] as Array).size() > 0, "the police arrive")
	ed.end_event("cancelled")
	Tuning.reload()


func test_supes_and_a_gig() -> void:
	var main := await _main()
	var ed := main.get_node("EventDirector") as EventDirector
	check(ed.start("appearance"), "a public appearance")
	await ticks(60)
	var r: Rival = null
	for a in ed.actors:
		if a is Ragdoll:
			for c in (a as Ragdoll).get_children():
				if c is Rival:
					r = c
	check(r != null and r.scripted == "pose", "the supe poses")
	var filming := 0
	for c in ed._crowd:
		if c._filming:
			filming += 1
	check(filming > 0, "people film it (%d)" % filming)
	ed.end_event("cancelled")
	check(ed.start("supe_fight"), "two supes fight")
	await ticks(60 * 5)
	ed.end_event("cancelled")
	check(ed.start("concert"), "a gig")
	await ticks(30)
	check(is_instance_valid(ed._stage), "a stage")
	check(is_instance_valid(ed._music) and ed._music.playing, "music")
	ed.end_event("cancelled")
	check(not is_instance_valid(ed._stage) or ed._stage.is_queued_for_deletion(), "packed away")
	check(ed.start("chase"), "a chase")
	await ticks(120)
	ed.end_event("cancelled")
	Tuning.reload()


## A night out (owner: "nights out"): drinkers outside a pub, swaying and
## talking; at closing time some of them square up.
func test_night_out_turns_into_a_brawl() -> void:
	var main := await _main()
	var ed := main.get_node("EventDirector") as EventDirector
	Tuning.set_value("events.night_fight_chance", 1.0)
	check(ed.start("night_out"), "a night out starts")
	check(ed._crowd.size() >= 4, "a few knots of drinkers (%d)" % ed._crowd.size())
	var drunk := 0
	for c in ed._crowd:
		if c.drunk and c.activity == "chat":
			drunk += 1
	check(drunk == ed._crowd.size(), "all drunk and talking")
	ed._night_fight_t = 0.5
	await ticks(60)
	check(ed.kind == "brawl" and ed._brawlers.size() >= 2, "closing time: a fight (%s, %d)" % [ed.kind, ed._brawlers.size()])
	ed.end_event("cancelled")
	Tuning.reload()
