class_name ScenarioState
extends RefCounted
## One seeded scenario's rules (M4, PLAN "M10" grows this): the definition
## (data/scenarios/<id>.json), a clock, a score from acts, and how it ends.
##   kind "score":   play until time runs out (or you go down); rank by score
##   kind "targets": put down every target before time runs out; win early,
##                   fail on time out or going down; time left adds points
## Ranks are minimum scores, S best. Pure data: the Scenario node feeds it.

var id := ""
var def: Dictionary = {}
var seed_value := 0
var time_left := 0.0
var score := 0
var counts: Dictionary = {}
var targets := 0
var state := "running"  ## running, won, failed, over
var corruption_start := 0.0


static func load_def(scenario_id: String) -> Dictionary:
	var f := FileAccess.open("res://data/scenarios/%s.json" % scenario_id, FileAccess.READ)
	if f == null:
		return {}
	var d: Variant = JSON.parse_string(f.get_as_text())
	return d if d is Dictionary else {}


static func ids() -> PackedStringArray:
	var out := PackedStringArray()
	for f in DirAccess.get_files_at("res://data/scenarios"):
		if f.ends_with(".json"):
			out.append(f.get_basename())
	out.sort()
	return out


func _init(scenario_id: String, p_seed: int) -> void:
	id = scenario_id
	def = load_def(scenario_id)
	seed_value = p_seed
	time_left = float(def.get("time_s", 120.0))
	if def.get("kind", "score") == "targets":
		var rng := GameRng.new(p_seed)
		targets = rng.randi_range(int(def.get("targets_min", 5)), int(def.get("targets_max", 8)))


func title() -> String:
	return str(def.get("title", id))


func running() -> bool:
	return state == "running"


## An act happened (Conscience act names). Returns the points it scored.
func note(act: String) -> int:
	if not running():
		return 0
	counts[act] = int(counts.get(act, 0)) + 1
	var pts := int((def.get("points", {}) as Dictionary).get(act, 0))
	score += pts
	if def.get("kind", "score") == "targets" and act == "guilty_kill" and remaining() <= 0:
		_finish("won")
	return pts


func remaining() -> int:
	return maxi(0, targets - int(counts.get("guilty_kill", 0)))


func tick(dt: float) -> void:
	if not running():
		return
	time_left = maxf(0.0, time_left - dt)
	if time_left <= 0.0:
		_finish("over" if def.get("kind", "score") == "score" else "failed")


## The player went down.
func player_down() -> void:
	if running():
		_finish("over" if def.get("kind", "score") == "score" else "failed")


func _finish(how: String) -> void:
	state = how
	if how == "won":
		score += int(time_left * float((def.get("points", {}) as Dictionary).get("time_left_s", 0)))


func rank() -> String:
	if state == "failed":
		return "F"
	var ranks: Dictionary = def.get("ranks", {})
	for r in ["S", "A", "B", "C", "D"]:
		if ranks.has(r) and score >= int(ranks[r]):
			return r
	return "D"


func clock_text() -> String:
	var t := int(ceilf(time_left))
	return "%d:%02d" % [t / 60, t % 60]
