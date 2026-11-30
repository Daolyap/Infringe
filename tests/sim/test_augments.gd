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
