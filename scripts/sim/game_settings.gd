class_name GameSettings
extends RefCounted
## Player settings kept in user://settings.json (brief 2.4, 10.3).
## Gore: 2 Full, 1 Reduced (blood and ragdolls, no gibs or severing),
## 0 Off (no blood or wounds). Gameplay is identical at every level.

const PATH := "user://settings.json"
const GORE_FULL := 2
const GORE_REDUCED := 1
const GORE_OFF := 0

static var gore := GORE_FULL
static var _loaded := false


static func ensure() -> void:
	if _loaded:
		return
	_loaded = true
	if not FileAccess.file_exists(PATH):
		return
	var d: Variant = JSON.parse_string(FileAccess.get_file_as_string(PATH))
	if typeof(d) == TYPE_DICTIONARY:
		gore = clampi(int((d as Dictionary).get("gore", GORE_FULL)), GORE_OFF, GORE_FULL)


static func save() -> void:
	var f := FileAccess.open(PATH, FileAccess.WRITE)
	if f:
		f.store_string(JSON.stringify({"version": 1, "gore": gore}, "  "))


static func gore_name(level: int) -> String:
	return ["Off", "Reduced", "Full"][clampi(level, 0, 2)]
