class_name Bench
extends Node3D
## M1 physics stress bench (PLAN M1). Scenes, each spawned in front of the
## bench viewpoint:
##   heap      200 ragdolls dropped into one pile
##   cars      50 cars (1,400 kg) thrown into each other
##   collapse  a 6-storey chunked building whose ground floor is blown out
##   debris    500 pieces of rubble blasted outward
##   all       everything at once (the worst case burst)
##   massacre  the real thing: 80 real people (skinned, severable) torn apart,
##             burst and bleeding, with blood, mist, gibs and guts; corpses
##             freeze and bake under CorpseKeeper
##   pileup    100 more ragdolls every 2 s, 1,000 in all: persistent carnage
##             piling up over a session, where leaving everything simulating fails
##
## Debug menu (F1) > Bench: spawn a scene, clear, Physics LOD on/off.
## Command line (exported builds too): `Infringe.exe -- bench` runs every
## scene with Physics LOD off then on, V-Sync off, and writes a report to
## infringe_bench.txt next to the executable (or user:// if that fails), then quits.
## `bench_seconds=N` changes the measured time per scene (default 24). Each
## scene reports the "chaos" (first 5 s) and the "aftermath" (last 5 s).

const SCENES := ["heap", "cars", "collapse", "debris", "all", "pileup", "massacre"]
const ORIGIN := Vector3(150, 0, -20)

var lod: PhysicsLod
var _rng := RandomNumberGenerator.new()
var _spawned: Array[Node] = []
var _generation := 0  # bumps on clear(), so a running pile-up stops
var _box_meshes: Array[BoxMesh] = []
var _debris_mat: StandardMaterial3D
var _car_mat: StandardMaterial3D


func _ready() -> void:
	add_to_group("bench")
	lod = get_tree().get_first_node_in_group("physics_lod") as PhysicsLod
	_debris_mat = StandardMaterial3D.new()
	_debris_mat.albedo_color = Color(0.55, 0.53, 0.5)
	_car_mat = StandardMaterial3D.new()
	_car_mat.albedo_color = Color(0.45, 0.12, 0.1)
	_car_mat.metallic = 0.6
	_car_mat.roughness = 0.35
	for i in 6:
		var bm := BoxMesh.new()
		bm.size = Vector3(0.15 + i * 0.07, 0.1 + i * 0.05, 0.2 + i * 0.06)
		_box_meshes.append(bm)
	DebugHook.pick(self, "Bench", "Spawn", SCENES, func(i: int) -> String:
		clear()
		spawn(SCENES[i])
		return "Bench: %s" % SCENES[i])
	DebugHook.button(self, "Bench", "Clear", func() -> String:
		clear()
		return "Bench cleared")
	DebugHook.toggle(self, "Bench", "Physics LOD", func() -> bool: return lod.enabled,
			func(v: bool) -> void: lod.enabled = v)
	var perf := get_tree().get_first_node_in_group("perf_overlay") as PerfOverlay
	if perf:
		perf.add_line("LOD", func() -> String:
			return "%s  simulating %d bodies  items: active %d  frozen %d  baked %d (%d batches)" % [
				"on" if lod.enabled else "OFF", lod.active_bodies(), lod.total(PhysicsLod.State.ACTIVE),
				lod.total(PhysicsLod.State.FROZEN), lod.total(PhysicsLod.State.BAKED), lod.batcher.batch_count()])
	if "bench" in OS.get_cmdline_user_args():
		_run_cmdline.call_deferred()


func clear() -> void:
	_generation += 1
	lod.clear()
	# Everything the carnage left behind, not only what the bench spawned.
	for g in ["corpse_keeper", "gibs", "viscera", "blood_system", "screen_blood", "tracers", "dispatch", "rubble", "dust", "voxels", "burning", "afflictions", "clash", "street_damage"]:
		var sys := get_tree().get_first_node_in_group(g)
		if sys and sys.has_method("clear"):
			sys.call("clear")
	for r in get_tree().get_nodes_in_group("ragdolls"):
		r.queue_free()
	for n in _spawned:
		if is_instance_valid(n):
			n.queue_free()
	_spawned.clear()


func spawn(scene: String) -> void:
	_rng.seed = 1234
	match scene:
		"heap": _heap(200)
		"cars": _cars(50)
		"collapse": _collapse()
		"debris": _debris(500, ORIGIN + Vector3(0, 2, 0))
		"pileup": _pileup(10, 100, 2.0)
		"massacre": _massacre(80)
		"all":
			_heap(200)
			_cars(50)
			_collapse()
			_debris(500, ORIGIN + Vector3(0, 2, 0))


func _add(n: Node) -> void:
	add_child(n)
	_spawned.append(n)


func _pileup(waves: int, per_wave: int, every_s: float) -> void:
	var gen := _generation
	for w in waves:
		if gen != _generation or not is_inside_tree():
			return
		for i in per_wave:
			var p := ORIGIN + Vector3(_rng.randf_range(-35, 35), 3.0 + _rng.randf_range(0, 6), _rng.randf_range(-30, 0))
			var basis := Basis.from_euler(Vector3(_rng.randf_range(-1.4, 1.4), _rng.randf_range(-PI, PI), _rng.randf_range(-1.4, 1.4)))
			var r := BenchRagdoll.build(Transform3D(basis, p))
			_add(r)
			var bodies: Array[RigidBody3D] = []
			bodies.assign(r.get_meta("bodies"))
			lod.track("ragdoll", r, bodies)
		await get_tree().create_timer(every_s).timeout


## Real bodies, spawned 8 a frame (instancing a body is not free), then hit
## the way the powers hit: bursts, severs, gut-punches, a few left whole.
func _massacre(n: int) -> void:
	var gen := _generation
	var people: Array[Ragdoll] = []
	for i in n:
		if gen != _generation or not is_inside_tree():
			return
		var p := ORIGIN + Vector3(_rng.randf_range(-20, 20), 0.05, _rng.randf_range(-20, 5))
		var r := Ragdoll.spawn(self, Ragdoll.random_civilian(_rng), Transform3D(Basis(Vector3.UP, _rng.randf_range(-PI, PI)), p))
		_spawned.append(r)
		people.append(r)
		if i % 8 == 7:
			await get_tree().process_frame
	await get_tree().create_timer(0.5).timeout
	var parts := ["head", "torso_upper", "torso_lower", "forearm_l", "thigh_r", "upperarm_r"]
	for i in people.size():
		if gen != _generation or not is_instance_valid(people[i]):
			return
		var r := people[i]
		var seg: String = parts[i % parts.size()]
		var dir := Vector3(_rng.randf_range(-1, 1), 0.3, _rng.randf_range(-1, 1)).normalized()
		var e := r.damage.burst_threshold(seg) * (2.0 if i % 3 == 0 else 0.7)
		r.take_hit(seg, e, true, r.segment_position(seg), dir, dir * 200.0)
		r.kill()
		if i % 4 == 3:
			await get_tree().process_frame


func _heap(n: int) -> void:
	for i in n:
		var col := i % 25
		var layer := i / 25
		var p := ORIGIN + Vector3(-30 + (col % 5) * 1.2 + _rng.randf_range(-0.2, 0.2), 2.0 + layer * 2.2,
				-4 + (col / 5) * 1.2 + _rng.randf_range(-0.2, 0.2))
		var basis := Basis.from_euler(Vector3(_rng.randf_range(-1.4, 1.4), _rng.randf_range(-PI, PI), _rng.randf_range(-1.4, 1.4)))
		var r := BenchRagdoll.build(Transform3D(basis, p))
		_add(r)
		var bodies: Array[RigidBody3D] = []
		bodies.assign(r.get_meta("bodies"))
		lod.track("ragdoll", r, bodies)


func _cars(n: int) -> void:
	for i in n:
		var car := RigidBody3D.new()
		car.name = "Car%d" % i
		car.mass = 1400.0
		var ring := TAU * i / n
		var p := ORIGIN + Vector3(30, 1.0 + (i % 3) * 2.0, -5) + Vector3(cos(ring), 0, sin(ring)) * 18.0
		car.position = p
		car.rotation.y = -ring
		_car_parts(car)
		_add(car)
		# Thrown inward and up, like a strength power.
		var to_centre := (ORIGIN + Vector3(30, 0, -5) - p).normalized()
		car.linear_velocity = to_centre * _rng.randf_range(12.0, 22.0) + Vector3.UP * _rng.randf_range(4.0, 10.0)
		car.angular_velocity = Vector3(_rng.randf_range(-2, 2), _rng.randf_range(-2, 2), _rng.randf_range(-2, 2))
		var one: Array[RigidBody3D] = [car]
		lod.track("car", car, one)


func _car_parts(car: RigidBody3D) -> void:
	for part in [[Vector3(4.4, 0.8, 1.8), Vector3(0, 0.55, 0)], [Vector3(2.3, 0.65, 1.6), Vector3(-0.2, 1.25, 0)]]:
		var cs := CollisionShape3D.new()
		var box := BoxShape3D.new()
		box.size = part[0]
		cs.shape = box
		cs.position = part[1]
		car.add_child(cs)
		var mi := MeshInstance3D.new()
		var bm := BoxMesh.new()
		bm.size = part[0]
		mi.mesh = bm
		mi.material_override = _car_mat
		mi.position = part[1]
		car.add_child(mi)


func _collapse() -> void:
	var b := BenchBuilding.new()
	b.name = "Building"
	b.position = ORIGIN + Vector3(-10, 0, -25)
	b.shattered.connect(_rubble)
	_add(b)
	await get_tree().create_timer(0.5).timeout
	if is_instance_valid(b):
		b.demolish_ground_floor()


## A smashed building piece becomes a burst of rubble (~3 pieces per m^3, 3 to 8).
func _rubble(at: Vector3, size: Vector3, push: Vector3) -> void:
	var n := clampi(int(size.x * size.y * size.z * 3.0), 3, 8)
	_debris(n, at, push, size * 0.5)


func _debris(n: int, at: Vector3, push := Vector3.ZERO, spread := Vector3(1, 1, 1)) -> void:
	for i in n:
		var d := RigidBody3D.new()
		d.name = "Debris%d" % i
		var bm: BoxMesh = _box_meshes[i % _box_meshes.size()]
		d.mass = bm.size.x * bm.size.y * bm.size.z * 2400.0
		d.position = at + Vector3(_rng.randf_range(-spread.x, spread.x), _rng.randf_range(-spread.y, spread.y) + (spread.y if push == Vector3.ZERO else 0.0), _rng.randf_range(-spread.z, spread.z))
		var cs := CollisionShape3D.new()
		var box := BoxShape3D.new()
		box.size = bm.size
		cs.shape = box
		d.add_child(cs)
		var mi := MeshInstance3D.new()
		mi.mesh = bm
		mi.material_override = _debris_mat
		mi.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
		d.add_child(mi)
		_add(d)
		var dir := Vector3(_rng.randf_range(-1, 1), _rng.randf_range(0.3, 1.2), _rng.randf_range(-1, 1)).normalized()
		d.linear_velocity = push + dir * (_rng.randf_range(6.0, 20.0) if push == Vector3.ZERO else _rng.randf_range(1.0, 4.0))
		d.angular_velocity = Vector3(_rng.randf_range(-8, 8), _rng.randf_range(-8, 8), _rng.randf_range(-8, 8))
		var one: Array[RigidBody3D] = [d]
		# Small rubble keeps no collision once baked: it is only decoration then.
		lod.track("debris", d, one, false)


# -- command-line benchmark ------------------------------------------------------

func _run_cmdline() -> void:
	var seconds := 24.0
	for a in OS.get_cmdline_user_args():
		if a.begins_with("bench_seconds="):
			seconds = float(a.substr(14))
	DisplayServer.window_set_vsync_mode(DisplayServer.VSYNC_DISABLED)
	var player := get_tree().get_first_node_in_group("player") as Node3D
	if player:
		player.set("intent_source", func() -> Dictionary: return {})
		player.global_transform = Transform3D(Basis(), ORIGIN + Vector3(0, 0, 30))
		var head := player.get_node("Head") as Node3D
		head.rotation.x = deg_to_rad(-4.0)
	await get_tree().create_timer(1.0).timeout
	var lines := PackedStringArray()
	lines.append("Infringe physics bench  %s  %s  %s  %dx%d  %.0f s per scene" % [
		Time.get_datetime_string_from_system(), RenderingServer.get_video_adapter_name(),
		OS.get_processor_name(), get_viewport().get_visible_rect().size.x, get_viewport().get_visible_rect().size.y, seconds])
	lines.append("")
	lines.append("%-9s %-4s | %-36s | %-36s | %7s %7s %7s %6s %6s" % ["", "", "chaos (first 5 s)", "aftermath (last 5 s)", "", "", "", "", ""])
	lines.append("%-9s %-4s | %8s %8s %8s %9s | %8s %8s %8s %9s | %7s %7s %7s %6s %6s" % ["scene", "lod",
		"avg ms", "p95 ms", "worst", "phys ms", "avg ms", "p95 ms", "worst", "phys ms",
		"act.pk", "act.end", "nodes", "frozen", "baked"])
	for on in [false, true]:
		lod.enabled = on
		for s: String in SCENES:
			clear()
			await get_tree().process_frame
			await get_tree().process_frame
			spawn(s)
			var r := await _measure(seconds)
			var a: Dictionary = r["early"]
			var z: Dictionary = r["late"]
			lines.append("%-9s %-4s | %8.2f %8.2f %8.2f %9.2f | %8.2f %8.2f %8.2f %9.2f | %7d %7d %7d %6d %6d" % [s, "on" if on else "off",
				a["avg"], a["p95"], a["worst"], a["phys"], z["avg"], z["p95"], z["worst"], z["phys"],
				r["active_peak"], r["active_end"], r["nodes_end"],
				lod.total(PhysicsLod.State.FROZEN), lod.total(PhysicsLod.State.BAKED)])
			print(lines[lines.size() - 1])
	clear()
	lines.append("")
	lines.append("ms = frame time. phys ms = physics step. act.pk / act.end = rigid bodies simulating (not frozen, not asleep) at peak / at the end.")
	lines.append("nodes = scene nodes at the end. frozen / baked = LOD items at the end. Timings only mean something on real hardware.")
	var text := "\n".join(lines)
	print(text)
	var path := OS.get_executable_path().get_base_dir().path_join("infringe_bench.txt")
	if OS.has_feature("editor") or OS.get_cmdline_user_args().has("bench_user_dir"):
		path = "user://infringe_bench.txt"
	var f := FileAccess.open(path, FileAccess.WRITE)
	if f == null:
		path = "user://infringe_bench.txt"
		f = FileAccess.open(path, FileAccess.WRITE)
	f.store_string(text + "\n")
	f.close()
	print("bench report: ", ProjectSettings.globalize_path(path))
	get_tree().quit()


func _measure(seconds: float) -> Dictionary:
	var samples: Array[Vector3] = []  # (t_s, frame_ms, physics_ms)
	var active_peak := 0
	var t0 := Time.get_ticks_msec()
	var last := Time.get_ticks_usec()
	while Time.get_ticks_msec() - t0 < int(seconds * 1000.0):
		await get_tree().process_frame
		var now := Time.get_ticks_usec()
		samples.append(Vector3((Time.get_ticks_msec() - t0) / 1000.0, (now - last) / 1000.0,
				Performance.get_monitor(Performance.TIME_PHYSICS_PROCESS) * 1000.0))
		last = now
		active_peak = maxi(active_peak, lod.active_bodies())
	return {
		"early": _phase(samples, 0.0, 5.0),
		"late": _phase(samples, seconds - 5.0, seconds),
		"active_peak": active_peak,
		"active_end": lod.active_bodies(),
		"nodes_end": int(Performance.get_monitor(Performance.OBJECT_NODE_COUNT)),
	}


static func _phase(samples: Array[Vector3], from_s: float, to_s: float) -> Dictionary:
	var ft: Array[float] = []
	var ph := 0.0
	for v in samples:
		if v.x >= from_s and v.x < to_s:
			ft.append(v.y)
			ph += v.z
	if ft.is_empty():
		return {"avg": 0.0, "p95": 0.0, "worst": 0.0, "phys": 0.0}
	var sorted := ft.duplicate()
	sorted.sort()
	var total := 0.0
	for t in ft:
		total += t
	return {"avg": total / ft.size(), "p95": sorted[int(sorted.size() * 0.95)], "worst": sorted.back(), "phys": ph / ft.size()}
