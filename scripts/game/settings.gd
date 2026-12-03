class_name Settings
extends RefCounted
## Player settings (pause menu > Settings): mouse sensitivity, field of view,
## volumes (master, effects, the handler's voice), fullscreen and V-sync.
## Saved in user://infringe_settings.json, applied at boot and on change.
## Tools never read or write it (`enabled` false under --script runs).

const PATH := "user://infringe_settings.json"
const DEFAULTS := {"sensitivity": 1.0, "fov": 90.0, "master": 1.0, "sfx": 1.0, "voice": 1.0, "fullscreen": false, "vsync": true, "look": 1, "sandbox": true}

static var enabled := true
static var values: Dictionary = DEFAULTS.duplicate()
static var _base_sens := -1.0


static func load_all() -> void:
	values = DEFAULTS.duplicate()
	if enabled and FileAccess.file_exists(PATH):
		var d: Variant = JSON.parse_string(FileAccess.get_file_as_string(PATH))
		if d is Dictionary:
			values.merge(d, true)


static func save() -> void:
	if not enabled:
		return
	var f := FileAccess.open(PATH, FileAccess.WRITE)
	if f:
		f.store_string(JSON.stringify(values, "\t"))
		f.close()


static func get_value(key: String) -> Variant:
	return values.get(key, DEFAULTS.get(key))


static func set_value(key: String, v: Variant) -> void:
	values[key] = v
	apply()
	save()


## Push everything to where it acts: tuning numbers, the audio buses, the window.
static func apply() -> void:
	if _base_sens < 0.0:
		_base_sens = Tuning.number("player.mouse_sensitivity", 0.0022)
	Tuning.set_value("player.mouse_sensitivity", _base_sens * float(get_value("sensitivity")))
	Tuning.set_value("player.fov", float(get_value("fov")))
	var tree := Engine.get_main_loop() as SceneTree
	var st := tree.get_first_node_in_group("stylise") as Stylise if tree else null
	if st:
		# `LOOK=n` (shots, comparisons) wins over the saved choice.
		st.set_mode(int(OS.get_environment("LOOK")) if OS.get_environment("LOOK") != "" else int(get_value("look")))
	_bus("Master", float(get_value("master")))
	_bus("Sfx", float(get_value("sfx")))
	_bus("Handler", float(get_value("voice")))
	if enabled and DisplayServer.get_name() != "headless" and not OS.has_environment("INF_FIXED_FPS"):
		DisplayServer.window_set_mode(DisplayServer.WINDOW_MODE_FULLSCREEN if bool(get_value("fullscreen")) else DisplayServer.WINDOW_MODE_WINDOWED)
		DisplayServer.window_set_vsync_mode(DisplayServer.VSYNC_ENABLED if bool(get_value("vsync")) else DisplayServer.VSYNC_DISABLED)


static func _bus(name: String, linear: float) -> void:
	var i := AudioServer.get_bus_index(name)
	if i >= 0:
		AudioServer.set_bus_volume_db(i, linear_to_db(maxf(linear, 0.0001)))
		AudioServer.set_bus_mute(i, linear <= 0.001)
