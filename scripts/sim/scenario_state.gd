class_name ScenarioState
extends RefCounted
## One seeded scenario's rules (M4, PLAN "M10" grows this): the definition
## (data/scenarios/<id>.json), a clock, a score from acts, and how it ends.
##   kind "score":   play until time runs out (or you go down); rank by score
##   kind "targets": put down every target before time runs out; win early,
##                   fail on time out or going down; time left adds points
##   kind "quota":   the same, counting any of `target_acts` (harvest N
##                   lives, topple N buildings, cull N enforcers)
##   kind "specimen": take one marked person alive ("abduct"); "specimen_lost"
##                   (they died) fails it
## Assignments (PLAN D25) are these, handed out aboard the ship: `briefing`
## and `debrief` lines are the handler's; `sanctioned` false marks the ones
## the harvesters didn't ask for; `essence` is the reward (rank-scaled).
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
	if has_targets():
		var rng := GameRng.new(p_seed)
		targets = rng.randi_range(int(def.get("targets_min", 1)), int(def.get("targets_max", 1)))


## Kinds that end when a count is reached.
func has_targets() -> bool:
	return def.get("kind", "score") in ["targets", "quota", "specimen", "rival"]


## The acts that count toward the target.
func target_acts() -> Array:
	match def.get("kind", "score"):
		"specimen":
			return ["abduct"]
		"rival":
			return ["rival_defeated"]
		"targets":
			return def.get("target_acts", ["guilty_kill"])
	return def.get("target_acts", [])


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
	# `fail_on`: {act: most allowed}; one more fails it (Panic: too many dead).
	var lim: Dictionary = def.get("fail_on", {})
	if lim.has(act) and int(counts[act]) > int(lim[act]):
		_finish("failed")
	elif has_targets() and act in target_acts() and remaining() <= 0:
		_finish("won")
	elif act == "specimen_lost" and def.get("kind", "") == "specimen":
		_finish("failed")
	return pts


func remaining() -> int:
	var n := 0
	for a: String in target_acts():
		n += int(counts.get(a, 0))
	return maxi(0, targets - n)


## Essence (the harvest currency) this run earns: the definition's base by
## rank, nothing on a failure; unsanctioned work pays less.
func essence() -> int:
	if state == "failed" or state == "running":
		return 0
	var mult := {"S": 1.6, "A": 1.3, "B": 1.0, "C": 0.75, "D": 0.5}
	var base := float(def.get("essence", 100))
	return int(round(base * float(mult.get(rank(), 0.5))))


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
