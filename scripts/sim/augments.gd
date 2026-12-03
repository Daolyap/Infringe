class_name Augments
extends RefCounted
## Upgrades bought with essence aboard the ship (PLAN D25: Destroy All
## Humans' upgrade bench). Each scales a few tuning numbers from their base
## value (defaults plus the tuning panel's saved overrides), so the tuning
## panel and augments don't fight. Levels live in the profile ("augments").
## Pure rules: the terminal buys, the Voyage applies on every descent.

## The skill tree (owner, 2026-12-02: "progression, skill tree, upgrades,
## freedom"): branches of nodes; a node needs every id in "requires" at
## level 1 or more; "unlock" nodes open a power (one level). In Sandbox
## (Settings) every power is open and the tree only upgrades.
const BRANCHES := ["BODY", "STRENGTH", "MIND", "ELEMENTS", "PLAGUE", "FLIGHT & TIME"]
const DEFS := {
	"frame": {"branch": "BODY", "title": "Dense Frame", "text": "More health.", "costs": [150, 320, 600],
		"scale": {"player.max_health": 0.25}},
	"hunger": {"branch": "BODY", "title": "Hunger", "text": "Heal faster, sooner.", "costs": [120, 260, 480], "requires": ["frame"],
		"scale": {"player.regen_per_s": 0.4, "player.regen_delay_s": -0.18}},
	"reflex": {"branch": "BODY", "title": "Reflex", "text": "Longer dodges, sooner again.", "costs": [200, 420], "requires": ["hunger"],
		"scale": {"dodge.iframe_s": 0.3, "dodge.cooldown_s": -0.25}},
	"hands": {"branch": "STRENGTH", "title": "Heavier Hands", "text": "Harder punches and slams.", "costs": [180, 380, 700],
		"scale": {"strength.jab_j": 0.22, "strength.haymaker_j": 0.22, "strength.slam_j_per_mps": 0.2, "strength.throw_speed": 0.1}},
	"quake": {"branch": "STRENGTH", "title": "Quake", "text": "Wider slams; takedowns hit harder.", "costs": [260, 520], "requires": ["hands"],
		"scale": {"strength.slam_radius": 0.3, "clash.slam_j": 0.3}},
	"harvester": {"branch": "STRENGTH", "title": "Harvester", "text": "More souls from every harvest.", "costs": [300, 600], "requires": ["quake"],
		"scale": {"strength.harvest_essence": 0.35}},
	"grasp": {"branch": "MIND", "title": "Wider Grasp", "text": "Telekinesis reaches further and holds more.", "costs": [180, 380, 700],
		"scale": {"tk.reach": 0.15, "tk.max_items": 0.34, "tk.fling_speed": 0.12}},
	"mind": {"branch": "MIND", "title": "Dominion", "text": "Unlock MIND CONTROL (8): take a person and turn them on their own.", "costs": [350], "requires": ["grasp"], "unlock": "mind"},
	"legion": {"branch": "MIND", "title": "Legion", "text": "More thralls, held longer.", "costs": [300, 600], "requires": ["mind"],
		"scale": {"mind.max": 0.34, "mind.duration_s": 0.3}},
	"laser": {"branch": "ELEMENTS", "title": "Heat Vision", "text": "Unlock HEAT VISION (4).", "costs": [200], "unlock": "laser"},
	"frost": {"branch": "ELEMENTS", "title": "Frost", "text": "Unlock FROST (5): freeze them solid, then shatter them.", "costs": [280], "requires": ["laser"], "unlock": "frost"},
	"lightning": {"branch": "ELEMENTS", "title": "Chain Lightning", "text": "Unlock LIGHTNING (6).", "costs": [320], "requires": ["frost"], "unlock": "lightning"},
	"fire": {"branch": "ELEMENTS", "title": "Pyre", "text": "Unlock FIRE (7): set them running.", "costs": [360], "requires": ["lightning"], "unlock": "fire"},
	"focus": {"branch": "ELEMENTS", "title": "Focus", "text": "Every element burns longer and harder.", "costs": [260, 520, 900], "requires": ["laser"],
		"scale": {"laser.j_per_s": 0.2, "laser.max_s": 0.2, "frost.freeze_s": -0.15, "lightning.chain": 0.2, "pyro.j_per_s": 0.2}},
	"radiation": {"branch": "PLAGUE", "title": "Fallout", "text": "Unlock RADIATION (9): a dose they don't walk off.", "costs": [300], "unlock": "radiation"},
	"poison": {"branch": "PLAGUE", "title": "Miasma", "text": "Unlock POISON (0): clouds that linger.", "costs": [300], "requires": ["radiation"], "unlock": "poison"},
	"virulence": {"branch": "PLAGUE", "title": "Virulence", "text": "Stronger doses, longer clouds.", "costs": [280, 560], "requires": ["poison"],
		"scale": {"rad.per_s": 0.3, "poison.per_s": 0.3, "poison.cloud_s": 0.35}},
	"burn": {"branch": "FLIGHT & TIME", "title": "Burn Rate", "text": "Faster flight, harder rams.", "costs": [160, 340, 640],
		"scale": {"flight.speed": 0.1, "flight.boost_speed": 0.12, "flight.ram_hit_max_j": 0.25}},
	"sonic": {"branch": "FLIGHT & TIME", "title": "Sound Barrier", "text": "Boost through the sound barrier: the boom knocks them flat and blows the glass out. It strains you; ease off to cool.", "costs": [380], "requires": ["burn"],
		"add": {"flight.sonic": 1.0}},
	"meteor": {"branch": "FLIGHT & TIME", "title": "Meteor", "text": "Come down from speed and the street goes with you: wider craters, everything thrown.", "costs": [320, 620], "requires": ["sonic"],
		"add": {"flight.meteor": 1.0}},
	"comet": {"branch": "FLIGHT & TIME", "title": "Comet", "text": "At full speed you go through people, not into them; punches carry your speed.", "costs": [480, 820], "requires": ["meteor"],
		"scale": {"flight.ram_hit_max_j": 3.0}, "add": {"flight.comet": 1.0}},
	"time": {"branch": "FLIGHT & TIME", "title": "Stillness", "text": "Unlock TIME BEND (T): the world slows, you don't.", "costs": [400], "requires": ["burn"], "unlock": "time"},
	"eternity": {"branch": "FLIGHT & TIME", "title": "Eternity", "text": "Bend time longer, refill sooner.", "costs": [320, 640], "requires": ["time"],
		"scale": {"time.max_s": 0.35, "time.refill_s": -0.2}},
}
## Powers open from the start (the ship gave you these).
const INNATE := ["strength", "telekinesis", "beam"]

static var _base: Dictionary = {}


static func ids() -> PackedStringArray:
	return PackedStringArray(DEFS.keys())


static func max_level(id: String) -> int:
	return (DEFS[id]["costs"] as Array).size()


## Cost of the next level, or -1 at the top.
static func cost(id: String, level: int) -> int:
	var c: Array = DEFS[id]["costs"]
	return int(c[level]) if level < c.size() else -1


## Every node `id` needs is bought (level 1+).
static func available(levels: Dictionary, id: String) -> bool:
	for r: String in DEFS[id].get("requires", []):
		if int(levels.get(r, 0)) < 1:
			return false
	return true


## Is `power` open: innate, unlocked in the tree, or everything (sandbox)?
static func has_power(levels: Dictionary, power: String, sandbox: bool) -> bool:
	if sandbox or INNATE.has(power):
		return true
	for id: String in DEFS:
		if str(DEFS[id].get("unlock", "")) == power:
			return int(levels.get(id, 0)) >= 1
	return true  # nothing gates it


## The nodes of a branch, in tree order (requirements before what needs them).
static func branch(name: String) -> PackedStringArray:
	var out := PackedStringArray()
	for id: String in DEFS:
		if str(DEFS[id].get("branch", "")) == name:
			out.append(id)
	return out


## Buy the next level of `id` from `state` ({"essence": n, "augments": {id: lvl}}).
## Returns true and changes `state` if it could be afforded (and its
## requirements are bought).
static func buy(state: Dictionary, id: String) -> bool:
	var levels: Dictionary = state.get("augments", {})
	var lvl := int(levels.get(id, 0))
	var c := cost(id, lvl)
	if c < 0 or int(state.get("essence", 0)) < c or not available(levels, id):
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
		var sc: Dictionary = DEFS[id].get("scale", {})
		for path: String in sc:
			var v := base(path) * maxf(0.1, 1.0 + float(sc[path]) * lvl)
			if path in ["tk.max_items", "mind.max", "lightning.chain"]:
				v = roundf(v)
			Tuning.set_value(path, v * float(extra.get(path, 1.0)))
		# Switches and steps: base plus so much per level.
		var add: Dictionary = DEFS[id].get("add", {})
		for path2: String in add:
			Tuning.set_value(path2, base(path2) + float(add[path2]) * lvl)


static func _scaled_by_augments(path: String) -> bool:
	for id: String in DEFS:
		if (DEFS[id].get("scale", {}) as Dictionary).has(path):
			return true
	return false


## Forget the remembered bases (after Tuning.reload in tests).
static func reset() -> void:
	_base.clear()
