extends TestCase
## The ship's beam (power 3): lifts the people standing in it, takes them
## up at the top (an abduction, essence), drops them hard when you let go.


func _main() -> Main:
	Tuning.reload()
	Profile.enabled = false
	OS.set_environment("INF_RANGE", "1")
	var main: Main = load("res://scenes/main.tscn").instantiate()
	world().add_child(main)
	await ticks(3)
	return main


func test_beam_lifts_and_harvests() -> void:
	var main := await _main()
	var r := main.player
	var pad := (main.world as TestRange).get_node("GorePad") as GorePad
	var at := TestRange.GORE_PAD + Vector3(0, 0.1, -6)
	var who := pad.spawn_person(Transform3D(Basis(), at))
	who.set_meta("role", "civilian")
	r.global_position = at + Vector3(0, 0, 10)
	r.rotation.y = 0.0
	r.head.rotation.x = deg_to_rad(-9.5)
	r.power = "beam"
	var it := {"primary": true}
	r.intent_source = func() -> Dictionary: return it
	Tuning.set_value("beam.harvest_h", 6.0)
	var bm := r.get_node("AbductBeam") as AbductBeam
	var essence0 := main.voyage.essence
	var top := 0.0
	var taken := [false]
	bm.harvested.connect(func(_o: Object, alive: bool) -> void: taken[0] = alive)
	for i in 300:
		await ticks(1)
		if is_instance_valid(who):
			top = maxf(top, who.segment_position("torso_upper").y)
		if taken[0]:
			break
	note("rose to %.1f m, beam holding %d" % [top, bm.held_count()])
	check(top > 3.0, "lifted")
	check(taken[0], "taken alive at the top")
	check(main.voyage.essence > essence0, "essence for the ship (%d)" % main.voyage.essence)
	check(main.conscience.morality.counts.get("abduct", 0) == 1, "weighed as an abduction")
	it["primary"] = false
	await ticks(3)
	check(not bm.on, "off when let go")
	Tuning.reload()
