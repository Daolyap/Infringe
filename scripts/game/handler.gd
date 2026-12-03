class_name Handler
extends Node
## The harvesters' voice in the Reaper's device (GAME_BRIEF 7, owner: "story"
## on the worst list). On first launch it wakes you and states the cull. In
## play it answers what you do (data/handler.json), in a tone set by your
## corruption: approving and intimate when corrupt, flat when unaligned, cold
## and then hostile as you defy it. Never one of its last dozen lines; a
## minimum gap between lines and cooldowns per trigger. It also keeps the
## harvest tally (lives taken / spared) in the profile.
## Voice (PLAN D27, the owner records it): every line has a stable id from
## its key and text (`line_id`); `assets/voice/handler/<id>.ogg` (or .wav)
## plays when it exists, through the "Handler" bus (a faint chorus and a
## small room: a voice in the device, not in the street), and the subtitle
## lasts as long as the take. `tools/voice_script` writes the recording
## script (docs/voice/handler_script.md) with every id. Lines with no take
## are subtitles only.

const DATA := "res://data/handler.json"
const STORY := "res://data/story.json"
const VOICE_DIR := "res://assets/voice/handler/"
const BUS := "Handler"

var harvested := 0
var spared := 0
var _data: Dictionary = {}
var _recent: Array[String] = []
var _last_line := -100.0
var _cool: Dictionary = {}  # trigger -> clock when allowed again
var _clock := 0.0
var _quiet := 0.0
var _stage := ""
var _intro: Array = []
var _intro_t := 0.0
var _dirty := false
var _save_t := 0.0
var _conscience: Conscience
var _voice: AudioStreamPlayer
## Clock when the current line (voiced or not) ends: the ship's eye pulses
## while it speaks.
var _speaking_until := 0.0
## The last id said (tests, the recording check).
var last_id := ""
## Story beats already told (data/story.json; kept in the profile).
var beats_seen: Array = []
var _story: Array = []


## The id a line's take is saved under: "<key>-<6 hex of md5(text)>", where
## key is "<trigger>-<tone>", "intro" or an assignment's "brief-<id>" etc.
## Editing a line's text changes its id (the old take no longer matches).
static func line_id(key: String, text: String) -> String:
	return "%s-%s" % [key, text.md5_text().substr(0, 6)]


## The take for `id`, or null.
static func take(id: String) -> AudioStream:
	for ext in [".ogg", ".wav"]:
		var p: String = VOICE_DIR + id + ext
		if ResourceLoader.exists(p):
			return load(p) as AudioStream
	return null


func _ready() -> void:
	add_to_group("handler")
	_make_bus()
	_voice = AudioStreamPlayer.new()
	_voice.bus = BUS
	_voice.process_mode = Node.PROCESS_MODE_ALWAYS  # debriefs speak while the game waits
	_voice.volume_db = Tuning.number("handler.voice_db", 0.0)
	add_child(_voice)
	var d: Variant = JSON.parse_string(FileAccess.get_file_as_string(DATA))
	_data = d if d is Dictionary else {}
	var story: Dictionary = Profile.read().get("story", {})
	harvested = int(story.get("harvested", 0))
	spared = int(story.get("spared", 0))
	beats_seen = (story.get("beats", []) as Array).duplicate()
	var sd: Variant = JSON.parse_string(FileAccess.get_file_as_string(STORY))
	_story = (sd as Dictionary).get("beats", []) if sd is Dictionary else []
	DebugHook.button(self, "Story", "Tell the next beat", func() -> String:
		var b := next_beat(true)
		if b.is_empty():
			return "No beats left"
		tell(b)
		return "Beat: " + str(b["id"]))
	if Profile.enabled and not bool(story.get("intro_seen", false)) and OS.get_environment("INF_NO_INTRO") == "":
		_intro = (_data.get("intro", []) as Array).duplicate()
		_intro_t = 1.5
	_bind.call_deferred()


func _bind() -> void:
	_conscience = get_tree().get_first_node_in_group("conscience") as Conscience
	if _conscience:
		_stage = _conscience.morality.stage()
		_conscience.acted.connect(_on_act)
		_conscience.heat.stars_changed.connect(func(s: int) -> void:
			if s == 3 or s == 5:
				say("heat_%d" % s))
	var pl := get_tree().get_first_node_in_group("player")
	if pl and pl.has_signal("downed"):
		pl.connect("downed", func() -> void: say("down", true))
	var sc := get_tree().get_first_node_in_group("scenario") as Scenario
	if sc:
		sc.finished.connect(func(st: ScenarioState) -> void:
			if st.state != "failed":
				say("scenario_win", true))


func tone() -> String:
	var v := _conscience.morality.value if _conscience else 0.0
	if v >= 20.0:
		return "corrupt"
	if v <= -60.0:
		return "hostile"
	if v <= -20.0:
		return "cold"
	return "neutral"


func _on_act(act: String, _at: Vector3) -> void:
	_quiet = 0.0
	match act:
		"innocent_kill":
			harvested += 1
			_dirty = true
			if harvested == 1:
				say("first_innocent_kill", true)
			elif FxRng.randf() < Tuning.number("handler.kill_chance", 0.45):
				say("innocent_kill")
		"police_kill", "guilty_kill":
			harvested += 1
			_dirty = true
			if FxRng.randf() < 0.5:
				say(act)
		"save":
			spared += 1
			_dirty = true
			say("save", true)
		"collapse":
			say("collapse", true)
		"abduct":
			harvested += 1
			_dirty = true
			if FxRng.randf() < 0.5:
				say("abduct")


## Say a line for `trigger` in the current tone (or neutral), unless it's too
## soon. `urgent` ignores the global gap (not the trigger's cooldown).
func say(trigger: String, urgent := false) -> String:
	if not _intro.is_empty():
		return ""
	if not urgent and _clock - _last_line < Tuning.number("handler.min_gap_s", 14.0):
		return ""
	if _clock < float(_cool.get(trigger, -1.0)):
		return ""
	var by: Dictionary = (_data.get("lines", {}) as Dictionary).get(trigger, {})
	var pool: Array = by.get(tone(), by.get("neutral", []))
	if pool.is_empty():
		for k: String in by:
			pool = by[k]
			break
	var fresh: Array = []
	for l: String in pool:
		if not _recent.has(l):
			fresh.append(l)
	if fresh.is_empty():
		return ""
	var line: String = fresh[int(FxRng.randf() * fresh.size()) % fresh.size()]
	_recent.append(line)
	if _recent.size() > 12:
		_recent.pop_front()
	_last_line = _clock
	_cool[trigger] = _clock + Tuning.number("handler.cooldown_s", 25.0)
	_show(line, 4.0 + line.length() * 0.04, line_id("%s-%s" % [trigger, _tone_of(by, pool)], line))
	return line


## Which tone key `pool` came from in `by` (for the line id).
func _tone_of(by: Dictionary, pool: Array) -> String:
	for k: String in by:
		if by[k] == pool:
			return k
	return "neutral"


## The first untold story beat whose conditions hold (or, with `any`, the
## first untold one at all), or {}.
func next_beat(any := false) -> Dictionary:
	for b: Dictionary in _story:
		if beats_seen.has(b["id"]):
			continue
		if any or beat_ready(b.get("when", {})):
			return b
	return {}


func beat_ready(when: Dictionary) -> bool:
	if when.has("harvested") and harvested < int(when["harvested"]):
		return false
	if when.has("spared") and spared < int(when["spared"]):
		return false
	if when.has("specimens"):
		var v := Voyage.of(get_tree())
		var n := (v.specimens() as Array).size() if v else 0
		if n < int(when["specimens"]):
			return false
	if when.has("stage"):
		var st := _conscience.morality.stage() if _conscience else ""
		if not (when["stage"] as Array).has(st):
			return false
	return true


## What a beat waits for, in words, with progress ("harvest 40 (12 so far)").
func condition_text(when: Dictionary) -> String:
	var parts: PackedStringArray = []
	if when.has("harvested"):
		parts.append("harvest %d (%d so far)" % [int(when["harvested"]), harvested])
	if when.has("spared"):
		parts.append("spare %d (%d so far)" % [int(when["spared"]), spared])
	if when.has("specimens"):
		var v := Voyage.of(get_tree())
		var n := (v.specimens() as Array).size() if v else 0
		parts.append("%d specimens in the tanks (%d so far)" % [int(when["specimens"]), n])
	if when.has("stage"):
		parts.append("be " + " or ".join(PackedStringArray(when["stage"])))
	return ", ".join(parts) if not parts.is_empty() else "soon"


## The campaign so far: [beats told, beats in all, the next beat or {}].
func progress() -> Array:
	var told := 0
	for b: Dictionary in _story:
		if beats_seen.has(b["id"]):
			told += 1
	return [told, _story.size(), next_beat(true)]


## The beat with this id ({} if none).
func beat(id: String) -> Dictionary:
	for b: Dictionary in _story:
		if str(b["id"]) == id:
			return b
	return {}


## Tell a beat: its lines in order, remembered, its assignment unlocked.
func tell(beat: Dictionary) -> float:
	beats_seen.append(beat["id"])
	_dirty = true
	_save()
	return speak_all("beat-" + str(beat["id"]), beat.get("lines", []))


func beat_seen(id: String) -> bool:
	return beats_seen.has(id)


## Speak a scripted line now (briefings, debriefs): `key` names it for the
## take. Returns how long it lasts.
func speak(key: String, text: String, subtitle := true) -> float:
	_last_line = _clock
	return _show(text, 3.2 + text.length() * 0.045, line_id(key, text), subtitle)


## Speak lines one after another (a briefing). Returns the total length.
func speak_all(key: String, lines: Array) -> float:
	var t := 0.0
	for l: String in lines:
		var at := t
		var line := l
		if at <= 0.0:
			t += speak(key, line) + 0.35
		else:
			get_tree().create_timer(at, false).timeout.connect(func() -> void: speak(key, line))
			var tk := take(line_id(key, line))
			t += (tk.get_length() + 0.5 if tk else 3.2 + line.length() * 0.045) + 0.35
	return t


## True while a line is being said (voiced or typed on).
func speaking() -> bool:
	return _clock < _speaking_until


## 0..1: how loud the voice is now (the eye's pulse); typed lines flutter.
func level() -> float:
	if _voice.playing:
		var db := AudioServer.get_bus_peak_volume_left_db(AudioServer.get_bus_index(BUS), 0)
		return clampf((db + 42.0) / 36.0, 0.0, 1.0)
	return 0.45 + 0.3 * sin(_clock * 23.0) * sin(_clock * 7.0) if speaking() else 0.0


func _show(line: String, seconds: float, id := "", subtitle := true) -> float:
	last_id = id
	var tk := take(id) if id != "" else null
	if tk:
		_voice.stop()
		_voice.stream = tk
		_voice.volume_db = Tuning.number("handler.voice_db", 0.0)
		_voice.play()
		seconds = tk.get_length() + 0.6
	_speaking_until = _clock + (seconds if tk else minf(seconds, 0.6 + line.length() * 0.035))
	var hud := get_tree().get_first_node_in_group("hud") as Hud
	if hud and subtitle:
		hud.subtitle(line, seconds)
	return seconds


## The voice's bus: a faint chorus and a small room, so the handler sounds
## like something in the device, not a person in the street.
func _make_bus() -> void:
	if AudioServer.get_bus_index(BUS) != -1:
		return
	AudioServer.add_bus()
	var i := AudioServer.bus_count - 1
	AudioServer.set_bus_name(i, BUS)
	AudioServer.set_bus_send(i, "Master")
	var ch := AudioEffectChorus.new()
	ch.voice_count = 2
	ch.wet = 0.18
	ch.dry = 1.0
	AudioServer.add_bus_effect(i, ch)
	var rv := AudioEffectReverb.new()
	rv.room_size = 0.25
	rv.damping = 0.7
	rv.wet = 0.12
	rv.dry = 1.0
	AudioServer.add_bus_effect(i, rv)


func _physics_process(dt: float) -> void:
	_clock += dt
	if not _intro.is_empty():
		_intro_t -= dt
		if _intro_t <= 0.0:
			var line: String = _intro.pop_front()
			_intro_t = _show(line, 4.2, line_id("intro", line)) + 0.4
			if _intro.is_empty():
				_mark_intro_seen()
		return
	_quiet += dt
	if _quiet > Tuning.number("handler.quiet_s", 100.0):
		_quiet = 0.0
		say("quiet")
	if _conscience:
		var st := _conscience.morality.stage()
		if st != _stage:
			var was := _stage
			_stage = st
			if (st == "Ruthless" or st == "Destroyer") and was != "Destroyer":
				say("stage_corrupt", true)
			elif st == "Guardian" or st == "Saviour":
				say("stage_defiant", true)
	_save_t += dt
	if _dirty and _save_t > 10.0:
		_save()


func _mark_intro_seen() -> void:
	var prof := Profile.read()
	var story: Dictionary = prof.get("story", {})
	story["intro_seen"] = true
	prof["story"] = story
	Profile.write(prof)


func _save() -> void:
	_save_t = 0.0
	_dirty = false
	var prof := Profile.read()
	var story: Dictionary = prof.get("story", {})
	story["harvested"] = harvested
	story["spared"] = spared
	story["beats"] = beats_seen
	prof["story"] = story
	Profile.write(prof)


func _exit_tree() -> void:
	if _dirty:
		_save()


## Skip the intro (any key while it plays: Main).
func skip_intro() -> void:
	if not _intro.is_empty():
		_intro.clear()
		_mark_intro_seen()
		var hud := get_tree().get_first_node_in_group("hud") as Hud
		if hud:
			hud.subtitle("", 0.0)
		_voice.stop()
		_speaking_until = 0.0
