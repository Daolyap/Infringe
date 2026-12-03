extends TestCase
## City life (owner: "the world should feel alive"): pigeons settle on the
## pavements near you and take off from violence, then land elsewhere;
## people stand about in talking knots and look in shop windows.


func _city() -> Main:
	Tuning.reload()
	Profile.enabled = false
	var main: Main = load("res://scenes/main.tscn").instantiate()
	world().add_child(main)
	await ticks(3)
	main.player.intent_source = func() -> Dictionary: return {}
	main.player.global_position = City.START
	main.city.build_all_now()
	await ticks(10)
	return main


func test_pigeons_settle_scatter_and_land_again() -> void:
	var main: Main = await _city()
	var birds := main.get_tree().get_first_node_in_group("birds") as Birds
	check(birds != null, "the city has birds")
	await ticks(150)
	var homes := 0
	for f: Dictionary in birds._flocks:
		if f["home"] != Vector3.INF:
			homes += 1
	check(homes >= 3, "flocks have pavements to sit on (%d)" % homes)
	var f0: Vector3 = birds._flocks[0]["home"]
	var near := 0
	for b: Dictionary in birds._b:
		if int(b["flock"]) == 0 and (b["pos"] as Vector3).distance_to(f0) < 4.0 and int(b["mode"]) == 0:
			near += 1
	check(near >= 5, "and sit there (%d)" % near)
	birds.scatter(f0, 10.0)
	await ticks(10)
	var flying := 0
	for b: Dictionary in birds._b:
		if int(b["flock"]) == 0 and int(b["mode"]) == 1:
			flying += 1
	check(flying >= 5, "violence nearby: they take off (%d)" % flying)
	var high := 0.0
	for i in 40:
		await ticks(1)
		for b: Dictionary in birds._b:
			if int(b["flock"]) == 0:
				high = maxf(high, (b["pos"] as Vector3).y - f0.y)
	check(high > 3.0, "up into the air (%.1f m)" % high)
	await ticks(900)
	var down := 0
	for b: Dictionary in birds._b:
		if int(b["flock"]) == 0 and int(b["mode"]) == 0:
			down += 1
	check(down >= 5, "and settle again somewhere else (%d)" % down)


func test_people_talk_in_knots() -> void:
	var main: Main = await _city()
	var n: int = main.city._spawn_group(City.START + Vector3(0, 0.16, 0), 3)
	await ticks(30)
	var chatting := 0
	var facing := 0
	for c in main.get_tree().get_nodes_in_group("civilians"):
		var cv := c as Civilian
		if cv.activity == "chat" and cv.ragdoll.home.origin.distance_to(City.START) < 3.0:
			chatting += 1
			var to := City.START - cv.ragdoll.home.origin
			to.y = 0.0
			if cv.ragdoll.home.basis.z.dot(to.normalized()) > 0.7:
				facing += 1
	note("spawned %d, chatting %d, facing in %d" % [n, chatting, facing])
	check(n >= 2 and chatting >= 2, "a knot of people stands talking")
	check(facing >= 2, "facing each other")
	# A scare breaks it up (those who heard it: shopkeepers keep arriving
	# as rooms nearby are furnished).
	var heard: Array = main.get_tree().get_nodes_in_group("civilians")
	for c in heard:
		(c as Civilian).alarm(City.START, 0.0)
	await ticks(5)
	var still := 0
	for c in heard:
		if is_instance_valid(c) and (c as Civilian).activity != "":
			still += 1
	check(still == 0, "and scatters when something happens")
