class_name EventDirector
extends Node
## The city doesn't wait for you (owner: "lack of dynamic events"). Every
## `events.every_min_s`-`every_max_s` seconds something happens 50-120 m
## away, out of view where possible, heard before it's seen:
##   mugging      an armed thug holds someone up; after a while he shoots.
##                Put him down first and you saved them (morality: save).
##   shootout     two crews trade fire across a street (bystanders too)
##   police_raid  officers and a gang shoot it out
##   crash        two cars collide; people lie dying in the road
## One at a time, never during a scenario; abandoned (actors cleared) once
## you're far away. A HUD hint points at it. F1 > Events to start one now.

signal started(kind: String, at: Vector3)
signal ended(kind: String, outcome: String)

const KINDS := ["mugging", "shootout", "police_raid", "crash"]

var kind := ""
var site := Vector3.INF
var actors: Array[Node] = []
var _t := 0.0
var _age := 0.0
var _victim: Ragdoll
var _mugger: Police
var _sides: Array = []
var _rng := RandomNumberGenerator.new()


func _ready() -> void:
	add_to_group("event_director")
	_rng.seed = 9311
	_t = Tuning.number("events.first_s", 40.0)
	DebugHook.pick(self, "Events", "Start now", KINDS, func(i: int) -> String:
		end_event("cancelled")
		return "Started %s" % KINDS[i] if start(KINDS[i]) else "No room for it here")


func active() -> bool:
	return kind != ""


func _physics_process(dt: float) -> void:
	if kind != "":
		_age += dt
		_update(dt)
		return
	_t -= dt
	if _t > 0.0:
		return
	_t = _rng.randf_range(Tuning.number("events.every_min_s", 45.0), Tuning.number("events.every_max_s", 90.0))
	var sc := get_tree().get_first_node_in_group("scenario") as Scenario
	if sc and sc.running() or Voyage.is_aboard(get_tree()):
		return
	start(KINDS[_rng.randi() % KINDS.size()])


func _player() -> Node3D:
	return get_tree().get_first_node_in_group("player") as Node3D


## A pavement spot 50-120 m away (out of view preferred), or INF.
func _find_site() -> Vector3:
	var pl := _player()
	var city := get_tree().get_first_node_in_group("city") as City
	if pl == null or city == null or City.RESERVED.has_point(Vector2(pl.global_position.x, pl.global_position.z)):
		return Vector3.INF
	var cam := get_viewport().get_camera_3d()
	var space := pl.get_world_3d().direct_space_state
	var best := Vector3.INF
	for c: Vector2i in city.chunks:
		for sp: Vector3 in (city.chunks[c] as CityChunk).spec["spawns"]:
			var d := Vector2(sp.x - pl.global_position.x, sp.z - pl.global_position.z).length()
			if d < Tuning.number("events.min_m", 50.0) or d > Tuning.number("events.max_m", 120.0):
				continue
			if not Civilian.spot_is_clear(space, sp + Vector3.UP * 0.16):
				continue
			best = sp
			var seen := cam != null and (-cam.global_basis.z).dot((sp - cam.global_position).normalized()) > 0.5
			if not seen and _rng.randf() < 0.3:
				return sp
	return best


func _parent() -> Node:
	var city := get_tree().get_first_node_in_group("city")
	return city if city else get_parent()


func _xf(p: Vector3, face: Vector3) -> Transform3D:
	var to := face - p
	return Transform3D(Basis(Vector3.UP, atan2(to.x, to.z)), p + Vector3.UP * 0.18)


## Start one now. False if there's nowhere to put it.
func start(what: String) -> bool:
	site = _find_site()
	if site == Vector3.INF:
		return false
	kind = what
	_age = 0.0
	actors.clear()
	_sides.clear()
	_victim = null
	_mugger = null
	var hint := ""
	match what:
		"mugging":
			var civ := Civilian.spawn(_parent(), Ragdoll.random_civilian(_rng), _xf(site, site + Vector3(0, 0, 3)))
			civ.cowering = 999.0  # frozen with fear, hands up
			if civ.anim:
				civ.anim.set_locomotion("crouch")
			_victim = civ.ragdoll
			actors.append(civ.ragdoll)
			_mugger = Police.spawn_officer(_parent(), _xf(site + Vector3(0, 0, 3), site), _rng, "guilty", Police.GANG, "gang")
			_mugger.hostile_to_player = false
			actors.append(_mugger.ragdoll)
			Voices.scream(_victim)
			hint = "Someone is being held up"
		"shootout", "police_raid":
			var a: Array[Police] = []
			var b: Array[Police] = []
			var across := Vector3(_rng.randf_range(-1, 1), 0, _rng.randf_range(-1, 1)).normalized() * 11.0
			for i in 3:
				var off := across.cross(Vector3.UP).normalized() * (i - 1) * 2.5
				var pa := site - across + off
				var pb := site + across + off
				if what == "police_raid":
					a.append(Police.spawn_officer(_parent(), _xf(pa, pb), _rng))
				else:
					a.append(Police.spawn_officer(_parent(), _xf(pa, pb), _rng, "guilty", Police.GANG, "gang"))
				b.append(Police.spawn_officer(_parent(), _xf(pb, pa), _rng, "guilty", Police.GANG, "gang"))
			for side: Array[Police] in [a, b]:
				for p in side:
					p.hostile_to_player = false
					p.passive = false
					actors.append(p.ragdoll)
			for p in a:
				for q in b:
					p.foes.append(q.ragdoll)
			for q in b:
				for p in a:
					q.foes.append(p.ragdoll)
			_sides = [a, b]
			hint = "Gunfire nearby" if what == "shootout" else "Police and a gang are shooting it out"
		"crash":
			var dir := Vector3(1, 0, 0) if _rng.randf() < 0.5 else Vector3(0, 0, 1)
			for k: float in [-1.0, 1.0]:
				var car := CityChunk.make_car(_rng.randi())
				car.freeze = false
				_parent().add_child(car)
				car.global_transform = Transform3D(Basis(Vector3.UP, atan2(dir.x, dir.z) + (0.0 if k < 0 else PI)), site - dir * 7.0 * k + Vector3.UP * 0.3)
				car.linear_velocity = dir * 16.0 * k
				actors.append(car)
				var lod := get_tree().get_first_node_in_group("physics_lod") as PhysicsLod
				if lod:
					var one: Array[RigidBody3D] = [car]
					lod.track("car", car, one, true)
			for i in _rng.randi_range(1, 3):
				var p := site + Vector3(_rng.randf_range(-4, 4), 0, _rng.randf_range(-4, 4))
				var hurt := Ragdoll.spawn(_parent(), Ragdoll.random_civilian(_rng), _xf(p, site), {"role": "civilian"})
				hurt.take_hit("thigh_l" if i % 2 == 0 else "shin_r", 1800.0, true, hurt.segment_position("thigh_l"), Vector3.UP, Vector3.UP * 60.0)
				hurt.become_dying()
				actors.append(hurt)
			Sfx.at(self, "car_hit", site, {"volume_db": 8.0})
			hint = "A crash nearby"
	_hint(hint)
	started.emit(kind, site)
	return true


func _hint(text: String) -> void:
	var hud := get_tree().get_first_node_in_group("hud") as Hud
	if hud == null:
		return
	if text != "":
		hud.toast(text, 3.0)
	var sc := get_tree().get_first_node_in_group("scenario") as Scenario
	if sc == null or not sc.running():
		hud.marker = site + Vector3.UP * 3.0 if kind != "" else Vector3.INF


func _update(_dt: float) -> void:
	var pl := _player()
	if pl and pl.global_position.distance_to(site) > Tuning.number("events.abandon_m", 260.0):
		end_event("abandoned")
		return
	match kind:
		"mugging":
			var victim_ok := is_instance_valid(_victim) and _victim.is_alive() and not _victim.dying
			var mugger_down := not is_instance_valid(_mugger) or not is_instance_valid(_mugger.ragdoll) or not _mugger.ragdoll.is_alive() or _mugger.ragdoll.dying
			if mugger_down and victim_ok:
				var cs := get_tree().get_first_node_in_group("conscience") as Conscience
				if cs:
					cs.saved(_victim.segment_position("torso_upper"))
				# Freed: they get up and run.
				var civ := _victim.get_node_or_null("Civilian") as Civilian
				if civ:
					civ.cowering = 0.0
					civ.alarm(site, 0.0)
				end_event("saved")
				return
			if not victim_ok:
				end_event("too late")
				return
			# He loses patience, or panics when you come close.
			var near := pl != null and pl.global_position.distance_to(site) < Tuning.number("events.mugger_spooked_m", 12.0)
			if (_age > Tuning.number("events.mugging_patience_s", 22.0) or near) and _mugger.foe == null and _mugger.foes.is_empty():
				_mugger.foes.append(_victim)
		"shootout", "police_raid":
			var alive_sides := 0
			for side: Array in _sides:
				for p: Variant in side:
					if is_instance_valid(p) and is_instance_valid((p as Police).ragdoll) and (p as Police).ragdoll.is_alive() and not (p as Police).ragdoll.dying:
						alive_sides += 1
						break
			if alive_sides < 2 or _age > Tuning.number("events.fight_max_s", 75.0):
				end_event("over")
		"crash":
			if _age > Tuning.number("events.crash_s", 40.0):
				end_event("over")


## Finish the current event. Abandoned events take their living actors away.
func end_event(outcome: String) -> void:
	if kind == "":
		return
	var k := kind
	if outcome == "abandoned" or outcome == "cancelled":
		for a in actors:
			if is_instance_valid(a) and (not (a is Ragdoll) or (a as Ragdoll).is_alive()):
				a.queue_free()
	elif outcome == "saved":
		var hud := get_tree().get_first_node_in_group("hud") as Hud
		if hud:
			hud.toast("Saved", 2.0)
	kind = ""
	actors.clear()
	_hint("")
	ended.emit(k, outcome)
