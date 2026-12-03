class_name PerfRun
extends Node
## One command for the owner's PC: `Infringe.console.exe -- perf` (add
## `voxel_people=0|1` to force a body style). Starts in the city, V-Sync off,
## and times four scenes by wall clock, frame by frame:
##   walk      walking down the high street at noon with the normal crowd;
##   massacre  40 people spawned round you and torn apart, then the fall;
##   corpses   the same 40 dead, settled (the cost of keeping them);
##   collapse  three buildings broken and their ground floors cut away.
## For each: average, median, 95th/99th percentile and worst frame, render
## CPU/GPU per frame, draw calls, nodes, active bodies and Prof's per-system
## script times. Writes infringe_perf_<voxel|realistic>.txt next to the
## executable (user:// from the editor), prints it, then quits.

const SETTLE_S := 3.0
const MEASURE_S := 15.0

var main: Main
var _lines: PackedStringArray = []
var _frames: PackedFloat32Array = []
var _tick0 := 0
## Hitches: frames over HITCH_MS with the systems that ran long in them.
const HITCH_MS := 33.0
var _hitches: Array[String] = []
var _prev: Dictionary = {}
var _cpu := 0.0
var _gpu := 0.0
var _n := 0
var _last := 0
var _recording := false
var _walk := false


func _ready() -> void:
	_run.call_deferred()


func _process(_dt: float) -> void:
	var now := Time.get_ticks_usec()
	if _recording and _last > 0:
		_frames.append((now - _last) / 1000.0)
		var vp := get_viewport().get_viewport_rid()
		_cpu += RenderingServer.viewport_get_measured_render_time_cpu(vp)
		_gpu += RenderingServer.viewport_get_measured_render_time_gpu(vp)
		_n += 1
		var ms := (now - _last) / 1000.0
		if ms > HITCH_MS and _hitches.size() < 12:
			_hitches.append(_hitch(ms))
	if _recording:
		_prev = Prof.totals.duplicate()
	_last = now


## What ran long in a slow frame (Prof's growth since the last frame); the
## remainder is engine work (physics solver, node and render CPU).
func _hitch(ms: float) -> String:
	var grew: Array = []
	var scripted := 0.0
	for k: String in Prof.totals:
		var d := (float(Prof.totals[k]) - float(_prev.get(k, 0.0))) / 1000.0
		scripted += d
		if d >= 1.0:
			grew.append([k, d])
	grew.sort_custom(func(a: Array, b: Array) -> bool: return float(a[1]) > float(b[1]))
	var parts := PackedStringArray()
	for g: Array in grew.slice(0, 4):
		parts.append("%s %.0f" % [g[0], g[1]])
	return "%.0f ms: %s; engine/other %.0f" % [ms, ", ".join(parts) if not parts.is_empty() else "no script", maxf(ms - scripted, 0.0)]


func _wait(s: float) -> void:
	var end := Time.get_ticks_msec() + int(s * 1000.0)
	while Time.get_ticks_msec() < end:
		await get_tree().process_frame


func _run() -> void:
	DisplayServer.window_set_vsync_mode(DisplayServer.VSYNC_DISABLED)
	Engine.max_fps = 0
	RenderingServer.viewport_set_measure_render_time(get_viewport().get_viewport_rid(), true)
	var pl := main.player
	pl.intent_source = func() -> Dictionary:
		return {"move": Vector2(0, 1) if _walk else Vector2.ZERO, "look": Vector2.ZERO}
	pl.global_transform = Transform3D(Basis(), City.START)
	main.city.build_all_now()
	var dl := get_tree().get_first_node_in_group("daylight")
	if dl:
		dl.set("hour", 12.0)
		dl.call("apply")
	_lines.append("Infringe perf run  %s" % Time.get_datetime_string_from_system())
	_lines.append("build %s  window %s  look %s  voxel people %s  GPU %s  CPU %s (%d threads)" % [
		str(ProjectSettings.get_setting("application/config/version", "?")), str(DisplayServer.window_get_size()),
		Stylise.MODES[clampi(int(Settings.get_value("look")), 0, Stylise.MODES.size() - 1)],
		str(VoxelFlesh.enabled()), RenderingServer.get_video_adapter_name(), OS.get_processor_name(), OS.get_processor_count()])
	await _wait(4.0)  # streaming and shaders settle
	# 1. Walk.
	_walk = true
	await _phase("walk")
	_walk = false
	# 2. Massacre: 40 round you, torn apart as they spawn.
	var at := pl.global_position
	var fwd := -pl.global_basis.z
	fwd.y = 0.0
	fwd = fwd.normalized()
	var side := fwd.cross(Vector3.UP)
	var segs := ["head", "torso_upper", "upperarm_l", "thigh_r", "forearm_l"]
	var bodies: Array[Ragdoll] = []
	for i in 40:
		var p := at + fwd * (6.0 + (i / 8) * 1.6) + side * ((i % 8) - 3.5) * 1.3 + Vector3.UP * 0.1
		var r := Ragdoll.spawn(main.city, Ragdoll.CIVILIANS[i % Ragdoll.CIVILIANS.size()], Transform3D(Basis(), p), {"role": "civilian"})
		bodies.append(r)
	await get_tree().physics_frame
	await get_tree().physics_frame
	_recording = true
	_start()
	for i in bodies.size():
		var r := bodies[i]
		if is_instance_valid(r):
			var sg: String = segs[i % segs.size()]
			Conscience.blame(r)
			r.take_hit(sg, 14000.0 if i % 3 == 0 else 6000.0, true, r.segment_position(sg), fwd, fwd * 30.0)
			r.kill()
		if i % 4 == 3:
			await get_tree().process_frame
	await _wait(MEASURE_S)
	_recording = false
	_report("massacre (40 torn apart, then the fall)")
	# 3. The same dead, settled.
	await _wait(SETTLE_S + 5.0)
	await _phase("corpses (40 dead, settled)")
	# 4. Collapse: the three buildings nearest ahead.
	var near: Array = []
	for b in get_tree().get_nodes_in_group("city_buildings"):
		var cb := b as CityBuilding
		if cb and cb.global_position.distance_to(at) < 60.0:
			near.append([cb.global_position.distance_to(at), cb])
	near.sort_custom(func(a: Array, b: Array) -> bool: return float(a[0]) < float(b[0]))
	near = near.slice(0, 3)
	for e: Array in near:
		var cb: CityBuilding = e[1]
		cb.damage(cb.global_position + Vector3.UP * 1.5, 1.5, Vector3.ZERO)
	await _wait(1.0)  # the voxel versions build (time-sliced)
	_recording = true
	_start()
	for e: Array in near:
		var cb: CityBuilding = e[1]
		if is_instance_valid(cb) and cb.chunked:
			cb.chunked.demolish_ground_floor()
	await _wait(MEASURE_S)
	_recording = false
	_report("collapse (3 buildings)")
	var text := "\n".join(_lines)
	print(text)
	var fname := "infringe_perf_%s.txt" % ("voxel" if VoxelFlesh.enabled() else "realistic")
	var path := OS.get_executable_path().get_base_dir().path_join(fname)
	if OS.has_feature("editor"):
		path = "user://" + fname
	var f := FileAccess.open(path, FileAccess.WRITE)
	if f == null:
		path = "user://" + fname
		f = FileAccess.open(path, FileAccess.WRITE)
	if f:
		f.store_string(text + "\n")
		f.close()
	print("perf: report written to ", ProjectSettings.globalize_path(path))
	get_tree().quit()


func _start() -> void:
	_frames.clear()
	_cpu = 0.0
	_gpu = 0.0
	_n = 0
	_hitches.clear()
	_prev = {}
	_tick0 = Engine.get_physics_frames()
	Prof.enabled = true
	Prof.reset()


func _phase(label: String) -> void:
	await _wait(SETTLE_S)
	_recording = true
	_start()
	await _wait(MEASURE_S)
	_recording = false
	_report(label)


func _active() -> int:
	var lod := get_tree().get_first_node_in_group("physics_lod") as PhysicsLod
	return lod.active_bodies() if lod else -1


func _report(label: String) -> void:
	var v := Array(_frames)
	v.sort()
	var n := v.size()
	if n == 0:
		_lines.append("%s: no frames" % label)
		return
	var sum := 0.0
	for x: float in v:
		sum += x
	var pct := func(p: float) -> float: return float(v[clampi(int(n * p), 0, n - 1)])
	var avg := sum / n
	var c := main.perf.counts() if main.perf else {}
	_lines.append("")
	_lines.append("== %s ==" % label)
	_lines.append("frames %d  avg %.2f ms (%.0f fps)  median %.2f  p95 %.2f  p99 %.2f  worst %.2f" % [
		n, avg, 1000.0 / maxf(avg, 0.001), pct.call(0.5), pct.call(0.95), pct.call(0.99), float(v[n - 1])])
	_lines.append("render per frame: CPU %.2f ms  GPU %.2f ms" % [_cpu / maxi(_n, 1), _gpu / maxi(_n, 1)])
	_lines.append("draws %s  shadow draws %s  objects %s  nodes %d  people %d  active bodies %d" % [
		str(c.get("draw_calls", "?")), str(c.get("shadow_draw_calls", "?")), str(c.get("objects", "?")),
		int(Performance.get_monitor(Performance.OBJECT_NODE_COUNT)), get_tree().get_nodes_in_group("ragdolls").size(),
		_active()])
	# Per physics tick, not per frame: a slow frame runs several ticks (the
	# cloud ran ~8 a frame), a fast one sometimes none.
	var ticks := maxi(Engine.get_physics_frames() - _tick0, 1)
	_lines.append("physics ticks %d (%.2f a frame)" % [ticks, float(ticks) / n])
	_lines.append("scripts (Prof, ms per tick; render-side ones ride ticks too): " + Prof.report(ticks))
	if not _hitches.is_empty():
		_lines.append("hitches (> %d ms; script ms by system, rest engine):" % int(HITCH_MS))
		for h in _hitches:
			_lines.append("  " + h)
	Prof.enabled = false
