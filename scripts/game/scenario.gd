class_name Scenario
extends Node
## Runs one seeded scenario (M4) on top of the sandbox: the rules are a
## ScenarioState (data/scenarios/<id>.json); this node sets the scene from
## the seed, feeds it the Conscience's acts, keeps the HUD line and marker
## current and shows the result with a rank. Started from F1 > Scenario.
##
##   rampage   score chaos before the clock runs out (heat starts at 1)
##   takedown  an armed gang (role "guilty") holds a street near you: put
##             them all down, spare the innocent
##   quota     harvest, terror, enforcers: reach a count of acts
##   specimen  a marked civilian: hold them (grab or telekinesis) while the
##             ship's beam locks on (`assign.specimen_lock_s`) to take them
##             alive; they go to the ship's tanks

signal finished(state: ScenarioState)


var current: ScenarioState
var gang: Array[Police] = []
var specimen: Civilian
var lock := 0.0  ## 0..1: the beam's lock on a held specimen
var _lock_beam: Beam
var site := Vector3.INF
var _conscience: Conscience
var _hud: Hud
var _player: Reaper
var _last_result := ""
var _shown := true  ## the current one's result has been shown


func _ready() -> void:
	add_to_group("scenario")
	var ids := ScenarioState.ids()
	DebugHook.pick(self, "Scenario", "Start", ids, func(i: int) -> String:
		var sd := int(Time.get_unix_time_from_system()) % 100000
		start(ids[i], sd)
		return "%s, seed %d" % [current.title(), sd])
	DebugHook.button(self, "Scenario", "End now", func() -> String:
		if current and current.running():
			current.time_left = 0.0
			current.tick(0.0)
		return "Ended")


func _bind() -> void:
	if _conscience == null:
		_conscience = get_tree().get_first_node_in_group("conscience") as Conscience
		if _conscience:
			_conscience.acted.connect(func(act: String, _at: Vector3) -> void:
				if current:
					current.note(act))
	if _hud == null:
		_hud = get_tree().get_first_node_in_group("hud") as Hud
	if _player == null:
		_player = get_tree().get_first_node_in_group("player") as Reaper
		if _player:
			_player.downed.connect(func() -> void:
				if current:
					current.player_down())


func running() -> bool:
	return current != null and current.running()


func start(id: String, seed_value: int) -> ScenarioState:
	_bind()
	_end_cleanup()
	current = ScenarioState.new(id, seed_value)
	_shown = false
	if _conscience:
		current.corruption_start = _conscience.morality.value
		_conscience.heat.clear()
		_conscience.heat.add(float(current.def.get("heat_start", 0.0)))
	site = Vector3.INF
	if current.def.get("kind", "") == "targets":
		_spawn_gang(GameRng.new(seed_value))
	elif current.def.get("kind", "") == "specimen":
		_spawn_specimen(GameRng.new(seed_value))
	elif current.def.get("kind", "") == "rival":
		var rd := get_tree().get_first_node_in_group("rival_director") as RivalDirector
		if rd:
			rd.send()
	if _hud:
		_hud.toast("%s\n%s\nSeed %d" % [current.title().to_upper(), str(current.def.get("brief", "")), seed_value], 4.0)
	Sfx.at(self, "scenario_start", Vector3.ZERO)
	return current


## Pavement spots between `near` and `far` metres from you, in a stable order.
func _spots(here: Vector3, near: float, far: float) -> Array[Vector3]:
	var spots: Array[Vector3] = []
	var city := get_tree().get_first_node_in_group("city") as City
	if city:
		for c: Vector2i in city.chunks:
			for sp: Vector3 in (city.chunks[c] as CityChunk).spec["spawns"]:
				var d := Vector2(sp.x - here.x, sp.z - here.z).length()
				if d > near and d < far:
					spots.append(sp)
	spots.sort_custom(func(a: Vector3, b: Vector3) -> bool: return a.x + a.z * 0.001 < b.x + b.z * 0.001)
	return spots


## The specimen: one civilian on a pavement 30-70 m away, marked.
func _spawn_specimen(rng: GameRng) -> void:
	if _player == null:
		return
	var here := _player.global_position
	var spots := _spots(here, 30.0, 70.0)
	var space := _player.get_world_3d().direct_space_state
	var p := Vector3.INF
	for tries in 12:
		if spots.is_empty():
			break
		var c: Vector3 = spots[rng.randi_range(0, spots.size() - 1)]
		if Civilian.spot_is_clear(space, c):
			p = c
			break
	if p == Vector3.INF:
		var a := rng.randf() * TAU
		p = Vector3(here.x + cos(a) * 40.0, 0.05, here.z + sin(a) * 40.0)
	var prng := RandomNumberGenerator.new()
	prng.seed = rng.randi_range(0, 2147483646)
	var city := get_tree().get_first_node_in_group("city") as City
	var parent: Node = city if city else get_parent()
	specimen = Civilian.spawn(parent, Ragdoll.random_civilian(prng), Transform3D(Basis(Vector3.UP, rng.randf() * TAU), p + Vector3.UP * 0.05))
	specimen.ragdoll.set_meta("specimen", true)
	lock = 0.0


## Is the specimen in the Reaper's grip (hands or mind)?
func specimen_held() -> bool:
	if not _alive(specimen) or _player == null:
		return false
	var r := specimen.ragdoll
	var st := _player.get_node_or_null("Strength") as Strength
	if st and is_instance_valid(st.held) and st.held is SegmentBody and (st.held as SegmentBody).ragdoll == r:
		return true
	var tk := _player.get_node_or_null("Telekinesis") as Telekinesis
	if tk:
		for h: Dictionary in tk.held:
			if h.get("ragdoll") == r:
				return true
	return false


func _alive(c: Civilian) -> bool:
	return is_instance_valid(c) and is_instance_valid(c.ragdoll) and c.ragdoll.is_alive()


func _specimen_step(dt: float) -> void:
	if not _alive(specimen):
		current.note("specimen_lost")
		specimen = null
		_drop_lock_beam()
		return
	var at := specimen.ragdoll.segment_position("torso_upper")
	if specimen_held():
		lock = minf(1.0, lock + dt / maxf(Tuning.number("assign.specimen_lock_s", 3.0), 0.1))
		if _lock_beam == null or not is_instance_valid(_lock_beam):
			_lock_beam = Beam.make(get_parent(), Vector3(at.x, at.y - 2.0, at.z), 120.0, 0.9, Color(1.0, 0.25, 0.3), 1.0)
			Sfx.at(self, "tk_push", at, {"pitch": 0.5})
		_lock_beam.global_position = Vector3(at.x, at.y - 2.0, at.z)
		_lock_beam.target = 0.4 + lock * 1.4
	else:
		lock = maxf(0.0, lock - dt * 0.35)
		_drop_lock_beam()
	if lock >= 1.0:
		_abduct()


func _drop_lock_beam() -> void:
	if _lock_beam and is_instance_valid(_lock_beam):
		_lock_beam.fade(0.4)
	_lock_beam = null


## Taken: up the beam and gone, into the ship's tanks.
func _abduct() -> void:
	var r := specimen.ragdoll
	var at := r.segment_position("torso_upper")
	var v := Voyage.of(get_tree())
	if v:
		v.add_specimen(r.variant, r.look_seed)
	var b := Beam.make(get_parent(), Vector3(at.x, at.y - 2.0, at.z), 120.0, 1.1, Color(1.0, 0.25, 0.3), 1.0)
	b.target = 2.0
	b.life = 1.6
	Sfx.at(self, "tk_push", at, {"pitch": 0.35, "volume_db": 3.0})
	var st := _player.get_node_or_null("Strength") as Strength if _player else null
	if st and is_instance_valid(st.held) and st.held is SegmentBody and (st.held as SegmentBody).ragdoll == r:
		st.held = null
	var tk := _player.get_node_or_null("Telekinesis") as Telekinesis if _player else null
	if tk:
		tk.drop()
	r.queue_free()
	specimen = null
	_drop_lock_beam()
	current.note("abduct")


## The gang: a few metres apart around a spot on the pavement 35-70 m from you.
func _spawn_gang(rng: GameRng) -> void:
	if _player == null:
		return
	var here := _player.global_position
	var spots: Array[Vector3] = []
	var city := get_tree().get_first_node_in_group("city") as City
	if city:
		for c: Vector2i in city.chunks:
			for sp: Vector3 in (city.chunks[c] as CityChunk).spec["spawns"]:
				var d := Vector2(sp.x - here.x, sp.z - here.z).length()
				if d > 35.0 and d < 70.0:
					spots.append(sp)
	spots.sort_custom(func(a: Vector3, b: Vector3) -> bool: return a.x + a.z * 0.001 < b.x + b.z * 0.001)
	if spots.is_empty():
		var a := rng.randf() * TAU
		site = Vector3(here.x + cos(a) * 45.0, 0.0, here.z + sin(a) * 45.0)
	else:
		site = spots[rng.randi_range(0, spots.size() - 1)]
	var parent: Node = city if city else get_parent()
	var prng := RandomNumberGenerator.new()
	prng.seed = rng.randi_range(0, 2147483646)
	var space := _player.get_world_3d().direct_space_state
	for i in current.targets:
		# Stand on the street (pavement, road), never on a car, in nobody.
		var p := site
		for tries in 10:
			var c := site + Vector3(rng.randf_range(-7, 7), 0, rng.randf_range(-7, 7))
			var q := PhysicsRayQueryParameters3D.create(Vector3(c.x, 30.0, c.z), Vector3(c.x, -10.0, c.z), 1)
			var hit := space.intersect_ray(q)
			if hit.is_empty() or (hit["position"] as Vector3).y > 0.5:
				continue
			c = hit["position"]
			if Civilian.spot_is_clear(space, c):
				p = c
				break
		var face := here - p
		var g := Police.spawn_officer(parent, Transform3D(Basis(Vector3.UP, atan2(face.x, face.z) + rng.randf_range(-1.2, 1.2)), p + Vector3.UP * 0.05), prng, "guilty", Police.GANG)
		gang.append(g)


func _physics_process(dt: float) -> void:
	if current == null:
		return
	if current.running():
		current.tick(dt)
		if current.running() and current.def.get("kind", "") == "specimen":
			_specimen_step(dt)
		_update_hud()
	if not current.running() and not _shown:
		_shown = true
		_finish()


func _update_hud() -> void:
	if _hud == null:
		return
	_hud.objective = "%s  %s" % [current.title().to_upper(), current.clock_text()]
	var kind := str(current.def.get("kind", ""))
	if kind == "targets":
		_hud.objective_sub = "Gang left %d   Innocents killed %d   Score %d" % [current.remaining(), int(current.counts.get("innocent_kill", 0)), current.score]
		_hud.marker = _gang_centre()
	elif kind == "rival":
		var rd2 := get_tree().get_first_node_in_group("rival_director") as RivalDirector
		var rv := rd2.active if rd2 else null
		_hud.objective_sub = "Kill it" if is_instance_valid(rv) and not rv.broken else "It's broken: finish it"
		_hud.marker = rv.ragdoll.segment_position("head") + Vector3.UP * 0.8 if is_instance_valid(rv) and is_instance_valid(rv.ragdoll) and rv.ragdoll.is_alive() else Vector3.INF
	elif kind == "quota":
		_hud.objective_sub = "%s %d / %d   Score %d" % [str(current.def.get("count_label", "Harvested")), current.targets - current.remaining(), current.targets, current.score]
		_hud.marker = Vector3.INF
	elif kind == "specimen":
		var held := specimen_held()
		_hud.objective_sub = ("BEAM LOCK %d%%: hold on" % int(lock * 100.0)) if held or lock > 0.01 else "Take the marked one alive: grab them or lift them"
		_hud.marker = specimen.ragdoll.segment_position("head") + Vector3.UP * 0.6 if _alive(specimen) else Vector3.INF
	else:
		_hud.objective_sub = "Score %d   Kills %d" % [current.score, int(current.counts.get("innocent_kill", 0)) + int(current.counts.get("police_kill", 0)) + int(current.counts.get("guilty_kill", 0))]
		_hud.marker = Vector3.INF


## Where the living gang are (the marker points there).
func _gang_centre() -> Vector3:
	var sum := Vector3.ZERO
	var n := 0
	for g in gang:
		if is_instance_valid(g) and is_instance_valid(g.ragdoll) and g.ragdoll.is_alive():
			sum += g.ragdoll.home.origin
			n += 1
	return sum / n + Vector3.UP * 2.2 if n > 0 else Vector3.INF


func _finish() -> void:
	var s := current
	var head := "%s  -  %s" % [s.title().to_upper(), "FAILED" if s.state == "failed" else "RANK " + s.rank()]
	var parts: PackedStringArray = ["Score %d" % s.score]
	if s.def.get("kind", "") == "targets":
		parts.append("Gang %d/%d" % [s.targets - s.remaining(), s.targets])
	parts.append("Innocents %d" % int(s.counts.get("innocent_kill", 0)))
	parts.append("Police %d" % int(s.counts.get("police_kill", 0)))
	if s.state == "won":
		parts.append("Time left %s" % s.clock_text())
	var line3 := ""
	if _conscience:
		var m := _conscience.morality
		line3 = "Corruption %+.1f  ->  %+.1f  (%s)" % [s.corruption_start, m.value, m.stage()]
	var best := _save_best(s)
	_last_result = "%s\n%s\n%s\nSeed %d%s" % [head, "   ".join(parts), line3, s.seed_value, "   NEW BEST" if best else ""]
	if _hud:
		_hud.objective = ""
		_hud.objective_sub = ""
		_hud.marker = Vector3.INF
		if Voyage.of(get_tree()) == null:
			_hud.toast(_last_result, 8.0)  # with a ship, the debrief shows it
	Sfx.at(self, "scenario_end", Vector3.ZERO)
	for g in gang:
		if is_instance_valid(g) and is_instance_valid(g.ragdoll) and g.ragdoll.is_alive():
			g.give_up()
	finished.emit(s)


## Stop the running one without a result (pause menu).
func abandon() -> void:
	if current and current.running():
		current.state = "over"
		_shown = true
	_end_cleanup()
	current = null
	if _hud:
		_hud.objective = ""
		_hud.objective_sub = ""
		_hud.marker = Vector3.INF
		_hud.toast("Scenario abandoned", 2.0)


func result_text() -> String:
	return _last_result


func _end_cleanup() -> void:
	_drop_lock_beam()
	specimen = null
	lock = 0.0
	for g in gang:
		if is_instance_valid(g) and is_instance_valid(g.ragdoll) and g.ragdoll.is_alive():
			g.ragdoll.queue_free()
	gang.clear()


## Best score per scenario in the profile. True on a new best.
func _save_best(s: ScenarioState) -> bool:
	if s.state == "failed" or not Profile.enabled:
		return false
	var prof := Profile.read()
	var best: Dictionary = prof.get("best", {})
	var prev: Dictionary = best.get(s.id, {})
	if prev.is_empty() or s.score > int(prev.get("score", -1000000)):
		best[s.id] = {"score": s.score, "rank": s.rank(), "seed": s.seed_value}
		prof["best"] = best
		if _conscience:
			prof["morality"] = _conscience.morality.to_dict()
		Profile.write(prof)
		return true
	return false
