extends TestCase
## Frost: held in the cone, a person freezes into a statue (dead, on you);
## a hard knock shatters it into shards.


func test_freeze_and_shatter() -> void:
	Tuning.reload()
	Profile.enabled = false
	Engine.time_scale = 1.0
	OS.set_environment("INF_RANGE", "1")
	var main: Main = load("res://scenes/main.tscn").instantiate()
	world().add_child(main)
	await ticks(3)
	var r := main.player
	var pad := (main.world as TestRange).get_node("GorePad") as GorePad
	var at := TestRange.GORE_PAD + Vector3(0, 0.1, -6)
	var who := pad.spawn_person(Transform3D(Basis(), at))
	who.set_meta("role", "civilian")
	await ticks(10)
	r.global_position = at + Vector3(0, 0, 6)
	r.rotation.y = 0.0
	r.head.rotation.x = deg_to_rad(-10.0)
	r.power = "frost"
	var it := {"primary": true}
	r.intent_source = func() -> Dictionary: return it
	var statue: IceStatue = null
	for i in 180:
		await ticks(1)
		var s := tree.get_nodes_in_group("statues")
		if not s.is_empty():
			statue = s[0]
			break
	check(statue != null, "frozen into a statue")
	it["primary"] = false
	await ticks(3)
	check(int(main.conscience.morality.counts.get("innocent_kill", 0)) == 1, "a death on you")
	if statue == null:
		return
	var gibs0 := (main.get_node("Gibs") as Gibs).total()
	await ticks(60)
	statue.freeze = false
	statue.linear_velocity = Vector3(12, 4, 0)  # a punch's worth
	await ticks(3)
	check(not is_instance_valid(statue) or statue.is_queued_for_deletion(), "it shattered")
	check((main.get_node("Gibs") as Gibs).total() > gibs0, "into pieces")
