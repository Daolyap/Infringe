extends TestCase
## The streamed city: blocks load around you and unload behind; buildings
## break up when hit and come down; blood lands as decals on city surfaces.


func _main() -> Main:
	var main: Main = load("res://scenes/main.tscn").instantiate()
	world().add_child(main)
	await ticks(3)
	main.player.intent_source = func() -> Dictionary: return {}
	main.player.global_position = City.START
	main.city.build_all_now()
	await ticks(3)
	return main


func test_blocks_stream_around_you() -> void:
	var main := await _main()
	var n0 := main.city.chunks.size()
	note("%d blocks around the start" % n0)
	check(n0 >= 40, "a 7x7 neighbourhood is built")
	check(main.player.global_position.y > -0.5, "standing on the street")
	main.player.global_position = City.START + Vector3(1000, 0, 0)
	for i in 120:
		await ticks(1)
	var here := CityGen.coord_of(main.player.global_position)
	var far_kept := 0
	for c: Vector2i in main.city.chunks:
		if absi(c.x - here.x) > 4:
			far_kept += 1
	note("%d blocks after moving 1 km" % main.city.chunks.size())
	check(far_kept == 0, "blocks far behind are gone")
	check(main.city.chunks.has(here), "the block you're in has loaded")


func test_a_building_breaks_up_and_comes_down() -> void:
	var main := await _main()
	var best: CityBuilding
	var bd := INF
	for b in main.get_tree().get_nodes_in_group("city_buildings"):
		var dd := (b as CityBuilding).global_position.distance_to(City.START)
		if dd < bd:
			bd = dd
			best = b
	var top := best.global_position.y + best.size.y
	# Break it up, then take out its whole ground floor (like a slam through the lobby).
	best.damage(best.global_position + Vector3(0, 1.6, best.size.z * 0.5), 1.0, Vector3.ZERO)
	for i in 30:
		await ticks(1)
		if best.chunked and best.chunked.is_done():
			break
	check(best.chunked != null and best.chunked.is_done(), "broke up into structure")
	check(best.get_child_count() == 0 or best.is_queued_for_deletion() or best.collision_layer == 0, "the intact proxy (and its occluder) is gone")
	best.chunked.demolish_ground_floor()
	var pieces0 := best.chunked.piece_count()
	await ticks(300)
	var high := 0.0
	var below := 0
	var ys: Array[float] = []
	for p in best.chunked.pieces:
		if is_instance_valid(p):
			high = maxf(high, p.global_position.y)
			ys.append(p.global_position.y)
			if p.global_position.y < -1.0:
				below += 1
	ys.sort()
	# The pile, not the one piece lodged highest (collapse is chaotic run to run).
	var p90 := ys[int(ys.size() * 0.9)] if not ys.is_empty() else 0.0
	note("%d pieces at break-up, %d left; top %.1f -> highest %.1f m, 90%% below %.1f m; %d fell through the ground" % [pieces0, best.chunked.piece_count(), top, high, p90, below])
	check(below == 0, "nothing falls through the street")
	check(p90 < top - 8.0, "it came down")


func test_blood_lands_as_decals_on_city_surfaces() -> void:
	var main := await _main()
	var blood := main.get_node("BloodSystem") as BloodSystem
	var r := Ragdoll.spawn(main.city, Ragdoll.CIVILIANS[0], Transform3D(Basis(), City.START + Vector3(0, 0, -4)))
	await ticks(10)
	r.take_hit("torso_upper", 30000.0, true, r.segment_position("torso_upper"), Vector3(0, 0.3, -1), Vector3.ZERO)
	await ticks(180)
	note("decals %d" % blood.decal_count())
	check(blood.decal_count() > 10, "blood on the street")
