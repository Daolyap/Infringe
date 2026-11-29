class_name Sfx
extends Node
## Sound (ported from Second-Hand). Events from data/sfx.json play from
## pooled players: positional ones at the event, the rest flat. Pitch
## follows Engine.time_scale (slow motion sounds deep). Presentation only:
## rules never wait on audio. Find it by group "sfx"; `Sfx.at` is safe
## anywhere (tests without one just record the event in `recent`).
## Candidate picks can be changed live (F2 > Sound): user://sfx_picks.json.

const DATA := "res://data/sfx.json"
const PICKS := "user://sfx_picks.json"
const POOL_3D := 28
const POOL_2D := 10

static var recent: Array[String] = []
static var _defs: Dictionary = {}
static var _user_picks: Dictionary = {}

var _streams := {}
var _last_ms := {}
var _p3: Array[AudioStreamPlayer3D] = []
var _p2: Array[AudioStreamPlayer] = []
var _next3 := 0
var _next2 := 0


func _ready() -> void:
	add_to_group("sfx")
	process_mode = Node.PROCESS_MODE_ALWAYS
	load_defs()
	if AudioServer.get_bus_index("Sfx") == -1:
		AudioServer.add_bus()
		var i := AudioServer.bus_count - 1
		AudioServer.set_bus_name(i, "Sfx")
		AudioServer.set_bus_send(i, "Master")
	for i in POOL_3D:
		var p := AudioStreamPlayer3D.new()
		p.bus = "Sfx"
		p.unit_size = 8.0
		p.max_distance = 140.0
		p.attenuation_model = AudioStreamPlayer3D.ATTENUATION_INVERSE_DISTANCE
		add_child(p)
		_p3.append(p)
	for i in POOL_2D:
		var p := AudioStreamPlayer.new()
		p.bus = "Sfx"
		add_child(p)
		_p2.append(p)


static func load_defs() -> void:
	var d: Variant = JSON.parse_string(FileAccess.get_file_as_string(DATA))
	_defs = d if d is Dictionary else {}
	_user_picks = {}
	if FileAccess.file_exists(PICKS):
		var u: Variant = JSON.parse_string(FileAccess.get_file_as_string(PICKS))
		if u is Dictionary:
			_user_picks = u


static func events() -> PackedStringArray:
	if _defs.is_empty():
		load_defs()
	var out := PackedStringArray()
	for k: String in _defs:
		if not k.begins_with("_") and not (_defs[k] as Dictionary).has("synth"):
			out.append(k)
	return out


static func dir_of(event: String) -> String:
	return str((_defs.get(event, {}) as Dictionary).get("dir", event))


## The candidates on disk for one event (assets/sfx/<dir>/*.ogg).
static func candidates(event: String) -> PackedStringArray:
	var out := PackedStringArray()
	var dir := DirAccess.open("res://assets/sfx/" + dir_of(event))
	if dir == null:
		return out
	for f in dir.get_files():
		var n := f.trim_suffix(".import")  # exports list <name>.ogg.import
		if n.ends_with(".ogg") and not out.has(n.get_basename()):
			out.append(n.get_basename())
	out.sort()
	return out


static func def_of(event: String) -> Dictionary:
	if _defs.is_empty():
		load_defs()
	return _defs.get(event, {})


static func pick(event: String) -> String:
	if _user_picks.has(event):
		return String(_user_picks[event])
	return String((_defs.get(event, {}) as Dictionary).get("pick", ""))


static func set_pick(event: String, id: String) -> void:
	_user_picks[event] = id
	var f := FileAccess.open(PICKS, FileAccess.WRITE)
	if f:
		f.store_string(JSON.stringify(_user_picks, " "))
		f.close()


func _stream(event: String) -> AudioStream:
	var def: Dictionary = _defs.get(event, {})
	var id := pick(event)
	# Pools (voices, impacts): a different candidate each time, unless the
	# player chose one in F2 (owner pet peeve: recycled barks).
	if bool(def.get("pool", false)) and not _user_picks.has(event):
		var cands := candidates(event)
		if not cands.is_empty():
			id = cands[int(FxRng.randf() * cands.size()) % cands.size()]
	return stream_for(event, id)


## One candidate's stream (cached); loop events loop.
func stream_for(event: String, id: String) -> AudioStream:
	var def: Dictionary = _defs.get(event, {})
	var key := event + "/" + id
	if not _streams.has(key):
		if def.has("synth"):
			_streams[key] = _synth(str(def["synth"]))
		else:
			var path := "res://assets/sfx/%s/%s.ogg" % [dir_of(event), id]
			var st: AudioStream = load(path) if ResourceLoader.exists(path) else null
			if st is AudioStreamOggVorbis and bool(def.get("loop", false)):
				st = st.duplicate()
				(st as AudioStreamOggVorbis).loop = true
			_streams[key] = st
	return _streams[key]


## Play `event` at `at` (Vector3.INF: flat). opts: volume_db (added), pitch (multiplied).
func play(event: String, at := Vector3.INF, opts := {}) -> void:
	var def: Dictionary = _defs.get(event, {})
	if def.is_empty():
		return
	var now := RealClock.ms()
	if now - int(_last_ms.get(event, -100000)) < int(def.get("min_gap_ms", 0)):
		return
	var s := _stream(event)
	if s == null:
		return
	_last_ms[event] = now
	var pitch := float(def.get("pitch", 1.0)) * (1.0 + FxRng.randf_range(-1.0, 1.0) * float(def.get("pitch_jitter", 0.0))) * float(opts.get("pitch", 1.0))
	if Engine.time_scale < 1.0:
		pitch *= clampf(Engine.time_scale, 0.35, 1.0)
	var vol := float(def.get("volume_db", 0.0)) + float(opts.get("volume_db", 0.0))
	if bool(def.get("positional", true)) and at != Vector3.INF:
		var p := _p3[_next3]
		_next3 = (_next3 + 1) % _p3.size()
		p.stream = s
		p.volume_db = vol
		p.pitch_scale = maxf(pitch, 0.05)
		p.global_position = at
		p.unit_size = float(def.get("unit_size", 8.0))
		p.play()
	else:
		var p := _p2[_next2]
		_next2 = (_next2 + 1) % _p2.size()
		p.stream = s
		p.volume_db = vol
		p.pitch_scale = maxf(pitch, 0.05)
		p.play()


## Play from anywhere (no-op without an Sfx node; always recorded for tests).
static func at(node: Node, event: String, pos := Vector3.INF, opts := {}) -> void:
	recent.append(event)
	if recent.size() > 64:
		recent.pop_front()
	if node == null or not node.is_inside_tree():
		return
	var s := node.get_tree().get_first_node_in_group("sfx") as Sfx
	if s:
		s.play(event, pos, opts)


## Sounds made in code. tinnitus: two close high tones beating, a sharp
## onset and a long fade (the ring after something you shouldn't have seen).
static func _synth(kind: String) -> AudioStream:
	var rate := 22050
	var secs := 3.2
	var n := int(rate * secs)
	var data := PackedByteArray()
	data.resize(n * 2)
	for i in n:
		var t := float(i) / rate
		var env := minf(t / 0.04, 1.0) * exp(-t * 1.1)
		var v := 0.0
		if kind == "tinnitus":
			v = (sin(TAU * 6100.0 * t) * 0.6 + sin(TAU * 6137.0 * t) * 0.4) * env
		data.encode_s16(i * 2, int(clampf(v, -1.0, 1.0) * 30000.0))
	var w := AudioStreamWAV.new()
	w.format = AudioStreamWAV.FORMAT_16_BITS
	w.mix_rate = rate
	w.stereo = false
	w.data = data
	return w


## Stop everything before the tree goes: a stream still playing at exit leaks.
func _exit_tree() -> void:
	for p in _p3:
		p.stop()
		p.stream = null
	for p in _p2:
		p.stop()
		p.stream = null
	_streams.clear()
