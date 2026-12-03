extends SceneTree
## Renders a named scenario to PNG (or, with --frames-dir, every frame).
## Args after "--": --scenario=NAME --seconds=S --out=PATH [--frames-dir=DIR --fps=N]

func _initialize() -> void:
	Profile.enabled = false  # never touch a real profile
	_run.call_deferred()


func _run() -> void:
	var args := {}
	for a in OS.get_cmdline_user_args():
		var kv := a.trim_prefix("--").split("=", true, 1)
		args[kv[0]] = kv[1] if kv.size() > 1 else "1"
	var scenario: String = args.get("scenario", "empty_room")
	var seconds := float(args.get("seconds", "1"))
	var fps := int(args.get("fps", "60"))
	var frames_dir: String = args.get("frames-dir", "")
	if scenario not in ShotScenarios.names():
		push_error("Unknown scenario '%s'. Known: %s" % [scenario, ", ".join(ShotScenarios.names())])
		quit(2)
		return
	var timeline := ShotScenarios.build(scenario, root)
	# --warp=S: simulate S seconds with drawing switched off first (reach loop 4 without rendering it).
	var warp := float(args.get("warp", "0"))
	if warp > 0.0:
		RenderingServer.render_loop_enabled = false
		var wt := Time.get_ticks_msec()
		for i in int(warp * 60.0):
			await physics_frame
			if timeline.is_valid():
				timeline.call(-1.0)
		RenderingServer.render_loop_enabled = true
		printerr("  warped %.1f s in %.1f s" % [warp, (Time.get_ticks_msec() - wt) / 1000.0])
	var frames := maxi(1, int(round(seconds * fps)))
	var t0 := Time.get_ticks_msec()
	# --frametimes: log every frame that takes far longer than the recent median (hitch hunting).
	var hitch := args.has("frametimes")
	var recent: Array[float] = []
	var last_us := Time.get_ticks_usec()
	for f in frames:
		await process_frame
		if hitch:
			var now_us := Time.get_ticks_usec()
			var ms := (now_us - last_us) / 1000.0
			last_us = now_us
			if recent.size() >= 10:
				var sorted := recent.duplicate()
				sorted.sort()
				var med: float = sorted[sorted.size() / 2]
				if ms > med * 2.5 and ms > med + 8.0:
					printerr("  HITCH frame %d (t=%.2f s): %.1f ms (median %.1f ms)" % [f, f / float(fps), ms, med])
			recent.append(ms)
			if recent.size() > 60:
				recent.pop_front()
		if f % 30 == 29 or f < 5:
			printerr("  frame %d/%d  %.2f s/frame" % [f + 1, frames, (Time.get_ticks_msec() - t0) / 1000.0 / (f + 1)])
		if timeline.is_valid():
			timeline.call(f / float(fps))
		if frames_dir != "":
			await RenderingServer.frame_post_draw
			root.get_texture().get_image().save_png(frames_dir.path_join("frame_%05d.png" % f))
	if frames_dir == "":
		await RenderingServer.frame_post_draw
		var out: String = args.get("out", "out.png")
		var err := root.get_texture().get_image().save_png(out)
		print("shot: %s %.2fs -> %s (%s, %s)" % [scenario, seconds, out, RenderingServer.get_current_rendering_driver_name(), error_string(err)])
		# Quit outside the draw callback (quitting inside frame_post_draw
		# can deadlock the shutdown; tools/shot also ends a hung exit).
		await process_frame
		quit(0 if err == OK else 1)
	else:
		print("record: %s %d frames -> %s" % [scenario, frames, frames_dir])
		await process_frame
		quit(0)
