extends TestCase
## Every sound event has its picked file (or a synth), and playing works.


func test_every_pick_loads() -> void:
	Sfx.load_defs()
	var defs: Dictionary = JSON.parse_string(FileAccess.get_file_as_string(Sfx.DATA))
	for e: String in defs:
		if e.begins_with("_") or (defs[e] as Dictionary).has("synth"):
			continue
		if bool((defs[e] as Dictionary).get("pool", false)):
			check(Sfx.candidates(e).size() >= 3, "%s: a pool of voices (%d)" % [e, Sfx.candidates(e).size()])
			continue
		var path := "res://assets/sfx/%s/%s.ogg" % [Sfx.dir_of(e), Sfx.pick(e)]
		check(ResourceLoader.exists(path), "%s -> %s" % [e, path])
		check(Sfx.candidates(e).size() >= 1, "%s has a file" % e)


func test_play_and_synth() -> void:
	var w := world()
	var s := Sfx.new()
	w.add_child(s)
	Sfx.at(w, "tinnitus")
	Sfx.at(w, "burst", Vector3(1, 0, 0))
	check(Sfx.recent.has("tinnitus") and Sfx.recent.has("burst"), "recorded")
	check(s._stream("tinnitus") is AudioStreamWAV, "tinnitus is made in code")


func test_loops_loop_and_pools_vary() -> void:
	var w := world()
	var s := Sfx.new()
	w.add_child(s)
	var amb := s.stream_for("amb_traffic", Sfx.pick("amb_traffic"))
	check(amb is AudioStreamOggVorbis and (amb as AudioStreamOggVorbis).loop, "ambience loops")
	check(amb.get_length() > 10.0, "a long bed (%.1f s)" % amb.get_length())
	var seen := {}
	for i in 30:
		seen[s._stream("scream_f")] = true
	check(seen.size() >= 3, "screams vary (%d different in 30)" % seen.size())
