extends TestCase
## Every sound event has its picked file (or a synth), and playing works.


func test_every_pick_loads() -> void:
	Sfx.load_defs()
	var defs: Dictionary = JSON.parse_string(FileAccess.get_file_as_string(Sfx.DATA))
	for e: String in defs:
		if e.begins_with("_") or (defs[e] as Dictionary).has("synth"):
			continue
		var path := "res://assets/sfx/%s/%s.ogg" % [Sfx.dir_of(e), Sfx.pick(e)]
		check(ResourceLoader.exists(path), "%s -> %s" % [e, path])
		check(Sfx.candidates(e).size() >= 2, "%s has alternatives" % e)


func test_play_and_synth() -> void:
	var w := world()
	var s := Sfx.new()
	w.add_child(s)
	Sfx.at(w, "tinnitus")
	Sfx.at(w, "burst", Vector3(1, 0, 0))
	check(Sfx.recent.has("tinnitus") and Sfx.recent.has("burst"), "recorded")
	check(s._stream("tinnitus") is AudioStreamWAV, "tinnitus is made in code")
