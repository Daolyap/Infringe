class_name ShotScenarios
extends RefCounted
## Named scenes for tools/shot and tools/record. build() sets the scene up
## under `root` and returns a timeline Callable(t_seconds) called every frame
## (t = -1 while warping), or an invalid Callable for a still.

const NAMES := ["range", "towers", "tower_top", "leap", "perf", "bench_heap", "bench_cars", "bench_collapse", "bench_debris", "bench_all", "bench_pileup", "bench_massacre", "gore", "gore_multi", "burst", "wall_burst", "rampage", "face_burst", "guts", "baked", "crowd80", "wall_throw", "panic", "city", "city_up", "city_smash", "city_blood", "conscience", "city_police", "city_takedown", "tk_lift", "tk_squeeze", "pause", "city_traffic", "city_slaughter", "gun_hold", "city_fly", "dying", "city_park", "ship", "ship_window", "ship_terminal", "ship_tanks", "debrief", "city_specimen", "city_descend", "city_cruiser", "city_fell", "city_beam", "city_heli", "city_fire", "city_hydrant", "city_ruin", "city_rival", "city_life", "city_homes", "city_high", "city_aerial", "city_mall", "city_rival_tell", "city_rival_leap", "city_rival_grab", "city_laser", "city_frost", "city_lightning", "city_cover", "city_yards", "ship_exhibits", "ship_dog", "ship_nuke", "power_fire", "power_mind", "power_radiation", "power_poison", "power_time", "city_at", "city_clash", "city_inside", "lineup", "city_voxel", "vox_people", "ship_decks", "city_dents", "city_sonic"]


static func names() -> PackedStringArray:
	return PackedStringArray(NAMES)


static func build(scenario: String, root: Node) -> Callable:
	var main: Main = load("res://scenes/main.tscn").instantiate()
	root.add_child(main)
	var r := main.player
	var it := {"move": Vector2.ZERO, "look": Vector2.ZERO, "jump": false, "sprint": false, "crouch": false}
	r.intent_source = func() -> Dictionary: return it
	var vps: Dictionary = (main.world as TestRange).viewpoints
	if OS.get_environment("F3") != "":
		main.perf.visible = true  # any scenario with the perf overlay
	match scenario:
		"range":
			r.global_transform = vps["spawn"]
			r.head.rotation.x = deg_to_rad(-6.0)
			if OS.get_environment("DUST") != "":
				var dd := [false]
				return func(t: float) -> void:
					if t > 0.2 and not dd[0]:
						dd[0] = true
						(main.get_node("Dust") as Dust).plume(r.global_position + Vector3(0, 1, -float(OS.get_environment("DUST"))), 21.8)
		"towers":
			r.global_transform = vps["towers"]
			r.head.rotation.x = deg_to_rad(8.0)
		"tower_top":
			r.global_transform = vps["tower_80m_top"]
			r.head.rotation.x = deg_to_rad(-25.0)
		"perf":
			r.global_transform = vps["spawn"]
			main.perf.visible = true
		"leap":
			r.global_transform = vps["spawn"]
			r.head.rotation.x = deg_to_rad(20.0)
			return func(t: float) -> void:
				it["crouch"] = t >= 0.0 and t < 0.9
				it["jump"] = t >= 0.88 and t < 0.92
				it["look"] = Vector2.ZERO if t < 1.2 else Vector2(0, -0.012)
	if scenario.begins_with("city"):
		var cs0 := City.START
		r.global_transform = Transform3D(Basis(), cs0)
		r.head.rotation.x = deg_to_rad(4.0)
		main.city.build_all_now()
		if scenario == "city" and OS.get_environment("HP") != "":
			# The visor at a given health (fog, heartbeat), with RAIN=1 for beads.
			var hp_k := float(OS.get_environment("HP"))
			return func(_t: float) -> void:
				r.health = r.max_health * hp_k
		if scenario == "city" and OS.get_environment("DUST") != "":
			var dd2 := [false]
			return func(t: float) -> void:
				if t > 0.2 and not dd2[0]:
					dd2[0] = true
					(main.get_node("Dust") as Dust).plume(r.camera.global_position - r.camera.global_basis.z * 20.0, 20.0)
		if scenario == "city_up":
			r.global_position = cs0 + Vector3(-30, 70, 0)
			r.head.rotation.x = deg_to_rad(-28.0)
		if scenario == "city_smash":
			# Find the building nearest the start, stand off it, and wreck its ground floor.
			var best: CityBuilding
			var bd := INF
			for b in main.get_tree().get_nodes_in_group("city_buildings"):
				var dd := (b as CityBuilding).global_position.distance_to(cs0)
				if dd < bd:
					bd = dd
					best = b
			var face := best.global_position + Vector3(0, 0, best.size.z * 0.5 + 0.4)
			r.global_transform = Transform3D(Basis(), face + Vector3(-4, 0, 22))
			r.head.rotation.x = deg_to_rad(18.0)
			var hits := [false, false]
			var street := OS.get_environment("VIEW") == "street"
			var cam_at := best.global_position + (Vector3(0, 10.0, best.size.z * 0.5 + 42.0) if street else Vector3(0, best.size.y + 35.0, best.size.z * 0.5 + 30.0))
			var look_yaw := 0.0
			if street:
				# Find a direction with a clear line to the building's middle.
				var mid := best.global_position + Vector3(0, best.size.y * 0.5, 0)
				var space := main.get_world_3d().direct_space_state
				var found := false
				for dist: float in [34.0, 28.0, 22.0, 17.0]:
					for k in 16:
						var a := TAU * k / 16.0
						var c := mid + Vector3(sin(a), 0, cos(a)) * (maxf(best.size.x, best.size.z) * 0.5 + dist)
						c.y = 3.0
						var q := PhysicsRayQueryParameters3D.create(c, mid, 1)
						var hit := space.intersect_ray(q)
						if not hit.is_empty() and hit["collider"] == best:
							cam_at = c
							look_yaw = a
							found = true
							break
					if found:
						break
				if not found:
					# Dense blocks: for this shot only, clear the buildings in between.
					var target := Vector2(best.global_position.x, best.global_position.z)
					var eye := Vector2(cam_at.x, cam_at.z)
					for b in main.get_tree().get_nodes_in_group("city_buildings"):
						if b == best:
							continue
						var bp := Vector2((b as Node3D).global_position.x, (b as Node3D).global_position.z)
						var seg := Geometry2D.get_closest_point_to_segment(bp, eye, target)
						if bp.distance_to(seg) < maxf((b as CityBuilding).size.x, (b as CityBuilding).size.z) * 0.75:
							(b as Node).queue_free()
					cam_at.y = 3.0
			r.global_transform = Transform3D(Basis(Vector3.UP, look_yaw), cam_at)
			r.head.rotation.x = deg_to_rad(22.0 if street else -52.0)
			return func(t: float) -> void:
				r.global_position = cam_at
				r.velocity = Vector3.ZERO
				if t > 0.3 and not hits[0]:
					hits[0] = true
					best.damage(face + Vector3(0, 1.6, 0), 2.5, Vector3(0, 0, -6))
				if hits[0] and not hits[1] and best.chunked and best.chunked.is_done():
					hits[1] = true
					if OS.get_environment("HOLES") != "":
						# Punched full of holes, still standing (voxel check).
						var rng := RandomNumberGenerator.new()
						rng.seed = 3
						for i in 9:
							best.damage(face + Vector3(rng.randf_range(-best.size.x * 0.4, best.size.x * 0.4), rng.randf_range(1.0, best.size.y - 1.0), 0), rng.randf_range(0.8, 2.2), Vector3(0, 0, -6))
					else:
						best.chunked.demolish_ground_floor()
				if OS.get_environment("DBG_DUST") != "" and absf(t - 1.0) < 0.01:
					(main.get_node("Dust") as Dust).plume(r.camera.global_position - r.camera.global_basis.z * 15.0, 20.0)
				if OS.get_environment("DBG_DUST") != "" and absf(t - 2.0) < 0.01:
					for e: GPUParticles3D in (main.get_node("Dust") as Dust)._emitters:
						printerr("emitter emitting %s at %s ratio %.2f visible %s" % [e.emitting, e.global_position, e.amount_ratio, e.is_visible_in_tree()])
				if OS.get_environment("DBG") != "":
					var top := 0.0
					if best.chunked:
						for pc in best.chunked.pieces:
							if is_instance_valid(pc):
								top = maxf(top, pc.global_position.y)
					printerr("t %.2f pieces %d top %.1f size %s cam %s" % [t, best.chunked.piece_count() if best.chunked else 0, top, str(best.size), str(r.camera.global_position)])
		if scenario == "city_blood":
			var ppl: Array[Ragdoll] = []
			for i in 4:
				ppl.append(Ragdoll.spawn(main.city, Ragdoll.CIVILIANS[i], Transform3D(Basis(), cs0 + Vector3(-6 + i * 1.5, 0, 4.5))))
			r.global_transform = Transform3D(Basis(), cs0 + Vector3(-3, 0, 11))
			r.head.rotation.x = deg_to_rad(-20.0)
			var done := [false]
			return func(t: float) -> void:
				if t > 0.3 and not done[0]:
					done[0] = true
					for p in ppl:
						p.take_hit("torso_upper", 30000.0, true, p.segment_position("torso_upper"), Vector3(0, 0.2, -1), Vector3.ZERO)
		if scenario == "city_park":
			# The nearest park: stand at its edge looking in.
			var best_c := Vector2i(0, 0)
			var bd := INF
			for dx in range(-6, 7):
				for dz in range(-6, 7):
					var cc := CityGen.coord_of(cs0) + Vector2i(dx, dz)
					if City.reserved(cc):
						continue
					if main.city.gen.chunk(cc.x, cc.y)["kind"] == "park" and Vector2(dx, dz).length() < bd:
						bd = Vector2(dx, dz).length()
						best_c = cc
			var o := Vector3(best_c.x * CityGen.CHUNK, 0, best_c.y * CityGen.CHUNK)
			r.global_transform = Transform3D(Basis(Vector3.UP, deg_to_rad(-135.0)), o + Vector3(9, 0.3, 9))
			r.head.rotation.x = deg_to_rad(-4.0)
			if OS.get_environment("VIEW") == "top":
				r.global_transform = Transform3D(Basis(Vector3.UP, deg_to_rad(180.0)), o + Vector3(50, 70, 0))
				r.head.rotation.x = deg_to_rad(-60.0)
			main.city.build_all_now()
			var hold := r.global_position
			return func(_t: float) -> void:
				main.city.build_all_now()
				r.global_position = hold
				r.velocity = Vector3.ZERO
		if scenario == "city_fly":
			# Boosting low down a street.
			r.global_position = cs0 + Vector3(0, 9, 30)
			r.set_flying(true)
			r.head.rotation.x = deg_to_rad(-6.0)
			it["move"] = Vector2(0, 1)
			it["sprint"] = true
			return Callable()
		if scenario == "city_slaughter":
			# 16 people cut up and killed in front of you; prints render counts each second
			# (STILLS=0 turns off settled corpses drawing as one mesh, to compare).
			if OS.get_environment("STILLS") == "0":
				Tuning.set_value("lod.stills_per_check", 0.0)
			var ppl2: Array[Ragdoll] = []
			for i in 16:
				ppl2.append(Ragdoll.spawn(main.city, Ragdoll.CIVILIANS[i % 8], Transform3D(Basis(), cs0 + Vector3(-6 + (i % 8) * 1.7, 0, 2.0 + (i / 8) * 2.5))))
			var stand := cs0 + (Vector3(-3, 0, 5.5) if OS.get_environment("CLOSE") != "" else Vector3(0, 0, 11))
			r.global_transform = Transform3D(Basis(), stand)
			r.head.rotation.x = deg_to_rad(-45.0 if OS.get_environment("CLOSE") != "" else -14.0)
			var segs := ["upperarm_l", "forearm_r", "thigh_l", "shin_r", "head"]
			var hit := [false]
			var last := [-1]
			return func(t: float) -> void:
				r.global_position = stand
				if t > 0.3 and not hit[0]:
					hit[0] = true
					for i in ppl2.size():
						var p := ppl2[i]
						var sg: String = segs[i % segs.size()]
						p.take_hit(sg, 7000.0, true, p.segment_position(sg), Vector3(0, 0.2, -1), Vector3.ZERO)
						p.kill()
				if int(t) != last[0]:
					last[0] = int(t)
					var c := main.perf.counts()
					var stills := 0
					for p in ppl2:
						if is_instance_valid(p) and p.still_view:
							stills += 1
					printerr("t %d: draws %d shadow draws %d objects %d stills %d" % [int(t), c["draw_calls"], c["shadow_draw_calls"], c["objects"], stills])
		if scenario == "city_traffic":
			# Hover over a junction looking down a street as traffic fills it.
			var j := Vector3(roundf(cs0.x / CityGen.CHUNK) * CityGen.CHUNK, 0, roundf(cs0.z / CityGen.CHUNK) * CityGen.CHUNK)
			var eye := j + Vector3(-6, 9, 8)
			r.global_transform = Transform3D(Basis(Vector3.UP, deg_to_rad(-90.0)), eye)
			r.head.rotation.x = deg_to_rad(-22.0)
			return func(_t: float) -> void:
				r.global_position = eye
				r.velocity = Vector3.ZERO
		if scenario == "city_takedown":
			# A takedown: stand 18 m from the gang, facing them, HUD up.
			var sc := main.scenario.start("takedown", int(OS.get_environment("SEED")) if OS.has_environment("SEED") else 31337)
			var at := main.scenario.site
			var from := at + (cs0 - at).normalized() * 18.0
			from.y = cs0.y
			r.global_transform = Transform3D(Basis(Vector3.UP, atan2(from.x - at.x, from.z - at.z)), from)
			r.head.rotation.x = deg_to_rad(-3.0)
			if OS.get_environment("DBG") != "":
				main.conscience.acted.connect(func(a: String, p: Vector3) -> void: printerr("ACT %s at %s" % [a, p]))
				for c in main.get_tree().get_nodes_in_group("ragdolls"):
					var cr: Ragdoll = c
					cr.impacted.connect(func(sg: String, e: float, p: Vector3, _n: Vector3, sp: float) -> void:
						if e > 200: printerr("impact %s %s %.0f J at %s speed %.1f" % [cr.get_meta("role", ""), sg, e, p, sp]))
					cr.hit_taken.connect(func(sg: String, e: float, p: Vector3, _d: Vector3) -> void:
						if e > 200: printerr("hit %s %s %.0f J at %s" % [cr.get_meta("role", ""), sg, e, p]))
			return func(_t: float) -> void:
				r.health = maxf(r.health, 150.0)
				sc.time_left = maxf(sc.time_left, 100.0)
		if scenario == "city_police":
			# Two stars: officers down the street open fire.
			main.conscience.heat.add(2.2)
			var prng := RandomNumberGenerator.new()
			prng.seed = 11
			for i in 3:
				var cop := Police.spawn_officer(main.city, Transform3D(Basis(), cs0 + Vector3(-3 + i * 3, 0, -1 - i * 2)), prng)
				main.get_node("Dispatch").officers.append(cop)
			r.global_transform = Transform3D(Basis(), cs0 + Vector3(0, 0, 9))
			r.head.rotation.x = deg_to_rad(-4.0)
			return func(_t: float) -> void:
				r.health = maxf(r.health, 200.0)
		if scenario == "city_cover":
			# A gunfight down the high street: officers in cover behind the
			# parked cars, one up and firing, the others down.
			main.conscience.heat.add(2.2)
			var prng := RandomNumberGenerator.new()
			prng.seed = 4
			for i in 4:
				var cop := Police.spawn_officer(main.city, Transform3D(Basis(), cs0 + Vector3(-3 + i * 2, 0, -13 - i)), prng)
				main.get_node("Dispatch").officers.append(cop)
			r.global_transform = Transform3D(Basis(), cs0 + Vector3(0, 0, 2))
			r.head.rotation.x = deg_to_rad(-3.0)
			return func(_t: float) -> void:
				r.health = maxf(r.health, 300.0)
		if scenario == "city_lightning":
			# A bolt chaining through a group on the pavement.
			var spot := main.city.nearest_street(r.global_position + Vector3(0, 0, -12))
			var prng := RandomNumberGenerator.new()
			prng.seed = 5
			for i in 4:
				var p := spot + Vector3(-3.0 + i * 2.0, 0.05, prng.randf_range(-1.0, 1.0))
				Civilian.spawn(main.city, Ragdoll.random_civilian(prng), Transform3D(Basis(Vector3.UP, prng.randf() * TAU), p))
			var to := spot - r.global_position
			r.global_position = spot - Vector3(to.x, 0, to.z).normalized() * 9.0 + Vector3.UP * 0.1
			r.rotation.y = atan2(-to.x, -to.z)
			r.head.rotation.x = deg_to_rad(-6.0)
			r.power = "lightning"
			return func(t: float) -> void:
				r.health = r.max_health
				it["primary"] = t > 0.2
		if scenario == "city_frost":
			# People frozen mid-stride on the pavement, frost still pouring.
			var spot := main.city.nearest_street(r.global_position + Vector3(0, 0, -10))
			var prng := RandomNumberGenerator.new()
			prng.seed = 21
			var people: Array = []
			for i in 4:
				var p := spot + Vector3(-2.4 + i * 1.6, 0.05, prng.randf_range(-0.8, 0.8))
				people.append(Civilian.spawn(main.city, Ragdoll.random_civilian(prng), Transform3D(Basis(Vector3.UP, prng.randf() * TAU), p)))
			var to := spot - r.global_position
			r.global_position = spot - Vector3(to.x, 0, to.z).normalized() * 7.0 + Vector3.UP * 0.1
			r.rotation.y = atan2(-to.x, -to.z)
			r.head.rotation.x = deg_to_rad(-8.0)
			r.power = "frost"
			var done := [false]
			return func(t: float) -> void:
				r.health = r.max_health
				it["primary"] = t > 0.05 and t < 1.5
				if t > 0.4 and not done[0]:
					done[0] = true
					for c: Variant in people:
						if is_instance_valid(c):
							IceStatue.make((c as Civilian).ragdoll)
		if scenario == "city_laser":
			# Heat vision cutting across a car toward the pavement.
			var street := main.city.nearest_street(r.global_position + Vector3(0, 0, -14))
			var car := CityChunk.make_car(1)
			car.transform = Transform3D(Basis(Vector3.UP, 1.2), Vector3(street.x + 3.0, 0.05, street.z + 2.0))
			main.city.add_child(car)
			r.power = "laser"
			var to := car.global_position + Vector3.UP * 0.8 - r.camera.global_position
			r.rotation.y = atan2(-to.x, -to.z)
			r.head.rotation.x = atan2(to.y, Vector2(to.x, to.z).length())
			return func(t: float) -> void:
				it["primary"] = t > 0.1
				it["look"] = Vector2(-0.004, 0.0)
				r.health = r.max_health
		if scenario == "city_rival":
			# A rival coming at you down the street, its health across the top.
			if OS.get_environment("PARAGON") != "":
				main.conscience.morality.value = 80.0
			var rd := main.get_node("RivalDirector") as RivalDirector
			var rv := rd.send()
			var spot := main.city.nearest_street(r.global_position + Vector3(0, 0, -22))
			rv.ragdoll.global_position = spot
			rv.ragdoll.home = Transform3D(Basis(Vector3.UP, PI), spot)
			r.head.rotation.x = deg_to_rad(2.0)
			return func(_t: float) -> void:
				r.health = r.max_health
		if scenario == "city_yards":
			# Over a block's back yards: YARD=homes (gardens, alley,
			# allotments/garages/green) or shops (service yards, car park).
			# The nearest such block on the plan without a tall middle block.
			var wantk := "residential" if OS.get_environment("YARD") == "homes" else "downtown"
			var sc0 := Vector2i(floori(cs0.x / CityGen.CHUNK), floori(cs0.z / CityGen.CHUNK))
			var pick := sc0
			var found := false
			for rad in 12:
				for dx in range(-rad, rad + 1):
					for dz in range(-rad, rad + 1):
						if found or maxi(absi(dx), absi(dz)) != rad:
							continue
						var cc6 := sc0 + Vector2i(dx, dz)
						if main.city.gen.kind_at(cc6.x, cc6.y) != wantk:
							continue
						var spec6 := main.city.gen.chunk(cc6.x, cc6.y)
						var tall := false
						for bb: Dictionary in spec6["buildings"]:
							tall = tall or not bb.has("row")
						if not tall:
							pick = cc6
							found = true
			r.set_flying(true)
			var o5 := Vector3(pick.x * CityGen.CHUNK, 0.0, pick.y * CityGen.CHUNK)
			r.global_position = o5 + Vector3(CityGen.CHUNK * 0.5, 30.0, 18.0)
			main.city.build_all_now()
			r.rotation.y = PI
			r.head.rotation.x = deg_to_rad(-42.0)
			var hold5 := r.global_position
			return func(_t: float) -> void:
				r.global_position = hold5
				r.velocity = Vector3.ZERO
		if scenario == "city_inside":
			# Inside the nearest walk-in room of a kind: INSIDE=bar|takeaway|
			# cafe|shop|bookies|launderette|barber|arcade (default bar),
			# standing by the door looking in. OUTSIDE=1: on the pavement
			# looking in through the door.
			var want9 := OS.get_environment("INSIDE") if OS.get_environment("INSIDE") != "" else "bar"
			var best9: Interior = null
			var room9: Dictionary = {}
			var bd9 := INF
			for n9 in main.get_tree().get_nodes_in_group("city_buildings"):
				var cb9 := n9 as CityBuilding
				if cb9.interior == null:
					continue
				for rr9: Dictionary in cb9.interior.rooms:
					var d9 := cb9.global_position.distance_to(City.START)
					if (str(rr9["cat"]) == want9 or str(rr9["type"]) == want9) and d9 < bd9:
						bd9 = d9
						best9 = cb9.interior
						room9 = rr9
			if best9:
				best9.ensure_built()
				var mt9 := (float(room9["a"]) + float(room9["b"])) * 0.5
				var out9 := OS.get_environment("OUTSIDE") != ""
				var stand9 := best9._p(float(room9["door"]), float(room9["f1"]) + (2.5 if out9 else -0.6), 0.2)
				var look9 := best9._p(mt9, float(room9["f0"]) + 0.5, 1.4)
				r.global_position = stand9
				r.look_at_from_position(stand9 + Vector3.UP * 0.0, Vector3(look9.x, stand9.y, look9.z))
				r.head.rotation.x = deg_to_rad(-6.0)
				print("inside: %s (%s) at %s" % [room9["name"], room9["type"], str(stand9)])
				if OS.get_environment("PANIC") != "":
					# PANIC=1: you burst in; they hide (behind the counter, under tables).
					var done9 := [false]
					var it9 := best9
					return func(t: float) -> void:
						if t > 0.6 and not done9[0]:
							done9[0] = true
							for w9: WeakRef in it9._people:
								var rg9 := w9.get_ref() as Ragdoll
								if rg9 and is_instance_valid(rg9):
									for c9 in rg9.get_children():
										if c9 is Civilian:
											(c9 as Civilian).alarm(r.global_position, 0.0)
			else:
				print("inside: none of kind ", want9)
		if scenario == "city_clash":
			# A takedown: E on an open rival, prompts answered after a beat.
			# CLASH=apex holds at the top (the RMB prompt up, the rival
			# upside down); CLASH=impact answers it (the crater, it's down).
			Tuning.set_value("traffic.cars", 0)
			Tuning.set_value("rival.stalk_min_s", 30.0)
			Tuning.set_value("rival.stalk_max_s", 30.0)
			r.global_position = Vector3(City.START.x + 30.0, 0.1, 100.0)
			r.rotation.y = -PI * 0.5
			var rd8 := main.get_node("RivalDirector") as RivalDirector
			rd8.active = Rival.spawn_rival(main.city, r.global_position + Vector3(2.5, 0.05, 0), "paragon")
			var rv8 := rd8.active
			rv8.ragdoll.home = Transform3D(Basis(Vector3.UP, -PI * 0.5), r.global_position + Vector3(2.5, 0.0, 0))
			var cl8 := main.get_node("Clash") as Clash
			var hold_apex := OS.get_environment("CLASH") != "impact"
			var state8 := {"wait": 0, "last": ""}
			var acts8 := {"LMB": "primary", "RMB": "secondary", "SPACE": "jump", "E": "use"}
			return func(t: float) -> void:
				for k8: String in acts8:
					it[acts8[k8]] = false
				if t < 0.0:
					return
				if t > 0.4 and not cl8.active() and int(state8["wait"]) == 0 and rv8.ragdoll.kinematic:
					rv8.open_for(3.0)
					state8["wait"] = 1
					cl8.begin_piledriver(rv8)
					return
				if cl8.prompt_key != "" and cl8.prompt_key != str(state8["last"]):
					state8["last"] = cl8.prompt_key
					state8["wait"] = 1
				if cl8.prompt_key != "":
					state8["wait"] = int(state8["wait"]) + 1
					if int(state8["wait"]) > 14 and not (hold_apex and cl8.prompt_key == "RMB"):
						it[acts8[cl8.prompt_key]] = true
		if scenario == "city_at":
			# Hold a view anywhere: AT="x,y,z,yaw_deg,pitch_deg" (default: on
			# the prom by the pier, looking out along the beach).
			var a := OS.get_environment("AT")
			var v := (a if a != "" else "1032,1.6,512,200,-8").split(",")
			r.set_flying(true)
			r.global_position = Vector3(float(v[0]), float(v[1]), float(v[2]))
			r.rotation.y = deg_to_rad(float(v[3]))
			r.head.rotation.x = deg_to_rad(float(v[4]))
			main.city.build_all_now()
			var hold2 := r.global_position
			return func(_t: float) -> void:
				r.global_position = hold2
				r.velocity = Vector3.ZERO
		if scenario == "city_voxel":
			# Option 3: a terrace punched full of holes from the street
			# (COLLAPSE=1: then its ground floor goes; INSIDE_VIEW=1: stand in a hole).
			main.city.build_all_now()
			var vb_best: CityBuilding = null
			var vbd := INF
			for n4 in main.get_tree().get_nodes_in_group("city_buildings"):
				var cb4 := n4 as CityBuilding
				if cb4.spec.has("front") and cb4.size.y > 9.0 and cb4.global_position.distance_to(City.START) < vbd:
					vbd = cb4.global_position.distance_to(City.START)
					vb_best = cb4
			var fr: Vector3 = vb_best.spec["front"]
			var half4 := (vb_best.size.z if absf(fr.z) > 0.5 else vb_best.size.x) * 0.5
			var wall4 := vb_best.global_position + fr * half4
			var side4 := Vector3(-fr.z, 0, fr.x)
			var eye4 := wall4 + fr * 13.0 + side4 * 4.0 + Vector3.UP * 1.7
			if OS.get_environment("INSIDE_VIEW") != "":
				eye4 = wall4 - fr * 1.5 + Vector3.UP * 5.6
			r.set_flying(true)
			r.global_position = eye4
			var look4 := wall4 + Vector3.UP * vb_best.size.y * 0.45
			if OS.get_environment("INSIDE_VIEW") != "":
				look4 = wall4 - fr * 8.0 + side4 * 6.0 + Vector3.UP * 4.0
			var d4 := look4 - eye4
			r.rotation.y = atan2(-d4.x, -d4.z)
			r.head.rotation.x = atan2(d4.y, Vector2(d4.x, d4.z).length())
			var hold4 := eye4
			var stage := [0]
			return func(t: float) -> void:
				r.global_position = hold4
				r.velocity = Vector3.ZERO
				if t > 0.1 and stage[0] == 0:
					stage[0] = 1
					vb_best.damage(wall4 + Vector3.UP * 2.0, 1.6, -fr * 6.0)
				if stage[0] == 1 and vb_best.chunked and vb_best.chunked.is_done():
					stage[0] = 2
					var rng4 := RandomNumberGenerator.new()
					rng4.seed = 5
					for i in 10:
						var along := rng4.randf_range(-6.0, 6.0)
						vb_best.damage(wall4 + side4 * along + Vector3.UP * rng4.randf_range(1.5, vb_best.size.y - 1.5), rng4.randf_range(0.9, 2.4), -fr * 6.0)
					if OS.get_environment("INSIDE_VIEW") != "":
						vb_best.damage(wall4 + Vector3.UP * 5.6, 2.6, -fr * 6.0)
				if stage[0] == 2 and t > 1.2 and OS.get_environment("COLLAPSE") != "":
					stage[0] = 3
					vb_best.chunked.demolish_ground_floor()
		if scenario == "city_aerial":
			# Over the town centre looking east: the high street, the
			# shopping centre, the offices, the river (data/map/town.json).
			r.set_flying(true)
			r.global_position = City.START + Vector3(-60.0, 140.0, 0.0)
			r.rotation.y = -PI * 0.5
			r.head.rotation.x = deg_to_rad(-32.0)
			var hold := r.global_position
			return func(_t: float) -> void:
				r.global_position = hold
				r.velocity = Vector3.ZERO
		if scenario == "city_mall":
			# In front of the shopping centre (the plan's "M").
			var mc: CityChunk = null
			for cc4: Vector2i in main.city.chunks:
				var ch4 := main.city.chunks[cc4] as CityChunk
				if ch4.spec.get("kind", "") == "mall":
					mc = ch4
					break
			if mc:
				var o4: Vector3 = mc.spec["origin"]
				r.global_position = o4 + Vector3(50.0, 0.2, -12.0)
				r.rotation.y = PI
				r.head.rotation.x = deg_to_rad(12.0)
			return Callable()
		if scenario in ["city_homes", "city_high"]:
			# A street of terraced houses (homes) or a high street (high),
			# standing on the pavement looking along it.
			var want := "residential" if scenario == "city_homes" else "downtown"
			var bestc: CityChunk = null
			for cc2: Vector2i in main.city.chunks:
				var ch3 := main.city.chunks[cc2] as CityChunk
				if ch3.spec.get("kind", "") == want and (bestc == null or (ch3.spec["origin"] as Vector3).distance_to(r.global_position) < (bestc.spec["origin"] as Vector3).distance_to(r.global_position)):
					bestc = ch3
			if bestc:
				var o3: Vector3 = bestc.spec["origin"]
				var eye3 := o3 + Vector3(30.0, 0.2, CityGen.ROAD * 0.5 + 1.0)
				r.global_position = eye3
				r.rotation.y = -PI * 0.5 + 0.35
				r.head.rotation.x = deg_to_rad(4.0)
			return Callable()
		if scenario == "city_life":
			# Street life up close: a pigeon flock on the pavement ahead and a
			# knot of people talking beside it.
			var birds := main.get_tree().get_first_node_in_group("birds") as Birds
			var placed := [false]
			return func(t: float) -> void:
				if placed[0] or t < 0.5 or birds == null:
					return
				var home: Vector3 = birds._flocks[0]["home"]
				if home == Vector3.INF:
					return
				placed[0] = true
				var eye := home + Vector3(7.5, 0, 0.0)
				r.global_position = eye
				r.rotation.y = atan2(-(home - eye).x, -(home - eye).z) - 0.35
				r.head.rotation.x = deg_to_rad(-10.0)
				main.city._spawn_group(home + Vector3(1.0, 0, -3.5), 3)
		if scenario in ["city_rival_tell", "city_rival_leap", "city_rival_grab"]:
			# The fight up close: a haymaker's tell (TELL=<attack> for others),
			# a leap's landing ring, being driven through a building.
			var rd2 := main.get_node("RivalDirector") as RivalDirector
			var what := OS.get_environment("TELL") if OS.get_environment("TELL") != "" else "haymaker"
			var dist := 3.2
			if scenario == "city_rival_leap":
				what = "leap"
				dist = 30.0
			var fwd2 := -r.global_basis.z
			fwd2.y = 0.0
			fwd2 = fwd2.normalized()
			var at2 := r.global_position + fwd2 * dist
			if scenario == "city_rival_grab":
				what = "grab"
				var bb: CityBuilding = null
				for n in main.get_tree().get_nodes_in_group("city_buildings"):
					var cb := n as CityBuilding
					if bb == null or cb.global_position.distance_to(r.global_position) < bb.global_position.distance_to(r.global_position):
						bb = cb
				var away2 := r.global_position - bb.global_position
				away2.y = 0.0
				var p2 := main.city.nearest_street(bb.global_position + away2.normalized() * (maxf(bb.size.x, bb.size.z) * 0.5 + 6.0))
				r.global_position = p2 + Vector3.UP * 0.1
				fwd2 = away2.normalized()
				at2 = p2 + fwd2 * 10.0
				r.rotation.y = atan2(-fwd2.x, -fwd2.z)
			at2.y = r.global_position.y
			rd2.active = Rival.spawn_rival(main.city, at2 + Vector3.UP * 0.05, "paragon" if OS.get_environment("PARAGON") != "" else "carrion")
			rd2.active.ragdoll.home = Transform3D(Basis(Vector3.UP, atan2(-fwd2.x, -fwd2.z)), at2)
			r.head.rotation.x = deg_to_rad(-4.0 if dist < 5.0 else -10.0)
			var rv2 := rd2.active
			var forced := [false]
			return func(t: float) -> void:
				r.health = r.max_health
				if t > 0.3 and not forced[0] and rv2.ragdoll.kinematic:
					forced[0] = true
					rv2.force(what)
		if scenario == "city_ruin":
			# The block you're in, rebuilt as if you'd brought two buildings down
			# on an earlier visit.
			var coord := CityGen.coord_of(r.global_position)
			var old := main.city.chunks[coord] as CityChunk
			main.city.chunks.erase(coord)
			old.free()
			main.city.memory[coord] = {"broken": {}, "ruined": {0: true, 1: true}}
			main.city._build(coord)
			var ch2 := main.city.chunks[coord] as CityChunk
			var bpos: Vector3 = (ch2.spec["buildings"][0] as Dictionary)["pos"]
			var to2 := bpos - r.global_position
			r.global_position = main.city.nearest_street(bpos) + Vector3.UP * 0.1
			to2 = bpos - r.global_position
			r.rotation.y = atan2(-to2.x, -to2.z)
			r.head.rotation.x = deg_to_rad(-6.0)
			return Callable()
		if scenario == "city_hydrant":
			# The nearest hydrant, knocked off, gushing.
			var best: Array = []
			for cc: Vector2i in main.city.chunks:
				var ch1 := main.city.chunks[cc] as CityChunk
				for it1: Dictionary in ch1.spec["props"]:
					if it1["type"] == "hydrant":
						var d1 := (it1["pos"] as Vector3).distance_to(r.global_position)
						if best.is_empty() or d1 < float(best[0]):
							best = [d1, ch1, it1["pos"]]
			if best.is_empty():
				return Callable()
			var hp: Vector3 = best[2]
			r.global_position = hp + Vector3(0, 0.1, 7.0)
			r.rotation.y = 0.0
			r.head.rotation.x = deg_to_rad(12.0)
			((best[1] as CityChunk).get_node("PropBody") as PropBody).smash(hp, 0.5, Vector3(0, 0, -4), 1)
			return Callable()
		if scenario == "city_fire":
			# Two cars on the road ahead: one burning, the other blowing up.
			var street := main.city.nearest_street(r.global_position + Vector3(0, 0, -20))
			var road := Vector3(roundf(street.x / CityGen.CHUNK) * CityGen.CHUNK, 0.05, street.z)
			var first := CityChunk.make_car(0)
			first.transform = Transform3D(Basis(Vector3.UP, 0.3), road + Vector3(-2.0, 0, 0))
			main.city.add_child(first)
			var second := CityChunk.make_car(2)
			second.transform = Transform3D(Basis(Vector3.UP, -0.2), road + Vector3(3.0, 0, -7.0))
			main.city.add_child(second)
			r.global_position = road + Vector3(0, 0.1, 16.0)
			r.rotation.y = 0.0
			r.head.rotation.x = deg_to_rad(4.0)
			var fires := main.get_node("Fires") as Fires
			var done := [false, false]
			return func(t: float) -> void:
				r.health = r.max_health
				if t > 0.05 and not done[0]:
					done[0] = true
					first.freeze = false
					fires.ignite(first)
				if t > float(OS.get_environment("BLOW_AT") if OS.get_environment("BLOW_AT") != "" else "1.6") and not done[1]:
					done[1] = true
					second.freeze = false
					fires.hurt(second, 200.0)
		if scenario == "city_dents":
			# A parked car beaten in (dents and panel off), and the street
			# cratered beside it by a slam (StreetDamage).
			var street2 := main.city.nearest_street(r.global_position + Vector3(0, 0, -14))
			var road2 := Vector3(roundf(street2.x / CityGen.CHUNK) * CityGen.CHUNK, 0.05, street2.z)
			var car := Vehicles.make("saloon", 3)
			car.transform = Transform3D(Basis(Vector3.UP, PI * 0.5 + 0.25), road2 + Vector3(0, 0, 0))
			main.city.add_child(car)
			r.global_position = road2 + Vector3(-0.8, 0.1, 4.2)
			r.rotation.y = deg_to_rad(-8.0)
			r.head.rotation.x = deg_to_rad(-16.0)
			var fires2 := main.get_node("Fires") as Fires
			var sd := main.get_node("StreetDamage") as StreetDamage
			var done2 := [false]
			return func(t: float) -> void:
				if t > 0.1 and not done2[0]:
					done2[0] = true
					var bx := Fires.car_box(car)
					var side := car.global_basis.x  # the -x flank faces the camera
					for k in 5:
						var lz := lerpf(bx.position.z * 0.7, bx.end.z * 0.7, k / 4.0)
						fires2.dent(car, car.global_transform * Vector3(bx.position.x, 0.7 + 0.2 * (k % 2), lz), side, 26.0)
						fires2._dents_left = 9
						car.set_meta("dent_ms", -100000)
					sd.crater(road2 + Vector3(2.6, 0, 3.0), 2.4, 42.0)
		if scenario == "city_sonic":
			# The sound barrier broken over the street ahead: the ring, people
			# knocked flat, glass out. SONIC=paragon: a Paragon II's sonic dash
			# coming at you (shot as it goes).
			var street3 := main.city.nearest_street(r.global_position + Vector3(0, 0, -14))
			var road3 := Vector3(roundf(street3.x / CityGen.CHUNK) * CityGen.CHUNK, 0.05, street3.z)
			r.global_position = road3 + Vector3(0, 0.1, 6.0)
			r.rotation.y = 0.0
			r.head.rotation.x = deg_to_rad(4.0)
			Tuning.set_value("traffic.cars", 0)
			main.city.traffic.clear()
			var rng3 := RandomNumberGenerator.new()
			rng3.seed = 3
			for k3 in 7:
				var p3 := road3 + Vector3(rng3.randf_range(-3.5, 3.5), 0.05, -14.0 - rng3.randf_range(0.0, 10.0))
				Civilian.spawn(main.city, Ragdoll.random_civilian(rng3), Transform3D(Basis(Vector3.UP, rng3.randf() * TAU), p3))
			var sb3 := main.get_node("SonicBoom") as SonicBoom
			var para3 := OS.get_environment("SONIC") == "paragon"
			var rv3: Rival = null
			if para3:
				rv3 = Rival.spawn_rival(main.city, road3 + Vector3(0, 0.05, -26.0), "paragon", 1)
				(main.get_node("RivalDirector") as RivalDirector).active = rv3
			var done3 := [false]
			return func(t: float) -> void:
				if t > 0.3 and not done3[0]:
					done3[0] = true
					if para3:
						rv3.force("sonic")
					else:
						sb3.boom(road3 + Vector3(0, 3.0, -16.0), Vector3.FORWARD, null)
		if scenario == "city_heli":
			# The helicopter overhead, searchlight on you.
			main.conscience.heat.add(4.0)
			Helicopter.spawn(main.city, r.global_position + Vector3(8, 26, -34))
			r.head.rotation.x = deg_to_rad(28.0)
			return func(_t: float) -> void:
				r.health = r.max_health
		if scenario == "city_beam":
			# The ship's beam on a pavement full of people, a car in it too.
			var spot := main.city.nearest_street(r.global_position + Vector3(0, 0, -25))
			var prng := RandomNumberGenerator.new()
			prng.seed = 5
			for i in 6:
				var p := spot + Vector3(prng.randf_range(-2.5, 2.5), 0.05, prng.randf_range(-2.5, 2.5))
				Civilian.spawn(main.city, Ragdoll.random_civilian(prng), Transform3D(Basis(Vector3.UP, prng.randf() * TAU), p))
			var to := spot - r.global_position
			r.global_position = spot - Vector3(to.x, 0, to.z).normalized() * 16.0 + Vector3.UP * 0.1
			r.rotation.y = atan2(-to.x, -to.z)
			r.head.rotation.x = deg_to_rad(-5.5)
			r.power = "beam"
			return func(t: float) -> void:
				it["primary"] = t > 0.2
				r.health = r.max_health
		if scenario == "city_fell":
			# A street tree knocked down, mid-fall, a bench thrown beside it.
			var best: Array = []
			for cc: Vector2i in main.city.chunks:
				var ch0 := main.city.chunks[cc] as CityChunk
				var trees0: Array = ch0.spec["trees"]
				for i0 in trees0.size():
					var tp: Vector3 = trees0[i0]["pos"]
					var d0 := Vector2(tp.x - r.global_position.x, tp.z - r.global_position.z).length()
					if d0 > 8.0 and (best.is_empty() or d0 < float(best[0])):
						best = [d0, ch0, tp]
			if best.is_empty():
				return Callable()
			var tpos: Vector3 = best[2]
			var to0 := tpos - r.global_position
			r.global_position = tpos - to0.normalized() * 9.0 + Vector3.UP * 0.1
			r.rotation.y = atan2(-to0.x, -to0.z)
			r.head.rotation.x = deg_to_rad(8.0)
			var side := to0.normalized().cross(Vector3.UP)
			var fell := [false]
			return func(t: float) -> void:
				if t > 0.05 and not fell[0]:
					fell[0] = true
					((best[1] as CityChunk).get_node("PropBody") as PropBody).smash(tpos + Vector3.UP, 0.5, side * 5.0, 1)
		if scenario == "city_cruiser":
			# A cruiser parked across the street ahead, lights going, two officers out.
			main.conscience.heat.add(2.0)
			var tr := main.city.traffic
			var street := main.city.nearest_street(r.global_position + Vector3(0, 0, -14))
			var road := Vector3(roundf(street.x / CityGen.CHUNK) * CityGen.CHUNK, 0.0, street.z)
			var truck := OS.get_environment("TRUCK") != ""
			if truck:
				main.conscience.heat.add(3.0)
			var c := tr._add(road + Vector3(-3.5, 0.02, 0), Vector3(0, 0, -1), road.x, Traffic.make_truck() if truck else Traffic.make_cruiser())
			c.goal = road
			c.arrived = true
			c.body.add_to_group("siren_car")
			(main.get_node("Dispatch") as Dispatch)._unload(c.body)
			r.global_position = road + Vector3(-1.0, 0.1, 13.0)
			r.rotation.y = 0.0
			r.head.rotation.x = deg_to_rad(-6.0)
			return func(_t: float) -> void:
				r.health = r.max_health
		if scenario == "city_specimen" or scenario == "city_descend":
			return _assignment_shot(scenario, main, r, it)
		return Callable()
	if scenario == "dying":
		# Four people lose a leg or an arm and go down, struggling.
		var pad15 := (main.world as TestRange).get_node("GorePad") as GorePad
		var c15 := TestRange.GORE_PAD + Vector3(0, 0.1, -3)
		var ppl15: Array[Ragdoll] = []
		for i in 4:
			ppl15.append(pad15.spawn_person(Transform3D(Basis(Vector3.UP, PI), c15 + Vector3(-2.4 + i * 1.6, 0, 0))))
		r.global_position = c15 + Vector3(0, 0, 5.0)
		r.head.rotation.x = deg_to_rad(-22.0)
		var segs15 := ["thigh_l", "upperarm_r", "shin_r", "forearm_l"]
		var done15 := [false]
		return func(t: float) -> void:
			if t > 0.4 and not done15[0]:
				done15[0] = true
				for i in ppl15.size():
					var p := ppl15[i]
					Conscience.blame(p)
					p.take_hit(segs15[i], 6000.0, true, p.segment_position(segs15[i]), Vector3(0.3, 0.1, -1).normalized(), Vector3.ZERO)
	if scenario == "gun_hold":
		# An officer and a heavy unit aiming at you from close by (UNIT=swat for one).
		var c14 := TestRange.GORE_PAD + Vector3(0, 0.1, 0)
		var prng := RandomNumberGenerator.new()
		prng.seed = 2
		var side := OS.get_environment("SIDE") != ""
		for i in 2:
			var unit := "swat" if i == 1 else "police"
			var at := c14 + Vector3(-0.9 + i * 1.8, 0, 0)
			var cop := Police.spawn_officer(main.world, Transform3D(Basis(Vector3.UP, 0.0), at), prng, "police", Police.SWAT if unit == "swat" else Police.UNIFORM, unit)
			cop.set("_rest", 99.0)
		r.global_position = c14 + (Vector3(1.8, 0, 1.4) if side else Vector3(0, 0, 2.2))
		r.rotation.y = deg_to_rad(53.0) if side else 0.0
		r.head.rotation.x = deg_to_rad(-12.0)
		return func(_t: float) -> void:
			r.health = r.max_health
	if scenario.begins_with("ship"):
		# Aboard (tools/shot starts ship* shots aboard): from the beam pad, the
		# table and the Eye with the planet through the window beyond.
		var ship := main.voyage.ship
		r.head.rotation.x = deg_to_rad(6.0)
		if scenario == "ship_window":
			r.global_transform = Transform3D(Basis(Vector3.UP, deg_to_rad(20.0)), ship.at(Vector3(3.0, 0.1, -6.5)))
			r.head.rotation.x = deg_to_rad(-8.0)
		elif scenario == "ship_tanks":
			var a: float = Mothership.TANKS[0]
			var c := ship.at(Vector3(sin(a), 0, cos(a)) * (Mothership.TANK_R - 4.0))
			r.global_transform = Transform3D(Basis(Vector3.UP, a + PI), c + Vector3.UP * 0.1)
			r.head.rotation.x = deg_to_rad(4.0)
		elif scenario == "ship_exhibits":
			# The left-hand tanks: dolphin, octopus, the nuke and its panel.
			r.global_transform = Transform3D(Basis(Vector3.UP, deg_to_rad(80.0)), ship.at(Vector3(-2.5, 0.1, -1.0)))
			r.head.rotation.x = deg_to_rad(4.0)
		elif scenario == "ship_decks":
			# DECK=corridor|lab|hold|hangar|reliquary|core (ShipDecks).
			var views := {
				"corridor": [Vector3(0, 0.1, 14.6), 180.0, -2.0], "lab": [Vector3(-3.0, 0.1, 23.2), 60.0, -24.0], "slab": [Vector3(-5.9, 0.1, 24.5), 90.0, -60.0],
				"hold": [Vector3(2.6, 0.1, 25.4), -110.0, -2.0], "hangar": [Vector3(-11.6, 0.1, 33.6), 70.0, -32.0],
				"reliquary": [Vector3(2.8, 0.1, 37.6), -108.0, -6.0], "core": [Vector3(0, 0.1, 48.2), 180.0, -12.0], "door": [Vector3(0, 0.1, 2.5), 180.0, 2.0]}
			var v: Array = views.get(OS.get_environment("DECK"), views["corridor"])
			r.global_transform = Transform3D(Basis(Vector3.UP, deg_to_rad(float(v[1]))), ship.at(v[0]))
			r.head.rotation.x = deg_to_rad(float(v[2]))
		elif scenario == "ship_dog":
			# The right-hand tanks: the person, the dog, the unknown species.
			r.global_transform = Transform3D(Basis(Vector3.UP, deg_to_rad(-80.0)), ship.at(Vector3(2.5, 0.1, -1.0)))
			r.head.rotation.x = deg_to_rad(4.0)
		elif scenario == "ship_nuke":
			# At the panel, 1337 typed in: the long shot, the flash, the card.
			r.global_transform = Transform3D(Basis(), ship.nuke_at() + Vector3.UP * 0.1)
			ship.nuke_pad.open()
			for k in ["1", "3", "3", "7"]:
				ship.nuke_pad.press(k)
		elif scenario == "ship_terminal":
			r.global_transform = Transform3D(Basis(), ship.at(Vector3(0, 0.1, 3.2)))
			main.voyage.terminal.open()
			if OS.get_environment("TREE") != "":
				main.voyage.essence = 900
				main.voyage.augments = {"frame": 2, "hands": 1, "laser": 1, "grasp": 1}
				main.voyage.terminal._refresh_augments()
				main.voyage.terminal._tab(true)
		var said := [false]
		return func(t: float) -> void:
			if scenario == "ship" and t > 0.1 and not said[0]:
				said[0] = true
				var h := main.get_node("Handler") as Handler
				h.speak("intro", "Below us is a world we have weighed. It is overripe.")
	if scenario == "debrief":
		var st := ScenarioState.new("harvest", 777)
		st.corruption_start = 10.0
		for i in st.targets:
			st.note("innocent_kill" if i % 3 else "police_kill")
		main.voyage.debrief.show_result(st, st.essence(), st.essence() + 340)
		return Callable()
	if scenario == "pause":
		r.global_transform = Transform3D(Basis(), City.START)
		main.city.build_all_now()
		main.pause_menu.open()
		if OS.get_environment("SETTINGS") != "":
			for b in main.pause_menu.find_children("*", "Button", true, false):
				if (b as Button).text == "Settings":
					(b as Button).pressed.emit()
		return Callable()
	if scenario.begins_with("power_"):
		# A group on the gore pad and a power held on them (POWER_S seconds).
		var padp := (main.world as TestRange).get_node("GorePad") as GorePad
		var cp := TestRange.GORE_PAD + Vector3(0, 0.1, -5)
		var ppl: Array[Ragdoll] = []
		for i in 6:
			var pr := padp.spawn_person(Transform3D(Basis(Vector3.UP, PI), cp + Vector3(-2.5 + i, 0, (i % 2) * 0.8)))
			pr.set_meta("role", "civilian")
			ppl.append(pr)
		r.global_position = cp + Vector3(0, 0, 6.5)
		r.head.rotation.x = deg_to_rad(-10.0)
		var pw := scenario.substr(6)
		r.power = pw if pw != "time" else "strength"
		var hold := float(OS.get_environment("POWER_S")) if OS.has_environment("POWER_S") else 1.5
		var started := [false]
		return func(t: float) -> void:
			if t < 0.0:
				return
			if pw == "mind" and not started[0] and t > 0.2:
				started[0] = true
				var mc := r.get_node("MindControl") as MindControl
				mc.enthral(ppl[2])
				mc.enthral(ppl[3])
			elif pw == "time" and not started[0] and t > 0.2:
				started[0] = true
				ppl[0].take_hit("head", 9000.0, true, ppl[0].segment_position("head"), Vector3.BACK, Vector3.BACK * 20.0)
				(r.get_node("TimeBend") as TimeBend).toggle()
			it["primary"] = pw != "mind" and pw != "time" and t > 0.2 and t < 0.2 + hold
	if scenario == "tk_lift" or scenario == "tk_squeeze":
		# Telekinesis on the gore pad: lift a group; tk_squeeze then pulls them apart.
		var pad13 := (main.world as TestRange).get_node("GorePad") as GorePad
		var c13 := TestRange.GORE_PAD + Vector3(0, 0.1, -4)
		for i in 4:
			pad13.spawn_person(Transform3D(Basis(Vector3.UP, PI), c13 + Vector3(-1.2 + i * 0.8, 0, (i % 2) * 0.6)))
		r.global_position = c13 + Vector3(0, 0, 9.0)
		r.head.rotation.x = deg_to_rad(-8.0)
		r.power = "telekinesis"
		it["primary"] = false
		it["secondary"] = false
		var squeeze := scenario == "tk_squeeze"
		return func(t: float) -> void:
			if t < 0.0:
				return
			it["secondary"] = t > 0.3
			if t > 0.9:
				r.head.rotation.x = deg_to_rad(4.0)
			it["primary"] = squeeze and t > 1.4 and t < 3.2
	if scenario == "conscience":
		# An innocent killed in front of you; CORRUPTION=<-100..100> sets how it lands.
		main.conscience.morality.value = float(OS.get_environment("CORRUPTION")) if OS.has_environment("CORRUPTION") else 0.0
		main.conscience.heat.add(1.4)
		var pad12 := (main.world as TestRange).get_node("GorePad") as GorePad
		var c12 := TestRange.GORE_PAD + Vector3(0, 0.1, -2)
		var ppl12: Array[Ragdoll] = []
		for i in 5:
			ppl12.append(pad12.spawn_person(Transform3D(Basis(Vector3.UP, PI), c12 + Vector3(-3 + i * 1.5, 0, 0))))
		r.global_position = c12 + Vector3(0, 0, 6.0)
		r.head.rotation.x = deg_to_rad(-10.0)
		var done12 := [false]
		return func(t: float) -> void:
			if t > 0.4 and not done12[0]:
				done12[0] = true
				var v12 := ppl12[2]
				Conscience.blame(v12)
				v12.take_hit("torso_upper", 30000.0, true, v12.segment_position("torso_upper"), Vector3(0, 0.2, -1), Vector3.ZERO)
	if scenario == "panic":
		# A loose crowd; one of them is blown apart and the rest flee.
		var pad11 := (main.world as TestRange).get_node("GorePad") as GorePad
		var c11 := TestRange.GORE_PAD + Vector3(0, 0.1, -2)
		var ppl11: Array[Ragdoll] = []
		for i in 14:
			var a := TAU * i / 14.0
			ppl11.append(pad11.spawn_person(Transform3D(Basis(Vector3.UP, a), c11 + Vector3(cos(a), 0, sin(a)) * (3.0 + (i % 3) * 1.5))))
		r.global_position = c11 + Vector3(0, 0, 11.0)
		r.head.rotation.x = deg_to_rad(-12.0)
		var done11 := [false]
		return func(t: float) -> void:
			if t > 0.8 and not done11[0]:
				done11[0] = true
				var v11 := ppl11[3]
				v11.take_hit("torso_upper", 30000.0, true, v11.segment_position("torso_upper"), Vector3.UP, Vector3.ZERO)
	if scenario == "wall_throw":
		# Grab people and hurl them into the pad's north wall.
		var pad10 := (main.world as TestRange).get_node("GorePad") as GorePad
		var c10 := TestRange.GORE_PAD + Vector3(0, 0.1, -8.0)
		var vics: Array[Ragdoll] = []
		for i in 3:
			vics.append(pad10.spawn_person(Transform3D(Basis(Vector3.UP, PI), c10 + Vector3(-1.2 + i * 1.2, 0, -1.5))))
		r.global_position = c10 + Vector3(0, 0, 0.5)
		var seq := [[0.3, 0], [1.3, 1], [2.3, 2]]
		return func(t: float) -> void:
			if t < 0.0:
				return
			it["secondary"] = false
			for st: Array in seq:
				var t0: float = st[0]
				var who: Ragdoll = vics[int(st[1])]
				if t >= t0 and t < t0 + 0.5:
					var d10 := who.segment_position("torso_upper") - r.camera.global_position
					if t < t0 + 0.15:
						r.rotation.y = atan2(-d10.x, -d10.z)
						r.head.rotation.x = atan2(d10.y, Vector2(d10.x, d10.z).length())
					else:
						r.rotation.y = 0.0
						r.head.rotation.x = deg_to_rad(4.0)
					it["secondary"] = t < t0 + 0.45
			if t > 2.9:
				r.head.rotation.x = deg_to_rad(5.0)
	if scenario == "crowd80":
		# 80 living people in front of you; MERGE=0 draws them unmerged.
		if OS.get_environment("MERGE") == "0":
			Tuning.set_value("body.merge_intact", 0.0)
		var pad9 := (main.world as TestRange).get_node("GorePad") as GorePad
		var c9 := TestRange.GORE_PAD + Vector3(0, 0.1, 0)
		for i in 80:
			var at9 := c9 + Vector3(-9.0 + (i % 10) * 2.0, 0, -10.0 + (i / 10) * 2.0)
			pad9.spawn_person(Transform3D(Basis(Vector3.UP, PI), at9))
		r.global_position = c9 + Vector3(0, 0, 9.0)
		r.head.rotation.x = deg_to_rad(-8.0)
		main.perf.visible = true
		return Callable()
	if scenario == "lineup":
		# Look checks: three cars and four people side by side on the gore
		# pad, at eye level 6 m off (pixel detail on vehicles and clothes).
		var padl := (main.world as TestRange).get_node("GorePad") as GorePad
		var cl := TestRange.GORE_PAD + Vector3(0, 0.1, 0)
		var kinds := ["hatch", "police", "van"]
		for i in 3:
			var car := Vehicles.make(kinds[i], i * 3)
			car.transform = Transform3D(Basis(Vector3.UP, PI * 0.5), cl + Vector3(-5.5 + i * 2.6, 0.05, -3.5))
			main.world.add_child(car)
		for i in 4:
			var who2 := padl.spawn_person(Transform3D(Basis(Vector3.UP, 0.0), cl + Vector3(-2.4 + i * 1.6, 0, 0.5)))
			who2.set_meta("role", "civilian")
		var close := OS.get_environment("CLOSE") != ""
		return func(_t: float) -> void:
			r.global_position = cl + (Vector3(-1.5, 0, 0.0) if close else Vector3(0, 0, 5.5))
			r.velocity = Vector3.ZERO
			r.rotation.y = 0.35 if close else 0.0
			r.head.rotation.x = deg_to_rad(-14.0 if close else -6.0)
	if scenario == "vox_people":
		# Voxel people (VOXEL=1): four in a row; at 0.3 s the first takes a
		# blow to the chest, the second loses a forearm, the third's head
		# bursts, the fourth is left whole. HURT=0 keeps them all whole.
		var padv := (main.world as TestRange).get_node("GorePad") as GorePad
		var cv := TestRange.GORE_PAD + Vector3(0, 0.1, 0)
		var ppl: Array[Ragdoll] = []
		for i in 4:
			ppl.append(padv.spawn_person(Transform3D(Basis(Vector3.UP, PI), cv + Vector3(-2.1 + i * 1.4, 0, 0))))
		var hit := [false]
		return func(t: float) -> void:
			r.global_position = cv + Vector3(0, 0, float(OS.get_environment("DIST")) if OS.get_environment("DIST") != "" else 3.4)
			r.velocity = Vector3.ZERO
			r.head.rotation.x = deg_to_rad(-12.0)
			if t > 0.3 and not hit[0] and OS.get_environment("HURT") != "0":
				hit[0] = true
				var a := ppl[0]
				a.take_hit("torso_upper", 2200.0, false, a.segment_position("torso_upper") + Vector3(0.05, 0.05, 0.12), Vector3.FORWARD, Vector3.FORWARD * 20.0)
				var b := ppl[1]
				b.take_hit("forearm_l", 5000.0, true, b.segment_position("forearm_l"), Vector3.LEFT, Vector3.LEFT * 30.0)
				var c := ppl[2]
				c.take_hit("head", 9000.0, true, c.segment_position("head"), Vector3.FORWARD, Vector3.FORWARD * 40.0)
	if scenario == "baked":
		# Left pair: baked corpses (static meshes). Right pair: live frozen ragdolls.
		var pad8 := (main.world as TestRange).get_node("GorePad") as GorePad
		var c8 := TestRange.GORE_PAD + Vector3(0, 0.1, 0)
		var who: Array[Ragdoll] = []
		for i in 4:
			who.append(pad8.spawn_person(Transform3D(Basis(Vector3.UP, PI), c8 + Vector3(-2.4 + i * 1.6, 0, 0))))
		var keeper := main.get_node("CorpseKeeper") as CorpseKeeper
		var step := [0]
		return func(t: float) -> void:
			r.global_position = c8 + Vector3(0, 0, 3.6)
			r.velocity = Vector3.ZERO
			r.head.rotation.x = deg_to_rad(-28.0)
			if t < 0.0:
				return
			if t > 0.2 and step[0] == 0:
				step[0] = 1
				for p8 in who:
					p8.take_hit("forearm_r", 2500.0, true, p8.segment_position("forearm_r"), Vector3.BACK, Vector3.ZERO)
					p8.kill()
			if t > 4.0 and step[0] == 1:
				step[0] = 2
				for p8 in [who[0], who[1]]:
					p8.settle_now()
					keeper.bake(p8)
	if scenario == "guts":
		# Torn in half at the waist, and a gut-punch: guts hanging and spilling.
		var pad7 := (main.world as TestRange).get_node("GorePad") as GorePad
		var c7 := TestRange.GORE_PAD + Vector3(0, 0.1, 0)
		var g1 := pad7.spawn_person(Transform3D(Basis(Vector3.UP, PI), c7 + Vector3(-0.7, 0, 0)))
		var g2 := pad7.spawn_person(Transform3D(Basis(Vector3.UP, PI), c7 + Vector3(0.7, 0, 0)))
		var acts := [false, false]
		return func(t: float) -> void:
			r.global_position = c7 + Vector3(0, 0, 2.6)
			r.velocity = Vector3.ZERO
			r.head.rotation.x = deg_to_rad(-24.0)
			if t < 0.0:
				return
			if t > 0.3 and not acts[0]:
				acts[0] = true
				g1.sever("torso_upper")
			if t > 0.6 and not acts[1]:
				acts[1] = true
				g2.take_hit("torso_lower", 6000.0, true, g2.segment_position("torso_lower"), Vector3(0, 0, 1), Vector3(0, 0, 40))
	if scenario == "face_burst":
		# A haymaker to a chest at arm's length: the view gets painted.
		var pad6 := (main.world as TestRange).get_node("GorePad") as GorePad
		var c6 := TestRange.GORE_PAD + Vector3(0, 0.1, 0)
		var v6 := pad6.spawn_person(Transform3D(Basis(Vector3.UP, PI), c6))
		r.global_position = c6 + Vector3(0, 0, 1.6)
		return func(t: float) -> void:
			if t < 0.0:
				return
			var d6 := v6.segment_position("torso_upper") - r.camera.global_position if t < 0.3 else Vector3(0, -0.2, -1)
			r.head.rotation.x = atan2(d6.y, Vector2(d6.x, d6.z).length())
			it["primary"] = t > 0.1 and t < 0.8
	if scenario == "rampage":
		# A ring of people; leap up, slam into the middle, then a haymaker.
		var pad5 := (main.world as TestRange).get_node("GorePad") as GorePad
		var c5 := TestRange.GORE_PAD + Vector3(0, 0.1, 0)
		var ring: Array[Ragdoll] = []
		for i in 10:
			var a := TAU * i / 10.0
			var at5 := c5 + Vector3(cos(a), 0, sin(a)) * 3.2
			ring.append(pad5.spawn_person(Transform3D(Basis(Vector3.UP, atan2(c5.x - at5.x, c5.z - at5.z) + PI), at5)))
		r.global_position = c5 + Vector3(0, 0, 2.5)
		return func(t: float) -> void:
			if t < 0.0:
				return
			it["move"] = Vector2.ZERO
			it["crouch"] = false
			it["jump"] = false
			it["primary"] = false
			if t < 0.4:
				it["move"] = Vector2(0, 1)
				r.head.rotation.x = deg_to_rad(-10.0)
			elif t < 1.0:
				it["crouch"] = true
				r.head.rotation.x = deg_to_rad(88.0)
			elif t < 1.05:
				it["jump"] = true
			elif t > 1.6 and t < 1.65:
				it["crouch"] = true
			elif t >= 1.05 and t < 2.4:
				r.head.rotation.x = lerpf(r.head.rotation.x, deg_to_rad(-55.0), 0.06)
			elif t > 2.8 and t < 3.45:
				it["primary"] = true
				r.head.rotation.x = deg_to_rad(-12.0)
	if scenario == "wall_burst":
		# Bodies broken against the pad's north wall: spatter, runs, pools.
		var pad4 := (main.world as TestRange).get_node("GorePad") as GorePad
		var base := TestRange.GORE_PAD + Vector3(0, 0.1, -12.8)
		var ppl: Array[Ragdoll] = []
		for i in 3:
			ppl.append(pad4.spawn_person(Transform3D(Basis(), base + Vector3(-1.6 + i * 1.6, 0, 0))))
		var plan := [[0.3, 0, "torso_upper", 4000.0], [0.8, 1, "head", 12000.0], [1.3, 2, "torso_upper", 30000.0], [1.6, 0, "forearm_r", 2500.0]]
		return func(t: float) -> void:
			r.global_position = base + Vector3(0.3, 0, 4.5)
			r.velocity = Vector3.ZERO
			r.head.rotation.x = deg_to_rad(-6.0)
			if t < 0.0:
				return
			for h: Array in plan:
				if t >= float(h[0]) and h.size() == 4:
					h.append(true)
					var who: Ragdoll = ppl[int(h[1])]
					var dir := Vector3(0, 0.15, -1).normalized()
					if not who.damage.destroyed.has(h[2]):
						who.take_hit(h[2], float(h[3]), true, who.segment_position(h[2]), dir, dir * 220.0)
	if scenario == "burst":
		# Two people: a head blown off, then a chest burst. CAM=x,z offsets the eye.
		var pad3 := (main.world as TestRange).get_node("GorePad") as GorePad
		var at3 := TestRange.GORE_PAD + Vector3(0, 0.1, 0)
		var a := pad3.spawn_person(Transform3D(Basis(), at3 + Vector3(-0.8, 0, 0)))
		var b := pad3.spawn_person(Transform3D(Basis(), at3 + Vector3(0.8, 0, 0)))
		var done := [false, false]
		return func(t: float) -> void:
			r.global_position = at3 + Vector3(0, 0, 3.2)
			r.velocity = Vector3.ZERO
			r.head.rotation.x = deg_to_rad(-14.0)
			if t < 0.0:
				return
			if t >= 0.4 and not done[0]:
				done[0] = true
				a.take_hit("head", 9000.0, true, a.segment_position("head"), Vector3(0.2, 0.2, -1).normalized(), Vector3(0, 20, -60))
			if t >= 1.2 and not done[1]:
				done[1] = true
				b.take_hit("torso_upper", 30000.0, true, b.segment_position("torso_upper"), Vector3(-0.1, 0.1, -1).normalized(), Vector3(0, 60, -400))
			if OS.get_environment("DBG") != "" and int(t * 10) % 5 == 0:
				printerr("cam %s person %s" % [r.camera.global_position, a.segment_position("torso_lower")])
	if scenario == "gore_multi":
		# Like pressing "Tear a limb off" again and again on one body.
		var pad2 := (main.world as TestRange).get_node("GorePad") as GorePad
		var at2 := TestRange.GORE_PAD + Vector3(0, 0.1, 0)
		var p2 := pad2.spawn_person(Transform3D(Basis(), at2))
		r.global_transform = Transform3D(Basis(), at2 + Vector3(0, 0, 3.0))
		var seq := ["forearm_l", "upperarm_l", "thigh_r", "shin_l", "upperarm_r", "head", "thigh_l"]
		var hit_i := [0]
		return func(t: float) -> void:
			r.global_position = at2 + Vector3(1.5, 0, 3.5)
			r.head.rotation.x = deg_to_rad(-30.0)
			if t >= 0.3 + hit_i[0] * 0.35 and hit_i[0] < seq.size():
				var seg: String = seq[hit_i[0]]
				hit_i[0] += 1
				if not p2.damage.severed.has(seg):
					p2.wake()
					var dir := Vector3(0.3, 0.1, -1).normalized()
					p2.take_hit(seg, 5000.0, true, p2.segment_position(seg), dir, dir * 250.0)
	if scenario == "gore":
		var pad := (main.world as TestRange).get_node("GorePad") as GorePad
		var at := TestRange.GORE_PAD + Vector3(0, 0.1, 0)
		var person := pad.spawn_person(Transform3D(Basis(Vector3.UP, 0.0), at))
		r.global_transform = Transform3D(Basis(), at + Vector3(0.4, 0, 2.2))
		r.head.rotation.x = deg_to_rad(-28.0)
		r.set_deferred("global_position", at + Vector3(0.4, 0, 2.2))
		var hits := [[0.4, "forearm_l"], [0.9, "head"], [1.4, "thigh_r"]]
		return func(t: float) -> void:
			for h: Array in hits:
				if t >= float(h[0]) and not person.damage.severed.has(h[1]) and not h.has("done"):
					h.append("done")
					var dir := Vector3(-0.6, 0.1, -1).normalized()
					person.take_hit(h[1], 5000.0, true, person.segment_position(h[1]), dir, dir * 250.0)
	if scenario.begins_with("bench_"):
		r.global_transform = vps["bench"]
		r.head.rotation.x = deg_to_rad(-4.0)
		main.perf.visible = true
		main.bench.spawn(scenario.trim_prefix("bench_"))
		var close := OS.get_environment("CLOSE")
		if close != "":
			var xyz := close.split(",")
			r.global_position = Bench.ORIGIN + Vector3(float(xyz[0]), 0, float(xyz[1]))
			r.rotation.y = deg_to_rad(float(xyz[2]))
			r.head.rotation.x = deg_to_rad(-25.0)
		if OS.get_environment("LOD") == "off":
			main.lod.enabled = false
	return Callable()


## Ship-flow shots in the city (called from the city block).
static func _assignment_shot(scenario: String, main: Main, r: Reaper, it: Dictionary) -> Callable:
	if scenario == "city_specimen":
		# A specimen held by the Reaper while the beam locks on.
		main.scenario.start("specimen", 11)
		var sp := main.scenario.specimen
		var at := r.global_position + Vector3(0, 0, -3.0)
		sp.ragdoll.global_position = at
		sp.ragdoll.home.origin = at
		r.head.rotation.x = deg_to_rad(-14.0)
		var grabbed := [false]
		return func(t: float) -> void:
			if t < 0.0:
				return
			if t > 0.3 and not grabbed[0]:
				grabbed[0] = true
				it["secondary"] = true
				r.power = "strength"
			if not is_instance_valid(sp) or main.scenario.current.state != "running":
				return
	if scenario == "city_descend":
		main.voyage.board(true)
		main.voyage.descend("harvest", 5)
		return Callable()
	return Callable()
