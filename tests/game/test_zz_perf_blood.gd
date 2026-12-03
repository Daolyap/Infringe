extends TestCase
## Cost of blood in flight (CPU, GDScript): 2,000 drops. Cloud numbers are
## only for before/after comparison.


func test_drop_update_cost() -> void:
	var w := world()
	var f := StaticBody3D.new()
	var cs := CollisionShape3D.new()
	var box := BoxShape3D.new()
	box.size = Vector3(100, 0.2, 100)
	cs.shape = box
	f.add_child(cs)
	f.position = Vector3(0, -0.1, 0)
	w.add_child(f)
	var blood := BloodSystem.new()
	w.add_child(blood)
	await ticks(2)
	blood.spray(Vector3(0, 6, 0), Vector3.UP, 2000, 1.0, 3.0, 1.2, 0.003, 0.01)
	var t0 := Time.get_ticks_usec()
	for i in 30:
		blood.call("_update_drops", 1.0 / 60.0)
	var per := (Time.get_ticks_usec() - t0) / 30.0 / 1000.0
	note("%.2f ms per tick for %d drops" % [per, blood.drops.size()])
	check(blood.drops.size() > 1600, "drops still in flight")
