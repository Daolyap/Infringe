extends TestCase
## Every modern civilian body type builds, stands, cuts, bursts and merges.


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


func test_every_civilian_works() -> void:
	for v: String in Ragdoll.CIVILIANS:
		var w := _world()
		var r := Ragdoll.spawn(w, v, Transform3D.IDENTITY)
		check(r.bodies.size() == 15, "%s: 15 segments (%d)" % [v, r.bodies.size()])
		check(r.is_merged(), "%s: merged while intact" % v)
		await ticks(90)
		var head_y := r.segment_position("head").y
		check(head_y > 1.35 and head_y < 1.95, "%s: stands (head %.2f m)" % [v, head_y])
		r.take_hit("forearm_l", 2500.0, true, r.segment_position("forearm_l"), Vector3.LEFT, Vector3.ZERO)
		r.take_hit("head", 12000.0, true, r.segment_position("head"), Vector3.BACK, Vector3.ZERO)
		await ticks(5)
		check(not r.damage.severed.is_empty(), "%s: cuts" % v)
		check(r.damage.destroyed.has("head"), "%s: bursts" % v)
		check(not r.is_alive(), "%s: dies" % v)
		var m := 0.0
		for s: String in r.bodies:
			m += (r.bodies[s] as RigidBody3D).mass
		note("%s %.0f kg head %.2f" % [v, m, head_y])
		w.queue_free()
		await ticks(2)
