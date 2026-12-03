extends TestCase
## Walk-in ground floors (owner: "detailed interiors to some buildings"):
## some shops are hollow behind the shopfront; you walk in through the
## door, the walls stop you elsewhere, the room is furnished and staffed.


func test_walk_into_a_pub() -> void:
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
	main.city.traffic.clear()
	await ticks(3)
	var rooms := 0
	var best: Interior = null
	var room: Dictionary = {}
	for n in main.get_tree().get_nodes_in_group("city_buildings"):
		var cb := n as CityBuilding
		if cb.interior:
			rooms += cb.interior.rooms.size()
			for r: Dictionary in cb.interior.rooms:
				if best == null and str(r["cat"]) in ["bar", "takeaway", "cafe"]:
					best = cb.interior
					room = r
	note("%d walk-in rooms near the start" % rooms)
	check(rooms >= 3, "some shops are open to walk into")
	if best == null:
		return
	best.ensure_built()
	# Stand on the pavement 2 m out from the door and walk in.
	var pl := main.player
	var door := best._p(float(room["door"]), float(room["f1"]) + 2.4, 0.3)
	var inside := best._p(float(room["door"]), float(room["f1"]) - 2.0, 0.3)
	pl.global_position = door
	pl.velocity = Vector3.ZERO
	pl.look_at_from_position(door, Vector3(inside.x, door.y, inside.z))
	it["move"] = Vector2(0, 1)
	await ticks(90)
	it["move"] = Vector2.ZERO
	var f := (pl.global_position - best._c).dot(best._f)
	check(f < float(room["f1"]) - 0.5, "through the door and in (%.1f m in from the front)" % (float(room["f1"]) - f))
	# Beside the door, the front wall stops you.
	var wall_at := best._p(float(room["door"]) + (1.4 if float(room["door"]) < (float(room["a"]) + float(room["b"])) * 0.5 else -1.4), float(room["f1"]) + 2.4, 0.3)
	pl.global_position = wall_at
	pl.velocity = Vector3.ZERO
	pl.look_at_from_position(wall_at, wall_at - best._f)
	it["move"] = Vector2(0, 1)
	await ticks(90)
	it["move"] = Vector2.ZERO
	var f2 := (pl.global_position - best._c).dot(best._f)
	check(f2 > float(room["f1"]), "the wall beside the door holds (%.2f)" % (f2 - float(room["f1"])))
	# Someone serves.
	await ticks(60)
	check(best._staffed and best._people.size() >= 1, "staffed when you come in (%d people)" % best._people.size())
	Tuning.reload()
