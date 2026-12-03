extends TestCase
## The badly hurt don't just stand or drop dead: they go down, writhe and
## crawl, cry out, and bleed out; a death you caused that way is still yours.


func test_leg_off_goes_down_writhes_crawls_and_bleeds_out() -> void:
	Tuning.reload()
	Tuning.set_value("body.bleed_min_s", 6.0)
	Tuning.set_value("body.bleed_max_s", 6.0)
	var w := world()
	var f := StaticBody3D.new()
	var cs := CollisionShape3D.new()
	var box := BoxShape3D.new()
	box.size = Vector3(80, 0.2, 80)
	cs.shape = box
	f.add_child(cs)
	f.position = Vector3(0, -0.1, 0)
	w.add_child(f)
	var con := Conscience.new()
	w.add_child(con)
	var c := Civilian.spawn(w, Ragdoll.CIVILIANS[0], Transform3D.IDENTITY)
	await ticks(20)
	var r := c.ragdoll
	Conscience.blame(r)
	r.take_hit("thigh_l", 7000.0, true, r.segment_position("thigh_l"), Vector3.LEFT, Vector3.ZERO)
	await ticks(20)
	check(r.damage.severed.has("thigh_l") or r.damage.destroyed.has("thigh_l"), "leg off")
	note("alive %s dying %s total %.0f lethal %.0f severed %s" % [r.is_alive(), r.dying, r.damage.total, r.damage.lethal(), str(r.damage.severed.keys())])
	check(r.is_alive() and r.dying, "alive but dying")
	r.crawl_from = Vector3(0, 0, 5)
	var p0 := r.segment_position("torso_upper")
	var moved := 0.0
	var last := {}
	for i in 120:
		await ticks(1)
		for seg in ["forearm_r", "shin_r", "head"]:
			var p := r.segment_position(seg)
			if last.has(seg):
				moved += p.distance_to(last[seg])
			last[seg] = p
	note("limb travel %.1f m in 2 s; chest moved %.2f m" % [moved, r.segment_position("torso_upper").distance_to(p0)])
	check(moved > 1.0, "writhing, not lying still")
	check(r.segment_position("head").y < 1.0, "down on the floor")
	check(c.state == "dying", "no more walking AI")
	await ticks(60 * 6)
	check(not r.is_alive(), "bled out")
	check(con.morality.value > 0.0, "and it counts against you (%.1f)" % con.morality.value)
	Tuning.reload()
