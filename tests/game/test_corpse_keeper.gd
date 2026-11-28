extends TestCase
## The dead past the budget become static scenery in their final pose.


func test_oldest_corpses_bake_past_the_budget() -> void:
	Tuning.reload()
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
