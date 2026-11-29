extends SceneTree
## In-repo test runner (PLAN D17). Finds res://tests/{sim,game}/**/test_*.gd,
## runs every test_* method, prints PASS/FAIL with time and notes, exits
## non-zero on any failure. Filter: TEST=<substring of "file::method">.

const DIRS := ["res://tests/sim", "res://tests/game"]


func _initialize() -> void:
	Profile.enabled = false  # never touch a real profile
	_run.call_deferred()


func _run() -> void:
	var filter := OS.get_environment("TEST")
	var files: PackedStringArray = []
	for d in DIRS:
		_collect(d, files)
	files.sort()
	var passed := 0
	var failed := 0
	var t_all := Time.get_ticks_usec()
	for path in files:
		var script: GDScript = load(path)
		if script == null or not script.can_instantiate():
			print("FAIL %s (does not load)" % path)
			failed += 1
			continue
		var short := path.trim_prefix("res://tests/").trim_suffix(".gd")
		for m in script.get_script_method_list():
			var mname: String = m["name"]
			if not mname.begins_with("test_"):
				continue
			var id := "%s::%s" % [short, mname]
			if filter != "" and not _matches(id, filter):
				continue
			var tc: TestCase = script.new()
			tc.tree = self
			var t0 := Time.get_ticks_usec()
			await tc.before_each()
			await tc.call(mname)
			await tc.after_each()
			tc._cleanup()
			await process_frame
			var ms := (Time.get_ticks_usec() - t0) / 1000.0
			var notes := "  " + ", ".join(tc._notes) if not tc._notes.is_empty() else ""
			if tc._fails.is_empty():
				passed += 1
				print("PASS %s (%.1f ms)%s" % [id, ms, notes])
			else:
				failed += 1
				print("FAIL %s (%.1f ms)%s" % [id, ms, notes])
				for f in tc._fails:
					print("     - " + f)
	print("\n%d passed, %d failed in %.2f s" % [passed, failed, (Time.get_ticks_usec() - t_all) / 1e6])
	quit(1 if failed > 0 or passed == 0 else 0)


## TEST=a,b runs tests whose id contains any of the comma-separated parts.
func _matches(id: String, filter: String) -> bool:
	for part in filter.split(","):
		if part != "" and id.contains(part):
			return true
	return false


func _collect(dir: String, out: PackedStringArray) -> void:
	var da := DirAccess.open(dir)
	if da == null:
		return
	for f in da.get_files():
		if f.begins_with("test_") and f.ends_with(".gd"):
			out.append(dir.path_join(f))
	for sub in da.get_directories():
		_collect(dir.path_join(sub), out)
