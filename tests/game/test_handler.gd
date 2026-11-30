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


## Line ids match tools/voice_script (md5 of the UTF-8 text), so a take
## recorded from the script plays for that line.
func test_line_ids_match_the_recording_script() -> void:
	check(Handler.line_id("intro", "Reaper. You are awake.") == "intro-a57126", "id %s" % Handler.line_id("intro", "Reaper. You are awake."))
	var script := FileAccess.get_file_as_string("res://docs/voice/handler_script.md")
	var d: Dictionary = JSON.parse_string(FileAccess.get_file_as_string(Handler.DATA))
	var missing := 0
	for trig: String in d["lines"]:
		for tone: String in d["lines"][trig]:
			for l: String in d["lines"][trig][tone]:
				if not script.contains("`%s`" % Handler.line_id("%s-%s" % [trig, tone], l)):
					missing += 1
	check(missing == 0, "every line is in the recording script (%d missing: run tools/voice_script)" % missing)


func test_scripted_speech_sets_the_id_and_speaks() -> void:
	Tuning.reload()
	Profile.enabled = false
	var w := world()
	var h := Handler.new()
	w.add_child(h)
	await ticks(2)
	var t := h.speak("brief-harvest", "Your first quota, Reaper.")
	check(t > 1.0, "lasts %.1f s" % t)
	check(h.last_id == Handler.line_id("brief-harvest", "Your first quota, Reaper."), "id %s" % h.last_id)
	check(h.speaking() and h.level() > 0.0, "speaking")
	await ticks(int(t * 60.0) + 10)
	check(not h.speaking(), "done")


## Story beats: told once, in order of their conditions, and they unlock.
func test_story_beats() -> void:
	Tuning.reload()
	Profile.enabled = false
	var w := world()
	var con := Conscience.new()
	w.add_child(con)
	var h := Handler.new()
	w.add_child(h)
	await ticks(3)
	check(h.next_beat().is_empty(), "nothing to tell at the start")
	h.harvested = 5
	var b := h.next_beat()
	check(str(b.get("id", "")) == "first_harvest", "the first harvest beat (%s)" % str(b.get("id", "")))
	var t := h.tell(b)
	check(t > 5.0 and h.beat_seen("first_harvest"), "told (%.1f s) and remembered" % t)
	check(h.next_beat().is_empty(), "not again")
	h.harvested = 40
	check(str(h.next_beat().get("id", "")) == "who_you_were", "the next one at 40")
