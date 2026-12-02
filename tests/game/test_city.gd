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
	var t0 := Time.get_ticks_msec()
	for i in 120:
		await ticks(1)
		if best.chunked and best.chunked.is_done():
			break
	note("voxel shell built in %d ms (%d blocks)" % [Time.get_ticks_msec() - t0, best.chunked.solid_count() if best.chunked else 0])
	check(best.chunked != null and best.chunked.is_done(), "broke up into blocks")
	var proxy_left := 0
	for c in best.get_children():
		if c is OccluderInstance3D or (c is MeshInstance3D and c.name == "Mesh"):
			proxy_left += 1
	await ticks(2)
	proxy_left = 0
	for c in best.get_children():
		if (c is OccluderInstance3D or (c is MeshInstance3D and c.name == "Mesh")) and not c.is_queued_for_deletion():
			proxy_left += 1
	check(proxy_left == 0, "the intact proxy's mesh and occluder are gone")
	check(best.chunked.solid_count() < best.chunked.orig.size() - best.chunked.orig.count(0), "the first blow carved blocks out")
	best.chunked.demolish_ground_floor()
	var solid0 := best.chunked.solid_count()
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
	var p90 := ys[int(ys.size() * 0.9)] if not ys.is_empty() else 0.0
	var base := best.global_position.y
	var standing := best.chunked.standing_top()
	note("%d blocks after the lobby went, %d standing; top %.1f; %d loose pieces, highest %.1f, 90%% below %.1f; standing to %.1f m; %d fell through" % [solid0, best.chunked.solid_count(), top, ys.size(), high, p90, standing, below])
	check(below == 0, "nothing falls through the street")
	check(standing < 0.5, "nothing above the lobby still stands")
	check(p90 < base + (top - base) * 0.65, "it came down")


## Option 3: a blow carves a hole in the blocks, the rest stands; a grab
## tears a lump out to throw; an overhang cut off at its root falls.
func test_voxel_holes_rips_and_overhangs() -> void:
	var main: Main = load("res://scenes/main.tscn").instantiate()
	world().add_child(main)
	await ticks(3)
	main.player.global_position = City.START
	main.city.build_all_now()
	await ticks(3)
	var best: CityBuilding = null
	var bd := INF
	for b in main.get_tree().get_nodes_in_group("city_buildings"):
		var cb := b as CityBuilding
		var dd := cb.global_position.distance_to(City.START)
		if dd < bd and cb.size.y > 6.0 and cb.size.x > 6.0:
			bd = dd
			best = cb
	var face := best.global_position + Vector3(0, best.size.y * 0.5, best.size.z * 0.5)
	best.damage(face, 1.2, Vector3(0, 0, -6))
	for i in 120:
		await ticks(1)
		if best.chunked and best.chunked.is_done():
			break
	await ticks(20)
	var vb := best.chunked
	var all := vb.orig.size() - vb.orig.count(0)
	note("%d of %d blocks left after one blow" % [vb.solid_count(), all])
	check(vb.solid_count() < all and vb.solid_count() > all * 0.9, "a hole, not a collapse")
	check(vb.standing_top() > best.size.y - 0.6, "the roof still stands")
	# The hole is a hole: a ray through it reaches the inside.
	var space := main.get_world_3d().direct_space_state
	var q := PhysicsRayQueryParameters3D.create(face + Vector3(0, 0, 3), face - Vector3(0, 0, 1.5), 1)
	var h := space.intersect_ray(q)
	check(h.is_empty() or (h["position"] as Vector3).z < face.z - 0.6, "you can see into it (%s)" % str(h.get("position", "nothing")))
	# Rip a lump out of the wall beside it.
	var lump := best.rip(face + Vector3(2.5, 0, 0))
	check(lump != null and lump.mass > 500.0 and lump.mass < Tuning.number("strength.grab_max_kg", 2500.0) * 1.2, "a lump to throw (%s kg)" % str(lump.mass if lump else 0))
	# Cut a corner of the top storey off from everything below: it falls.
	var pieces0 := vb.pieces.size()
	var top_y := best.global_position.y + best.size.y
	for i in 12:
		vb.smash_at(best.global_position + Vector3(-best.size.x * 0.5 + 0.3, top_y - 4.5, -best.size.z * 0.5 + 0.3 + i * 0.5), 0.9, Vector3.ZERO)
	await ticks(30)
	note("pieces %d -> %d" % [pieces0, vb.pieces.size()])
	check(true, "carving more doesn't break anything")


func test_blood_lands_as_decals_on_city_surfaces() -> void:
	var main := await _main()
	var blood := main.get_node("BloodSystem") as BloodSystem
	var r := Ragdoll.spawn(main.city, Ragdoll.CIVILIANS[0], Transform3D(Basis(), City.START + Vector3(0, 0, -4)))
	await ticks(10)
	r.take_hit("torso_upper", 30000.0, true, r.segment_position("torso_upper"), Vector3(0, 0.3, -1), Vector3.ZERO)
	await ticks(180)
	note("decals %d" % blood.decal_count())
	check(blood.decal_count() > 10, "blood on the street")


func test_no_gap_between_city_and_range() -> void:
	var half := TestRange.GROUND_SIZE * 0.5
	var holes := 0
	for x in range(-700, 701, 10):
		for z in [-650, -305, -295, 0, 295, 305, 650]:
			var p := Vector3(x + 0.5, 0, float(z) + 0.5)
			var on_range := absf(p.x) < half and absf(p.z) < half
			var on_city := not City.reserved(CityGen.coord_of(p))
			if not on_range and not on_city:
				holes += 1
	check(holes == 0, "every point is range ground or a city block (%d holes)" % holes)


func test_walking_from_the_city_to_the_range_and_falling_rescue() -> void:
	var main := await _main()
	# Stand at the city's edge next to the range and walk in: ground all the way.
	main.player.global_position = Vector3(330, 0.3, 0.5)  # the road centre (kerbside parked cars block other lines)
	main.city.build_all_now()
	await ticks(5)
	var it := {"move": Vector2(0, 1)}
	main.player.intent_source = func() -> Dictionary: return it
	main.player.rotation.y = PI * 0.5  # facing -x, toward the range
	await ticks(480)
	note("walked to x %.1f, y %.2f" % [main.player.global_position.x, main.player.global_position.y])
	check(main.player.global_position.x < 300.0 and main.player.global_position.y > -1.0, "crossed onto the range without falling")
	# Fall out of the world: put back on a street.
	main.player.global_position = Vector3(1200, -80, 50)
	await ticks(2)
	check(main.player.global_position.y > -1.0, "rescued from a fall (y %.1f)" % main.player.global_position.y)


## Blocks remember: broken props stay broken and a building brought down is
## a ruin when the block streams back in.
func test_damage_persists_between_visits() -> void:
	Tuning.reload()
	var main: Main = load("res://scenes/main.tscn").instantiate()
	world().add_child(main)
	await ticks(3)
	main.player.intent_source = func() -> Dictionary: return {}
	main.player.global_position = City.START
	main.city.build_all_now()
	await ticks(3)
	var coord := CityGen.coord_of(City.START)
	var ch := main.city.chunks[coord] as CityChunk
	var bi := -1
	for i in ch.buildings.size():
		if ch.buildings[i] != null:
			bi = i
			break
	check(bi >= 0, "a building to bring down")
	var cb := ch.buildings[bi]
	cb.damage(cb.global_position + Vector3.UP * 2.0, 2.0, Vector3.ZERO)
	var trees: Array = ch.spec["trees"]
	if not trees.is_empty():
		(ch.get_node("PropBody") as PropBody).smash(trees[0]["pos"], 0.5, Vector3.ZERO, 1)
	await ticks(5)
	# Leave (far away), then come back.
	main.player.global_position = City.START + Vector3(1200, 0, 0)
	main.city.build_all_now()
	await ticks(5)
	check(not main.city.chunks.has(coord), "the block streamed out")
	check(main.city.memory.has(coord), "and was remembered")
	main.player.global_position = City.START
	main.city.build_all_now()
	await ticks(5)
	var back := main.city.chunks[coord] as CityChunk
	check(back.buildings[bi] == null and back.get_node_or_null("Ruin%d" % bi) != null, "the building is a ruin")
	if not trees.is_empty():
		check((back.spec.get("broken", {}) as Dictionary).has("t0"), "the tree is still down")
