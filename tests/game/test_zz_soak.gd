extends TestCase
## Soak (SOAK=1, opt-in): everything at once for a few simulated minutes:
## the city at night in the rain, the alert climbing to TOTAL (police,
## helicopter, army), a rival, burning cars, and the Reaper on a scripted
## rampage (flying, punching, beaming, harvesting). Checks the game is still
## standing: the player in the world, node and body counts levelling off
## rather than climbing, and where the CPU goes per minute (Prof).
## SOAK_MIN=<minutes> (default 3).

var main: Main


func _counts() -> Dictionary:
	var lod := main.get_node("PhysicsLod") as PhysicsLod
	return {
		"nodes": int(Performance.get_monitor(Performance.OBJECT_NODE_COUNT)),
		"ragdolls": tree.get_nodes_in_group("ragdolls").size(),
		"police": tree.get_nodes_in_group("police").size(),
		"cars": tree.get_nodes_in_group("cars").size(),
		"active": lod.active_bodies() if lod else -1,
	}


func _count(n: Node) -> int:
	var c := 1
	for ch in n.get_children():
		c += _count(ch)
	return c


## Nodes under each of Main's children (and the city's biggest parts).
func _breakdown() -> String:
	var out := []
	for ch in main.get_children():
		var k := _count(ch)
		if k > 200:
			out.append("%s %d" % [ch.name, k])
	var kinds := {}
	for ch in main.city.get_children():
		var key := str(ch.name).rstrip("0123456789_-").split("_")[0]
		kinds[key] = int(kinds.get(key, 0)) + _count(ch)
	for k: String in kinds:
		if int(kinds[k]) > 300:
			out.append("city/%s %d" % [k, int(kinds[k])])
	return ", ".join(PackedStringArray(out))


func test_soak() -> void:
	if OS.get_environment("SOAK") == "":
		return
	var minutes := float(OS.get_environment("SOAK_MIN")) if OS.get_environment("SOAK_MIN") != "" else 3.0
	Tuning.reload()
	Profile.enabled = false
	OS.set_environment("HOUR", "22")
	OS.set_environment("RAIN", "1")
	main = load("res://scenes/main.tscn").instantiate()
	world().add_child(main)
	await ticks(3)
	var r := main.player
	var it := {"move": Vector2(0, 1), "look": Vector2.ZERO, "jump": false, "sprint": true, "crouch": false,
		"primary": false, "secondary": false, "use": false, "power": 0}
	r.intent_source = func() -> Dictionary: return it
	r.global_position = City.START
	main.city.build_all_now()
	await ticks(30)
	main.conscience.heat.add(3.0)
	(main.get_node("RivalDirector") as RivalDirector).send()
	var fires := main.get_node("Fires") as Fires
	var start := _counts()
	note("start %s" % str(start))
	var t := 0
	var total := int(minutes * 60.0 * 60.0)
	var per_min: Array = []
	Prof.enabled = true
	Prof.reset()
	while t < total:
		var phase := (t / 60) % 26  # a new act every second, 26 s cycle
		it["primary"] = false
		it["secondary"] = false
		it["use"] = false
		it["jump"] = false
		it["power"] = 0
		it["look"] = Vector2(0.01 if (t / 120) % 2 == 0 else -0.008, 0.0)
		match phase:
			0, 1, 2:
				it["power"] = 1
				it["primary"] = (t % 40) < 20  # punches
			3, 4:
				it["power"] = 1
				it["secondary"] = true  # grab
				it["use"] = phase == 4  # and harvest
			5, 6, 7:
				it["power"] = 3
				it["primary"] = true  # the beam
			8:
				it["jump"] = (t % 30) < 2  # double-taps: flight on/off
			9, 10, 11:
				it["power"] = 2
				it["secondary"] = true  # lift
			12:
				it["power"] = 2
				it["primary"] = (t % 20) < 3  # fling
			14, 15:
				it["power"] = 4
				it["primary"] = true  # heat vision
			16, 17:
				it["power"] = 5
				it["primary"] = true  # frost
			18:
				it["power"] = 1
				it["primary"] = (t % 30) < 15  # punch the statues
			19, 20:
				it["power"] = 6
				it["primary"] = true  # lightning
			13:
				if t % 60 == 0:
					for n in tree.get_nodes_in_group("cars"):
						var cb := n as RigidBody3D
						if cb.global_position.distance_to(r.global_position) < 50.0:
							cb.freeze = false
							fires.ignite(cb)
							break
		if r.down:
			r.revive()
		r.health = maxf(r.health, r.max_health * 0.5)
		await ticks(1)
		t += 1
		if t % 3600 == 0:
			var c := _counts()
			per_min.append(c)
			note("minute %d: %s | %s | %s" % [t / 3600, str(c), _breakdown(), Prof.report(3600)])
			Prof.reset()
	Prof.enabled = false
	var end := _counts()
	note("end %s, alert %d" % [str(end), main.conscience.heat.stars()])
	var samples := {}
	for ch in main.city.get_children():
		if str(ch.name).begins_with("@"):
			var kids := PackedStringArray()
			for k in ch.get_children().slice(0, 4):
				kids.append("%s:%s" % [k.name, k.get_class()])
			var key := ch.get_class() + " [" + ", ".join(kids) + "]"
			samples[key] = int(samples.get(key, 0)) + 1
	note("unnamed under the city: " + str(samples))
	check(r.global_position.y > -30.0, "the player is still in the world")
	check(int(end["ragdolls"]) < 260, "bodies are kept in budget (%d)" % int(end["ragdolls"]))
	if per_min.size() >= 2:
		var a := int(per_min[per_min.size() - 2]["nodes"])
		var b := int(per_min[per_min.size() - 1]["nodes"])
		check(b < a * 1.4 + 2000, "node count levels off (%d -> %d)" % [a, b])
