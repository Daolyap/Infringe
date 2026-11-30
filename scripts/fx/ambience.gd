class_name Ambience
extends Node
## The city's sound beds (owner: "ambience, sirens" missing). Looping beds,
## blended by where you are and what's happening:
##   traffic  street level, fading as you climb; silent on the range
##   wind     grows with height (rooftops, leaps)
##   siren    from the police themselves (the nearest responding officer), in
##            the scene: it stays where they are, it doesn't follow you
## (A flat crowd-panic bed was removed: unplaced voices read as voices in
## your head. Panic is heard from the people panicking.)
## Smoothly faded (no snapping). Volumes in data/sfx.json, blend in "ambience".

var _beds := {}    # event -> AudioStreamPlayer
var _gain := {}    # event -> current linear gain
var _siren: AudioStreamPlayer3D
var _siren_gain := 0.0
var _t := 0.0


func _ready() -> void:
	add_to_group("ambience")
	Sfx.load_defs()
	var sfx := get_tree().get_first_node_in_group("sfx") as Sfx
	if sfx == null:
		return
	for ev: String in ["amb_traffic", "amb_wind"]:
		var p := AudioStreamPlayer.new()
		p.stream = sfx.stream_for(ev, Sfx.pick(ev))
		p.bus = "Sfx"
		p.volume_db = -80.0
		add_child(p)
		if p.stream:
			p.play(FxRng.randf() * maxf(p.stream.get_length() - 1.0, 0.0))
		_beds[ev] = p
		_gain[ev] = 0.0
	_siren = AudioStreamPlayer3D.new()
	_siren.stream = sfx.stream_for("siren", Sfx.pick("siren"))
	_siren.bus = "Sfx"
	_siren.unit_size = float(Sfx.def_of("siren").get("unit_size", 30.0))
	_siren.max_distance = 400.0
	_siren.volume_db = -80.0
	add_child(_siren)


func gain(ev: String) -> float:
	return float(_gain.get(ev, 0.0)) if ev != "siren" else _siren_gain


func _process(dt: float) -> void:
	var cam := get_viewport().get_camera_3d()
	if cam == null or _beds.is_empty():
		return
	var eye := cam.global_position
	var in_city := not City.RESERVED.has_point(Vector2(eye.x, eye.z))
	var height := clampf(eye.y / 60.0, 0.0, 1.0)
	# Speed roars: flying fast fills the wind bed.
	var pl := get_tree().get_first_node_in_group("player") as CharacterBody3D
	var rush := clampf(pl.velocity.length() / 70.0, 0.0, 1.0) if pl else 0.0
	var want := {
		"amb_traffic": (1.0 - height * 0.8) if in_city else 0.0,
		"amb_wind": maxf(0.25 + height * 0.75, rush * 1.6),
	}
	if Voyage.is_aboard(get_tree()):
		want = {"amb_traffic": 0.0, "amb_wind": 0.0}
	var k := 1.0 - exp(-dt * 1.5)
	for ev: String in _beds:
		_gain[ev] = lerpf(float(_gain[ev]), float(want[ev]), k)
		var g: float = _gain[ev]
		var bed := _beds[ev] as AudioStreamPlayer
		bed.volume_db = float(Sfx.def_of(ev).get("volume_db", -12.0)) + linear_to_db(maxf(g, 0.0001))
		# A silent bed stops (aboard the ship, out of the city): no playback
		# kept alive for nothing; it picks up again when it's wanted.
		if g < 0.003 and bed.playing:
			bed.stop()
		elif g >= 0.003 and not bed.playing and bed.stream:
			bed.play()
	_update_siren(eye, dt)


func _update_siren(eye: Vector3, dt: float) -> void:
	var cs := get_tree().get_first_node_in_group("conscience") as Conscience
	var stars := cs.heat.stars() if cs else 0
	# The nearest responding officer carries the siren (a world position that
	# moves with them, never with you).
	var best: Police = null
	var bd := INF
	for p: Police in get_tree().get_nodes_in_group("police"):
		if p.unit != "gang" and is_instance_valid(p.ragdoll) and p.ragdoll.is_alive():
			var d := p.ragdoll.home.origin.distance_to(eye)
			if d < bd:
				bd = d
				best = p
	# A cruiser on its way is louder and takes the siren first.
	var at := best.ragdoll.home.origin + Vector3.UP * 2.0 if best else Vector3.INF
	for car: Node3D in get_tree().get_nodes_in_group("siren_car"):
		var d := car.global_position.distance_to(eye)
		if d < bd + 30.0:
			bd = d - 30.0
			at = car.global_position + Vector3.UP * 1.8
	var want := clampf(stars / 3.0, 0.0, 1.0) if stars > 0 and at != Vector3.INF else 0.0
	_siren_gain = lerpf(_siren_gain, want, 1.0 - exp(-dt * 0.8))
	if _siren_gain > 0.01 and _siren.stream and at != Vector3.INF:
		_siren.global_position = at
		_siren.volume_db = float(Sfx.def_of("siren").get("volume_db", -8.0)) + linear_to_db(_siren_gain)
		if not _siren.playing:
			_siren.play()
	elif _siren.playing and _siren_gain <= 0.01:
		_siren.stop()


## Stop the loops before the tree goes: a stream still playing at exit leaks.
func _exit_tree() -> void:
	for p: AudioStreamPlayer in _beds.values():
		p.stop()
		p.stream = null
	if _siren:
		_siren.stop()
		_siren.stream = null
