class_name PerfOverlay
extends CanvasLayer
## F3: frame and physics numbers (PLAN D6, efficiency rules). FPS and frame
## times, render counts (draw calls, objects, primitives; main view and
## shadows), physics (active bodies, pairs, islands), memory. Real timings
## only mean something on real hardware: in the cloud (lavapipe) only the
## counts do. Systems can add their own lines with `add_line(label, fn)`.
##
## `measure(frames)` averages the numbers over a run of frames, for benches
## and handovers.

var _label: Label
var _lines: Array[Dictionary] = []  # {label, fn: Callable -> String}
var _ft_ms: Array[float] = []
var _last_us := 0


func _ready() -> void:
	add_to_group("perf_overlay")
	layer = 80
	process_mode = Node.PROCESS_MODE_ALWAYS
	var panel := PanelContainer.new()
	panel.position = Vector2(12, 12)
	var sb := StyleBoxFlat.new()
	sb.bg_color = Color(0, 0, 0, 0.62)
	sb.set_content_margin_all(8)
	panel.add_theme_stylebox_override("panel", sb)
	add_child(panel)
	_label = Label.new()
	_label.add_theme_font_size_override("font_size", 13)
	_label.add_theme_color_override("font_color", Color(0.85, 0.95, 0.8))
	panel.add_child(_label)
	visible = false
	DevMenuHook.toggle(self, "Performance", "Overlay (F3)", func() -> bool: return visible,
			func(v: bool) -> void: visible = v)
	DevMenuHook.toggle(self, "Performance", "V-Sync", func() -> bool:
		return DisplayServer.window_get_vsync_mode() != DisplayServer.VSYNC_DISABLED,
		func(v: bool) -> void: DisplayServer.window_set_vsync_mode(
			DisplayServer.VSYNC_ENABLED if v else DisplayServer.VSYNC_DISABLED))
	DevMenuHook.action(self, "Performance", "Print snapshot", func() -> String:
		var t := snapshot_text()
		print(t)
		return "Snapshot printed to the log")


func add_line(label: String, fn: Callable) -> void:
	_lines.append({"label": label, "fn": fn})


func _unhandled_input(event: InputEvent) -> void:
	if event.is_action_pressed("perf_overlay"):
		visible = not visible


func _process(_dt: float) -> void:
	var now := Time.get_ticks_usec()
	if _last_us > 0:
		_ft_ms.append((now - _last_us) / 1000.0)
		if _ft_ms.size() > 120:
			_ft_ms.pop_front()
	_last_us = now
	if visible and Engine.get_process_frames() % 10 == 0:
		_label.text = snapshot_text()


## Current numbers as a dictionary (for benches and tests).
func counts() -> Dictionary:
	var vp := get_viewport().get_viewport_rid()
	var info := func(type: int, what: int) -> int:
		return RenderingServer.viewport_get_render_info(vp, type, what)
	var V := RenderingServer.VIEWPORT_RENDER_INFO_TYPE_VISIBLE
	var S := RenderingServer.VIEWPORT_RENDER_INFO_TYPE_SHADOW
	return {
		"draw_calls": info.call(V, RenderingServer.VIEWPORT_RENDER_INFO_DRAW_CALLS_IN_FRAME),
		"objects": info.call(V, RenderingServer.VIEWPORT_RENDER_INFO_OBJECTS_IN_FRAME),
		"primitives": info.call(V, RenderingServer.VIEWPORT_RENDER_INFO_PRIMITIVES_IN_FRAME),
		"shadow_draw_calls": info.call(S, RenderingServer.VIEWPORT_RENDER_INFO_DRAW_CALLS_IN_FRAME),
		"shadow_primitives": info.call(S, RenderingServer.VIEWPORT_RENDER_INFO_PRIMITIVES_IN_FRAME),
		"physics_active": int(Performance.get_monitor(Performance.PHYSICS_3D_ACTIVE_OBJECTS)),
		"physics_pairs": int(Performance.get_monitor(Performance.PHYSICS_3D_COLLISION_PAIRS)),
		"physics_islands": int(Performance.get_monitor(Performance.PHYSICS_3D_ISLAND_COUNT)),
		"nodes": int(Performance.get_monitor(Performance.OBJECT_NODE_COUNT)),
		"process_ms": Performance.get_monitor(Performance.TIME_PROCESS) * 1000.0,
		"physics_ms": Performance.get_monitor(Performance.TIME_PHYSICS_PROCESS) * 1000.0,
		"vram_mb": Performance.get_monitor(Performance.RENDER_VIDEO_MEM_USED) / 1048576.0,
		"static_mb": Performance.get_monitor(Performance.MEMORY_STATIC) / 1048576.0,
	}


func frame_ms_avg() -> float:
	if _ft_ms.is_empty():
		return 0.0
	var s := 0.0
	for v in _ft_ms:
		s += v
	return s / _ft_ms.size()


func frame_ms_worst() -> float:
	var w := 0.0
	for v in _ft_ms:
		w = maxf(w, v)
	return w


func snapshot_text() -> String:
	var c := counts()
	var avg := frame_ms_avg()
	var lines := PackedStringArray([
		"FPS %d   frame %.1f ms avg / %.1f worst (last 2 s)" % [Engine.get_frames_per_second(), avg, frame_ms_worst()],
		"CPU process %.2f ms   physics %.2f ms" % [c["process_ms"], c["physics_ms"]],
		"Main  draws %d  objects %d  prims %d" % [c["draw_calls"], c["objects"], c["primitives"]],
		"Shadow draws %d  prims %d" % [c["shadow_draw_calls"], c["shadow_primitives"]],
		"Physics active %d  pairs %d  islands %d" % [c["physics_active"], c["physics_pairs"], c["physics_islands"]],
		"Nodes %d   VRAM %.0f MB   RAM %.0f MB" % [c["nodes"], c["vram_mb"], c["static_mb"]],
		"Renderer %s (%s)" % [RenderingServer.get_current_rendering_driver_name(), RenderingServer.get_video_adapter_name()],
	])
	for l in _lines:
		lines.append("%s %s" % [l["label"], str((l["fn"] as Callable).call())])
	return "\n".join(lines)


## Average frame time and counts over `frames` frames after `settle` frames.
func measure(frames := 120, settle := 30) -> Dictionary:
	for i in settle:
		await get_tree().process_frame
	var t0 := Time.get_ticks_usec()
	var worst := 0.0
	var last := t0
	var phys := 0.0
	for i in frames:
		await get_tree().process_frame
		var now := Time.get_ticks_usec()
		worst = maxf(worst, (now - last) / 1000.0)
		last = now
		phys += Performance.get_monitor(Performance.TIME_PHYSICS_PROCESS) * 1000.0
	var out := counts()
	out["frame_ms_avg"] = (Time.get_ticks_usec() - t0) / 1000.0 / frames
	out["frame_ms_worst"] = worst
	out["physics_ms_avg"] = phys / frames
	return out
