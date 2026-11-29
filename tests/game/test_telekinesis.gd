extends TestCase
## Telekinesis: lift a group, fling them, squeeze people apart, push.


func _setup() -> Array:
	Tuning.reload()
	InputSetup.ensure()
	var w := world()
	var f := StaticBody3D.new()
	var cs := CollisionShape3D.new()
	var box := BoxShape3D.new()
	box.size = Vector3(200, 0.2, 200)
	cs.shape = box
	f.add_child(cs)
	f.position = Vector3(0, -0.1, 0)
	w.add_child(f)
	var con := Conscience.new()
	w.add_child(con)
	var it := {"primary": false, "secondary": false}
	var r := Reaper.new()
	r.intent_source = func() -> Dictionary: return it
	w.add_child(r)
	r.global_position = Vector3(0, 0.1, 0)
	r.power = "telekinesis"
	return [w, r, it, con]


func test_lift_and_fling_a_group() -> void:
	var s := _setup()
	var w: Node3D = s[0]
	var r: Reaper = s[1]
	var it: Dictionary = s[2]
	var people: Array[Civilian] = []
	for i in 3:
		people.append(Civilian.spawn(w, Ragdoll.CIVILIANS[i], Transform3D(Basis(Vector3.UP, PI), Vector3(-0.8 + i * 0.8, 0, -12))))
	await ticks(20)
	r.head.rotation.x = deg_to_rad(-5.0)
	it["secondary"] = true
	await ticks(2)
	var tk := r.get_node("Telekinesis") as Telekinesis
	check(tk.held.size() == 3, "lifted all three (%d)" % tk.held.size())
	await ticks(90)
	var h: float = 0.0
	for p in people:
		h += p.ragdoll.segment_position("torso_upper").y
	h /= 3.0
	check(h > 1.6, "they float in front of you (chest at %.2f m)" % h)
	var d0 := people[0].ragdoll.segment_position("torso_upper").distance_to(r.global_position)
	check(d0 < 9.0, "brought close (%.1f m)" % d0)
	it["primary"] = true
	await ticks(3)
	it["primary"] = false
	await ticks(1)
	check(tk.held.is_empty(), "flung")
	await ticks(20)
	# Three bodies flung together can collide; judge the group by its furthest.
	var d1 := 0.0
	for pp in people:
		d1 = maxf(d1, pp.ragdoll.segment_position("torso_upper").distance_to(r.global_position))
	note("distance after fling %.1f m" % d1)
	check(d1 > d0 + 8.0, "thrown away along the view")
	it["secondary"] = false


func test_squeeze_pulls_apart_then_bursts() -> void:
	var s := _setup()
	var w: Node3D = s[0]
	var r: Reaper = s[1]
	var it: Dictionary = s[2]
	var con: Conscience = s[3]
	var c := Civilian.spawn(w, Ragdoll.CIVILIANS[2], Transform3D(Basis(Vector3.UP, PI), Vector3(0, 0, -8)))
	await ticks(20)
	r.head.rotation.x = deg_to_rad(-6.0)
	it["secondary"] = true
	await ticks(40)
	it["primary"] = true
	await ticks(int((Tuning.number("tk.squeeze_after_s", 0.3) + Tuning.number("tk.squeeze_s", 1.2)) * 60.0) + 10)
	it["primary"] = false
	await ticks(2)
	var rd := c.ragdoll
	check(rd.damage.severed.has("upperarm_l") and rd.damage.severed.has("thigh_r"), "arms and legs torn off")
	check(rd.damage.destroyed.has("torso_upper"), "the body burst")
	check(not rd.is_alive(), "dead")
	check(con.morality.value > 0.0, "and it was you (%.1f)" % con.morality.value)
	it["secondary"] = false


func test_push_throws_people_back() -> void:
	var s := _setup()
	var w: Node3D = s[0]
	var r: Reaper = s[1]
	var it: Dictionary = s[2]
	var c := Civilian.spawn(w, Ragdoll.CIVILIANS[3], Transform3D(Basis(Vector3.UP, PI), Vector3(0, 0, -5)))
	await ticks(20)
	it["primary"] = true
	await ticks(2)
	it["primary"] = false
	await ticks(40)
	var z := c.ragdoll.segment_position("torso_lower").z
	check(z < -9.0, "pushed away (z %.1f)" % z)


func test_strength_is_off_while_telekinesis_is_on() -> void:
	var s := _setup()
	var r: Reaper = s[1]
	var it: Dictionary = s[2]
	it["primary"] = true
	await ticks(30)
	check((r.get_node("Strength") as Strength).charge() == 0.0, "no punch wind-up on power 2")
	it["primary"] = false
