extends TestCase
## The dead past the budget become static scenery in their final pose.


## These cover the realistic skinned body (merged mesh, stills, cut
## visuals), which stays as `body.voxel` 0; voxel people: test_voxel_people.
func before_each() -> void:
	Tuning.set_value("body.voxel", 0)


func after_each() -> void:
	Tuning.reload()


func test_oldest_corpses_bake_past_the_budget() -> void:
	Tuning.reload()
	Tuning.set_value("body.voxel", 0)
	Tuning.set_value("lod.budget.corpse.frozen", 2)
	var w := world()
	var f := StaticBody3D.new()
	var cs := CollisionShape3D.new()
	var box := BoxShape3D.new()
	box.size = Vector3(60, 0.2, 60)
	cs.shape = box
	f.add_child(cs)
	f.position = Vector3(0, -0.1, 0)
	w.add_child(f)
	var keeper := CorpseKeeper.new()
	w.add_child(keeper)
	var dead: Array[Ragdoll] = []
	for i in 5:
		var r := Ragdoll.spawn(w, Ragdoll.DEFAULT_VARIANT, Transform3D(Basis(), Vector3(i * 2.0 - 4.0, 0, 0)))
		dead.append(r)
	await ticks(10)
	dead[0].take_hit("head", 9000.0, true, dead[0].segment_position("head"), Vector3.BACK, Vector3.ZERO)
	for r in dead:
		r.kill()
	for i in 90:
		await ticks(10)
		if keeper.baked_count() >= 3:
			break
	note("baked %d, frozen %d" % [keeper.baked_count(), keeper.frozen_count()])
	check(keeper.baked_count() == 3, "three oldest baked")
	check(keeper.frozen_count() <= 2, "frozen within budget")
	var alive := 0
	for r in dead:
		if is_instance_valid(r):
			alive += 1
	check(alive == 2, "baked ragdolls are freed")
	# The baked corpse still has its shape on the floor and keeps collision.
	var c0 := keeper.get_child(0) as Node3D
	var meshes := 0
	var shapes := 0
	for c in c0.get_children():
		if c is MeshInstance3D:
			meshes += 1
		elif c is StaticBody3D:
			shapes = c.get_child_count()
	check(meshes == 1, "one merged mesh (%d)" % meshes)
	var surf := 0
	for c in c0.get_children():
		if c is MeshInstance3D:
			surf = (c as MeshInstance3D).mesh.get_surface_count()
	note("surfaces %d" % surf)
	check(surf > 3 and surf < 40, "a handful of surfaces, one per material")
	check(shapes >= 14, "collision kept (%d shapes, head burst)" % shapes)
	Tuning.reload()
	Tuning.set_value("body.voxel", 0)


func test_corpses_near_you_stay_real_and_baked_ones_come_back() -> void:
	Tuning.reload()
	Tuning.set_value("body.voxel", 0)
	Tuning.set_value("lod.budget.corpse.frozen", 0)
	var w := world()
	var f := StaticBody3D.new()
	var cs := CollisionShape3D.new()
	var box := BoxShape3D.new()
	box.size = Vector3(200, 0.2, 200)
	cs.shape = box
	f.add_child(cs)
	f.position = Vector3(0, -0.1, 0)
	w.add_child(f)
	var cam := Camera3D.new()
	w.add_child(cam)
	cam.global_position = Vector3(0, 1.7, 5)
	cam.make_current()
	var keeper := CorpseKeeper.new()
	w.add_child(keeper)
	var near_one := Ragdoll.spawn(w, Ragdoll.DEFAULT_VARIANT, Transform3D(Basis(), Vector3(0, 0, 0)))
	var far_one := Ragdoll.spawn(w, Ragdoll.DEFAULT_VARIANT, Transform3D(Basis(), Vector3(0, 0, -60)))
	await ticks(10)
	far_one.take_hit("forearm_r", 2500.0, true, far_one.segment_position("forearm_r"), Vector3.BACK, Vector3.ZERO)
	near_one.kill()
	far_one.kill()
	for i in 60:
		await ticks(10)
		if keeper.baked_count() >= 1 and near_one.frozen:
			break
	await ticks(30)
	check(is_instance_valid(near_one), "the corpse near you is still a real body")
	check(keeper.baked_count() == 1, "only the far one baked (%d)" % keeper.baked_count())
	# Walk over to the baked one: it comes back as a real, hittable body.
	cam.global_position = Vector3(0, 1.7, -55)
	await ticks(30)
	# (The first corpse is now 60 m behind you, so it may bake in turn.)
	var back: Ragdoll
	for r in w.get_children():
		if r is Ragdoll and r != near_one:
			back = r
	check(back != null, "a ragdoll stands in for the baked corpse")
	if back:
		check(not back.is_alive(), "still dead")
		check(back.damage.severed.has("forearm_r"), "keeps its missing forearm")
		check(back.segment_position("torso_lower").distance_to(Vector3(0, 0, -60)) < 2.0, "where it lay")
		back.take_hit("head", 9000.0, true, back.segment_position("head"), Vector3.BACK, Vector3.ZERO)
		await ticks(3)
		check(back.damage.destroyed.has("head"), "and you can keep mutilating it")
	Tuning.reload()
	Tuning.set_value("body.voxel", 0)


func test_near_corpses_draw_as_one_mesh_and_wake_on_touch() -> void:
	Tuning.reload()
	Tuning.set_value("body.voxel", 0)
	var w := world()
	var f := StaticBody3D.new()
	var cs := CollisionShape3D.new()
	var box := BoxShape3D.new()
	box.size = Vector3(60, 0.2, 60)
	cs.shape = box
	f.add_child(cs)
	f.position = Vector3(0, -0.1, 0)
	w.add_child(f)
	var keeper := CorpseKeeper.new()
	w.add_child(keeper)
	var dead: Array[Ragdoll] = []
	for i in 3:
		dead.append(Ragdoll.spawn(w, Ragdoll.CIVILIANS[i], Transform3D(Basis(), Vector3(i * 2.0 - 2.0, 0, 0))))
	await ticks(10)
	dead[0].take_hit("upperarm_l", 6000.0, true, dead[0].segment_position("upperarm_l"), Vector3.LEFT, Vector3.ZERO)
	for r in dead:
		r.kill()
	for i in 90:
		await ticks(10)
		var n := 0
		for r in dead:
			if r.still_view:
				n += 1
		if n == 3:
			break
	var shown := 0
	for r in dead:
		check(r.still_view != null, "%s settled into one mesh" % r.variant)
		for v in r.visuals:
			if (v["node"] as Node3D).visible:
				shown += 1
	check(shown == 0, "the skinned pieces are hidden (%d shown)" % shown)
	if dead[0].still_view:
		note("still mesh surfaces %d" % dead[0].still_view.mesh.get_surface_count())
	# Mutilate one: the real body is back and takes the cut.
	var r0 := dead[0]
	r0.take_hit("thigh_r", 9000.0, true, r0.segment_position("thigh_r"), Vector3.RIGHT, Vector3.ZERO)
	await ticks(2)
	check(r0.still_view == null, "touched: back to the real pieces")
	check(r0.damage.severed.has("thigh_r") or r0.damage.destroyed.has("thigh_r"), "and it takes the cut")
