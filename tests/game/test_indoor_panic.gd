extends TestCase
## Panic indoors (owner: "people should hide behind counters if they're
## scared, or try to run out"): the staff duck behind their counter, the
## customers hide (danger at the door) or run out (danger down the street),
## and people fleeing in the street come in through a door and hide.


func _setup() -> Main:
	Tuning.reload()
	Profile.enabled = false
	var main: Main = load("res://scenes/main.tscn").instantiate()
	world().add_child(main)
	return main


## The nearest staffed room of `cat` (a counter to hide behind) and its people.
func _staffed_room(main: Main, cats: Array) -> Array:
	main.player.global_position = City.START
	main.city.build_all_now()
	Tuning.set_value("traffic.cars", 0)
	main.city.traffic.clear()
	var cands: Array = []
	for n in main.get_tree().get_nodes_in_group("interiors"):
		var it := n as Interior
		for i in it.rooms.size():
			if str(it.rooms[i]["cat"]) in cats:
				cands.append([it._c.distance_to(City.START), it, i])
	cands.sort_custom(func(p: Array, q: Array) -> bool: return float(p[0]) < float(q[0]))
	var best: Interior = null
	var ri := -1
	for cd: Array in cands:
		var it2: Interior = cd[1]
		it2.ensure_built()
		var r: Dictionary = it2.rooms[int(cd[2])]
		if r.has("staff") and (r["hides"] as Array).size() >= 2:
			best = it2
			ri = cd[2]
			break
	if best == null:
		return []
	var r2: Dictionary = best.rooms[ri]
	# Stand outside, across the street, so they're staffed.
	main.player.global_position = best._p(float(r2["door"]), float(r2["f1"]) + 8.0, 0.2)
	await ticks(45)
	var people: Array[Civilian] = []
	for w: WeakRef in best._people:
		var rg := w.get_ref() as Ragdoll
		if rg and is_instance_valid(rg):
			for c in rg.get_children():
				if c is Civilian and (c as Civilian).room_i == ri:
					people.append(c)
	return [best, ri, people]


func test_staff_hide_behind_the_counter_customers_hide_when_its_at_the_door() -> void:
	var main := await _setup()
	await ticks(3)
	var found: Array = await _staffed_room(main, ["bar", "takeaway", "cafe", "counter"])
	check(not found.is_empty(), "a staffed room with a counter")
	if found.is_empty():
		return
	var it: Interior = found[0]
	var ri: int = found[1]
	var people: Array = found[2]
	var r: Dictionary = it.rooms[ri]
	note("%s (%s), %d people" % [r["name"], r["type"], people.size()])
	check(people.size() >= 2, "a shopkeeper and a customer at least")
	var ex_out: Vector2 = r["exit_out"]
	var danger := it._p(ex_out.x, ex_out.y, 1.0)
	main.player.global_position = danger + it._f * 3.0  # out on the street by the door
	for c: Civilian in people:
		c.alarm(danger, 0.0)
	await ticks(360)
	var hid := 0
	for c: Civilian in people:
		if not is_instance_valid(c) or not c.ragdoll.is_alive():
			continue
		var m := it.local_tf(c.ragdoll.home.origin)
		var inside := m.y < float(r["f1"]) and m.x > float(r["a"]) - 0.1 and m.x < float(r["b"]) + 0.1
		check(inside, "%s stayed inside (%.1f, %.1f)" % ["the staff" if c.is_staff else "a customer", m.x, m.y])
		if c._hiding:
			hid += 1
		if c.is_staff:
			var sh: Vector2 = r["staff_hide"]
			check(m.distance_to(sh) < 0.6 and c._hiding, "the staff duck behind the counter (%.2f m off)" % m.distance_to(sh))
	check(hid == people.size(), "everyone hid (%d of %d)" % [hid, people.size()])
	Tuning.reload()


func test_customers_run_out_when_the_door_is_clear() -> void:
	var main := await _setup()
	await ticks(3)
	var found: Array = await _staffed_room(main, ["bar", "takeaway", "cafe", "shop", "counter", "rails"])
	if found.is_empty():
		check(false, "a staffed room")
		return
	var it: Interior = found[0]
	var ri: int = found[1]
	var people: Array = found[2]
	var r: Dictionary = it.rooms[ri]
	Tuning.set_value("interior.out_chance", 1.0)
	# The danger down the street, 30 m along the front.
	var danger := it._p(float(r["door"]) + 30.0, float(r["f1"]) + 5.0, 1.0)
	main.player.global_position = danger
	var customers := 0
	for c: Civilian in people:
		if not c.is_staff:
			customers += 1
		c.alarm(danger, 0.0)
	await ticks(420)
	var out := 0
	for c: Civilian in people:
		if not is_instance_valid(c) or c.is_staff:
			continue
		var m := it.local_tf(c.ragdoll.home.origin)
		if m.y > float(r["f1"]) + 0.5 and c.indoor == null:
			out += 1
	note("%s (%s): %d of %d customers out" % [r["name"], r["type"], out, customers])
	check(customers == 0 or out == customers, "the customers ran out of the door")
	Tuning.reload()


func test_fleeing_into_a_shop_means_hiding_inside() -> void:
	var main := await _setup()
	await ticks(3)
	main.player.global_position = City.START
	main.city.build_all_now()
	Tuning.set_value("traffic.cars", 0)
	main.city.traffic.clear()
	var it: Interior = null
	var ri := -1
	for n in main.get_tree().get_nodes_in_group("interiors"):
		var it2 := n as Interior
		if it2._c.distance_to(City.START) < 120.0:
			it2.ensure_built()
		for i in it2.rooms.size():
			if (it2.rooms[i]["hides"] as Array).size() >= 1 and it2._c.distance_to(City.START) < 120.0:
				it = it2
				ri = i
				break
		if it:
			break
	check(it != null, "a room nearby")
	if it == null:
		return
	var r: Dictionary = it.rooms[ri]
	var mid := (float(r["a"]) + float(r["b"])) * 0.5
	# Someone on the pavement outside the shop; the danger up the street.
	var start := it._p(mid + 4.0, float(r["f1"]) + 1.8, 0.0)
	start.y = 0.16
	var c := Civilian.spawn(main.city, Ragdoll.random_civilian(RandomNumberGenerator.new()), Transform3D(Basis(), start))
	await ticks(5)
	var danger := it._p(mid + 25.0, float(r["f1"]) + 4.0, 1.0)
	main.player.global_position = danger
	c.alarm(danger, 0.0)
	c._will_hide = true
	c._shelter = Vector3(INF, INF, INF)
	# Their shelter is this shop's door.
	var door := (it._c + it._f * (float(r["f1"]) + 0.2 + 0.5) + it._t * mid)
	door.y = 0.16
	c._shelter = door
	await ticks(480)
	check(is_instance_valid(c), "still with us (not despawned at the door)")
	if not is_instance_valid(c):
		return
	var m := it.local_tf(c.ragdoll.home.origin)
	check(c.indoor == it and m.y < float(r["f1"]), "came in through the door (%.1f, %.1f)" % [m.x, m.y])
	check(c._hiding, "and hid")
	Tuning.reload()
