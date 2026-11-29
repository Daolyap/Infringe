extends TestCase
## The handler answers what you do, in a tone set by your corruption, never
## repeating itself soon; it keeps the harvest tally.


func test_tone_and_no_repeats() -> void:
	Tuning.reload()
	Profile.enabled = false
	var w := world()
	var con := Conscience.new()
	w.add_child(con)
	var h := Handler.new()
	w.add_child(h)
	await ticks(3)
	con.morality.value = 80.0
	check(h.tone() == "corrupt", "corrupt tone at +80")
	con.morality.value = -80.0
	check(h.tone() == "hostile", "hostile tone at -80")
	con.morality.value = 80.0
	Tuning.set_value("handler.min_gap_s", 0.0)
	Tuning.set_value("handler.cooldown_s", 0.0)
	var said := {}
	for i in 8:
		var l := h.say("innocent_kill")
		check(l != "" and not said.has(l), "a fresh line (%s)" % l)
		said[l] = true
	h._on_act("save", Vector3.ZERO)
	h._on_act("innocent_kill", Vector3.ZERO)
	check(h.spared == 1 and h.harvested == 1, "tally kept")
	Tuning.reload()
