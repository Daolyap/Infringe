extends TestCase
## Corruption and heat rules (PLAN D18).


func test_innocent_kills_corrupt() -> void:
	var m := Morality.new()
	m.act("innocent_kill")
	near(m.value, Morality.base_delta("innocent_kill"), 0.001, "after one kill")
	check(m.value > 0.0, "an innocent kill corrupts")
	check(int(m.counts["innocent_kill"]) == 1, "counted")


func test_redemption_costs_more_when_corrupt() -> void:
	var a := Morality.new()
	a.value = 10.0
	var small := -a.act("save")
	var b := Morality.new()
	b.value = 80.0
	var big := -b.act("save")
	note("redeem at 10: %.2f, at 80: %.2f" % [small, big])
	check(big < small * 0.6, "a deeply corrupt Reaper redeems far more slowly")
	# Corrupting further is never discounted.
	var c := Morality.new()
	c.value = 80.0
	near(c.act("innocent_kill"), Morality.base_delta("innocent_kill"), 0.001, "full corruption step")


func test_clamped_and_decays_slowly() -> void:
	var m := Morality.new()
	m.act("innocent_kill", 100.0)
	near(m.value, 100.0, 0.001, "clamped")
	for i in 600:
		m.tick(0.1)  # one minute
	check(m.value < 100.0 and m.value > 99.0, "fades, but slowly (%.2f)" % m.value)


func test_feel_inverts_with_corruption() -> void:
	var m := Morality.new()
	near(m.innocent_feel(), -1.0, 0.001, "clean: feels wrong")
	m.value = 100.0
	near(m.innocent_feel(), 1.0, 0.001, "corrupt: feels rewarding")
	m.value = -50.0
	near(m.innocent_feel(), -1.0, 0.001, "saviour: feels wrong")
	check(m.stage() == "Saviour" or m.stage() == "Guardian", "saviour stage")


func test_round_trip() -> void:
	var m := Morality.new()
	m.act("innocent_kill", 3.0)
	var n := Morality.new()
	n.from_dict(JSON.parse_string(JSON.stringify(m.to_dict())))
	near(n.value, m.value, 0.001, "value")


func test_heat_stars_and_cooling() -> void:
	var h := Heat.new()
	var seen: Array[int] = []
	h.stars_changed.connect(func(s: int) -> void: seen.append(s))
	for i in 3:
		h.act("innocent_kill")
	check(h.stars() == 1, "three kills: one star (%d, heat %.2f)" % [h.stars(), h.value])
	check(seen == [1], "signalled once")
	h.add(10.0)
	check(h.stars() == 5, "capped at five")
	# Quiet: nothing happens before the cool-down, then it drops.
	for i in int(Heat.k("cool_after_s", 20.0) * 10.0) - 5:
		h.tick(0.1)
	check(h.stars() == 5, "hot until the quiet spell is over")
	for i in 600:
		h.tick(0.1)
	check(h.stars() < 5, "cools after (%d)" % h.stars())
	h.act("police_kill")
	check(not h.cooling(), "new mayhem stops the cooling")
