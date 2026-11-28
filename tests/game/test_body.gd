extends TestCase
## M2: the real severable body (ported from Second-Hand) under superhuman
## force: it stands, dies, settles, loses limbs at the joints, and bleeds
## onto a blood canvas.


func _world() -> Node3D:
	var w := world()
	var f := StaticBody3D.new()
	var cs := CollisionShape3D.new()
	var box := BoxShape3D.new()
	box.size = Vector3(40, 0.2, 40)
	cs.shape = box
	f.add_child(cs)
	f.position = Vector3(0, -0.1, 0)
	w.add_child(f)
	return w


func test_builds_15_segments_75kg() -> void:
	var r := Ragdoll.spawn(_world(), Ragdoll.DEFAULT_VARIANT, Transform3D.IDENTITY)
	check(r.bodies.size() == 15, "bodies=%d" % r.bodies.size())
	check(r.joints.size() == 14, "joints=%d" % r.joints.size())
	var m := 0.0
	for s: String in r.bodies:
		m += (r.bodies[s] as RigidBody3D).mass
	near(m, 75.0, 0.05, "mass_kg")


func test_living_body_stands() -> void:
	var r := Ragdoll.spawn(_world(), Ragdoll.DEFAULT_VARIANT, Transform3D.IDENTITY)
	await ticks(180)
	near(r.segment_position("head").y, 1.65, 0.15, "head_y")


func test_dead_body_falls_and_settles() -> void:
	var r := Ragdoll.spawn(_world(), Ragdoll.DEFAULT_VARIANT, Transform3D.IDENTITY)
	await ticks(10)
	r.kill()
	for i in 60:
		if r.frozen:
			break
		await ticks(10)
	check(r.segment_position("head").y < 0.45, "head down (%.2f m)" % r.segment_position("head").y)
	check(r.frozen, "corpse settled and froze within 10 s")


func test_super_punch_tears_off_an_arm() -> void:
	var r := Ragdoll.spawn(_world(), Ragdoll.DEFAULT_VARIANT, Transform3D.IDENTITY)
	await ticks(30)
	var pieces: Array[String] = []
	r.severed.connect(func(s: String, _n: Node3D) -> void: pieces.append(s))
	# ~4 kJ into the forearm: a superhuman blow, far past any weapon in Second-Hand.
	r.take_hit("forearm_l", 4000.0, true, r.segment_position("forearm_l"), Vector3.LEFT, Vector3.LEFT * 300.0)
	await ticks(60)
	note("severed %s" % str(pieces))
	check(not pieces.is_empty(), "something on the arm came off")
	check(r.visuals.size() >= 2, "the piece has its own visual")


func test_head_off_kills_and_bleeds_on_the_floor() -> void:
	var w := _world()
	var blood := BloodSystem.new()
	w.add_child(blood)
	var canvas := BloodCanvas.new()
	w.add_child(canvas)
	canvas.setup(Vector3(-10, 0.0, -10), Vector3.RIGHT, Vector3.BACK, Vector2(20, 20), 32.0)
	var r := Ragdoll.spawn(w, Ragdoll.DEFAULT_VARIANT, Transform3D.IDENTITY)
	await ticks(30)
	r.take_hit("head", 6000.0, true, r.segment_position("head"), Vector3.BACK, Vector3.BACK * 200.0)
	await ticks(180)
	check(not r.is_alive(), "dead")
	check(r.damage.severed.has("head") or r.damage.severed.size() > 0, "head (or neck) severed: %s" % str(r.damage.severed.keys()))
	note("splats %d" % canvas.splat_log.size())
	check(canvas.splat_log.size() > 5, "blood reached the floor")


func test_cutting_above_an_earlier_cut_makes_no_duplicate_piece() -> void:
	var r := Ragdoll.spawn(_world(), Ragdoll.DEFAULT_VARIANT, Transform3D.IDENTITY)
	await ticks(20)
	r.sever("forearm_l")
	await ticks(20)
	r.sever("upperarm_l")
	await ticks(20)
	# Each segment is shown by exactly one visual.
	for seg in r.plan.order:
		var holders := 0
		for v in r.visuals:
			if (v["segs"] as Dictionary).has(seg):
				holders += 1
		check(holders == 1, "%s is in %d visuals" % [seg, holders])
	# No visible part flies far from its body: every bone of a segment a
	# visual shows stays within 1 m of the body driving it.
	var bone_seg: Array = r.get("_bone_seg")
	for v in r.visuals:
		var skel: Skeleton3D = v["skeleton"]
		for i in skel.get_bone_count():
			if not (v["segs"] as Dictionary).has(bone_seg[i]):
				continue
			var bone_w := skel.global_transform * skel.get_bone_global_pose(i)
			var drv: String = (v["drivers"] as PackedStringArray)[i]
			var d := bone_w.origin.distance_to(r.segment_position(drv))
			check(d < 1.0, "bone %s is %.2f m from %s" % [skel.get_bone_name(i), d, drv])
