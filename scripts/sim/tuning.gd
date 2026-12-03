class_name Tuning
extends RefCounted
## Feel numbers from res://data/tuning.json, read by dotted path
## ("player.walk_speed"). The tuning panel (M2) writes overrides to
## user://tuning.json, which win over the defaults.

const DEFAULTS_PATH := "res://data/tuning.json"
const OVERRIDES_PATH := "user://tuning.json"

static var _data: Dictionary = {}
static var _loaded := false


static func reload() -> void:
	_data = _read(DEFAULTS_PATH)
	_merge(_data, _read(OVERRIDES_PATH))
	_loaded = true


static func number(path: String, fallback: float = 0.0) -> float:
	var v: Variant = value(path)
	return float(v) if v != null else fallback


static func value(path: String) -> Variant:
	if not _loaded:
		reload()
	var node: Variant = _data
	for key in path.split("."):
		if typeof(node) != TYPE_DICTIONARY or not (node as Dictionary).has(key):
			return null
		node = (node as Dictionary)[key]
	return node


static func set_value(path: String, v: Variant) -> void:
	if not _loaded:
		reload()
	var keys := path.split(".")
	var node: Dictionary = _data
	for i in keys.size() - 1:
		if not node.has(keys[i]):
			node[keys[i]] = {}
		node = node[keys[i]]
	node[keys[keys.size() - 1]] = v


static func _read(path: String) -> Dictionary:
	if not FileAccess.file_exists(path):
		return {}
	var parsed: Variant = JSON.parse_string(FileAccess.get_file_as_string(path))
	return parsed if typeof(parsed) == TYPE_DICTIONARY else {}


static func _merge(into: Dictionary, from: Dictionary) -> void:
	for k in from:
		if typeof(from[k]) == TYPE_DICTIONARY and typeof(into.get(k)) == TYPE_DICTIONARY:
			_merge(into[k], from[k])
		else:
			into[k] = from[k]
