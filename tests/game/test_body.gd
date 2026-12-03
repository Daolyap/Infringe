extends TestCase
## M2: the real severable body (ported from Second-Hand) under superhuman
## force: it stands, dies, settles, loses limbs at the joints, and bleeds
## onto a blood canvas.


## These cover the realistic skinned body (merged mesh, stills, cut
## visuals), which stays as `body.voxel` 0; voxel people: test_voxel_people.
func before_each() -> void:
	Tuning.set_value("body.voxel", 0)


func after_each() -> void:
	Tuning.reload()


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
	# ~2.5 kJ into the forearm: past its sever threshold, below its burst (~3.7 kJ).
	r.take_hit("forearm_l", 2500.0, true, r.segment_position("forearm_l"), Vector3.LEFT, Vector3.LEFT * 300.0)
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
	r.kill()  # about cut visuals: a living one would be dying and writhing (thrashing limbs)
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
			if skel.get_bone_name(i) == "Root":
				continue  # the armature root sits at the feet, ~1 m below the pelvis that drives it: not a visible part
			var bone_w := skel.global_transform * skel.get_bone_global_pose(i)
			var drv: String = (v["drivers"] as PackedStringArray)[i]
			var d := bone_w.origin.distance_to(r.segment_position(drv))
			check(d < 1.0, "bone %s is %.2f m from %s (dying %s, v %.1f)" % [skel.get_bone_name(i), d, drv, r.dying, (r.bodies[drv] as RigidBody3D).linear_velocity.length()])


func test_overwhelming_blow_bursts_the_head() -> void:
	var w := _world()
	var blood := BloodSystem.new()
	w.add_child(blood)
	var r := Ragdoll.spawn(w, Ragdoll.DEFAULT_VARIANT, Transform3D.IDENTITY)
	await ticks(20)
	var got := []
	r.burst.connect(func(s: String, _p: Vector3, _d: Vector3, _e: float) -> void: got.append(s))
	r.take_hit("head", 9000.0, true, r.segment_position("head"), Vector3.BACK, Vector3.BACK * 100.0)
	await ticks(5)
	check(got == ["head"], "head burst (%s)" % str(got))
	check(not r.is_alive(), "dead")
	check(r.damage.destroyed.has("head"), "head destroyed")
	note("drops in flight %d" % blood.drops.size())
	check(blood.drops.size() > 60, "a burst of blood")
	for v in r.visuals:
		for mi: MeshInstance3D in v["meshes"]:
			if String(mi.name).begins_with("head_") and mi.visible:
				check(false, "head mesh still visible: %s" % mi.name)
	var neck_cap := false
	for v in r.visuals:
		for mi: MeshInstance3D in v["meshes"]:
			if String(mi.name) == "torso_upper_cap_head" and mi.visible:
				neck_cap = true
	check(neck_cap, "torn neck stump shows")


func test_chest_burst_throws_off_head_and_arms() -> void:
	var r := Ragdoll.spawn(_world(), Ragdoll.DEFAULT_VARIANT, Transform3D.IDENTITY)
	await ticks(20)
	r.take_hit("torso_upper", 30000.0, true, r.segment_position("torso_upper"), Vector3.BACK, Vector3.BACK * 300.0)
	await ticks(30)
	check(r.damage.destroyed.has("torso_upper"), "chest destroyed")
	for s in ["head", "upperarm_l", "upperarm_r"]:
		check(not r.joints.has(s), "%s came off" % s)
	var holders := {}
	for v in r.visuals:
		for s: String in v["segs"]:
			holders[s] = holders.get(s, 0) + 1
	for s: String in holders:
		check(holders[s] == 1, "%s shown once" % s)


func test_ordinary_hits_never_burst() -> void:
	var r := Ragdoll.spawn(_world(), Ragdoll.DEFAULT_VARIANT, Transform3D.IDENTITY)
	await ticks(20)
	for i in 6:
		r.take_hit("thigh_l", 600.0, true, r.segment_position("thigh_l"), Vector3.BACK, Vector3.ZERO)
	await ticks(5)
	check(r.damage.destroyed.is_empty(), "many smaller hits cut, they don't burst")


func test_corpse_pools_blood_on_a_raised_floor() -> void:
	var w := _world()
	var blood := BloodSystem.new()
	w.add_child(blood)
	# A slab whose top is 0.1 m up, like the gore pad (pools used to assume y = 0).
	var slab := StaticBody3D.new()
	var cs := CollisionShape3D.new()
	var box := BoxShape3D.new()
	box.size = Vector3(10, 0.1, 10)
	cs.shape = box
	slab.add_child(cs)
	slab.position = Vector3(0, 0.05, 0)
	w.add_child(slab)
	var canvas := BloodCanvas.new()
	w.add_child(canvas)
	canvas.setup(Vector3(-5, 0.1, -5), Vector3.RIGHT, Vector3.BACK, Vector2(10, 10), 16.0)
	var r := Ragdoll.spawn(w, Ragdoll.DEFAULT_VARIANT, Transform3D(Basis(), Vector3(0, 0.1, 0)))
	await ticks(10)
	r.kill()
	await ticks(600)
	var big := 0
	for sp: Array in canvas.splat_log:
		if float(sp[2]) / canvas.px_per_m > 0.3:
			big += 1
	note("splats %d, pool-sized %d" % [canvas.splat_log.size(), big])
	check(big > 3, "a pool spreads under the corpse")


func test_intact_body_draws_as_one_mesh_and_splits_on_a_cut() -> void:
	var r := Ragdoll.spawn(_world(), Ragdoll.DEFAULT_VARIANT, Transform3D.IDENTITY)
	await ticks(5)
	check(r.is_merged(), "intact body is merged")
	var shown := 0
	for mi: MeshInstance3D in r.visuals[0]["meshes"]:
		if mi.visible:
			shown += 1
	check(shown == 0, "pieces hidden while merged (%d shown)" % shown)
	var m: MeshInstance3D = r.visuals[0]["merged"]
	note("merged surfaces %d" % m.mesh.get_surface_count())
	check(m.mesh.get_surface_count() <= 12, "a handful of surfaces")
	r.take_hit("forearm_l", 2500.0, true, r.segment_position("forearm_l"), Vector3.LEFT, Vector3.ZERO)
	await ticks(2)
	check(not r.is_merged(), "split back on the cut")
	var after := 0
	for mi: MeshInstance3D in r.visuals[0]["meshes"]:
		if mi.visible:
			after += 1
	check(after > 20, "pieces shown again (%d)" % after)


func test_gibs_never_rest_in_mid_air() -> void:
	var w := _world()
	var lod := PhysicsLod.new()
	w.add_child(lod)
	var gibs := Gibs.new()
	w.add_child(gibs)
	# Thrown straight up: slow at the top of the arc, but must not stop there.
	for i in 20:
		gibs.spawn("meat", Vector3(i * 0.2, 1.0, 0), Vector3(0, 30.0, 0))
	for i in 600:
		await ticks(1)
	var stuck := 0
	for c in gibs.get_children():
		if c is RigidBody3D and (c as RigidBody3D).global_position.y > 1.0:
			stuck += 1
	check(stuck == 0, "%d gibs left above the ground" % stuck)
	check(gibs.live.is_empty(), "all came to rest (%d still live)" % gibs.live.size())
	gibs.clear()
	await ticks(2)
	check(lod.batcher.count() == 0, "clear removes resting gibs too")


func test_torn_off_parts_never_freeze_in_the_air() -> void:
	var r := Ragdoll.spawn(_world(), Ragdoll.DEFAULT_VARIANT, Transform3D.IDENTITY)
	await ticks(10)
	r.kill()
	await ticks(60)
	# The body lies still; then an arm is torn off and thrown high.
	var piece := r.sever("upperarm_l")
	(r.bodies["upperarm_l"] as RigidBody3D).linear_velocity = Vector3(0, 14, 0)
	(r.bodies["forearm_l"] as RigidBody3D).linear_velocity = Vector3(0, 14, 0)
	(r.bodies["hand_l"] as RigidBody3D).linear_velocity = Vector3(0, 14, 0)
	var froze_high := false
	for i in 600:
		await ticks(1)
		if r.frozen and r.segment_position("upperarm_l").y > 0.6:
			froze_high = true
			break
	check(not froze_high, "froze while the arm was in the air (%.2f m)" % r.segment_position("upperarm_l").y)
	check(r.segment_position("upperarm_l").y < 0.6, "the arm came down")
