class_name Rival
extends Civilian
## A rival super (M9): someone with powers of their own who comes for you.
## Which one depends on you: a Destroyer gets the Paragon (the city's hero,
## steel-blue and gold), anyone else gets Carrion (a killer, oxblood and bone).
## Both are big, heavy bodies (rival_* variants: ~2 m, 125-132 kg) in an
## armoured suit, built and cut like everyone else.
##
## The fight is read and dodged (owner: "impactful, not basic ... dodgeable
## and dynamic"). It stalks: circles you at a distance, sometimes feints.
## Every attack has a TELL (a slowed wind-up of the real clip, its glow
## flaring, a sound; a red ring where a leap will land; a car lifted
## overhead) and then commits. A miss leaves it OPEN (stumbling, glow dim):
## blows then wear its pool down `rival.open_k` times faster.
##   combo     close: two or three quick strikes, each with a short tell
##   haymaker  close: one slow, huge blow that sends you flying
##   lunge     mid: a straight dash at where you were; sidestep it
##   leap      far: up and onto you, the landing ring shows where
##   throw     mid/far: lifts the nearest car overhead, then hurls it
##   grab      its signature: a roar, a charge; if it catches you it drives
##             you through the buildings in its way. Mash E to break free
##             (it staggers, open); fail and it hurls you.
## Light blows make it flinch; heavy ones stagger it (Ragdoll armour).
## Its body is armoured (Ragdoll meta "armour"): blows wear down its health
## pool (the boss bar) instead of tearing it apart. When the pool is gone it
## is broken: the armour drops and it can be killed like anyone, and from the
## body you can absorb its power (hold E: Absorption). Numbers: "rival".

signal defeated(r: Rival)

const KINDS := {
	"paragon": {"title": "THE PARAGON", "variant": "rival_paragon", "glow": Color(0.5, 0.7, 1.0)},
	"carrion": {"title": "CARRION", "variant": "rival_carrion", "glow": Color(1.0, 0.25, 0.15)},
}
const TELL := Color(1.0, 0.35, 0.1)

var rival_kind := "carrion"
## How many times you have taken this kind's power before (its tier: tougher, faster).
var tier := 0
## Scripted by an event (EventDirector): "pose" (a public appearance: faces
## `scripted_face`, plays to the crowd), "spar" (fighting `spar_with`, another
## rival). A blow from you ends it: it turns on you.
var scripted := ""
var scripted_face := Vector3.INF
var spar_with: Rival
var _script_t := 0.0
var health := 1.0
var max_health := 1.0
var broken := false
## stalk, tell, strike, dash, leap, fetch, lift, charge, carry, open
var mode := "stalk"
var attack := ""
var _t := 0.0
var _mode_t := 0.0
var _stalk_for := 1.2
var _side := 1.0
var _strikes := 0
var _aim := Vector3.ZERO      # where a committed attack goes
var _dir := Vector3.ZERO      # a dash/charge heading (flat, unit)
var _open_until := -1.0
var _grab_ready_at := 0.0
var _leap: Dictionary = {}    # from, to, t, dur, h
var _car: RigidBody3D = null  # being fetched/lifted
var _thrown: Array = []       # [body, until, hit]
var _carry: Dictionary = {}   # dir, t, dist, hits, speed, slow
var _qte := 0.0
var _immune_until := -1.0     # a Clash's slam: its own landing doesn't count again
var _poise := 0.0
var forced := ""              # the next attack, chosen from outside (debug menu, tests)
var _slipped := false
var _fv := Vector3.ZERO       # flight velocity
var _air_cd := 0.0
var _smashed_fly: Dictionary = {}         # you dodged through this attack: it can't land now
var _ring_r := 0.0            # the landing ring's radius when not the slam's (meteor)
var _glow: OmniLight3D
var _glow_want := 1.6
var _ring: MeshInstance3D
var _ring_fill: MeshInstance3D
var _smashed: Dictionary = {}  # collider id -> time last hit while carrying


static func kind_for(corruption: float) -> String:
	return "paragon" if corruption >= Tuning.number("rival.paragon_from", 40.0) else "carrion"


static func spawn_rival(parent: Node, at: Vector3, p_kind: String, p_tier := 0) -> Rival:
	var r := Rival.new()
	r.name = "Rival"
	r.rival_kind = p_kind
	r.tier = p_tier
	r.anim_role = "civilian"
	var body := Ragdoll.spawn(parent, KINDS[p_kind]["variant"], Transform3D(Basis(), at), {"role": "rival"})
	r.ragdoll = body
	body.add_child(r)
	return r


func _ready() -> void:
	super._ready()
	remove_from_group("civilians")
	add_to_group("rivals")
	max_health = Tuning.number("rival.health_j", 160000.0) * (1.0 + Tuning.number("rival.tier_health", 0.5) * tier)
	health = max_health
	ragdoll.set_meta("armour", Tuning.number("rival.armour", 0.06))
	ragdoll.armoured_hit.connect(_on_armoured_hit)
	ragdoll.died.connect(func() -> void: _on_dead())
	_run_speed = Tuning.number("rival.speed", 9.0) * (1.0 + Tuning.number("rival.tier_speed", 0.08) * tier)
	state = "hunt"
	_side = 1.0 if _rng.randf() < 0.5 else -1.0
	_grab_ready_at = Tuning.number("rival.grab_first_s", 6.0)
	_glow = OmniLight3D.new()
	_glow.light_color = KINDS[rival_kind]["glow"]
	_glow.omni_range = 5.0
	_glow.light_energy = 1.6
	ragdoll.add_child(_glow)
	_make_ring()
	var h := get_tree().get_first_node_in_group("handler") as Handler
	if h:
		h.say("rival_" + rival_kind, true)


func _exit_tree() -> void:
	_release_player()
	if is_instance_valid(_ring):
		_ring.queue_free()
	if is_instance_valid(_ring_fill):
		_ring_fill.queue_free()


func title() -> String:
	var t: String = KINDS[rival_kind]["title"]
	return t if tier <= 0 else "%s %s" % [t, ["II", "III", "IV", "V", "VI"][mini(tier - 1, 4)]]


## Open after a miss or a broken grab: blows count `rival.open_k` times over.
func is_open() -> bool:
	return _t < _open_until


func grabbing() -> bool:
	return mode == "carry"


## 0..1 toward breaking its grab (the HUD's bar).
func qte_progress() -> float:
	return clampf(_qte / maxf(Tuning.number("rival.qte_presses", 13.0), 1.0), 0.0, 1.0)


func _on_armoured_hit(seg: String, energy: float, p: Vector3) -> void:
	if broken or _t < _immune_until:
		return  # (a Clash already counted this landing)
	if scripted != "" and energy > 200.0:
		scripted = ""  # you hit it: it's you it fights now
		_to_stalk(0.2)
	var k := Tuning.number("rival.open_k", 2.5) if is_open() else 1.0
	health = maxf(0.0, health - energy * k)
	if health <= 0.0:
		_break()
		return
	# Physical answers: a flinch for a light blow (it stops a combo), a
	# stagger for a heavy one or a run of them (poise). Heavy wind-ups and
	# a charge carry through flinches (that's what makes them dangerous).
	_poise += energy
	if not ragdoll.kinematic or mode == "carry":
		return
	var away := ragdoll.home.origin - p
	away.y = 0.0
	if _poise > Tuning.number("rival.poise_j", 9000.0):
		_poise = 0.0
		_stagger(away.normalized(), 0.9)
	elif energy > Tuning.number("rival.flinch_j", 600.0):
		var upper := seg.begins_with("head") or seg.begins_with("torso_upper")
		anim.play("hit_head" if upper else "hit_stomach", 0.45, "upper", 0.05)
		ragdoll.home.origin += away.normalized() * clampf(energy / 8000.0, 0.08, 0.5)
		if mode == "tell" and attack in ["combo", "lunge", "throw"]:
			_to_stalk(0.3)


## Knocked back on its feet, open for a moment.
func _stagger(away: Vector3, seconds: float) -> void:
	_drop_car()
	anim.play("zombie_stumble", seconds, "full", 0.06)
	ragdoll.home.origin += away * 0.8
	_set_mode("open")
	_open_until = _t + seconds + 0.4


## The pool is gone: armour off, it staggers, and anything now hurts it.
func _break() -> void:
	broken = true
	_release_player()
	_drop_car()
	_hide_ring()
	ragdoll.set_meta("armour", 1.0)
	ragdoll.knock_out(2.5)
	_glow.light_energy = 0.4
	_glow_want = 0.4
	Sfx.at(self, "impact_heavy", ragdoll.segment_position("torso_upper"), {"pitch": 0.6, "volume_db": 4.0})
	var hud := get_tree().get_first_node_in_group("hud") as Hud
	if hud:
		hud.toast("%s IS BROKEN" % title(), 2.5)


func _on_dead() -> void:
	broken = true
	health = 0.0
	_release_player()
	_drop_car()
	_hide_ring()
	defeated.emit(self)


func _player() -> Reaper:
	return get_tree().get_first_node_in_group("player") as Reaper


func _set_mode(m: String) -> void:
	mode = m
	_mode_t = 0.0


func _to_stalk(extra := 0.0) -> void:
	_set_mode("stalk")
	attack = ""
	_stalk_for = _rng.randf_range(Tuning.number("rival.stalk_min_s", 0.5), Tuning.number("rival.stalk_max_s", 1.4)) + extra
	if _rng.randf() < 0.35:
		_side = -_side


func _prof_physics_process(dt: float) -> void:
	if not is_instance_valid(ragdoll) or not ragdoll.is_alive() or anim == null:
		_release_player()
		return
	_t += dt
	_mode_t += dt
	_poise = maxf(0.0, _poise - dt * Tuning.number("rival.poise_j", 9000.0) * 0.5)
	_glow.position = ragdoll.segment_position("torso_upper") - ragdoll.global_position
	_glow_step(dt)
	_track_thrown()
	var pl := _player()
	if pl == null or pl.down or Voyage.is_aboard(get_tree()):
		_release_player()
		_drop_car()
		_hide_ring()
		_walk(Vector3.ZERO, 0.0, dt)
		_drive(dt)
		return
	if scripted != "" and ragdoll.kinematic:
		_scripted_step(dt)
		_drive(dt)
		return
	if not ragdoll.kinematic:
		# Knocked down or staggered by a heavy blow: it gets up on its own
		# (Ragdoll); whatever it was doing is lost.
		_release_player()
		_drop_car()
		_hide_ring()
		if mode != "stalk" and mode != "open":
			_to_stalk(0.4)
		_drive(dt)
		return
	if mode == "stalk" and _wants_air(pl):
		_take_off()
	match mode:
		"fly": _fly_step(pl, dt)
		"stalk": _stalk(pl, dt)
		"tell": _tell(pl, dt)
		"strike": _strike_step(pl, dt)
		"dash": _dash_step(pl, dt)
		"leap": _leap_step(pl, dt)
		"fetch": _fetch_step(pl, dt)
		"lift": _lift_step(pl, dt)
		"charge": _charge_step(pl, dt)
		"sonic": _sonic_step(pl, dt)
		"meteor": _meteor_step(pl, dt)
		"carry": _carry_step(pl, dt)
		"held": pass  # in a Clash: placed by it every tick
		"open":
			_walk(Vector3.ZERO, 0.0, dt, _flat_to(pl))
			if _t > _open_until:
				_to_stalk(0.2)
	_drive(dt)


func _scripted_step(dt: float) -> void:
	_script_t -= dt
	match scripted:
		"pose":
			var to := scripted_face - ragdoll.home.origin if scripted_face != Vector3.INF else Vector3.ZERO
			to.y = 0.0
			_walk(Vector3.ZERO, 0.0, dt, to)
			if _script_t <= 0.0:
				_script_t = _rng.randf_range(2.5, 5.0)
				anim.play(["taunt_battlecry", "taunt_chest"][_rng.randi() % 2], 2.2, "full", 0.15)
				scripted_face = ragdoll.home.origin + Vector3(cos(_rng.randf() * TAU), 0, sin(_rng.randf() * TAU)) * 5.0
		"spar":
			if not is_instance_valid(spar_with) or not is_instance_valid(spar_with.ragdoll) or not spar_with.ragdoll.is_alive():
				scripted = ""
				return
			var me := ragdoll.home.origin
			var to2 := spar_with.ragdoll.segment_position("torso_lower") - me
			to2.y = 0.0
			var d := to2.length()
			if d > 2.4:
				_walk(to2.normalized(), _run_speed * 0.8, dt, to2)
				return
			_walk(Vector3.ZERO, 0.0, dt, to2)
			if _script_t > 0.0:
				return
			_script_t = _rng.randf_range(1.4, 2.6)
			anim.play(["zombie_punch", "zombie_punch_2", "zombie_headbutt", "kick"][_rng.randi() % 4], 0.6, "full", 0.05)
			_spar_hit.call_deferred(to2.normalized())


## A blow lands on the other rival: it's thrown (into whatever is behind it).
func _spar_hit(dir: Vector3) -> void:
	if not is_instance_valid(spar_with) or not is_instance_valid(spar_with.ragdoll):
		return
	var o := spar_with.ragdoll
	o.go_physical()
	o.knock_out(0.9)
	var push := (dir * Tuning.number("events.spar_push", 9.0) + Vector3.UP * 3.0)
	for seg in ["torso_upper", "torso_lower"]:
		if o.bodies.has(seg):
			var b := o.bodies[seg] as RigidBody3D
			o._pending_impulses.append([b, push * b.mass, Vector3.ZERO])
	var at := o.segment_position("torso_upper")
	Sfx.at(o, "impact_heavy", at, {"pitch": 0.7, "volume_db": 6.0})
	var dust := get_tree().get_first_node_in_group("dust") as Dust
	if dust:
		dust.plume(at, 4.0)
	# Through the shopfront behind them.
	var space := o.get_world_3d().direct_space_state
	var q := PhysicsRayQueryParameters3D.create(at, at + dir * 6.0, 1)
	var hit := space.intersect_ray(q)
	if not hit.is_empty() and hit["collider"] is CityBuilding:
		(hit["collider"] as CityBuilding).damage(hit["position"], 1.0, dir * 8.0)
	var pl := _player()
	if pl and pl.global_position.distance_to(at) < 40.0:
		pl.add_shake(0.08)


## Make `what` its next attack (as soon as it's stalking again).
func force(what: String) -> void:
	forced = what
	if what == "grab":
		_grab_ready_at = 0.0
	if mode == "stalk":
		_stalk_for = 0.0


func _flat_to(pl: Reaper) -> Vector3:
	var to := pl.global_position - ragdoll.home.origin
	to.y = 0.0
	return to


## Circle at a fighting distance, facing you; pick the next attack.
func _stalk(pl: Reaper, dt: float) -> void:
	_glow_want = 1.6
	var to := _flat_to(pl)
	var d := to.length()
	var n := to / maxf(d, 0.01)
	var want := Tuning.number("rival.circle_m", 8.0)
	if d > Tuning.number("rival.leap_from_m", 24.0) and _mode_t > 0.3:
		_begin("leap", pl)
		return
	if d > want + 5.0:
		_walk(n, _run_speed, dt)  # close in
	else:
		var tangent := Vector3(-n.z, 0, n.x) * _side
		var radial := n * clampf((d - want) * 0.6, -1.0, 1.0)
		var mv := (tangent + radial).normalized()
		_walk(mv, Tuning.number("rival.circle_speed", 4.5), dt, to)
	if _mode_t >= _stalk_for:
		var what := forced if forced != "" else _choose(pl, d)
		forced = ""
		_begin(what, pl)


func _choose(pl: Reaper, d: float) -> String:
	var opts := {}
	var grab_ok := _t >= _grab_ready_at and pl.is_on_floor()
	if d < 4.0:
		opts = {"combo": 4.0, "haymaker": 2.0, "grab": 1.5 if grab_ok else 0.0}
	elif d < 12.0:
		opts = {"lunge": 3.0, "grab": 2.5 if grab_ok else 0.0, "throw": 1.0 if _nearest_car(14.0) else 0.0, "feint": 0.8}
	else:
		opts = {"grab": 2.0 if grab_ok and d < 20.0 else 0.0, "throw": 2.5 if _nearest_car(16.0) else 0.0, "leap": 1.5, "lunge": 0.6 if d < 16.0 else 0.0}
	# The Paragon grows into a Viltrumite (owner: GB27's flyers, "nobody too
	# OP early"): Paragon II dashes at the sound barrier, Paragon III drops
	# on you from the sky. Both are telegraphed and dodgeable.
	if rival_kind == "paragon" and tier >= 1 and d >= 9.0:
		opts["sonic"] = Tuning.number("rival.sonic_weight", 2.0)
	if rival_kind == "paragon" and tier >= 2 and d >= 8.0 and d < 45.0 and pl.is_on_floor():
		opts["meteor"] = Tuning.number("rival.meteor_weight", 1.5)
	var total := 0.0
	for k: String in opts:
		total += float(opts[k])
	if total <= 0.0:
		return "leap" if d >= 12.0 else "lunge"
	var x := _rng.randf() * total
	for k: String in opts:
		x -= float(opts[k])
		if x <= 0.0:
			return k
	return "lunge"


## Commit to an attack: start its tell.
func _begin(what: String, pl: Reaper) -> void:
	attack = what
	_strikes = 0
	_slipped = false
	var me := ragdoll.segment_position("torso_upper")
	match what:
		"combo":
			_strikes = 2 + int(_rng.randf() < 0.45)
			_tell_strike(true)
			return
		"haymaker":
			_set_mode("tell")
			anim.play("zombie_punch_2", Tuning.number("rival.haymaker_tell_s", 0.6) / 0.45, "full", 0.08)
			Sfx.at(self, "tk_push", me, {"pitch": 0.45, "volume_db": 2.0})
		"lunge":
			_set_mode("tell")
			anim.play("zombie_attack", Tuning.number("rival.lunge_tell_s", 0.5) / 0.4, "full", 0.08)
			Sfx.at(self, "tk_push", me, {"pitch": 0.55})
		"leap":
			_set_mode("tell")
			anim.play("pick_up", 0.5, "full", 0.08)  # a deep crouch before it springs
			Sfx.at(self, "rumble", me, {"pitch": 1.3, "volume_db": -4.0})
		"throw":
			_car = _nearest_car(16.0)
			if _car == null:
				_begin("lunge", pl)
				return
			_set_mode("fetch")
		"grab":
			_set_mode("tell")
			anim.play("taunt_battlecry", Tuning.number("rival.grab_tell_s", 0.75), "full", 0.08)
			Sfx.at(self, "scream_m", me, {"pitch": 0.55, "volume_db": 6.0})
			Sfx.at(self, "rumble", me, {"pitch": 0.8})
		"sonic":
			# A crouch, the glow going white, a rising whine: then the barrier.
			_set_mode("tell")
			anim.play("pick_up", 0.7, "full", 0.08)
			Sfx.at(self, "rumble", me, {"pitch": 1.6, "volume_db": 2.0})
		"meteor":
			# Straight up, out of reach; the ring finds you on the ground.
			_leap = {"from": ragdoll.home.origin, "phase": "up", "t": 0.0, "at": pl.global_position}
			_set_mode("meteor")
			anim.play("roll", 0.5, "full", 0.08)
			Sfx.at(self, "tk_push", me, {"pitch": 0.5, "volume_db": 4.0})
			var dust := get_tree().get_first_node_in_group("dust") as Dust
			if dust:
				dust.plume(ragdoll.home.origin, 5.0)
		"feint":
			# Starts the lunge's tell and pulls it: don't dodge everything.
			_set_mode("tell")
			anim.play("zombie_attack", 0.9, "full", 0.08)
			Sfx.at(self, "tk_push", me, {"pitch": 0.55})


func _tell_strike(first: bool) -> void:
	_set_mode("tell")
	var tell := Tuning.number("rival.combo_tell_s", 0.3) * (1.4 if first else 1.0)
	var clips := ["zombie_punch", "zombie_punch_2", "zombie_headbutt", "kick"]
	anim.play(clips[_rng.randi() % clips.size()], tell / 0.45, "full", 0.05)
	Sfx.at(self, "punch_whiff", ragdoll.segment_position("torso_upper"), {"pitch": 0.6, "volume_db": -4.0})


## The wind-up: it tracks you, glows, and then commits.
func _tell(pl: Reaper, dt: float) -> void:
	var to := _flat_to(pl)
	var t_len := 0.3
	match attack:
		"combo":
			t_len = Tuning.number("rival.combo_tell_s", 0.3)
			# Steps in as it swings.
			_walk(to.normalized(), 2.5 if to.length() > 1.8 else 0.0, dt, to)
		"haymaker":
			t_len = Tuning.number("rival.haymaker_tell_s", 0.6)
			_walk(Vector3.ZERO, 0.0, dt, to)
		"lunge", "feint":
			t_len = Tuning.number("rival.lunge_tell_s", 0.5)
			_walk(Vector3.ZERO, 0.0, dt, to)
		"leap":
			t_len = Tuning.number("rival.leap_tell_s", 0.35)
			_walk(Vector3.ZERO, 0.0, dt, to)
		"grab":
			t_len = Tuning.number("rival.grab_tell_s", 0.75)
			_walk(Vector3.ZERO, 0.0, dt, to)
		"sonic":
			t_len = Tuning.number("rival.sonic_tell_s", 0.9)
			_walk(Vector3.ZERO, 0.0, dt, to)
	_glow_want = lerpf(2.0, 7.0, clampf(_mode_t / t_len, 0.0, 1.0))
	_glow.light_color = KINDS[rival_kind]["glow"].lerp(Color(1, 1, 1) if attack == "sonic" else TELL, clampf(_mode_t / t_len, 0.0, 1.0))
	if _mode_t < t_len:
		return
	_glow.light_color = KINDS[rival_kind]["glow"]
	var me := ragdoll.home.origin
	match attack:
		"combo", "haymaker":
			_strike(pl)
		"lunge":
			_aim = pl.global_position + pl.velocity * 0.12
			_dir = (_aim - me) * Vector3(1, 0, 1)
			_dir = _dir.normalized() if _dir.length() > 0.1 else ragdoll.home.basis.z
			_set_mode("dash")
			Sfx.at(self, "tk_push", ragdoll.segment_position("torso_upper"), {"pitch": 0.4, "volume_db": 4.0})
		"feint":
			anim.play("taunt", 1.2, "upper", 0.1)
			_to_stalk(0.6)
		"leap":
			_start_leap(pl)
		"grab":
			_dir = to.normalized() if to.length() > 0.1 else ragdoll.home.basis.z
			_set_mode("charge")
			anim.stop_action()
		"sonic":
			# At where you ARE (no lead): a sidestep or a dodge beats it.
			_aim = pl.global_position
			_dir = (_aim - me) * Vector3(1, 0, 1)
			_dir = _dir.normalized() if _dir.length() > 0.1 else ragdoll.home.basis.z
			_set_mode("sonic")
			anim.play("roll", 0.4, "full", 0.05)
			var sb := get_tree().get_first_node_in_group("sonic_boom") as SonicBoom
			if sb:
				sb.boom(ragdoll.segment_position("torso_upper"), _dir, self, 0.7)


## A blow lands now if you're in reach and in front of it, and not dodging.
func _strike(pl: Reaper) -> void:
	var heavy := attack == "haymaker"
	var reach := Tuning.number("rival.haymaker_reach_m" if heavy else "rival.combo_reach_m", 3.0 if heavy else 2.6)
	var to := _flat_to(pl)
	var fwd := ragdoll.home.basis.z
	var hit := to.length() < reach and fwd.dot(to.normalized()) > 0.3 and absf(pl.global_position.y - ragdoll.home.origin.y) < 2.2
	var at := ragdoll.segment_position("torso_upper")
	if hit and not pl.dodging():
		var dmg := Tuning.number("rival.haymaker_damage" if heavy else "rival.combo_damage", 55.0 if heavy else 22.0)
		var push := Tuning.number("rival.haymaker_push" if heavy else "rival.combo_push", 24.0 if heavy else 9.0)
		pl.take_damage(dmg, at)
		pl.velocity += (to.normalized() + Vector3.UP * (0.45 if heavy else 0.2)).normalized() * push
		pl.add_shake(0.25 if heavy else 0.1)
		_hitstop(90.0 if heavy else 45.0)
		Sfx.at(self, "punch_hit", pl.global_position + Vector3.UP, {"pitch": 0.7 if heavy else 0.9, "volume_db": 4.0 if heavy else 0.0})
		if heavy:
			Sfx.at(self, "impact_heavy", pl.global_position + Vector3.UP)
	else:
		if hit:
			pl.take_damage(1.0 if not heavy else 60.0, at)  # through the i-frames: a near miss
		Sfx.at(self, "punch_whiff", at, {"pitch": 0.5 if heavy else 0.8})
	_set_mode("strike")
	_mode_t = 0.0
	if not hit and heavy:
		# Swung at nothing: it over-commits.
		_open(Tuning.number("rival.haymaker_open_s", 1.0), "zombie_stumble")


## After a blow: the next in the combo, or back to stalking.
func _strike_step(pl: Reaper, dt: float) -> void:
	_walk(Vector3.ZERO, 0.0, dt, _flat_to(pl))
	if _mode_t < 0.18:
		return
	if attack == "combo":
		_strikes -= 1
		if _strikes > 0:
			_tell_strike(false)
			return
		_open(Tuning.number("rival.combo_open_s", 0.55), "")
		return
	_to_stalk()


func _open(seconds: float, clip: String) -> void:
	_set_mode("open")
	_open_until = _t + seconds
	_glow_want = 0.35
	if clip != "":
		anim.play(clip, seconds, "full", 0.08)


## The lunge: a straight dash at where you were. Hits once; overshoots.
func _dash_step(pl: Reaper, dt: float) -> void:
	var spd := Tuning.number("rival.lunge_speed", 24.0)
	_move_home(_dir * spd * dt, _dir)
	var to := pl.global_position - ragdoll.home.origin
	if not _slipped and to.length() < Tuning.number("rival.lunge_hit_m", 1.9) and absf(to.y) < 2.0:
		if pl.dodging():
			_slipped = true  # through it: this lunge can't land any more
			pl.take_damage(45.0, ragdoll.home.origin)  # the near miss
		else:
			pl.take_damage(Tuning.number("rival.lunge_damage", 45.0), ragdoll.home.origin)
			pl.velocity += (_dir + Vector3.UP * 0.4).normalized() * Tuning.number("rival.lunge_push", 20.0)
			pl.add_shake(0.22)
			_hitstop(80.0)
			Sfx.at(self, "punch_hit", pl.global_position + Vector3.UP, {"pitch": 0.6, "volume_db": 4.0})
			Sfx.at(self, "impact_heavy", pl.global_position + Vector3.UP)
			_to_stalk(0.3)
			return
	var past := (_aim - ragdoll.home.origin).dot(_dir) < -2.5
	if past or _mode_t > Tuning.number("rival.lunge_max_s", 0.7) or _blocked(_dir):
		_open(Tuning.number("rival.lunge_open_s", 1.1), "zombie_stumble")


## The sonic dash: straight at where you were at the sound barrier. Through
## anything in the way but a building (which it smashes into and stops);
## a long overshoot and a long opening after.
func _sonic_step(pl: Reaper, dt: float) -> void:
	var spd := Tuning.number("rival.sonic_speed", 70.0)
	var me := ragdoll.home.origin
	if _blocked(_dir):
		var q := PhysicsRayQueryParameters3D.create(me + Vector3.UP, me + Vector3.UP + _dir * 3.0, 1)
		var hit := ragdoll.get_world_3d().direct_space_state.intersect_ray(q)
		if not hit.is_empty() and hit["collider"] is CityBuilding:
			(hit["collider"] as CityBuilding).damage(hit["position"], 2.5, _dir * 10.0)
			Sfx.at(self, "impact_heavy", hit["position"])
		_open(Tuning.number("rival.sonic_open_s", 1.6), "zombie_stumble")
		return
	_move_home(_dir * spd * dt, _dir)
	var to := pl.global_position - ragdoll.home.origin
	if not _slipped and to.length() < Tuning.number("rival.sonic_hit_m", 2.2) and absf(to.y) < 2.2:
		if pl.dodging():
			_slipped = true
			pl.take_damage(55.0, ragdoll.home.origin)  # the near miss
		else:
			_slipped = true
			pl.take_damage(Tuning.number("rival.sonic_damage", 50.0), ragdoll.home.origin)
			pl.velocity += (_dir + Vector3.UP * 0.35).normalized() * Tuning.number("rival.sonic_push", 32.0)
			pl.add_shake(0.35)
			_hitstop(110.0)
			Sfx.at(self, "punch_hit", pl.global_position + Vector3.UP, {"pitch": 0.5, "volume_db": 6.0})
			Sfx.at(self, "impact_heavy", pl.global_position + Vector3.UP)
	var past := (_aim - ragdoll.home.origin).dot(_dir) < -Tuning.number("rival.sonic_overshoot_m", 7.0)
	if past or _mode_t > Tuning.number("rival.sonic_max_s", 0.8):
		_open(Tuning.number("rival.sonic_open_s", 1.6), "zombie_stumble")


## The meteor: up out of reach, a ring tracking you on the ground (it locks
## for the last part of the wait), then down on it like a falling star:
## a wide slam, a crater, a boom along the street.
func _meteor_step(pl: Reaper, dt: float) -> void:
	_leap["t"] = float(_leap["t"]) + dt
	var from: Vector3 = _leap["from"]
	var h := Tuning.number("rival.meteor_h", 28.0)
	var up_s := Tuning.number("rival.meteor_up_s", 0.7)
	var aim_s := Tuning.number("rival.meteor_tell_s", 1.2)
	var t := float(_leap["t"])
	_glow_want = 6.0
	match str(_leap["phase"]):
		"up":
			var k := clampf(t / up_s, 0.0, 1.0)
			ragdoll.home = Transform3D(ragdoll.home.basis, from + Vector3.UP * h * (1.0 - pow(1.0 - k, 2.0)))
			if k >= 1.0:
				_leap["phase"] = "aim"
				_leap["t"] = 0.0
				var at := pl.global_position
				at.y = _floor_y(at, pl.global_position.y - 1.0)
				_leap["at"] = at
				_ring_r = Tuning.number("rival.meteor_slam_m", 9.0)
				_show_ring(at)
		"aim":
			var k2 := clampf(t / aim_s, 0.0, 1.0)
			if k2 < Tuning.number("rival.meteor_lock_k", 0.7):
				var at2 := pl.global_position
				at2.y = _floor_y(at2, pl.global_position.y - 1.0)
				_leap["at"] = (_leap["at"] as Vector3).lerp(at2, 1.0 - exp(-8.0 * dt))
				_show_ring(_leap["at"])
			_ring_step(k2 * 0.6)
			var over := (_leap["at"] as Vector3) + Vector3.UP * h
			var hp := ragdoll.home.origin.lerp(over, 1.0 - exp(-3.0 * dt))
			var face := (_leap["at"] as Vector3) - hp
			ragdoll.home = Transform3D(Basis(Vector3.UP, atan2(face.x, face.z)) * Basis(Vector3.RIGHT, deg_to_rad(80.0)), hp)
			if k2 >= 1.0:
				_leap["phase"] = "fall"
				_leap["t"] = 0.0
				_leap["top"] = hp
				Sfx.at(self, "tk_push", hp, {"pitch": 0.35, "volume_db": 6.0})
		"fall":
			var top: Vector3 = _leap["top"]
			var at3: Vector3 = _leap["at"]
			var dur := maxf(top.distance_to(at3) / Tuning.number("rival.meteor_speed", 60.0), 0.15)
			var k3 := clampf(t / dur, 0.0, 1.0)
			_ring_step(0.6 + 0.4 * k3)
			var p := top.lerp(at3, k3 * k3)
			ragdoll.home = Transform3D(ragdoll.home.basis, p)
			if k3 >= 1.0:
				_hide_ring()
				_ring_r = 0.0
				ragdoll.home = Transform3D(Basis(Vector3.UP, ragdoll.home.basis.get_euler().y), at3)
				_slam(at3, pl, Tuning.number("rival.meteor_slam_m", 9.0), Tuning.number("rival.meteor_damage", 70.0))
				var sd := get_tree().get_first_node_in_group("street_damage") as StreetDamage
				if sd:
					sd.crater(at3, 3.5, 60.0)
				var sb := get_tree().get_first_node_in_group("sonic_boom") as SonicBoom
				if sb:
					sb.boom(at3 + Vector3.UP * 0.3, Vector3.UP, self, 0.8)
				_leap = {}
				_open(Tuning.number("rival.meteor_open_s", 1.4), "stand_up")


## Is there a wall right ahead? (it stops a dash rather than ghosting through)
## A building right ahead stops a dash; street furniture in the way is
## smashed aside (a super doesn't stop for a bin), and you aren't a wall.
func _blocked(dir: Vector3) -> bool:
	var space := ragdoll.get_world_3d().direct_space_state
	var from := ragdoll.home.origin + Vector3.UP * 1.0
	var q := PhysicsRayQueryParameters3D.create(from, from + dir * 1.2, 1)
	var pl := _player()
	if pl:
		q.exclude = [pl.get_rid()]
	var hit := space.intersect_ray(q)
	if hit.is_empty():
		return false
	var col: Object = hit["collider"]
	if col is PropBody:
		(col as PropBody).smash(hit["position"], 1.2, dir * 8.0, 2)
		return false
	# Only a building stops it (lamp posts, kerbs, parked cars: through them).
	return col is CityBuilding


func _move_home(step: Vector3, face: Vector3) -> void:
	var o := ragdoll.home.origin + step
	var yaw := ragdoll.home.basis.get_euler().y
	if face.length() > 0.1:
		yaw = atan2(face.x, face.z)
	ragdoll.home = Transform3D(Basis(Vector3.UP, yaw), o)
	_vel = step / maxf(get_physics_process_delta_time(), 1e-4)
	_speed = _vel.length()


## Up and onto you: the landing shows as a red ring on the ground.
func _start_leap(pl: Reaper) -> void:
	var from := ragdoll.home.origin
	var to := pl.global_position + Vector3(pl.velocity.x, 0, pl.velocity.z) * 0.25
	var off := to - from
	off.y = 0.0
	# Land a short step short of you (a body on top of yours is no fight).
	if off.length() > 2.0:
		to -= off.normalized() * 1.2
	to.y = _floor_y(to, from.y)
	var dist := Vector2(to.x - from.x, to.z - from.z).length()
	_leap = {"from": from, "to": to, "t": 0.0, "dur": clampf(dist / 24.0, 0.8, 1.8), "h": clampf(dist * 0.35, 4.0, 16.0)}
	_set_mode("leap")
	anim.play("roll", -1.0, "full", 0.1)
	Sfx.at(self, "tk_push", from, {"pitch": 0.6})
	_show_ring(to)


func _leap_step(pl: Reaper, dt: float) -> void:
	_leap["t"] = float(_leap["t"]) + dt
	var k := clampf(float(_leap["t"]) / float(_leap["dur"]), 0.0, 1.0)
	var p := (_leap["from"] as Vector3).lerp(_leap["to"], k) + Vector3.UP * sin(k * PI) * float(_leap["h"])
	var fwd := (_leap["to"] as Vector3) - (_leap["from"] as Vector3)
	ragdoll.home = Transform3D(Basis(Vector3.UP, atan2(fwd.x, fwd.z)), p)
	_ring_step(k)
	if k >= 1.0:
		_leap = {}
		_hide_ring()
		_slam(p, pl)
		_open(Tuning.number("rival.leap_open_s", 0.8), "stand_up")


## Landing: a ring of force. You're hurt and thrown if you're in it (and not
## dodging); people and loose things around are flung (the rival's doing).
func _slam(at: Vector3, pl: Reaper, radius := -1.0, damage := -1.0) -> void:
	if radius <= 0.0:
		radius = Tuning.number("rival.slam_m", 6.0)
	if damage <= 0.0:
		damage = Tuning.number("rival.slam_damage", 60.0)
	var dust := get_tree().get_first_node_in_group("dust") as Dust
	if dust:
		dust.plume(at, 8.0)
	Sfx.at(self, "slam", at)
	Sfx.at(self, "impact_heavy", at, {"pitch": 0.6})
	if pl:
		var d := pl.global_position.distance_to(at)
		if d < radius:
			var k := 1.0 - d / radius
			pl.take_damage(damage * (0.4 + 0.6 * k), at)
			if not pl.dodging():
				var push := (pl.global_position - at).normalized() + Vector3.UP * 0.6
				pl.velocity += push.normalized() * 16.0 * k
				_hitstop(70.0)
		pl.add_shake(clampf(0.3 - d / 60.0, 0.03, 0.3))
	var space := ragdoll.get_world_3d().direct_space_state
	var q := PhysicsShapeQueryParameters3D.new()
	var sp := SphereShape3D.new()
	sp.radius = radius
	q.shape = sp
	q.transform = Transform3D(Basis(), at)
	q.collision_mask = 2 | 4 | 64
	var done := {}
	for h in space.intersect_shape(q, 64):
		var col: Object = h["collider"]
		if col is SegmentBody:
			var r := (col as SegmentBody).ragdoll
			if r == ragdoll or done.has(r):
				continue
			done[r] = true
			var dir := ((col as Node3D).global_position - at).normalized() + Vector3.UP * 0.8
			r.take_hit("torso_upper", 1500.0, false, (col as Node3D).global_position, dir.normalized(), dir.normalized() * 400.0)
		elif col is RigidBody3D and not (col as RigidBody3D).get_parent() is BenchBuilding:
			var rb := col as RigidBody3D
			rb.freeze = false
			rb.apply_central_impulse(((rb.global_position - at).normalized() + Vector3.UP).normalized() * rb.mass * 6.0)
	var lod := get_tree().get_first_node_in_group("physics_lod") as PhysicsLod
	if lod:
		lod.wake_sphere(at, radius)


# --- Flight: it follows you into the air ------------------------------------

## Fly when you do, or when you're well above it (a roof).
func _wants_air(pl: Reaper) -> bool:
	if Tuning.number("rival.fly", 1.0) < 0.5:
		return false
	return pl.flying or pl.global_position.y - ragdoll.home.origin.y > Tuning.number("rival.fly_above_m", 6.0)


func _take_off() -> void:
	_set_mode("fly")
	_fv = Vector3.UP * 12.0
	_smashed_fly.clear()
	anim.play("roll", 0.5, "full", 0.08)
	Sfx.at(self, "tk_push", ragdoll.home.origin, {"pitch": 0.5, "volume_db": 4.0})
	var dust := get_tree().get_first_node_in_group("dust") as Dust
	if dust:
		dust.plume(ragdoll.home.origin, 4.0)


## Heavy flight: accelerate toward you, carve, ram you when it reaches you.
## Land (with a slam) when you're back on the ground.
func _fly_step(pl: Reaper, dt: float) -> void:
	_air_cd = maxf(0.0, _air_cd - dt)
	var me := ragdoll.home.origin
	var target := pl.global_position + Vector3.UP * 0.8
	if _air_cd > 0.0:
		target += (me - target).normalized() * 9.0 + Vector3.UP * 3.0  # wheel away, come round again
	var want := (target - me).normalized() * Tuning.number("rival.fly_speed", 40.0)
	_fv = _fv.move_toward(want, Tuning.number("rival.fly_accel", 45.0) * dt)
	var step := _fv * dt
	# Through buildings, not round them.
	var space := ragdoll.get_world_3d().direct_space_state
	var q := PhysicsRayQueryParameters3D.create(me + Vector3.UP, me + Vector3.UP + step + _fv.normalized() * 1.5, 1)
	var hit := space.intersect_ray(q)
	if not hit.is_empty() and hit["collider"] is CityBuilding:
		var cb := hit["collider"] as CityBuilding
		if not _smashed_fly.has(cb.get_instance_id()):
			_smashed_fly[cb.get_instance_id()] = true
			cb.damage(hit["position"], 3.0, _fv * 0.4)
			Sfx.at(self, "impact_heavy", hit["position"])
	elif not hit.is_empty() and float(hit["normal"].y) > 0.6 and _fv.y < 0.0:
		_fv.y = 0.0  # skims the ground or a roof rather than sinking into it
		step.y = maxf(step.y, 0.0)
	# The body leans into the flight: up to `fly_pitch_deg` at full speed.
	var flat := Vector3(_fv.x, 0, _fv.z)
	var yaw := atan2(flat.x, flat.z) if flat.length() > 0.5 else ragdoll.home.basis.get_euler().y
	var pitch := deg_to_rad(Tuning.number("rival.fly_pitch_deg", 70.0)) * clampf(_fv.length() / Tuning.number("rival.fly_speed", 40.0), 0.0, 1.0)
	var b := Basis(Vector3.UP, yaw) * Basis(Vector3.RIGHT, pitch)
	ragdoll.home = Transform3D(b, me + step)
	_vel = Vector3.ZERO
	_glow_want = 3.0
	# Reaching you: a ram (dodge it).
	var to := pl.global_position + Vector3.UP - (me + Vector3.UP)
	if _air_cd <= 0.0 and to.length() < Tuning.number("rival.fly_hit_m", 2.4):
		_air_cd = Tuning.number("rival.fly_hit_cd_s", 1.4)
		if pl.dodging():
			pl.take_damage(40.0, me)
		else:
			pl.take_damage(Tuning.number("rival.fly_damage", 35.0), me)
			pl.velocity += _fv * 0.6 + Vector3.UP * 4.0
			pl.add_shake(0.22)
			_hitstop(80.0)
			Sfx.at(self, "punch_hit", pl.global_position + Vector3.UP, {"pitch": 0.6, "volume_db": 4.0})
	if not _wants_air(pl) and _mode_t > 0.6:
		# You're down: it comes down on you.
		_set_mode("stalk")
		ragdoll.home = Transform3D(Basis(Vector3.UP, yaw), ragdoll.home.origin)
		_start_leap(pl)


## Floor height under `p` (street, roof), else `fallback`.
func _floor_y(p: Vector3, fallback: float) -> float:
	var space := ragdoll.get_world_3d().direct_space_state
	var q := PhysicsRayQueryParameters3D.create(p + Vector3.UP * 3.0, p + Vector3.DOWN * 60.0, 1)
	var hit := space.intersect_ray(q)
	return float((hit["position"] as Vector3).y) if not hit.is_empty() else fallback


# --- Car throw: fetch it, lift it overhead (the tell), hurl it ---------------

func _nearest_car(reach: float) -> RigidBody3D:
	var me := ragdoll.home.origin
	var best: RigidBody3D = null
	var bd := reach
	for n in get_tree().get_nodes_in_group("cars"):
		var c := n as RigidBody3D
		if c == null or c.is_in_group("helicopters") or c.is_queued_for_deletion():
			continue
		var d := c.global_position.distance_to(me)
		if d < bd and _reachable(c):
			bd = d
			best = c
	return best


## No building between it and the car (cars parked in the yards behind a
## terrace are out of reach: it walked at the wall and stuck there).
func _reachable(c: RigidBody3D) -> bool:
	var from := ragdoll.home.origin + Vector3.UP * 1.2
	var q := PhysicsRayQueryParameters3D.create(from, c.global_position + Vector3.UP * 0.8, 1)
	var own: Array[RID] = [c.get_rid()]
	for b: RigidBody3D in ragdoll.bodies.values():
		own.append(b.get_rid())
	q.exclude = own
	var hit := ragdoll.get_world_3d().direct_space_state.intersect_ray(q)
	return hit.is_empty() or not (hit["collider"] is CityBuilding)


func _fetch_step(pl: Reaper, dt: float) -> void:
	if not is_instance_valid(_car):
		_to_stalk()
		return
	var to := _car.global_position - ragdoll.home.origin
	to.y = 0.0
	if to.length() > 2.8 and _mode_t < 2.5:
		_walk(to.normalized(), _run_speed * 1.4, dt)
		return
	# Hands on it: it's a loose body from now on (traffic lets go of it).
	_car.freeze = false
	_car.sleeping = false
	_set_mode("lift")
	anim.play("pick_up", 0.5, "full", 0.08)
	Sfx.at(self, "car_hit", _car.global_position, {"pitch": 0.6})
	Sfx.at(self, "rumble", _car.global_position, {"pitch": 1.1})


func _lift_step(pl: Reaper, dt: float) -> void:
	if not is_instance_valid(_car):
		_to_stalk()
		return
	var to := _flat_to(pl)
	_walk(Vector3.ZERO, 0.0, dt, to)
	var t_len := Tuning.number("rival.lift_s", 0.8)
	# Up over its head, held there (steered by velocity: a real body).
	var k := clampf(_mode_t / (t_len * 0.6), 0.0, 1.0)
	var hold := ragdoll.home.origin + Vector3.UP * lerpf(1.0, 3.6, k) + ragdoll.home.basis.z * 0.3
	_car.linear_velocity = (hold - _car.global_position) * 14.0
	_car.angular_velocity *= 0.6
	_glow_want = lerpf(2.0, 7.0, _mode_t / t_len)
	if _mode_t >= t_len * 0.55 and _mode_t - dt < t_len * 0.55:
		anim.play("throw", 0.7, "full", 0.08)
	if _mode_t < t_len:
		return
	# Hurl it: at you, leading you a little. Step aside.
	var aim := pl.global_position + Vector3.UP * 1.0 + pl.velocity * 0.25
	var from := _car.global_position
	var flight := clampf(from.distance_to(aim) / 32.0, 0.35, 1.4)
	var v := (aim - from) / flight
	v.y += 0.5 * 9.81 * flight
	_car.linear_velocity = v
	_car.angular_velocity = Vector3(_rng.randf_range(-2, 2), _rng.randf_range(-2, 2), _rng.randf_range(-2, 2))
	_thrown.append([_car, _t + flight + 1.0, false])
	Sfx.at(self, "throw", from, {"pitch": 0.6, "volume_db": 4.0})
	_car = null
	_to_stalk(0.5)


func _drop_car() -> void:
	if is_instance_valid(_car) and not _car.freeze:
		_car.linear_velocity = Vector3.ZERO
	_car = null


## A thrown thing that reaches you hurts (once), unless you dodge it.
func _track_thrown() -> void:
	var pl := _player()
	var kept: Array = []
	for e: Array in _thrown:
		var bv: Variant = e[0]
		if not is_instance_valid(bv) or _t > float(e[1]):
			continue
		var b := bv as RigidBody3D
		if pl and not e[2] and b.global_position.distance_to(pl.global_position + Vector3.UP) < 2.6:
			e[2] = true
			pl.take_damage(Tuning.number("rival.throw_damage", 70.0), b.global_position)
			if not pl.dodging():
				pl.velocity += b.linear_velocity * 0.4
				pl.add_shake(0.25)
				_hitstop(60.0)
		kept.append(e)
	_thrown = kept


# --- The grab: charge, catch, drive you through buildings ------------------

func _charge_step(pl: Reaper, dt: float) -> void:
	var to := _flat_to(pl)
	# It steers after you, but only so fast: a late sidestep beats it.
	var want := to.normalized() if to.length() > 0.5 else _dir
	var ang := _dir.signed_angle_to(want, Vector3.UP)
	var turn := Tuning.number("rival.charge_turn", 1.4) * dt
	_dir = _dir.rotated(Vector3.UP, clampf(ang, -turn, turn))
	var spd := Tuning.number("rival.charge_speed", 22.0)
	_move_home(_dir * spd * dt, _dir)
	_glow_want = 6.0
	if _mode_t > 0.15 and int(_mode_t * 60.0) % 12 == 0:
		Sfx.at(self, "rumble", ragdoll.home.origin, {"pitch": 1.4, "volume_db": -8.0})
	var d3 := pl.global_position - ragdoll.home.origin
	if not _slipped and d3.length() < Tuning.number("rival.grab_m", 1.8) and absf(d3.y) < 1.8 and not pl.carried:
		if pl.dodging():
			_slipped = true
			pl.take_damage(60.0, ragdoll.home.origin)  # slipped it: the near miss
		else:
			_catch(pl)
			return
	var passed := to.dot(_dir) < -2.0
	if passed or _mode_t > Tuning.number("rival.charge_max_s", 1.3) or _blocked(_dir):
		_grab_ready_at = _t + Tuning.number("rival.grab_cd_s", 9.0)
		_open(Tuning.number("rival.grab_open_s", 1.6), "zombie_stumble")


func _catch(pl: Reaper) -> void:
	_grab_ready_at = _t + Tuning.number("rival.grab_cd_s", 9.0)
	# Where to: on the way it was charging, bent toward the nearest building
	# in a cone ahead (it wants walls).
	var me := ragdoll.home.origin
	var dir := _dir
	var bd := Tuning.number("rival.carry_seek_m", 45.0)
	for n in get_tree().get_nodes_in_group("city_buildings"):
		var b := n as Node3D
		if b == null or b.is_queued_for_deletion():
			continue
		var off := b.global_position - me
		off.y = 0.0
		var dist := off.length()
		if dist < bd and dist > 3.0 and off.normalized().dot(_dir) > 0.82:
			bd = dist
			dir = off.normalized()
	_carry = {"dir": dir, "t": 0.0, "dist": 0.0, "hits": 0, "slow": 0.0}
	_smashed.clear()
	_qte = 0.0
	pl.mash = 0
	pl.carried = true
	pl.set_flying(false)
	# Your view snaps round to its face: it's driving you backward.
	pl.rotation.y = atan2(dir.x, dir.z)
	pl.head.rotation.x = deg_to_rad(-16.0)
	pl.set_disguised(false, "hurt")
	pl.take_damage(Tuning.number("rival.grab_damage", 15.0), me)
	pl.add_shake(0.2)
	_hitstop(70.0)
	Sfx.at(self, "punch_hit", pl.global_position + Vector3.UP, {"pitch": 0.6, "volume_db": 4.0})
	Sfx.at(self, "scream_m", me, {"pitch": 0.5, "volume_db": 4.0})
	anim.play("zombie_walk", 0.5, "upper", 0.08, true)  # arms out, holding you
	_set_mode("carry")


## Driving you through whatever is in the way. Mash E to break the hold.
func _carry_step(pl: Reaper, dt: float) -> void:
	var dir: Vector3 = _carry["dir"]
	_carry["t"] = float(_carry["t"]) + dt
	_carry["slow"] = maxf(0.0, float(_carry["slow"]) - dt)
	var spd := Tuning.number("rival.carry_speed", 20.0) * (0.35 if float(_carry["slow"]) > 0.0 else 1.0)
	var step := dir * spd * dt
	_move_home(step, dir)
	_carry["dist"] = float(_carry["dist"]) + step.length()
	_glow_want = 6.0
	# You, pinned in front of its chest, facing it.
	var hold := ragdoll.home.origin + dir * Tuning.number("rival.carry_ahead_m", 1.15) + Vector3.UP * 0.05
	pl.global_position = hold
	pl.velocity = Vector3.ZERO
	# Breaking free: presses add up, idle hands let it slip back.
	_qte = maxf(0.0, _qte + float(pl.mash) - dt * Tuning.number("rival.qte_decay", 1.5))
	pl.mash = 0
	if _qte >= Tuning.number("rival.qte_presses", 13.0):
		_break_free(pl, dir)
		return
	_carry_smash(pl, hold, dir)
	var done := float(_carry["t"]) > Tuning.number("rival.carry_s", 3.2) \
		or float(_carry["dist"]) > Tuning.number("rival.carry_m", 60.0) \
		or int(_carry["hits"]) >= int(Tuning.number("rival.carry_walls", 3))
	if done:
		# Sometimes it leaps with you and pounds you into the street
		# (a Clash: one prompt to reverse it); otherwise it hurls you on.
		var clash := get_tree().get_first_node_in_group("clash") as Clash
		if clash and not clash.active() and _rng.randf() < Tuning.number("rival.pound_chance", 0.45) and _open_sky(hold):
			_release_player()
			clash.begin_pound(self)
		else:
			_hurl(pl, dir)


## Anything you're driven into: buildings burst open, props and cars too.
## Each wall hurts you and shakes the world.
func _carry_smash(pl: Reaper, at: Vector3, dir: Vector3) -> void:
	var q := PhysicsShapeQueryParameters3D.new()
	var sph := SphereShape3D.new()
	sph.radius = 1.3
	q.shape = sph
	q.transform = Transform3D(Basis(), at + Vector3.UP * 0.9 + dir * 0.9)
	q.collision_mask = 1 | 4 | 64
	q.exclude = [pl.get_rid()]
	var hit_wall := false
	for h in ragdoll.get_world_3d().direct_space_state.intersect_shape(q, 24):
		var col: Object = h["collider"]
		var key := col.get_instance_id()
		if _t - float(_smashed.get(key, -9.0)) < 0.6:
			continue
		_smashed[key] = _t
		# A building counts (hurts you, shakes the world) once however many
		# of its pieces you go through; the pieces in the way all break.
		if col is CityBuilding:
			var cb := col as CityBuilding
			cb.damage(at + dir * 1.5, Tuning.number("rival.carry_hole_m", 2.6), dir * 10.0)
			hit_wall = _first_time(cb) or hit_wall
			if cb.chunked:
				_smashed[cb.chunked.get_instance_id()] = INF
		elif col is PropBody:
			(col as PropBody).smash(at + dir, 1.4, dir * 8.0, 2)
		elif col is RigidBody3D:
			var rb := col as RigidBody3D
			if rb.is_in_group("cars") or (rb.collision_layer & 1) != 0:
				rb.freeze = false
				rb.sleeping = false
				rb.apply_central_impulse((dir + Vector3.UP * 0.3).normalized() * rb.mass * 9.0)
				var fires := get_tree().get_first_node_in_group("fires") as Fires
				if fires and rb.is_in_group("cars"):
					fires.hurt(rb, 25.0)
				Sfx.at(self, "car_hit", rb.global_position)
	if hit_wall:
		_carry["hits"] = int(_carry["hits"]) + 1
		_carry["slow"] = 0.12
		pl.take_damage(Tuning.number("rival.carry_wall_damage", 28.0), at + dir)
		pl.add_shake(0.35)
		_hitstop(110.0)
		Sfx.at(self, "impact_heavy", at, {"volume_db": 6.0})
		Sfx.at(self, "rumble", at)
		var dust := get_tree().get_first_node_in_group("dust") as Dust
		if dust:
			dust.plume(at + dir, 6.0)
		var lod := get_tree().get_first_node_in_group("physics_lod") as PhysicsLod
		if lod:
			lod.wake_sphere(at, 4.0)


## True the first time this carry meets `building` (its id marked INF).
func _first_time(building: Node) -> bool:
	var k := building.get_instance_id()
	if float(_smashed.get(k, 0.0)) == INF:
		return false
	_smashed[k] = INF
	return true


## You broke its hold: it reels back, open, and you spring clear.
func _break_free(pl: Reaper, dir: Vector3) -> void:
	_release_player()
	pl.velocity = -dir * Tuning.number("rival.escape_push", 12.0) + Vector3.UP * 6.0
	pl.add_shake(0.15)
	_hitstop(90.0)
	Sfx.at(self, "punch_hit", ragdoll.segment_position("torso_upper"), {"pitch": 0.5, "volume_db": 6.0})
	var hud := get_tree().get_first_node_in_group("hud") as Hud
	if hud:
		hud.toast("BROKE FREE", 1.5)
	_stagger(dir, Tuning.number("rival.escape_open_s", 1.8))


## You didn't: it hurls you on along the way you were going.
func _hurl(pl: Reaper, dir: Vector3) -> void:
	_release_player()
	pl.velocity = dir * Tuning.number("rival.hurl_speed", 28.0) + Vector3.UP * 9.0
	pl.take_damage(Tuning.number("rival.hurl_damage", 30.0), ragdoll.home.origin)
	pl.add_shake(0.3)
	_hitstop(80.0)
	anim.play("throw", 0.6, "full", 0.05)
	Sfx.at(self, "throw", ragdoll.segment_position("torso_upper"), {"pitch": 0.5, "volume_db": 6.0})
	_to_stalk(0.8)


## Nothing overhead for a leap (`clash.leap_h` up from `at`)?
func _open_sky(at: Vector3) -> bool:
	var q := PhysicsRayQueryParameters3D.create(at + Vector3.UP * 2.5, at + Vector3.UP * (Tuning.number("clash.leap_h", 14.0) + 2.0), 1)
	return ragdoll.get_world_3d().direct_space_state.intersect_ray(q).is_empty()


## A Clash has it (true) or lets it go (false).
func hold_for_clash(on: bool) -> void:
	_drop_car()
	_hide_ring()
	if on:
		_carry = {}
		_qte = 0.0
		attack = ""
		_set_mode("held")
		_glow_want = 5.0
	elif mode == "held":
		_to_stalk(0.6)
		# Back upright wherever it was left.
		var o := ragdoll.home.origin
		ragdoll.home = Transform3D(Basis(Vector3.UP, ragdoll.home.basis.get_euler().y), o)


## A blow from a Clash: its pool takes it (no open bonus: the move is the
## bonus); a broken rival
## takes it for real, in the head.
func clash_damage(j: float, at: Vector3) -> void:
	if broken:
		Conscience.blame(ragdoll)
		ragdoll.take_hit("head" if ragdoll.bodies.has("head") else "torso_upper", j, true, at, Vector3.DOWN, Vector3.DOWN * 20.0)
		return
	health = maxf(0.0, health - j)
	_immune_until = _t + 1.2
	if health <= 0.0:
		_break()


## Open for `seconds` from now (0 closes it).
func open_for(seconds: float) -> void:
	_open_until = _t + seconds
	if seconds > 0.0 and mode == "stalk":
		_set_mode("open")


func _release_player() -> void:
	if mode == "carry":
		_set_mode("stalk")
		if anim:
			anim.stop_action()  # let go of the held arms
	var pl := _player() if is_inside_tree() else null
	if pl and pl.carried and _carry.size() > 0:
		pl.carried = false
		pl.mash = 0
	_carry = {}
	_qte = 0.0


func _hitstop(ms: float) -> void:
	var hs := get_tree().get_first_node_in_group("hitstop") as HitStop
	if hs:
		hs.kick(ms)


# --- Tells: the glow and the landing ring ----------------------------------

func _glow_step(dt: float) -> void:
	var want := _glow_want
	if is_open():
		want = 0.3 + 0.4 * absf(sin(_t * 18.0))  # flickering: an opening
	_glow.light_energy = lerpf(_glow.light_energy, want, 1.0 - exp(-12.0 * dt))


func _make_ring() -> void:
	var mat := StandardMaterial3D.new()
	mat.shading_mode = BaseMaterial3D.SHADING_MODE_UNSHADED
	mat.transparency = BaseMaterial3D.TRANSPARENCY_ALPHA
	mat.albedo_color = Color(TELL, 0.85)
	mat.cull_mode = BaseMaterial3D.CULL_DISABLED
	var r := Tuning.number("rival.slam_m", 6.0)
	var torus := TorusMesh.new()
	torus.inner_radius = r - 0.22
	torus.outer_radius = r
	torus.rings = 64
	torus.ring_segments = 6
	torus.material = mat
	_ring = MeshInstance3D.new()
	_ring.mesh = torus
	_ring.scale = Vector3(1, 0.15, 1)
	_ring.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
	_ring.top_level = true
	_ring.visible = false
	add_child(_ring)
	var fmat := mat.duplicate() as StandardMaterial3D
	fmat.albedo_color = Color(TELL, 0.12)
	var disc := CylinderMesh.new()
	disc.top_radius = 1.0
	disc.bottom_radius = 1.0
	disc.height = 0.02
	disc.radial_segments = 48
	disc.material = fmat
	_ring_fill = MeshInstance3D.new()
	_ring_fill.mesh = disc
	_ring_fill.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
	_ring_fill.top_level = true
	_ring_fill.visible = false
	add_child(_ring_fill)


func _show_ring(at: Vector3) -> void:
	var p := at + Vector3.UP * 0.06
	_ring.global_position = p
	_ring_fill.global_position = p
	_ring.visible = true
	_ring_fill.visible = true
	_ring_step(0.0)


## The fill grows to the ring as the landing nears.
func _ring_step(k: float) -> void:
	if not _ring.visible:
		return
	var big := _ring_r if _ring_r > 0.0 else Tuning.number("rival.slam_m", 6.0)
	var r := big * maxf(k, 0.02)
	_ring_fill.scale = Vector3(r, 1, r)
	var rs := big / Tuning.number("rival.slam_m", 6.0)
	_ring.scale = Vector3(rs, 0.15, rs)


func _hide_ring() -> void:
	_ring_r = 0.0
	if is_instance_valid(_ring):
		_ring.visible = false
		_ring_fill.visible = false
