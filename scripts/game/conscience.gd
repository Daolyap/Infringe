class_name Conscience
extends Node
## Binds the morality and heat rules (scripts/sim) to what happens in the
## world. Hears every body (registration group "conscience"): who died, what
## they were (`Ragdoll` meta "role": civilian, police, guilty; untagged bench
## bodies don't count), and what was done to the dead. Building damage comes
## from the buildings themselves (`on_shattered`).
##
## Acts go to `morality` and `heat`; `innocent_died` carries how the death
## should feel (Morality.innocent_feel) to the presentation (Desensitisation).

signal innocent_died(feel: float, at: Vector3)
signal acted(act: String, at: Vector3)
## After an act the alert weighs: how much it was seen (witness_k).
signal witnessed(k: float)

var morality := Morality.new()
var heat := Heat.new()
var _hurt_t := {}        # ragdoll id -> last innocent_hurt time (s)
var _mutilate_t := {}    # ragdoll id -> last mutilate time
var _buildings := {}     # building id -> {t: last property time, collapsed: bool}
var _clock := 0.0
## Recent violence by the Reaper: [{at, r2, until (physics frame)}]. A death
## inside one, or of a body the Reaper touched (`blame`), is the Reaper's.
var _zones: Array = []


var _save_t := 0.0
var _saved_value := 0.0


func _ready() -> void:
	add_to_group("conscience")
	# Corruption follows you between sessions (the profile).
	morality.from_dict(Profile.read().get("morality", {}))
	_saved_value = morality.value
	DebugHook.pick(self, "Morality", "Set corruption", ["-80 (Saviour)", "0", "+40", "+80 (Destroyer)"], func(i: int) -> String:
		morality.value = [-80.0, 0.0, 40.0, 80.0][i]
		morality.changed.emit(morality.value, 0.0, "debug")
		return "Corruption %+.0f (%s)" % [morality.value, morality.stage()])
	DebugHook.pick(self, "Morality", "Set heat", ["0", "1 star", "3 stars", "5 stars"], func(i: int) -> String:
		heat.clear()
		heat.add([0.0, 1.0, 3.0, 5.0][i])
		return "Heat %d" % heat.stars())


## The Reaper laid hands (or power) on `r`: its death in the next
## `conscience.blame_s` seconds is on you.
static func blame(r: Ragdoll) -> void:
	if is_instance_valid(r):
		r.set_meta("blame_frame", Engine.get_physics_frames())


## The Reaper did something violent at `at`: deaths within `radius` over the
## next `seconds` count as theirs (debris, thrown bodies, shockwaves).
func violence(at: Vector3, radius: float, seconds: float) -> void:
	_zones.append({"at": at, "r2": radius * radius, "until": Engine.get_physics_frames() + int(seconds * 60.0)})
	if _zones.size() > 64:
		_zones.pop_front()


## Is what happens to `r` (now) the Reaper's doing?
func culpable(r: Ragdoll) -> bool:
	# Bled out from wounds the Reaper gave them (however long it took).
	if r.has_meta("hurt_by_reaper"):
		return true
	var f := Engine.get_physics_frames()
	if r.has_meta("blame_frame") and f - int(r.get_meta("blame_frame")) <= int(Tuning.number("conscience.blame_s", 15.0) * 60.0):
		return true
	var p := r.segment_position("torso_lower") if r.bodies.has("torso_lower") else r.global_position
	for z: Dictionary in _zones:
		if f <= int(z["until"]) and p.distance_squared_to(z["at"]) <= float(z["r2"]):
			return true
	return false


static func role_of(r: Ragdoll) -> String:
	return str(r.get_meta("role", ""))


## Every body registers; untagged ones (bench bodies) are ignored when
## something happens, since roles are set just after a body is built.
func register(r: Ragdoll) -> void:
	var id := r.get_instance_id()
	r.died.connect(func() -> void:
		if is_instance_valid(r) and culpable(r):
			_on_death(r))
	# A body the Reaper threw spreads the blame where it lands.
	r.impacted.connect(func(_s: String, e: float, p: Vector3, _n: Vector3, _sp: float) -> void:
		if e > 300.0 and is_instance_valid(r) and r.impact_boost > 1.0 and culpable(r):
			violence(p, 3.0, 2.0))
	r.hit_taken.connect(func(_s: String, e: float, _p: Vector3, _d: Vector3) -> void:
		if not is_instance_valid(r) or e < 40.0 or not culpable(r):
			return
		if e > 400.0:
			r.set_meta("hurt_by_reaper", true)
		if r.is_alive():
			if _clock - float(_hurt_t.get(id, -9.0)) > 1.0:
				_hurt_t[id] = _clock
				_act("innocent_hurt" if role_of(r) == "civilian" else ("police_hurt" if role_of(r) == "police" else ""), r))
	var desecrate := func() -> void:
		if is_instance_valid(r) and not r.is_alive() and role_of(r) == "civilian" and culpable(r):
			if _clock - float(_mutilate_t.get(id, -9.0)) > 1.5:
				_mutilate_t[id] = _clock
				_act("mutilate", r)
	r.severed.connect(func(_s: String, _p: Node3D) -> void: desecrate.call())
	r.burst.connect(func(_s: String, _p: Vector3, _d: Vector3, _e: float) -> void: desecrate.call())


func _on_death(r: Ragdoll) -> void:
	var at := r.segment_position("torso_upper")
	match role_of(r):
		"civilian":
			var feel := morality.innocent_feel()  # how it lands, judged before it corrupts you further
			_act("innocent_kill", r)
			innocent_died.emit(feel, at)
		"police":
			_act("police_kill", r)
		"guilty":
			_act("guilty_kill", r)


func _act(what: String, r: Node3D = null, at := Vector3.ZERO) -> void:
	if what == "":
		return
	if Morality.base_delta(what) != 0.0:
		morality.act(what)  # what you did weighs the same, seen or not
	if r is Ragdoll:
		at = (r as Ragdoll).segment_position("torso_upper")
	# The alert rises with who saw it. With reports on (owner, 2026-12-02:
	# "they must be called or see you"): police who see it raise it at once
	# and know where you are; civilians who see it call it in (one of them,
	# Civilian.start_call, `heat.call_s`; stop them and nothing comes); seen
	# by nobody, it waits for someone to find the body.
	var k := 1.0
	if Heat.points(what) > 0.0 and at != Vector3.ZERO and is_inside_tree():
		k = witness_k(at, r)
		last_witnesses = k
		witnessed.emit(k)
		if Tuning.number("heat.reports", 1.0) > 0.5:
			if _police_saw:
				heat.act(what, k)
				spotted(at)
			elif _caller != null:
				_report(Heat.points(what) * k, at, _caller)
			elif r is Ragdoll and not (r as Ragdoll).is_alive():
				_unfound.append([weakref(r), Heat.points(what) * Tuning.number("heat.found_k", 0.6)])
			acted.emit(what, at)
			return
	heat.act(what, k)
	acted.emit(what, at)


## How much the alert rises for something at `at`: nobody living in sight
## -> `heat.unseen_k`; each civilian who sees it adds, officers count more
## (`heat.police_witness`), up to 1.5. Night halves how far people see.
## A few line-of-sight rays against the world, nearest people first.
var last_witnesses := 1.0


## Set by witness_k: did an officer see it; the nearest civilian who did.
var _police_saw := false
var _caller: Civilian = null
## Reports being phoned in: [WeakRef caller (Civilian), points, at, seconds left].
var reports: Array = []
## Bodies nobody saw fall: [WeakRef ragdoll, points] (found -> a report).
var _unfound: Array = []
var _find_t := 0.0
## Where the police last knew you were (sightings, completed reports).
var last_known := Vector3.INF
signal reported(at: Vector3)
signal call_cut(at: Vector3)


func _report(points: float, at: Vector3, caller: Civilian) -> void:
	# One call per scene: a second crime the same caller sees, or anything
	# near a call already being made, adds to that call.
	for rp: Array in reports:
		if (rp[0] as WeakRef).get_ref() == caller or (rp[2] as Vector3).distance_to(at) < Tuning.number("heat.merge_m", 20.0):
			rp[1] = float(rp[1]) + points
			return
	var secs := Tuning.number("heat.call_s", 7.0)
	caller.start_call(secs, at)
	reports.append([weakref(caller), points, at, secs])


## Police have eyes on you (or saw it happen): they know where you are and
## the alert won't cool while they do.
func spotted(at: Vector3) -> void:
	last_known = at
	heat.hold()


func _reports_step(dt: float) -> void:
	var kept: Array = []
	for rp: Array in reports:
		var c := (rp[0] as WeakRef).get_ref() as Civilian
		# Dead, dying or knocked cold ends the call (a shove doesn't).
		var ok: bool = c != null and is_instance_valid(c.ragdoll) and c.ragdoll.is_alive() and not c.ragdoll.dying and float(c.ragdoll.get("_knocked_out")) <= 0.0
		if not ok:
			call_cut.emit(rp[2])
			_toast("CALL CUT OFF")
			continue
		rp[3] = float(rp[3]) - dt
		if float(rp[3]) <= 0.0:
			heat.add(float(rp[1]))
			last_known = rp[2]
			reported.emit(rp[2])
			_toast("REPORTED: POLICE ON THE WAY")
			c.end_call()
			continue
		kept.append(rp)
	reports = kept
	# Someone finds a body nobody saw fall (a check a second).
	_find_t -= dt
	if _find_t > 0.0 or _unfound.is_empty():
		return
	_find_t = 1.0
	var still: Array = []
	for u: Array in _unfound:
		var body := (u[0] as WeakRef).get_ref() as Ragdoll
		if body == null or not is_instance_valid(body):
			continue
		var at := body.segment_position("torso_upper")
		var finder := _finder(at, body)
		if finder:
			_report(float(u[1]), at, finder)
		else:
			still.append(u)
	_unfound = still


func _toast(text: String) -> void:
	var hud := get_tree().get_first_node_in_group("hud") as Hud
	if hud:
		hud.toast(text, 2.0)


## A calm civilian close to `at` with a clear look at it.
func _finder(at: Vector3, body: Ragdoll) -> Civilian:
	var space := get_viewport().find_world_3d().direct_space_state
	var near := Tuning.number("heat.find_m", 9.0)
	for n in get_tree().get_nodes_in_group("civilians"):
		var c := n as Civilian
		if c == null or c is Police or not is_instance_valid(c.ragdoll) or c.ragdoll == body or not c.ragdoll.is_alive():
			continue
		if c.calling > 0.0 or c.ragdoll.home.origin.distance_to(at) > near:
			continue
		var q := PhysicsRayQueryParameters3D.create(c.ragdoll.home.origin + Vector3.UP * 1.6, at + Vector3.UP * 0.3, 1)
		if space.intersect_ray(q).is_empty():
			return c
	return null


func witness_k(at: Vector3, victim: Node3D = null) -> float:
	_police_saw = false
	_caller = null
	var reach := Tuning.number("heat.witness_m", 45.0) * lerpf(1.0, 0.5, Daylight.night) * lerpf(1.0, 0.7, Weather.wet)
	var seen := []
	for n in get_tree().get_nodes_in_group("ragdolls"):
		var p := n as Ragdoll
		if p == victim or not p.is_alive() or Conscience.role_of(p) == "":
			continue
		var d := p.home.origin.distance_to(at)
		if d < reach:
			seen.append([d, p])
	seen.sort_custom(func(a: Array, b: Array) -> bool: return float(a[0]) < float(b[0]))
	var space := get_viewport().find_world_3d().direct_space_state
	var k := 0.0
	var rays := 0
	for e: Array in seen:
		if rays >= int(Tuning.number("heat.witness_rays", 8)):
			break
		rays += 1
		var p: Ragdoll = e[1]
		var eye := p.home.origin + Vector3.UP * 1.6
		var q := PhysicsRayQueryParameters3D.create(eye, at + Vector3.UP * 0.5, 1)
		var pl := get_tree().get_first_node_in_group("player") as CollisionObject3D
		if pl:
			q.exclude = [pl.get_rid()]
		if space.intersect_ray(q).is_empty():
			var police := Conscience.role_of(p) == "police"
			k += Tuning.number("heat.police_witness", 0.6) if police else Tuning.number("heat.civilian_witness", 0.3)
			if police:
				_police_saw = true
			elif _caller == null and Conscience.role_of(p) == "civilian":
				var civ := p.get_node_or_null("Civilian") as Civilian
				if civ == null:
					for ch in p.get_children():
						if ch is Civilian and not (ch is Police):
							civ = ch
				if civ and civ.calling <= 0.0:
					_caller = civ
	return clampf(maxf(k, Tuning.number("heat.unseen_k", 0.2)), 0.0, 1.5)


## Taken up the ship's beam: the living are abducted (weighed like a cruel
## act), the dead only harvested (nothing more to answer for).
func abducted(r: Ragdoll, alive: bool) -> void:
	if alive and role_of(r) != "":
		_act("abduct", r)


## A police vehicle blew up (Fires): the alert jumps; assignments count it.
func vehicle_destroyed(at: Vector3) -> void:
	_act("vehicle_kill", null, at)


## A rival super died (M9): assignments count it; no corruption either way.
func rival_defeated(at: Vector3) -> void:
	acted.emit("rival_defeated", at)


## Someone broke and ran (once per person). Only scenarios care.
func terrified(r: Ragdoll) -> void:
	if role_of(r) == "civilian":
		acted.emit("terrify", r.segment_position("torso_upper"))


## A person saved (scenario rules decide what counts).
func saved(at: Vector3) -> void:
	_act("save", null, at)


## A building lost a piece. Heat per building is throttled; a building that
## loses most of itself counts as a collapse once.
func on_shattered(b: Node, at: Vector3) -> void:
	var id := b.get_instance_id()
	violence(at, 12.0, 20.0)  # falling structure: whoever it crushes is on you
	var st: Dictionary = _buildings.get(id, {"t": -9.0, "collapsed": false})
	if _clock - float(st["t"]) > 2.0:
		st["t"] = _clock
		_act("property", null, at)
	if not st["collapsed"] and int(b.call("piece_count")) > 0 and float(b.call("loose_count")) / float(int(b.call("piece_count")) + int(b.call("loose_count"))) > 0.35:
		st["collapsed"] = true
		_act("collapse", null, at)
		Sfx.at(self, "rumble", at)
	_buildings[id] = st


func _physics_process(dt: float) -> void:
	var _pt := Prof.t0()
	_prof_physics_process(dt)
	Prof.add("conscience", _pt)


func _prof_physics_process(dt: float) -> void:
	_clock += dt
	if not _zones.is_empty() and int(_zones[0]["until"]) < Engine.get_physics_frames():
		_zones.pop_front()
	morality.tick(dt)
	if not reports.is_empty() or not _unfound.is_empty():
		_reports_step(dt)
	# Disguised: they've lost you, so the alert cools at once and faster.
	var pl := get_tree().get_first_node_in_group("player") as Reaper
	if pl and pl.disguised:
		heat._quiet = maxf(heat._quiet, Heat.k("cool_after_s", 20.0) + 0.01)
		heat.tick(dt * Tuning.number("disguise.cool_mult", 6.0))
	else:
		heat.tick(dt)
	_save_t += dt
	if _save_t > 10.0:
		_save_t = 0.0
		save()


## Keep corruption in the profile (every 10 s if it moved, and on quit).
func save() -> void:
	if absf(morality.value - _saved_value) < 0.05:
		return
	_saved_value = morality.value
	var prof := Profile.read()
	prof["morality"] = morality.to_dict()
	Profile.write(prof)


func _exit_tree() -> void:
	save()


func clear_heat() -> void:
	reports.clear()
	_unfound.clear()
	last_known = Vector3.INF
	heat.clear()
