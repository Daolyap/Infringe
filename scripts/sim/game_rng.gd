class_name GameRng
extends RefCounted
## The one source of gameplay randomness. Seeded, so a seed and the same
## inputs replay the same room. Cosmetic randomness uses FxRng instead, so
## visuals can never change gameplay or test outcomes.

var seed_value: int
var _rng := RandomNumberGenerator.new()


func _init(p_seed: int = 1) -> void:
	seed_value = p_seed
	_rng.seed = p_seed


## A child stream for one purpose ("room:3", "loot"). Children don't disturb
## the parent's sequence, so adding a new use of randomness elsewhere does not
## reshuffle existing rooms.
func fork(stream_name: String) -> GameRng:
	return GameRng.new(hash("%d/%s" % [seed_value, stream_name]))


func randf() -> float:
	return _rng.randf()


func randf_range(from: float, to: float) -> float:
	return _rng.randf_range(from, to)


## Inclusive at both ends.
func randi_range(from: int, to: int) -> int:
	return _rng.randi_range(from, to)


func chance(p: float) -> bool:
	return _rng.randf() < p


func pick(items: Array) -> Variant:
	assert(not items.is_empty(), "GameRng.pick on an empty array")
	return items[_rng.randi_range(0, items.size() - 1)]


func shuffle(items: Array) -> void:
	for i in range(items.size() - 1, 0, -1):
		var j := _rng.randi_range(0, i)
		var tmp: Variant = items[i]
		items[i] = items[j]
		items[j] = tmp


## For saves: the full generator state. The 64-bit state is a string, because
## JSON numbers lose precision past 2^53 and a resumed run would diverge.
func get_state() -> Dictionary:
	return {"seed": seed_value, "state": str(_rng.state)}


func set_state(d: Dictionary) -> void:
	seed_value = int(d["seed"])
	_rng.seed = seed_value
	_rng.state = String(d["state"]).to_int() if typeof(d["state"]) == TYPE_STRING else int(d["state"])
