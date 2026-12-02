class_name Voyage
extends Node
## Ship and city (PLAN D25, Destroy All Humans' shape): the game starts
## aboard the Mothership. At the holo-table you take an assignment (the
## handler briefs you); the beam pad takes you down into the city; when the
## assignment ends a debrief ranks it and pays essence, and you beam back
## up (or stay down and roam). The pause menu recalls you any time.
##
## Aboard, the city stops streaming and hides, the world's sun and sky give
## way to the ship's, the Alert clears, and the Reaper is restrained (walk
## and look only). Descending puts you on a street near the city's start,
## lowered in a beam, with augments applied.

signal boarded
signal descended(assignment: String)

const TEAL := Color(0.3, 1.0, 0.85)
const CRIMSON := Color(1.0, 0.25, 0.3)

var aboard := false
var busy := false          ## a beam transition is running
var pending := {}          ## the accepted assignment: {"id", "seed"}
var essence := 0
var augments: Dictionary = {}
## Rivals whose power you took (RivalDirector): permanent perks.
var absorbed: Array = []
## Rival kind -> how many times you have taken its power (its next one is that tier).
var rival_beaten: Dictionary = {}
var ship: Mothership
var terminal: ShipTerminal
var debrief: Debrief
var _fade_layer: CanvasLayer
var _fade: ColorRect
var _hold_t := 0.0
var _hold_v := 0.0
var _player: Reaper
var _city: City
var _hud: Hud
var _scenario: Scenario
var _conscience: Conscience
var _boarded_once := false
var _debrief_t := -1.0
var _save_t := -1.0
var _finished: ScenarioState
var _got := 0


static func of(tree: SceneTree) -> Voyage:
	return tree.get_first_node_in_group("voyage") as Voyage


## Can you use `power` now? Innate ones always; the rest once unlocked in
## the skill tree, or always in Sandbox (Settings; tools have no Voyage).
static func power_open(tree: SceneTree, power: String) -> bool:
	var v := of(tree)
	if v == null:
		return true
	return Augments.has_power(v.augments, power, bool(Settings.get_value("sandbox")))


static func is_aboard(tree: SceneTree) -> bool:
	var v := of(tree)
	return v != null and v.aboard


func _ready() -> void:
	add_to_group("voyage")
	process_physics_priority = -10  # before the Reaper: the beam holds it
	var prof := Profile.read()
	essence = int(prof.get("essence", 0))
	augments = prof.get("augments", {})
	absorbed = (prof.get("absorbed", []) as Array).duplicate()
	rival_beaten = (prof.get("rival_beaten", {}) as Dictionary).duplicate()
	for k: String in absorbed:
		if not rival_beaten.has(k):
			rival_beaten[k] = 1  # profiles from before tiers
	Synth.sweep()  # render now, not on the first descent
	ship = Mothership.new()
	ship.name = "Mothership"
	add_child(ship)
	ship.set_active(false)
	terminal = ShipTerminal.new()
	terminal.name = "ShipTerminal"
	add_child(terminal)
	debrief = Debrief.new()
	debrief.name = "Debrief"
	add_child(debrief)
	_fade_layer = CanvasLayer.new()
	_fade_layer.layer = 25
	_fade_layer.process_mode = Node.PROCESS_MODE_ALWAYS
	_fade = ColorRect.new()
	_fade.color = Color(0.75, 1.0, 0.95, 0.0)
	_fade.set_anchors_preset(Control.PRESET_FULL_RECT)
	_fade.mouse_filter = Control.MOUSE_FILTER_IGNORE
	_fade_layer.add_child(_fade)
	add_child(_fade_layer)
	DebugHook.pick(self, "Ship", "Go", ["Board (instant)", "Descend (instant)"], func(i: int) -> String:
		if i == 0:
			board(true)
			return "Aboard"
		descend("", -1, true)
		return "In the city")
	DebugHook.button(self, "Ship", "Essence +500", func() -> String:
		essence += 500
		save()
		return "Essence %d" % essence)
	_bind.call_deferred()


func _bind() -> void:
	_player = get_tree().get_first_node_in_group("player") as Reaper
	_city = get_tree().get_first_node_in_group("city") as City
	_hud = get_tree().get_first_node_in_group("hud") as Hud
	_conscience = get_tree().get_first_node_in_group("conscience") as Conscience
	_scenario = get_tree().get_first_node_in_group("scenario") as Scenario
	if _scenario and not _scenario.finished.is_connected(_on_finished):
		_scenario.finished.connect(_on_finished)


## Save within a few seconds (many small gains, one write).
func save_soon() -> void:
	_save_t = 3.0


func save() -> void:
	var prof := Profile.read()
	prof["essence"] = essence
	prof["augments"] = augments
	prof["absorbed"] = absorbed
	prof["rival_beaten"] = rival_beaten
	Profile.write(prof)


## Beam up to the ship (recall). A running assignment is abandoned.
func board(instant := false) -> void:
	_bind()
	if aboard or busy or _player == null:
		return
	if _scenario and _scenario.running():
		_scenario.abandon()
	if instant:
		_go_aboard()
		return
	busy = true
	_player.restrained = true
	_player.set_flying(false)
	var foot := _player.global_position + Vector3.DOWN * 0.9
	var b := Beam.make(get_parent(), foot, 80.0, 1.5, TEAL, 1.0)
	_whoosh(foot)
	_hold_t = 1.4
	_hold_v = 7.0
	await get_tree().create_timer(1.1, false).timeout
	await _fade_to(1.0, 0.35)
	_go_aboard()
	if is_instance_valid(b):
		b.queue_free()
	await _fade_to(0.0, 0.7)
	busy = false


func _go_aboard() -> void:
	aboard = true
	_hold_t = 0.0
	if _city:
		_city.streaming = false
		_city.visible = false
		_city.save_memory()
	_world_look(false)
	ship.set_active(true)
	ship.fill_tanks(specimens())
	_player.set_flying(false)
	_player.global_transform = ship.spawn_transform()
	_player.velocity = Vector3.ZERO
	_player.restrained = true
	if _player.down:
		_player.revive()
	_player.health = _player.max_health
	if _conscience:
		_conscience.heat.clear()
	if _hud:
		_hud.aboard = true
		_hud.marker = Vector3.INF
		_hud.objective = ""
		_hud.objective_sub = ""
	ship.set_pad_armed(not pending.is_empty())
	var h := get_tree().get_first_node_in_group("handler") as Handler
	if h and _boarded_once:
		var beat := h.next_beat()
		if not beat.is_empty():
			h.tell(beat)
		else:
			h.say("aboard", true)
	_boarded_once = true
	boarded.emit()


## Down to the city, on assignment `id` (empty: free roam) with `seed_value`
## (-1: a new one).
func descend(id := "", seed_value := -1, instant := false) -> void:
	_bind()
	if not aboard or busy or _player == null:
		return
	if instant:
		_go_down(id, seed_value, false)
		return
	busy = true
	terminal.close()
	ship.pad_beam.target = 1.6
	_whoosh(_player.global_position)
	_hold_t = 0.6
	_hold_v = 2.0
	await get_tree().create_timer(0.55, false).timeout
	await _fade_to(1.0, 0.3)
	_go_down(id, seed_value, true)
	await _fade_to(0.0, 0.6)
	busy = false


func _go_down(id: String, seed_value: int, lowered: bool) -> void:
	aboard = false
	ship.set_active(false)
	for s: Variant in ship.specimens:  # untyped: Clear may have freed them
		if is_instance_valid(s):
			(s as Node).queue_free()
	ship.specimens.clear()
	_world_look(true)
	if _hud:
		_hud.aboard = false
		_hud.prompt = ""
		_hud.objective = ""
		_hud.objective_sub = ""
	apply_augments()
	var sd := seed_value if seed_value >= 0 else int(Time.get_unix_time_from_system() * 1000.0) % 1000000
	var rng := GameRng.new(sd)
	var guess := City.START + Vector3(rng.randf_range(-160.0, 160.0), 0.0, rng.randf_range(-160.0, 160.0))
	_player.global_position = guess + Vector3.UP * 2.0
	var street := guess
	if _city:
		_city.visible = true
		_city.streaming = true
		_city.build_all_now()
		var s := _city.nearest_street(guess)
		if s != Vector3.INF:
			street = s
	# Face along the street (not into a wall): roads run on the chunk grid.
	var cx := absf(street.x - roundf(street.x / CityGen.CHUNK) * CityGen.CHUNK)
	var cz := absf(street.z - roundf(street.z / CityGen.CHUNK) * CityGen.CHUNK)
	var yaw := (0.0 if cx < cz else PI * 0.5) + (PI if rng.randf() < 0.5 else 0.0)
	_player.global_transform = Transform3D(Basis(Vector3.UP, yaw), street + Vector3.UP * (24.0 if lowered else 0.3))
	_player.velocity = Vector3.ZERO
	if lowered:
		var b := Beam.make(get_parent(), street, 40.0, 1.4, CRIMSON if id != "" else TEAL, -1.0)
		b.target = 1.4
		b.life = 3.0
		_hold_t = 1.75
		_hold_v = -13.0
		_player.restrained = true
	else:
		_player.restrained = false
	pending = {}
	if id != "" and _scenario:
		_scenario.start(id, sd)
	descended.emit(id)


## The transport's sweep, at `at` (Synth).
func _whoosh(at: Vector3) -> void:
	var p := AudioStreamPlayer3D.new()
	p.stream = Synth.sweep()
	p.unit_size = 14.0
	p.bus = "Sfx" if AudioServer.get_bus_index("Sfx") != -1 else "Master"
	p.finished.connect(p.queue_free)
	get_parent().add_child(p)
	p.global_position = at
	p.play()


## Augments into tuning, and into the Reaper's health now.
func apply_augments() -> void:
	Augments.apply(augments, absorbed)
	if _player:
		_player.max_health = Tuning.number("player.max_health", 400.0)
		_player.health = _player.max_health


## The world's sun, sky and fog, or the ship's.
func _world_look(world: bool) -> void:
	for n in get_tree().get_nodes_in_group("sun"):
		(n as Node3D).visible = world
	var we := get_tree().get_first_node_in_group("world_env") as WorldEnvironment
	if we:
		if not we.has_meta("world_env"):
			we.set_meta("world_env", we.environment)
		we.environment = we.get_meta("world_env") if world else ship.env


func _fade_to(a: float, seconds: float) -> void:
	var tw := create_tween()
	tw.set_pause_mode(Tween.TWEEN_PAUSE_PROCESS)
	tw.tween_property(_fade, "color:a", a, seconds)
	await tw.finished


## Accept an assignment at the table: the handler briefs it, the pad arms.
func accept(id: String, seed_value := -1) -> void:
	pending = {"id": id, "seed": seed_value}
	ship.set_pad_armed(true)
	var def := ScenarioState.load_def(id)
	var h := get_tree().get_first_node_in_group("handler") as Handler
	if h and def.has("briefing"):
		h.speak_all("brief-" + id, def["briefing"])


## Abducted people, newest first (they fill the tanks).
func specimens() -> Array:
	var prof := Profile.read()
	if not prof.has("specimens"):
		# Taken before you woke: two already in the tanks.
		return [{"variant": "civ_m_office", "look": 4101}, {"variant": "civ_f_casual", "look": 77}]
	return prof["specimens"]


func add_specimen(variant: String, look: int) -> void:
	var prof := Profile.read()
	var list: Array = prof.get("specimens", specimens())
	list.push_front({"variant": variant, "look": look})
	prof["specimens"] = list.slice(0, Mothership.TANKS.size())
	Profile.write(prof)


func _on_finished(st: ScenarioState) -> void:
	var got := st.essence()
	essence += got
	save()
	_finished = st
	_got = got
	_debrief_t = 1.6


func _physics_process(dt: float) -> void:
	if _player == null:
		return
	if _save_t > 0.0:
		_save_t -= dt
		if _save_t <= 0.0:
			save()
	if _debrief_t > 0.0:
		_debrief_t -= dt
		if _debrief_t <= 0.0 and _finished:
			debrief.show_result(_finished, _got, essence)
	if _hold_t > 0.0:
		_hold_t -= dt
		_player.velocity = Vector3(0.0, _hold_v, 0.0)
		if _hold_t <= 0.0 and not aboard:
			_player.restrained = false
	if aboard and _hud and not busy:
		_hud.prompt = ""
		if not terminal.visible and not ship.nuke_pad.visible:
			if ship.near_nuke(_player.global_position):
				_hud.prompt = "E  Arming panel"
			elif ship.near_table(_player.global_position):
				_hud.prompt = "E  Assignments and augments"
			elif ship.on_pad(_player.global_position):
				_hud.prompt = "E  Descend: " + ScenarioState.load_def(str(pending["id"])).get("title", "") if not pending.is_empty() else "E  Descend (free roam)"
		if not pending.is_empty():
			_hud.objective = "ASSIGNMENT: " + str(ScenarioState.load_def(str(pending["id"])).get("title", pending["id"])).to_upper()
			_hud.objective_sub = "Step into the beam at the back of the bridge"
		else:
			_hud.objective = ""
			_hud.objective_sub = ""


func _unhandled_input(event: InputEvent) -> void:
	if not aboard or busy or _player == null or terminal.visible or ship.nuke_pad.visible:
		return
	if event.is_action_pressed("interact"):
		if ship.near_nuke(_player.global_position):
			ship.nuke_pad.open()
			get_viewport().set_input_as_handled()
		elif ship.near_table(_player.global_position):
			terminal.open()
			get_viewport().set_input_as_handled()
		elif ship.on_pad(_player.global_position):
			descend(str(pending.get("id", "")), int(pending.get("seed", -1)))
			get_viewport().set_input_as_handled()
