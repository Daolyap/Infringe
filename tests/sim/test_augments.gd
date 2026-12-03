extends TestCase
## Augments: bought with essence, scale tuning from its base, never compound.


func test_buy_and_apply() -> void:
	Tuning.reload()
	Augments.reset()
	var st := {"essence": 500, "augments": {}}
	check(Augments.buy(st, "frame"), "afford level 1")
	check(int(st["essence"]) == 350 and int(st["augments"]["frame"]) == 1, "paid %d" % int(st["essence"]))
	check(Augments.buy(st, "frame"), "afford level 2")
	check(not Augments.buy(st, "frame"), "can't afford level 3 (%d left)" % int(st["essence"]))
	var base := Tuning.number("player.max_health")
	Augments.apply(st["augments"])
	near(Tuning.number("player.max_health"), base * 1.5, 0.01, "frame 2: +50%")
	Augments.apply(st["augments"])
	near(Tuning.number("player.max_health"), base * 1.5, 0.01, "applying twice doesn't compound")
	Augments.apply({})
	near(Tuning.number("player.max_health"), base, 0.01, "back to base")
	check(Augments.cost("frame", 3) == -1, "top level")
	Tuning.reload()
	Augments.reset()


## The skill tree: nodes need the ones above; unlock nodes open powers; in
## Sandbox every power is open; every scaled path is a real tuning number.
func test_skill_tree_requires_and_unlocks() -> void:
	Tuning.reload()
	Augments.reset()
	var st := {"essence": 5000, "augments": {}}
	check(not Augments.buy(st, "frost"), "frost needs heat vision first")
	check(not Augments.has_power(st["augments"], "frost", false), "frost locked")
	check(Augments.has_power(st["augments"], "frost", true), "open in sandbox")
	check(Augments.has_power(st["augments"], "strength", false), "strength is innate")
	check(Augments.buy(st, "laser"), "heat vision unlocks")
	check(Augments.has_power(st["augments"], "laser", false), "heat vision open")
	check(Augments.buy(st, "frost"), "then frost")
	check(Augments.cost("frost", 1) == -1, "an unlock is one level")
	for id: String in Augments.DEFS:
		var def: Dictionary = Augments.DEFS[id]
		check(Augments.BRANCHES.has(str(def.get("branch", ""))), "%s sits on a branch" % id)
		for r: String in def.get("requires", []):
			check(Augments.DEFS.has(r), "%s needs a real node (%s)" % [id, r])
		for path: String in def.get("scale", {}):
			check(Tuning.value(path) != null, "%s scales a real number (%s)" % [id, path])
		for path: String in def.get("add", {}):
			check(Tuning.value(path) != null, "%s adds to a real number (%s)" % [id, path])
	Tuning.reload()
	Augments.reset()


func test_the_sound_barrier_is_earned() -> void:
	Tuning.reload()
	Augments.reset()
	Augments.apply({})
	check(Tuning.number("flight.sonic") < 0.5, "no sound barrier at the start")
	check(Tuning.number("flight.meteor") == 0.0 and Tuning.number("flight.comet") == 0.0, "no meteor, no comet")
	var st := {"essence": 99999, "augments": {}}
	check(not Augments.buy(st, "sonic"), "it needs Burn Rate first")
	check(Augments.buy(st, "burn") and Augments.buy(st, "sonic"), "then it can be bought")
	check(not Augments.available(st["augments"], "comet"), "Comet waits on Meteor")
	Augments.buy(st, "meteor")
	Augments.buy(st, "meteor")
	Augments.buy(st, "comet")
	Augments.apply(st["augments"])
	check(Tuning.number("flight.sonic") > 0.5, "the barrier opens")
	check(Tuning.number("flight.meteor") == 2.0, "meteor at level 2")
	check(Tuning.number("flight.ram_hit_max_j") > Augments.base("flight.ram_hit_max_j") * 3.0, "comet lifts the ram cap")
	Augments.apply({})
	check(Tuning.number("flight.sonic") < 0.5 and Tuning.number("flight.comet") == 0.0, "and goes again without the levels")
	Tuning.reload()
	Augments.reset()
