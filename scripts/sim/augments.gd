class_name Augments
extends RefCounted
## Upgrades bought with essence aboard the ship (PLAN D25: Destroy All
## Humans' upgrade bench). Each scales a few tuning numbers from their base
## value (defaults plus the tuning panel's saved overrides), so the tuning
## panel and augments don't fight. Levels live in the profile ("augments").
## Pure rules: the terminal buys, the Voyage applies on every descent.

const DEFS := {
	"frame": {"title": "Dense Frame", "text": "More health.", "costs": [150, 320, 600],
		"scale": {"player.max_health": 0.25}},
	"hunger": {"title": "Hunger", "text": "Heal faster, sooner.", "costs": [120, 260, 480],
		"scale": {"player.regen_per_s": 0.4, "player.regen_delay_s": -0.18}},
	"hands": {"title": "Heavier Hands", "text": "Harder punches and slams.", "costs": [180, 380, 700],
		"scale": {"strength.jab_j": 0.22, "strength.haymaker_j": 0.22, "strength.slam_j_per_mps": 0.2, "strength.throw_speed": 0.1}},
	"grasp": {"title": "Wider Grasp", "text": "Telekinesis reaches further and holds more.", "costs": [180, 380, 700],
		"scale": {"tk.reach": 0.15, "tk.max_items": 0.34, "tk.fling_speed": 0.12}},
	"burn": {"title": "Burn Rate", "text": "Faster flight, harder rams.", "costs": [160, 340, 640],
		"scale": {"flight.speed": 0.1, "flight.boost_speed": 0.12, "flight.ram_hit_max_j": 0.25}},
}

static var _base: Dictionary = {}


static func ids() -> PackedStringArray:
	return PackedStringArray(DEFS.keys())


static func max_level(id: String) -> int:
	return (DEFS[id]["costs"] as Array).size()


## Cost of the next level, or -1 at the top.
static func cost(id: String, level: int) -> int:
	var c: Array = DEFS[id]["costs"]
	return int(c[level]) if level < c.size() else -1


## Buy the next level of `id` from `state` ({"essence": n, "augments": {id: lvl}}).
## Returns true and changes `state` if it could be afforded.
static func buy(state: Dictionary, id: String) -> bool:
	var levels: Dictionary = state.get("augments", {})
	var lvl := int(levels.get(id, 0))
	var c := cost(id, lvl)
	if c < 0 or int(state.get("essence", 0)) < c:
		return false
	state["essence"] = int(state.get("essence", 0)) - c
	levels[id] = lvl + 1
	state["augments"] = levels
	return true


## The base (un-augmented) value of a tuning path, remembered the first time.
static func base(path: String) -> float:
	if not _base.has(path):
		_base[path] = Tuning.number(path)
	return float(_base[path])


## Set every augmented tuning number from its base and the levels.
static func apply(levels: Dictionary, absorbed: Array = []) -> void:
	# Rival powers taken (M9) multiply on top: the Paragon's resolve, Carrion's hunger.
	var extra := {}
	if absorbed.has("paragon"):
		extra["player.damage_taken_k"] = 0.75
	if absorbed.has("carrion"):
		extra["player.regen_per_s"] = 2.0
		extra["strength.harvest_essence"] = 1.5
	for path: String in extra:
		if not _scaled_by_augments(path):
			Tuning.set_value(path, base(path) * float(extra[path]))
	for id: String in DEFS:
		var lvl := int(levels.get(id, 0))
		var sc: Dictionary = DEFS[id]["scale"]
		for path: String in sc:
			var v := base(path) * maxf(0.1, 1.0 + float(sc[path]) * lvl)
			if path == "tk.max_items":
				v = roundf(v)
			Tuning.set_value(path, v * float(extra.get(path, 1.0)))


static func _scaled_by_augments(path: String) -> bool:
	for id: String in DEFS:
		if (DEFS[id]["scale"] as Dictionary).has(path):
			return true
	return false


## Forget the remembered bases (after Tuning.reload in tests).
static func reset() -> void:
	_base.clear()
