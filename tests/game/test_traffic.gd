extends TestCase
## Cars drive the streets in their lanes, brake for you, run people down and
## become wrecks when a power touches them.


func _main() -> Main:
	Tuning.reload()  # earlier tests may have turned traffic off
	var main: Main = load("res://scenes/main.tscn").instantiate()
	world().add_child(main)
	await ticks(3)
	main.player.intent_source = func() -> Dictionary: return {}
	main.player.global_position = City.START
	main.city.build_all_now()
	await ticks(3)
	return main


func _lane_offset(c: Traffic.Car) -> float:
	var p := c.body.global_position
	return absf(p.z - c.line) if absf(c.dir.x) > 0.5 else absf(p.x - c.line)


func test_cars_drive_in_lanes() -> void:
	var main := await _main()
	var tr := main.city.traffic
	await ticks(150)
	check(tr.driving() >= 8, "cars on the road (%d)" % tr.driving())
	var start := {}
	for c in tr.cars:
		start[c] = c.body.global_position
	await ticks(300)
	var moved := 0
	var off_lane := 0
	var worst := 0.0
	for c: Traffic.Car in tr.cars:
		if c.wrecked or not start.has(c):
			continue
		if c.body.global_position.distance_to(start[c]) > 20.0:
			moved += 1
		# Away from junctions, a car keeps to its lane.
		var along := c.body.global_position.x if absf(c.dir.x) > 0.5 else c.body.global_position.z
		var m := fposmod(along, CityGen.CHUNK)
		if m > 15.0 and m < CityGen.CHUNK - 15.0:
			var o := _lane_offset(c)
			var lane := Tuning.number("traffic.lane_m", 1.9)
			worst = maxf(worst, absf(o - lane))
			if absf(o - lane) > 1.0:
				off_lane += 1
	note("moved %d, worst lane error %.2f m" % [moved, worst])
	check(moved >= 6, "they drive")
	check(off_lane == 0, "and keep their lanes")


func test_brakes_for_you_and_wrecks_when_punched() -> void:
	var main := await _main()
	var tr := main.city.traffic
	tr.clear()
	await ticks(1)
	Tuning.set_value("traffic.cars", 0.0)
	# A car heading +x on the road at z = 0, in its lane (the left: -z).
	var lz := (Traffic.kerb_side(Vector3(1, 0, 0)) * Tuning.number("traffic.lane_m", 1.9)).z
	var p := Vector3(1030, 0, lz)
	var c := tr._add(p, Vector3(1, 0, 0), 0.0, Vehicles.make("hatch"))  # a known car: a van is twice the mass
	main.player.global_position = Vector3(1052, 0.2, lz)
	await ticks(240)
	var gap := main.player.global_position.x - c.body.global_position.x
	note("stopped %.1f m short, speed %.1f" % [gap, c.speed])
	check(c.speed < 0.5 and gap > 2.0, "brakes for the Reaper in the road")
	# Punch it: a wreck.
	main.player.look_at(c.body.global_position + Vector3.UP * 0.8)
	main.player.rotation.x = 0.0
	var st := main.player.get_node("Strength") as Strength
	main.player.global_position = c.body.global_position + Vector3(2.6, 0, 0)
	main.player.rotation.y = PI * 0.5
	main.player.head.rotation.x = deg_to_rad(-20.0)
	await ticks(2)
	st.punch(12000.0)
	await ticks(10)
	check(c.wrecked, "punched: a wreck")
	check(c.body.linear_velocity.length() > 1.0, "and it flies (%.1f m/s)" % c.body.linear_velocity.length())
	Tuning.reload()


func test_runs_down_someone_in_the_road() -> void:
	var main := await _main()
	var tr := main.city.traffic
	tr.clear()
	Tuning.set_value("traffic.cars", 0.0)
	await ticks(1)
	var lz := (Traffic.kerb_side(Vector3(1, 0, 0)) * Tuning.number("traffic.lane_m", 1.9)).z
	var c := tr._add(Vector3(1020, 0, lz), Vector3(1, 0, 0), 0.0)
	c.speed = 14.0
	var v := Civilian.spawn(main.city, Ragdoll.CIVILIANS[0], Transform3D(Basis(), Vector3(1030, 0.05, lz)))
	await ticks(90)
	var pos := v.ragdoll.segment_position("torso_lower")
	note("person thrown to %s, alive %s" % [pos, v.ragdoll.is_alive()])
	check(pos.x > 1031.0 or not v.ragdoll.is_alive(), "hit by the car")
	check(main.conscience.morality.value == 0.0, "not your doing: no corruption")
	Tuning.reload()


## Police arrive by cruiser: it drives in, parks short of you and two
## officers get out.
func test_cruiser_drives_in_and_unloads() -> void:
	var main := await _main()
	var tr := main.city.traffic
	var disp := main.get_node("Dispatch") as Dispatch
	var before := disp.officers.size()
	var car: Variant = disp.send_cruiser(main.player.global_position)
	check(car != null, "a cruiser is sent")
	if car == null:
		return
	var c := car as Traffic.Car
	var d0 := Vector2(c.body.global_position.x - City.START.x, c.body.global_position.z - City.START.z).length()
	for i in 1500:
		await ticks(1)
		if c.arrived:
			break
	var d1 := Vector2(c.body.global_position.x - City.START.x, c.body.global_position.z - City.START.z).length()
	note("from %.0f m to %.0f m" % [d0, d1])
	check(c.arrived, "it arrived")
	check(d1 < d0 - 20.0, "drove toward you")
	await ticks(3)
	check(disp.officers.size() == before + 2, "two officers got out (%d)" % (disp.officers.size() - before))


## At the top alert the army comes by truck: four soldiers get out.
func test_army_truck_at_top_alert() -> void:
	var main := await _main()
	var disp := main.get_node("Dispatch") as Dispatch
	main.conscience.heat.add(5.0)
	var before := disp.officers.size()
	var car: Variant = disp.send_cruiser(main.player.global_position)
	check(car != null and (car as Traffic.Car).body.get_meta("truck", false), "a truck is sent")
	if car == null:
		return
	var c := car as Traffic.Car
	for i in 1500:
		await ticks(1)
		if c.arrived:
			break
	await ticks(3)
	var army := 0
	for i in range(before, disp.officers.size()):
		if disp.officers[i].unit == "army":
			army += 1
	check(c.arrived and army >= 4, "it arrived and soldiers got out (%d army, Dispatch adds its own at alert 5)" % army)
