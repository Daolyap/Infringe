extends TestCase
## Street furniture and trees break: a blow tears them loose as rigid
## bodies (trees topple), the block rebuilds without them; a grab rips one out.


func _main() -> Main:
	Tuning.reload()
	Profile.enabled = false
	var main: Main = load("res://scenes/main.tscn").instantiate()
	world().add_child(main)
	await ticks(3)
	main.player.intent_source = func() -> Dictionary: return {}
	main.player.global_position = City.START
	main.city.build_all_now()
	await ticks(3)
	return main


## The nearest block with a tree; returns [chunk, key, item].
func _find(main: Main, want_tree: bool) -> Array:
	for c: Vector2i in main.city.chunks:
		var ch := main.city.chunks[c] as CityChunk
		var list: Array = ch.spec["trees"] if want_tree else ch.spec["props"]
		for i in list.size():
			var it: Dictionary = list[i]
			var key := ("t%d" if want_tree else "p%d") % i
			if StreetProps.MASS.has(StreetProps.type_of(key, it)):
				return [ch, key, it]
	return []


func test_a_blow_fells_a_tree() -> void:
	var main := await _main()
	var f := _find(main, true)
	check(not f.is_empty(), "a tree to fell")
	if f.is_empty():
		return
	var ch: CityChunk = f[0]
	var pos: Vector3 = f[2]["pos"]
	var body := ch.get_node("PropBody") as PropBody
	var shapes := body.get_child_count()
	# Push it toward the nearest road (a kerbside tree on a narrow British
	# pavement pushed the other way just leans on the shopfront).
	var lx := fposmod(pos.x, CityGen.CHUNK)
	var lz := fposmod(pos.z, CityGen.CHUNK)
	var dx := lx if lx < CityGen.CHUNK * 0.5 else lx - CityGen.CHUNK
	var dz := lz if lz < CityGen.CHUNK * 0.5 else lz - CityGen.CHUNK
	var push := Vector3(-signf(dx) * 6.0, 0, 0) if absf(dx) < absf(dz) else Vector3(0, 0, -signf(dz) * 6.0)
	var n := body.smash(pos + Vector3.UP, 0.5, push, 1)
	check(n == 1, "one thing broke")
	var deb := body.last_debris
	check(deb != null and deb.mass >= 100.0, "a heavy loose tree")
	await ticks(3)
	var nb := ch.get_node("PropBody") as PropBody
	check(nb != body and nb.get_child_count() < shapes, "the block's colliders rebuilt without it (%d -> %d)" % [shapes, nb.get_child_count()])
	check((ch.spec["broken"] as Dictionary).has(f[1]), "remembered as broken")
	var top0 := Vector3.UP
	await ticks(90)
	var tilt := rad_to_deg(top0.angle_to(deb.global_transform.basis.y))
	check(tilt > 30.0, "it toppled (%.0f deg)" % tilt)


func test_grab_rips_out_a_prop() -> void:
	var main := await _main()
	var f := _find(main, false)
	check(not f.is_empty(), "a prop")
	if f.is_empty():
		return
	var ch: CityChunk = f[0]
	var body := ch.get_node("PropBody") as PropBody
	var torn := body.rip(f[2]["pos"])
	check(torn != null and torn is RigidBody3D, "ripped out: %s" % (torn.name if torn else "nothing"))


func test_broken_hydrant_gushes() -> void:
	var main := await _main()
	for c: Vector2i in main.city.chunks:
		var ch := main.city.chunks[c] as CityChunk
		var props: Array = ch.spec["props"]
		for i in props.size():
			if props[i]["type"] == "hydrant":
				(ch.get_node("PropBody") as PropBody).smash(props[i]["pos"], 0.5, Vector3.ZERO, 1)
				await ticks(2)
				check(ch.find_children("*", "WaterJet", false, false).size() > 0, "water gushes from the stump")
				return
	note("no hydrant in these blocks")


## Option 3: a hard blow breaks a prop into pieces made of blocks, each a
## loose body with a mesh, instead of knocking it loose whole.
func test_a_hard_blow_shatters_a_prop_into_blocks() -> void:
	var main := await _main()
	var f := _find(main, false)
	check(not f.is_empty(), "a prop")
	if f.is_empty():
		return
	var ch: CityChunk = f[0]
	var body := ch.get_node("PropBody") as PropBody
	var before := get_tree().get_nodes_in_group("blocks").size()
	var n := body.smash(f[2]["pos"] + Vector3.UP * 0.5, 0.5, Vector3(Tuning.number("props.shatter_push", 7.0) + 1.0, 0, 0), 1)
	check(n == 1, "it broke")
	await ticks(2)
	var pieces := get_tree().get_nodes_in_group("blocks").size() - before
	check(pieces >= 2 and pieces <= 4, "in %d pieces of blocks" % pieces)
	var any_mesh := false
	for b in get_tree().get_nodes_in_group("blocks"):
		var mi := (b as Node).get_child(0) as MeshInstance3D
		if mi and mi.mesh and mi.mesh.get_surface_count() > 0:
			any_mesh = true
	check(any_mesh, "the pieces have block meshes")
