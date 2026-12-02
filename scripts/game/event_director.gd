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
##   brawl        closing time: two groups of drunks scrap, a ring watches
##                (at night, near pubs, more often)
##   robbery      a gang comes out of a shop with a hostage; police arrive
##                and it turns into a gunfight
##   chase        a suspect legs it down the street, armed police after him
##   appearance   a supe's public appearance: a crowd films and cheers; hit
##                it and it fights you
##   supe_fight   two supes trade blows through the shopfronts
##   concert      a band on a pop-up stage, a dancing crowd, the music loud
## One at a time, never during a scenario; abandoned (actors cleared) once
## you're far away. A HUD hint points at it. F1 > Events to start one now.

signal started(kind: String, at: Vector3)
signal ended(kind: String, outcome: String)

const KINDS := ["mugging", "shootout", "police_raid", "crash", "brawl", "robbery", "chase", "appearance", "supe_fight", "concert", "night_out"]

var kind := ""
var site := Vector3.INF
var actors: Array[Node] = []
var _t := 0.0
var _age := 0.0
var _victim: Ragdoll
var _mugger: Police
var _sides: Array = []
var _rng := RandomNumberGenerator.new()
## Brawls, thralls of a sort: [Civilian, side] pairs and their strike clocks.
var _brawlers: Array = []   # [Civilian, side int, strike countdown]
var _crowd: Array[Civilian] = []
var _stage: Node3D
var _music: AudioStreamPlayer3D
var _robbery_cops_due := 0.0
var _night_fight_t := -1.0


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
	start(_pick_kind())


func _pick_kind() -> String:
	var w := {"mugging": 1.0, "shootout": 0.7, "police_raid": 0.7, "crash": 0.8, "brawl": 0.6 + 2.0 * Daylight.night,
		"robbery": 0.8, "chase": 0.9, "appearance": 0.7 * (1.0 - Daylight.night), "supe_fight": 0.5, "concert": 0.5 + Daylight.night,
		"night_out": 2.2 * Daylight.night}
	var total := 0.0
	for k: String in w:
		total += float(w[k])
	var roll := _rng.randf() * total
	for k: String in w:
		roll -= float(w[k])
		if roll <= 0.0:
			return k
	return "mugging"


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
	p = _clear(p)
	var to := face - p
	return Transform3D(Basis(Vector3.UP, atan2(to.x, to.z)), p + Vector3.UP * 0.18)


## `p`, or the nearest clear standing spot round it (people spawned inside
## a car, a wall or each other are flung out and die).
func _clear(p: Vector3) -> Vector3:
	var space := get_viewport().find_world_3d().direct_space_state
	if Civilian.spot_is_clear(space, p + Vector3.UP * 0.16):
		return p
	for ring: float in [0.9, 1.6, 2.4, 3.2]:
		for k in 8:
			var a := TAU * k / 8.0 + ring
			var q := p + Vector3(cos(a), 0, sin(a)) * ring
			if Civilian.spot_is_clear(space, q + Vector3.UP * 0.16):
				return q
	return p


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
	_brawlers.clear()
	_brawl_hits.clear()
	_crowd.clear()
	var hint := ""
	match what:
		"brawl":
			for side in 2:
				for i in _rng.randi_range(2, 3):
					var off := Vector3((side * 2 - 1) * 2.0, 0, (i - 1) * 1.4)
					var c := Civilian.spawn(_parent(), Ragdoll.random_civilian(_rng), _xf(site + off, site))
					c.drunk = true
					c.state = "brawl"
					_brawlers.append([c, side, _rng.randf_range(0.3, 1.2)])
					actors.append(c.ragdoll)
			_ring(6, 5.5, site)
			hint = "A fight's broken out"
		"robbery":
			var city := get_tree().get_first_node_in_group("city") as City
			var door := city.shelter_door(site, site + Vector3(0, 0, 40), 30.0) if city else Vector3.INF
			if door != Vector3.INF:
				site = door
			var hostage := Civilian.spawn(_parent(), Ragdoll.random_civilian(_rng), _xf(site + Vector3(1.0, 0, 0.8), site))
			hostage.cowering = 999.0
			if hostage.anim:
				hostage.anim.set_locomotion("crouch")
			_victim = hostage.ragdoll
			actors.append(hostage.ragdoll)
			var gang: Array[Police] = []
			for i in 3:
				var g := Police.spawn_officer(_parent(), _xf(site + Vector3(-1.5 + i * 1.5, 0, 1.6), site + Vector3(0, 0, 10)), _rng, "guilty", Police.GANG, "gang")
				g.hostile_to_player = false
				g.passive = false
				gang.append(g)
				actors.append(g.ragdoll)
			var none: Array[Police] = []
			_sides = [gang, none]
			_robbery_cops_due = Tuning.number("events.robbery_police_s", 7.0)
			Sfx.at(self, "siren", site, {"pitch": 1.6, "volume_db": 4.0})
			hint = "Armed robbery in progress"
		"chase":
			var dir := Vector3(1, 0, 0) if _rng.randf() < 0.5 else Vector3(0, 0, 1)
			var runner := Civilian.spawn(_parent(), Ragdoll.random_civilian(_rng), _xf(site, site + dir * 10.0))
			runner.ragdoll.set_meta("role", "guilty")
			runner.alarm(site - dir * 12.0, 0.0)
			_victim = runner.ragdoll
			actors.append(runner.ragdoll)
			var cops: Array[Police] = []
			for i in 2:
				var c2 := Police.spawn_officer(_parent(), _xf(site - dir * (12.0 + i * 2.0) + Vector3(i * 1.2, 0, 0), site), _rng)
				c2.hostile_to_player = false
				c2.foes.append(runner.ragdoll)
				cops.append(c2)
				actors.append(c2.ragdoll)
			_sides = [cops]
			hint = "Police chasing someone"
		"appearance", "supe_fight":
			var cs := get_tree().get_first_node_in_group("conscience") as Conscience
			var kind_a := Rival.kind_for(cs.morality.value if cs else 0.0)
			var r1 := Rival.spawn_rival(_parent(), site + Vector3.UP * 0.05, kind_a)
			actors.append(r1.ragdoll)
			if what == "appearance":
				r1.scripted = "pose"
				r1.scripted_face = site + Vector3(0, 0, 6)
				_ring(14, 7.0, site, true)
				hint = "%s is making a public appearance" % r1.title()
			else:
				var other := "carrion" if kind_a == "paragon" else "paragon"
				var r2 := Rival.spawn_rival(_parent(), site + Vector3(3.0, 0.05, 0), other)
				actors.append(r2.ragdoll)
				r1.scripted = "spar"
				r2.scripted = "spar"
				r1.spar_with = r2
				r2.spar_with = r1
				_ring(8, 14.0, site, true)
				hint = "Two supes are fighting in the street"
		"night_out":
			# Outside a pub at night: knots of drinkers swaying and talking
			# over each other; at closing time it may turn into a brawl.
			var pub := _pub_door()
			if pub != Vector3.INF:
				site = pub
			for g in _rng.randi_range(2, 3):
				var centre := site + Vector3(_rng.randf_range(-4.0, 4.0), 0, _rng.randf_range(-1.0, 1.0))
				for i in _rng.randi_range(2, 4):
					var a := TAU * i / 3.0 + g
					var c := Civilian.spawn(_parent(), Ragdoll.random_civilian(_rng), _xf(centre + Vector3(cos(a), 0, sin(a)) * 0.8, centre))
					c.drunk = true
					if c.anim:
						c.anim.set_locomotion("drunk")
					c.set_activity("chat", 1.0e6, centre)
					actors.append(c.ragdoll)
					_crowd.append(c)
			_night_fight_t = _rng.randf_range(15.0, 35.0) if _rng.randf() < Tuning.number("events.night_fight_chance", 0.55) else -1.0
			hint = "Chucking-out time at the pub"
		"concert":
			_build_stage(site)
			for i in 3:
				var m := Civilian.spawn(_parent(), Ragdoll.random_civilian(_rng), _xf(site + Vector3(-1.6 + i * 1.6, 1.0, -1.0), site + Vector3(0, 1.0, 8)))
				m.set_activity("look", 1.0e6, site + Vector3(0, 1.0, 8))
				actors.append(m.ragdoll)
				_crowd.append(m)
			_ring(16, 6.0, site + Vector3(0, 0, 6.5), false, 2.5)
			hint = "A gig on the street"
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
		"night_out":
			if _night_fight_t > 0.0 and _age > _night_fight_t:
				_night_fight_t = -1.0
				_night_brawl()
			if _age > Tuning.number("events.show_s", 90.0):
				end_event("over")
		"brawl":
			if not _brawl_step(_dt) or _age > Tuning.number("events.brawl_s", 50.0):
				end_event("over")
		"robbery":
			_robbery_cops_due -= _dt
			if _robbery_cops_due <= 0.0 and (_sides[1] as Array).is_empty():
				_robbery_police()
			if _age > Tuning.number("events.fight_max_s", 75.0) or (_age > 15.0 and _side_alive(0) == 0):
				end_event("over")
		"chase":
			if not is_instance_valid(_victim) or not _victim.is_alive() or _age > 45.0:
				end_event("over")
		"appearance", "supe_fight", "concert":
			for c in _crowd:
				if is_instance_valid(c) and is_instance_valid(c.ragdoll) and c.state == "panic":
					c.film(false)
			if _age > Tuning.number("events.show_s", 90.0):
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
	if is_instance_valid(_stage):
		_stage.queue_free()
	_stage = null
	if is_instance_valid(_music):
		_music.stop()
		_music.queue_free()
	_music = null
	for c in _crowd:
		if is_instance_valid(c) and is_instance_valid(c.ragdoll):
			c.film(false)
			if c.ragdoll.is_alive() and c.state != "panic":
				c.activity = ""
	_crowd.clear()
	_brawlers.clear()
	kind = ""
	actors.clear()
	_hint("")
	ended.emit(k, outcome)


## Onlookers in a ring round `at`, facing it; some film it on their phones.
func _ring(n: int, radius: float, at: Vector3, filming := false, depth := 0.0) -> void:
	var space := get_viewport().find_world_3d().direct_space_state
	for i in n:
		var a := TAU * i / n + _rng.randf_range(-0.15, 0.15)
		var rr := radius + _rng.randf_range(-0.6, 0.6) + _rng.randf() * depth
		var p := at + Vector3(cos(a), 0, sin(a)) * rr
		if depth > 0.0:
			p = at + Vector3(_rng.randf_range(-5, 5), 0, _rng.randf_range(-depth, depth))
		if not Civilian.spot_is_clear(space, p + Vector3.UP * 0.16):
			continue
		var c := Civilian.spawn(_parent(), Ragdoll.random_civilian(_rng), _xf(p, at))
		c.set_activity("look", 1.0e6, at - Vector3(0, 0, 6.5) if depth > 0.0 else at)
		if filming and _rng.randf() < 0.45:
			c.film(true)
		actors.append(c.ragdoll)
		_crowd.append(c)


func _side_alive(i: int) -> int:
	var n := 0
	for p: Variant in _sides[i]:
		if is_instance_valid(p) and is_instance_valid((p as Police).ragdoll) and (p as Police).ragdoll.is_alive():
			n += 1
	return n


## The police arrive at the robbery: they and the gang open up on each other.
func _robbery_police() -> void:
	var cops: Array[Police] = []
	for i in 3:
		var p := site + Vector3(-4.0 + i * 4.0, 0, 16.0)
		var c := Police.spawn_officer(_parent(), _xf(p, site), _rng)
		c.hostile_to_player = false
		cops.append(c)
		actors.append(c.ragdoll)
	for c in cops:
		for g: Variant in _sides[0]:
			if is_instance_valid(g):
				c.foes.append((g as Police).ragdoll)
	for g: Variant in _sides[0]:
		if is_instance_valid(g):
			for c in cops:
				(g as Police).foes.append(c.ragdoll)
	_sides[1] = cops
	Sfx.at(self, "siren", site + Vector3(0, 0, 16), {"volume_db": 6.0})


## Two groups of drunks: each goes for the nearest of the other side and
## swings. Returns false once one side is all down.
func _brawl_step(dt: float) -> bool:
	var alive := [0, 0]
	for b: Array in _brawlers:
		var c := b[0] as Civilian
		if not is_instance_valid(c) or not is_instance_valid(c.ragdoll) or not c.ragdoll.is_alive():
			continue
		if c.state != "brawl" or not c.ragdoll.kinematic:
			if c.state == "brawl":
				alive[int(b[1])] += 1
			continue
		alive[int(b[1])] += 1
		var me := c.ragdoll.home.origin
		var best: Ragdoll = null
		var bd := 20.0
		for o: Array in _brawlers:
			var oc := o[0] as Civilian
			if int(o[1]) == int(b[1]) or not is_instance_valid(oc) or not is_instance_valid(oc.ragdoll) or not oc.ragdoll.is_alive():
				continue
			if not oc.ragdoll.kinematic:
				continue  # down: they let them get up
			var d := oc.ragdoll.home.origin.distance_to(me)
			if d < bd:
				bd = d
				best = oc.ragdoll
		if best == null:
			continue
		var to := best.segment_position("torso_upper") - me
		to.y = 0.0
		if to.length() > 1.35:  # closer and the swinging arms physically hit a limp body
			c._walk(to.normalized(), 2.6, dt, to)
			continue
		c._walk(Vector3.ZERO, 0.0, dt, to)
		b[2] = float(b[2]) - dt
		if float(b[2]) > 0.0:
			continue
		b[2] = _rng.randf_range(0.8, 1.6)
		if c.anim:
			c.anim.play(["zombie_punch", "zombie_punch_2", "kick"][_rng.randi() % 3], 0.9, "full", 0.05)
		# Fists, not superpowers: a flinch and a stagger (not the gore damage
		# model, where a few head punches cripple). Enough of them and they're
		# down and out of it.
		var dir := to.normalized()
		var seg := "head" if _rng.randf() < 0.5 else "torso_upper"
		Sfx.at(best, "punch_hit", best.segment_position(seg), {"volume_db": -4.0})
		var bc := _brawler_of(best)
		if bc and bc.anim:
			bc.anim.play("hit", -1.0, "upper", 0.05)
		var id := best.get_instance_id()
		_brawl_hits[id] = int(_brawl_hits.get(id, 0)) + 1
		if int(_brawl_hits[id]) >= _rng.randi_range(4, 7) and bc:
			# Out cold on the cobbles. No shove on this blow: moving the
			# kinematic body and going limp in one tick hands every segment
			# the jump as speed (18 m/s into the ground broke legs).
			best.go_physical()
			best.knock_out(6.0)
			bc.state = "calm"
			bc.hurt()
			# The others step over them, not through them: an animated leg
			# kicking a limp body flings it (Jolt gives the pose infinite mass).
			for o: Array in _brawlers:
				var oc := o[0] as Civilian
				if oc != bc and is_instance_valid(oc) and is_instance_valid(oc.ragdoll):
					for a: RigidBody3D in best.bodies.values():
						for b2: RigidBody3D in oc.ragdoll.bodies.values():
							a.add_collision_exception_with(b2)
		else:
			best.home.origin += dir * 0.12
	return alive[0] > 0 and alive[1] > 0


var _brawl_hits: Dictionary = {}


func _brawler_of(r: Ragdoll) -> Civilian:
	for b: Array in _brawlers:
		var c := b[0] as Civilian
		if is_instance_valid(c) and c.ragdoll == r:
			return c
	return null


## A pop-up stage: a deck, two speaker stacks, coloured lights; the band
## plays (Synth.gig), the lights pulse with the beat.
func _build_stage(at: Vector3) -> void:
	_stage = Node3D.new()
	_stage.name = "Stage"
	_parent().add_child(_stage)
	_stage.global_position = at
	var body := StaticBody3D.new()
	_stage.add_child(body)
	var parts := [[Vector3(0, 0.5, -1.0), Vector3(6.0, 1.0, 3.5), Color(0.12, 0.12, 0.14)],
		[Vector3(-3.6, 1.2, -1.0), Vector3(1.0, 2.4, 1.0), Color(0.05, 0.05, 0.06)],
		[Vector3(3.6, 1.2, -1.0), Vector3(1.0, 2.4, 1.0), Color(0.05, 0.05, 0.06)],
		[Vector3(0, 4.2, -2.6), Vector3(7.5, 0.25, 0.25), Color(0.2, 0.2, 0.22)],
		[Vector3(-3.7, 2.1, -2.6), Vector3(0.2, 4.2, 0.2), Color(0.2, 0.2, 0.22)],
		[Vector3(3.7, 2.1, -2.6), Vector3(0.2, 4.2, 0.2), Color(0.2, 0.2, 0.22)]]
	for pt: Array in parts:
		var mi := MeshInstance3D.new()
		var bm := BoxMesh.new()
		bm.size = pt[1]
		mi.mesh = bm
		var m := StandardMaterial3D.new()
		m.albedo_color = pt[2]
		mi.material_override = m
		mi.position = pt[0]
		_stage.add_child(mi)
		var cs := CollisionShape3D.new()
		var bx := BoxShape3D.new()
		bx.size = pt[1]
		cs.shape = bx
		cs.position = pt[0]
		body.add_child(cs)
	for i in 4:
		var l := SpotLight3D.new()
		l.light_color = [Color(1, 0.2, 0.4), Color(0.2, 0.5, 1), Color(1, 0.8, 0.2), Color(0.3, 1, 0.5)][i]
		l.spot_range = 14.0
		l.spot_angle = 28.0
		l.light_energy = 6.0
		l.position = Vector3(-3.0 + i * 2.0, 4.0, -2.4)
		l.rotation = Vector3(deg_to_rad(-60.0), 0, 0)
		l.name = "Spot%d" % i
		_stage.add_child(l)
	_music = AudioStreamPlayer3D.new()
	_music.stream = Synth.gig()
	_music.unit_size = 22.0
	_music.max_distance = 160.0
	_music.volume_db = 2.0
	_music.bus = "Sfx" if AudioServer.get_bus_index("Sfx") != -1 else "Master"
	_stage.add_child(_music)
	_music.position = Vector3(0, 2.0, -1.0)
	_music.play()


func _process(_delta: float) -> void:
	if is_instance_valid(_stage):
		var beat := fmod(Time.get_ticks_msec() / 500.0, 1.0)
		for i in 4:
			var l := _stage.get_node_or_null("Spot%d" % i) as SpotLight3D
			if l:
				l.light_energy = 2.0 + 6.0 * pow(1.0 - beat, 3.0) * (1.0 if (int(Time.get_ticks_msec() / 500.0) + i) % 2 == 0 else 0.4)
				l.rotation.y = sin(Time.get_ticks_msec() * 0.001 + i) * 0.4


## The door of the nearest pub or bar 30-120 m away, on its pavement; INF if none.
func _pub_door() -> Vector3:
	var pl := _player()
	if pl == null:
		return Vector3.INF
	var best := Vector3.INF
	var bd := INF
	for n in get_tree().get_nodes_in_group("city_buildings"):
		var b := n as CityBuilding
		if b == null or not b.spec.has("front"):
			continue
		for sh: Dictionary in b.spec.get("shops", []):
			if str(CityGen.INSIDE.get(str(sh["type"]), "")) != "bar":
				continue
			var f: Vector3 = b.spec["front"]
			var half := (b.size.z if absf(f.z) > 0.5 else b.size.x) * 0.5
			var t := Vector3(-f.z, 0, f.x)
			var p := b.global_position + f * (half + 1.6) + t * float(sh.get("door_x", sh["off"]))
			p.y = 0.0
			var d := p.distance_to(Vector3(pl.global_position.x, 0, pl.global_position.z))
			if d > 30.0 and d < 120.0 and d < bd:
				bd = d
				best = p
	return best


## Closing time: two of the drinkers square up, their mates pile in.
func _night_brawl() -> void:
	var living: Array[Civilian] = []
	for c in _crowd:
		if is_instance_valid(c) and is_instance_valid(c.ragdoll) and c.ragdoll.is_alive() and c.state != "panic":
			living.append(c)
	if living.size() < 2:
		return
	for i in mini(living.size(), _rng.randi_range(2, 4)):
		var c := living[i]
		c.activity = ""
		c.state = "brawl"
		_brawlers.append([c, i % 2, _rng.randf_range(0.3, 1.2)])
	kind = "brawl"
	_age = 0.0
	_hint("A fight's broken out outside the pub")
