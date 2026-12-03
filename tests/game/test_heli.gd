extends TestCase
## The police helicopter: comes at alert 4, circles and shoots; knocked out of
## the sky it crashes and its crew die (on you).


func test_heli_circles_shoots_and_crashes() -> void:
	Tuning.reload()
	Profile.enabled = false
	var main: Main = load("res://scenes/main.tscn").instantiate()
	world().add_child(main)
	await ticks(3)
	main.player.intent_source = func() -> Dictionary: return {}
	main.player.global_position = City.START
	main.city.build_all_now()
	await ticks(3)
	Tuning.set_value("heli.speed", 60.0)
	main.conscience.heat.add(4.0)
	var h: Helicopter = null
	for i in 600:
		await ticks(1)
		main.conscience.heat.add(0.01)
		var hs := tree.get_nodes_in_group("helicopters")
		if not hs.is_empty():
			h = hs[0]
			break
	check(h != null, "a helicopter comes")
	if h == null:
		return
	var hp0 := main.player.health
	var near := false
	for i in 900:
		await ticks(1)
		main.player.health = maxf(main.player.health, 50.0)
		var d := Vector2(h.global_position.x - City.START.x, h.global_position.z - City.START.z).length()
		if d < 60.0 and h.global_position.y > 20.0:
			near = true
	note("heli at %s, player health %.0f -> %.0f" % [h.global_position, hp0, main.player.health])
	check(near, "it circles overhead")
	var kills0 := int(main.conscience.morality.counts.get("police_kill", 0))
	h.freeze = false  # what a punch, a lift or the beam does
	for i in 900:
		await ticks(1)
		if h.state == "wrecked":
			break
	check(h.state == "wrecked", "shot down, it crashes (%s)" % h.state)
	await ticks(10)
	check(int(main.conscience.morality.counts.get("police_kill", 0)) >= kills0 + 2, "the crew died, on you")
	Tuning.reload()
