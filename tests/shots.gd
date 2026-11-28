class_name ShotScenarios
extends RefCounted
## Named scenes for tools/shot and tools/record. build() sets the scene up
## under `root` and returns a timeline Callable(t_seconds) called every frame
## (t = -1 while warping), or an invalid Callable for a still.

const NAMES := ["range", "towers", "tower_top", "leap", "perf", "bench_heap", "bench_cars", "bench_collapse", "bench_debris", "bench_all", "gore", "gore_multi"]


static func names() -> PackedStringArray:
	return PackedStringArray(NAMES)


static func build(scenario: String, root: Node) -> Callable:
	var main: Main = load("res://scenes/main.tscn").instantiate()
	root.add_child(main)
	var r := main.player
	var it := {"move": Vector2.ZERO, "look": Vector2.ZERO, "jump": false, "sprint": false, "crouch": false}
	r.intent_source = func() -> Dictionary: return it
	var vps: Dictionary = (main.world as TestRange).viewpoints
	match scenario:
		"range":
			r.global_transform = vps["spawn"]
			r.head.rotation.x = deg_to_rad(-6.0)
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
