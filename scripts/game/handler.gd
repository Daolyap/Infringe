class_name Handler
extends Node
## The harvesters' voice in the Reaper's device (GAME_BRIEF 7, owner: "story"
## on the worst list). On first launch it wakes you and states the cull. In
## play it answers what you do (data/handler.json), in a tone set by your
## corruption: approving and intimate when corrupt, flat when unaligned, cold
## and then hostile as you defy it. Never one of its last dozen lines; a
## minimum gap between lines and cooldowns per trigger. It also keeps the
## harvest tally (lives taken / spared) in the profile.
## Text subtitles for now (Hud.subtitle); a voice comes later.

const DATA := "res://data/handler.json"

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


func _ready() -> void:
	add_to_group("handler")
	var d: Variant = JSON.parse_string(FileAccess.get_file_as_string(DATA))
	_data = d if d is Dictionary else {}
	var story: Dictionary = Profile.read().get("story", {})
	harvested = int(story.get("harvested", 0))
	spared = int(story.get("spared", 0))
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
	_show(line, 4.0 + line.length() * 0.04)
	return line


func _show(line: String, seconds: float) -> void:
	var hud := get_tree().get_first_node_in_group("hud") as Hud
	if hud:
		hud.subtitle(line, seconds)


func _physics_process(dt: float) -> void:
	_clock += dt
	if not _intro.is_empty():
		_intro_t -= dt
		if _intro_t <= 0.0:
			var line: String = _intro.pop_front()
			_show(line, 4.2)
			_intro_t = 4.6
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
