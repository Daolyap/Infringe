class_name Clash
extends Node
## Takedowns: quick-time choreography between you and a rival super (owner,
## 2026-12-02: "dynamic and engaging fights: quick time events, flying and
## ground states, slamming, QTE animations, e.g. slamming each other into the
## ground"). Group "clash".
##
## In the air (flying, or it is): strike, then RMB drives it down from
## there, no leap.
##
## Yours, the piledriver: when a rival is OPEN (after a miss, a stagger, a
## broken grab) or BROKEN, get within `clash.reach_m` and press E. Time
## slows and a key flashes up with a closing ring: hit it in time.
##   1  LMB    strike it while you hold it (it reels)
##   2  SPACE  leap: you carry it up `clash.leap_h` m, turning it over
##   3  RMB    at the top, drive it head-first into the street: a crater, a
##             shockwave, a big bite of its health (a broken one dies)
## Miss 1 or 2 and it shrugs you off and throws you; miss 3 and it turns it
## round in the air and slams YOU into the ground.
##
## Its, the pound (`begin_pound`): at the end of its grab it may leap with
## you instead of throwing you. One prompt at the top: RMB to reverse it (you
## drive IT down: the piledriver's ending), or you're slammed into the street.
##
## While a clash runs you're `Reaper.carried` (no movement or powers) and the
## rival is in mode "held"; both are placed here every tick.

signal finished(kind: String, won: bool)

const KEYS := {"LMB": "primary", "RMB": "secondary", "SPACE": "jump", "E": "use"}

var rival: Rival = null
## A finisher's victim (an officer, a soldier, a gang member) and their AI.
var victim: Ragdoll = null
var _victim_ai: Civilian = null
var _wall := false        ## a building close ahead: SPACE drives it through
var kind := ""            ## "piledriver" or "pound" while one runs
var phase := ""           ## grab, prompt, rise, dive, done
var prompt_key := ""      ## the key the HUD shows ("" = none)
var prompt_text := ""
var _step := 0            ## which prompt we're on
var _t0 := 0              ## RealClock ms the phase began
var _window := 0          ## ms allowed for the current prompt
var _was := {}            ## key -> held last tick (edges)
var _from := Vector3.ZERO ## where the move started (ground point)
var _fwd := Vector3.FORWARD
var _apex := 0.0
var _airborne := false    ## started in the air: strike, then straight down
var _you_down := false    ## the slam lands on you (failed / pound)
var _craters: Array[Decal] = []
var _calm_until := 0
var _rng := RandomNumberGenerator.new()


func _ready() -> void:
	add_to_group("clash")
	_rng.seed = 4242


func active() -> bool:
	return rival != null or victim != null


## 0..1 of the current prompt's time left (the HUD's closing ring).
func prompt_left() -> float:
	if prompt_key == "" or _window <= 0:
		return 0.0
	return clampf(1.0 - float(RealClock.ms() - _t0) / float(_window), 0.0, 1.0)


## The rival you could take down now, or null.
func target(pl: Reaper) -> Rival:
	if active() or pl == null or pl.carried or pl.down:
		return null
	var rd := get_tree().get_first_node_in_group("rival_director") as RivalDirector
	if rd == null or not is_instance_valid(rd.active):
		return null
	var r := rd.active
	if not is_instance_valid(r.ragdoll) or not r.ragdoll.is_alive() or not r.ragdoll.kinematic:
		return null
	if not (r.is_open() or r.broken) or r.mode in ["carry", "held"]:
		return null
	var to := r.ragdoll.home.origin - pl.global_position
	if absf(to.y) > (4.0 if pl.flying or r.mode == "fly" else 2.5):
		return null
	to.y = 0.0
	if to.length() > Tuning.number("clash.reach_m", 4.0):
		return null
	var fwd := -pl.global_basis.z
	fwd.y = 0.0
	if to.length() > 0.8 and fwd.normalized().dot(to.normalized()) < 0.35:
		return null
	return r


func _physics_process(dt: float) -> void:
	var pl := get_tree().get_first_node_in_group("player") as Reaper
	if pl == null:
		return
	var raw := pl.raw_intent
	if pl.carried and not active():
		_calm_until = RealClock.ms() + 700  # mashing E out of its grab mustn't start a takedown
	if not active():
		var r := target(pl)
		if _pressed("E", raw) and _hands_free(pl) and RealClock.ms() > _calm_until:
			if r:
				begin_piledriver(r)
			else:
				var h := target_human(pl)
				if h:
					begin_finisher(h)
		_edges(raw)
		return
	if victim != null:
		_finisher_step(pl, raw)
		_edges(raw)
		return
	if not is_instance_valid(rival) or not is_instance_valid(rival.ragdoll):
		_end(pl, false)
		_edges(raw)
		return
	_step_phase(pl, raw, dt)
	_edges(raw)


func _hands_free(pl: Reaper) -> bool:
	var st := pl.get_node_or_null("Strength") as Strength
	return st == null or st.held_alive() == null


func _pressed(key: String, raw: Dictionary) -> bool:
	var act: String = KEYS[key]
	return bool(raw.get(act, false)) and not bool(_was.get(act, false))


func _edges(raw: Dictionary) -> void:
	for k: String in KEYS:
		var act: String = KEYS[k]
		_was[act] = bool(raw.get(act, false))


# --- Starting ----------------------------------------------------------------

func begin_piledriver(r: Rival) -> void:
	var pl := get_tree().get_first_node_in_group("player") as Reaper
	if pl == null:
		return
	_start(r, pl, "piledriver")
	r.anim.play("hit_head", 0.5, "upper", 0.05)
	_hitstop(90.0)
	Sfx.at(self, "punch_hit", r.ragdoll.segment_position("torso_upper"), {"pitch": 0.7, "volume_db": 4.0})
	_phase("grab")


## The rival's version: it has you; it leaps and pounds you into the street.
func begin_pound(r: Rival) -> void:
	var pl := get_tree().get_first_node_in_group("player") as Reaper
	if pl == null or active():
		return
	_start(r, pl, "pound")
	_you_down = true
	# It holds you: the move starts from where it stands, facing you.
	_from = Vector3(r.ragdoll.home.origin.x, _ground_y(r.ragdoll.home.origin + Vector3.UP), r.ragdoll.home.origin.z)
	var to := pl.global_position - r.ragdoll.home.origin
	to.y = 0.0
	if to.length() > 0.1:
		_fwd = to.normalized()
	Sfx.at(self, "scream_m", r.ragdoll.home.origin, {"pitch": 0.45, "volume_db": 6.0})
	_phase("rise")


func _start(r: Rival, pl: Reaper, what: String) -> void:
	rival = r
	kind = what
	_step = 0
	_you_down = false
	r.hold_for_clash(true)
	pl.carried = true
	pl.mash = 0
	pl.set_flying(false)
	pl.set_disguised(false, "hurt")
	_from = Vector3(pl.global_position.x, _ground_y(pl.global_position), pl.global_position.z)
	var to := r.ragdoll.home.origin - pl.global_position
	to.y = 0.0
	_fwd = to.normalized() if to.length() > 0.1 else -pl.global_basis.z
	_fwd.y = 0.0
	_fwd = _fwd.normalized()
	_apex = Tuning.number("clash.leap_h", 14.0)
	# Already up there (flying, mid-leap): no leap, straight down from here.
	_airborne = pl.global_position.y - _from.y > 4.0
	if _airborne:
		_apex = pl.global_position.y - _from.y


func _phase(p: String) -> void:
	phase = p
	_t0 = RealClock.ms()
	prompt_key = ""
	prompt_text = ""


func _ask(key: String, text: String) -> void:
	phase = "prompt"
	prompt_key = key
	prompt_text = text
	_t0 = RealClock.ms()
	_window = int(Tuning.number("clash.window_ms", 1100.0))
	var hs := get_tree().get_first_node_in_group("hitstop") as HitStop
	if hs:
		hs.slow(Tuning.number("clash.slow", 0.3), _window)


# --- Running -------------------------------------------------------------------

func _step_phase(pl: Reaper, raw: Dictionary, _dt: float) -> void:
	var ms := RealClock.ms() - _t0
	match phase:
		"grab":
			_place(pl, _apex if _airborne else 0.0, 0.0)
			if ms > 220:
				_ask("LMB", "STRIKE")
		"prompt":
			_place(pl, _height_now(), _flip_now())
			var wrong := false
			for k: String in KEYS:
				if k != prompt_key and _pressed(k, raw):
					wrong = true
			if _pressed(prompt_key, raw):
				_success(pl)
			elif wrong or ms > _window:
				_fail(pl)
		"rise":
			var k := clampf(float(ms) / Tuning.number("clash.rise_ms", 650.0), 0.0, 1.0)
			var e := 1.0 - (1.0 - k) * (1.0 - k)
			_place(pl, _apex * e, e * PI)
			if k >= 1.0:
				if kind == "pound" and _step == 0:
					_step = 9
					_ask("RMB", "REVERSE IT")
				elif kind == "piledriver" and _step == 2:
					_ask("RMB", "DRIVE IT DOWN")
				else:
					_phase("dive")
		"drive":
			_drive_step(pl, _dt, ms)
		"dive":
			var k2 := clampf(float(ms) / Tuning.number("clash.dive_ms", 220.0), 0.0, 1.0)
			_place(pl, _apex * (1.0 - k2 * k2), PI)
			if k2 >= 1.0:
				_impact(pl)


func _success(pl: Reaper) -> void:
	_release_slow()
	match _step:
		0:
			# The strike: it reels in your grip.
			_step = 1
			rival.anim.play("hit_head", 0.45, "upper", 0.04)
			rival.clash_damage(Tuning.number("clash.strike_j", 2500.0), rival.ragdoll.segment_position("head"))
			_hitstop(70.0)
			pl.add_shake(0.12)
			Sfx.at(self, "punch_hit", rival.ragdoll.segment_position("head"), {"pitch": 0.6, "volume_db": 6.0})
			if _airborne:
				_step = 2
				_ask("RMB", "DRIVE IT DOWN")
			else:
				_wall = _wall_ahead(pl)
				_ask("SPACE", "THROUGH THE WALL" if _wall else "LEAP")
		1:
			_step = 2
			Sfx.at(self, "punch_whiff", pl.global_position, {"pitch": 0.5, "volume_db": 4.0})
			if _wall:
				_step = 5
				_phase("drive")
			else:
				_phase("rise")
		2:
			_step = 3
			_phase("dive")
		9:
			# You turn the pound round: now it's going down.
			_you_down = false
			_step = 3
			_toast("REVERSED")
			Sfx.at(self, "punch_hit", rival.ragdoll.segment_position("torso_upper"), {"pitch": 0.5, "volume_db": 6.0})
			_phase("dive")


func _fail(pl: Reaper) -> void:
	_release_slow()
	if _step >= 2:
		# In the air: it turns it round and the slam lands on you.
		_you_down = true
		_toast("REVERSED ON YOU")
		_phase("dive")
		return
	# On the ground: it shrugs you off and throws you.
	var away := -_fwd
	var r := rival
	_end(pl, false)
	pl.velocity = away * Tuning.number("clash.shrug_speed", 16.0) + Vector3.UP * 6.0
	pl.take_damage(Tuning.number("clash.shrug_damage", 18.0), r.ragdoll.home.origin)
	pl.add_shake(0.25)
	r.anim.play("throw", 0.6, "full", 0.05)
	Sfx.at(self, "throw", r.ragdoll.segment_position("torso_upper"), {"pitch": 0.5, "volume_db": 4.0})
	_toast("IT SHRUGGED YOU OFF")


## Both of you: you at the start point raised by `h`; it held at arm's
## length in front of your chest, turned `flip` over (head down at PI). In
## a pound it's the other way round: it holds you.
func _place(pl: Reaper, h: float, flip: float) -> void:
	var base := _from + Vector3.UP * h
	var yaw := atan2(_fwd.x, _fwd.z)
	var right := _fwd.cross(Vector3.UP).normalized()
	var held := base + _fwd * 1.3
	if _you_down:
		# It holds you over its head on the way up.
		rival.ragdoll.home = Transform3D(Basis(Vector3.UP, yaw), base)
		pl.global_position = base + Vector3.UP * (1.2 + 0.6 * flip / PI) + _fwd * 0.6
		pl.rotation.y = yaw
		pl.head.rotation.x = deg_to_rad(-50.0 * flip / PI)
	else:
		# Turned over about its own middle (~1 m up) so the head comes down.
		var b := Basis(right, flip) * Basis(Vector3.UP, yaw + PI)
		var mid := Vector3.UP * 1.0
		rival.ragdoll.home = Transform3D(b, held + mid - b * mid)
		pl.global_position = base
		pl.rotation.y = yaw + PI  # the view looks along -z: face the rival
		pl.head.rotation.x = deg_to_rad(-10.0 - 25.0 * flip / PI)
	pl.velocity = Vector3.ZERO


func _height_now() -> float:
	return _apex if _step >= 2 or _airborne else 0.0


func _flip_now() -> float:
	return PI if _step >= 2 else 0.0


## Down into the street: whoever is underneath takes it.
func _impact(pl: Reaper) -> void:
	var at := _from + _fwd * (0.6 if _you_down else 1.3)
	var st := pl.get_node_or_null("Strength") as Strength
	if st:
		st.shockwave(at, Tuning.number("clash.shock_speed", 45.0), 1.2, rival.ragdoll)
	var dust := get_tree().get_first_node_in_group("dust") as Dust
	if dust:
		dust.plume(at, 9.0)
	_crater(at)
	var vx := get_tree().get_first_node_in_group("voxels") as Voxels
	if vx:
		vx.burst(at, Vector3(1.6, 0.1, 1.6), Color(0.07, 0.07, 0.08), 150, Vector3.UP * 14.0, 0.2)
	pl.add_shake(0.6)
	_hitstop(170.0)
	Sfx.at(self, "impact_heavy", at, {"volume_db": 8.0, "pitch": 0.7})
	Sfx.at(self, "rumble", at, {"volume_db": 4.0})
	var r := rival
	var you := _you_down
	_end(pl, not you)
	if you:
		pl.take_damage(Tuning.number("clash.slammed_damage", 35.0), at + Vector3.UP)
		pl.global_position = at + Vector3.UP * 0.3
		r.ragdoll.home = Transform3D(Basis(Vector3.UP, atan2(-_fwd.x, -_fwd.z)), at - _fwd * 1.6)
		_toast("SLAMMED")
	else:
		r.clash_damage(Tuning.number("clash.slam_j", 30000.0), at)
		if is_instance_valid(r.ragdoll) and r.ragdoll.is_alive():
			r.ragdoll.home = Transform3D(Basis(Vector3.UP, atan2(_fwd.x, _fwd.z)), at)
			r.ragdoll.go_physical()
			r.ragdoll.knock_out(Tuning.number("clash.down_s", 2.5))
			# It bounces in the crater.
			for seg: String in ["torso_upper", "pelvis"]:
				if r.ragdoll.bodies.has(seg):
					var sb := r.ragdoll.bodies[seg] as RigidBody3D
					r.ragdoll._pending_impulses.append([sb, (Vector3.UP * 3.0 - _fwd * 1.5) * sb.mass, Vector3.ZERO])
		pl.global_position = _from - _fwd * 0.6 + Vector3.UP * 0.3
		pl.velocity = Vector3.UP * 5.0 - _fwd * 3.0
		_toast("PILEDRIVER")


func _end(pl: Reaper, won: bool) -> void:
	_release_slow()
	var k := kind
	if is_instance_valid(rival):
		rival.hold_for_clash(false)
		if not won:
			rival.open_for(0.0)
		else:
			rival.open_for(Tuning.number("clash.after_open_s", 2.5))
	rival = null
	kind = ""
	_phase("")
	if pl:
		pl.carried = false
		pl.mash = 0
	finished.emit(k, won)


func _release_slow() -> void:
	var hs := get_tree().get_first_node_in_group("hitstop") as HitStop
	if hs:
		hs.slow(1.0, 0)


func _hitstop(ms: float) -> void:
	var hs := get_tree().get_first_node_in_group("hitstop") as HitStop
	if hs:
		hs.kick(ms)


func _toast(t: String) -> void:
	var hud := get_tree().get_first_node_in_group("hud") as Hud
	if hud:
		hud.toast(t, 1.4)


func _ground_y(p: Vector3) -> float:
	var space := get_viewport().world_3d.direct_space_state if get_viewport() else null
	if space == null:
		return p.y
	var q := PhysicsRayQueryParameters3D.create(p + Vector3.UP * 0.5, p + Vector3.DOWN * 30.0, 1)
	var h := space.intersect_ray(q)
	return float((h["position"] as Vector3).y) if h else p.y - 0.9


## A crater: a dark cracked ring pressed into whatever it hit (pooled).
func _crater(at: Vector3) -> void:
	var d: Decal
	if _craters.size() >= int(Tuning.number("clash.max_craters", 8)):
		d = _craters.pop_front()
	else:
		d = Decal.new()
		d.size = Vector3(7.0, 3.0, 7.0)
		d.texture_albedo = _crater_tex()
		d.cull_mask = 1
		add_child(d)
	d.global_position = at
	d.rotation.y = _rng.randf() * TAU
	_craters.append(d)


static var _tex: ImageTexture


static func _crater_tex() -> Texture2D:
	if _tex:
		return _tex
	var n := 128
	var img := Image.create(n, n, false, Image.FORMAT_RGBA8)
	var rng := RandomNumberGenerator.new()
	rng.seed = 77
	var cracks: Array[float] = []
	for i in 9:
		cracks.append(rng.randf() * TAU)
	for y in n:
		for x in n:
			var v := Vector2(x - n * 0.5, y - n * 0.5) / (n * 0.5)
			var r := v.length()
			var a := 0.0
			if r < 0.55:
				a = 0.85 - r * 0.6  # the scorched, compressed bowl
			var ang := atan2(v.y, v.x)
			for c in cracks:
				var dd := absf(wrapf(ang - c, -PI, PI))
				if dd < 0.035 * (1.2 - r) and r < 0.98:
					a = maxf(a, 0.9 * (1.0 - r * 0.7))
			img.set_pixel(x, y, Color(0.05, 0.045, 0.04, clampf(a, 0.0, 1.0)))
	_tex = ImageTexture.create_from_image(img)
	return _tex


func clear() -> void:
	for d in _craters:
		if is_instance_valid(d):
			d.queue_free()
	_craters.clear()



# --- Through a wall ---------------------------------------------------------

## A building within `clash.wall_m` the way you're facing it?
func _wall_ahead(pl: Reaper) -> bool:
	# Waist height and over a door (a shop door's gap lets one ray through).
	for y: float in [1.2, 2.8]:
		if _wall_ray(pl, rival.ragdoll.home.origin + Vector3.UP * y):
			return true
	return false


func _wall_ray(pl: Reaper, from: Vector3) -> bool:
	var space := pl.get_world_3d().direct_space_state
	var q := PhysicsRayQueryParameters3D.create(from, from + _fwd * Tuning.number("clash.wall_m", 9.0), 1)
	var ex: Array[RID] = [pl.get_rid()]
	for b: RigidBody3D in rival.ragdoll.bodies.values():
		ex.append(b.get_rid())
	# Past lamps, bins and signs on the way: is there a building behind them?
	for i in 6:
		q.exclude = ex
		var h := space.intersect_ray(q)
		if h.is_empty():
			return false
		var col: Object = h["collider"]
		if col is CityBuilding or (col is Node and (col as Node).get_parent() is ChunkedBuilding):
			return true
		ex.append(h["rid"])
	return false


## Charging it backwards into the building: the first wall it meets breaks
## round it; it drops in the rubble.
func _drive_step(pl: Reaper, dt: float, ms: int) -> void:
	_from += _fwd * Tuning.number("clash.drive_speed", 16.0) * dt
	_place(pl, 0.0, 0.0)
	var at := rival.ragdoll.home.origin + Vector3.UP * 1.1 + _fwd * 0.6
	var q := PhysicsShapeQueryParameters3D.new()
	var sph := SphereShape3D.new()
	sph.radius = 0.9
	q.shape = sph
	q.transform = Transform3D(Basis(), at)
	q.collision_mask = 1
	q.exclude = [pl.get_rid()]
	var hit: Object = null
	for h in pl.get_world_3d().direct_space_state.intersect_shape(q, 16):
		var col: Object = h["collider"]
		if col is CityBuilding or (col is Node and (col as Node).get_parent() is ChunkedBuilding):
			hit = col
			break
	if hit == null and ms < 900:
		return
	if hit is CityBuilding:
		(hit as CityBuilding).damage(at + _fwd, Tuning.number("clash.wall_hole_m", 3.0), _fwd * 14.0)
	elif hit is Node and (hit as Node).get_parent() is ChunkedBuilding:
		((hit as Node).get_parent() as ChunkedBuilding).smash_at(at + _fwd, 3.0, _fwd * 14.0)
	var dust := get_tree().get_first_node_in_group("dust") as Dust
	if dust:
		dust.plume(at, 7.0)
	pl.add_shake(0.5)
	_hitstop(160.0)
	Sfx.at(self, "impact_heavy", at, {"volume_db": 8.0, "pitch": 0.75})
	Sfx.at(self, "rumble", at, {"volume_db": 4.0})
	var lod := get_tree().get_first_node_in_group("physics_lod") as PhysicsLod
	if lod:
		lod.wake_sphere(at, 5.0)
	var r := rival
	_end(pl, true)
	r.clash_damage(Tuning.number("clash.slam_j", 28000.0) * (0.85 if hit else 0.3), at)
	if is_instance_valid(r.ragdoll) and r.ragdoll.is_alive():
		r.ragdoll.go_physical()
		r.ragdoll.knock_out(Tuning.number("clash.down_s", 2.5))
		for seg: String in ["torso_upper", "pelvis"]:
			if r.ragdoll.bodies.has(seg):
				var sb := r.ragdoll.bodies[seg] as RigidBody3D
				r.ragdoll._pending_impulses.append([sb, (_fwd * 6.0 + Vector3.UP) * sb.mass, Vector3.ZERO])
	pl.velocity = -_fwd * 3.0
	_toast("THROUGH THE WALL" if hit else "SHOVED")


# --- Finishers on people ----------------------------------------------------

## An armed human (police, army, gang) in arm's reach in front of you.
func target_human(pl: Reaper) -> Ragdoll:
	if active() or pl == null or pl.carried or pl.down:
		return null
	var fwd := -pl.global_basis.z
	fwd.y = 0.0
	fwd = fwd.normalized()
	var best: Ragdoll = null
	var bd := Tuning.number("clash.finisher_m", 2.4)
	for n in get_tree().get_nodes_in_group("police"):
		var p := n as Police
		if p == null or not is_instance_valid(p.ragdoll):
			continue
		var r := p.ragdoll
		if not r.is_alive() or r.dying or not r.kinematic:
			continue
		var to := r.home.origin - pl.global_position
		if absf(to.y) > 1.5:
			continue
		to.y = 0.0
		var d := to.length()
		if d < bd and (d < 0.6 or fwd.dot(to / d) > 0.5):
			bd = d
			best = r
	return best


func begin_finisher(r: Ragdoll) -> void:
	var pl := get_tree().get_first_node_in_group("player") as Reaper
	if pl == null or active():
		return
	victim = r
	kind = "finisher"
	_step = 0
	_victim_ai = null
	for c in r.get_children():
		if c is Civilian:
			_victim_ai = c
	if _victim_ai:
		_victim_ai.set_physics_process(false)  # it stops fighting; we place it
	pl.carried = true
	pl.mash = 0
	pl.set_flying(false)
	pl.set_disguised(false, "hurt")
	_from = Vector3(pl.global_position.x, _ground_y(pl.global_position), pl.global_position.z)
	var to := r.home.origin - pl.global_position
	to.y = 0.0
	_fwd = to.normalized() if to.length() > 0.1 else -pl.global_basis.z
	_fwd = Vector3(_fwd.x, 0, _fwd.z).normalized()
	Voices.scream(r)
	_hitstop(60.0)
	_phase("grab")


func _finisher_step(pl: Reaper, raw: Dictionary) -> void:
	if not is_instance_valid(victim) or not victim.is_alive():
		_end_finisher(pl)
		return
	var ms := RealClock.ms() - _t0
	match phase:
		"grab":
			_place_victim(pl, 0.0, 0.0)
			if ms > 180:
				_ask("LMB", "SLAM")
				_window = int(Tuning.number("clash.finisher_window_ms", 900.0))
		"prompt":
			_place_victim(pl, 0.0, 0.0)
			var wrong := false
			for k: String in KEYS:
				if k != prompt_key and _pressed(k, raw):
					wrong = true
			if _pressed(prompt_key, raw):
				_release_slow()
				_phase("rise")
			elif wrong or ms > _window:
				# They twist free and shove you off.
				_release_slow()
				var r := victim
				_end_finisher(pl)
				pl.take_damage(Tuning.number("clash.finisher_fail_damage", 6.0), r.home.origin)
				pl.velocity = -_fwd * 6.0
				if _victim_ai is Police:
					(_victim_ai as Police).provoke()
				_toast("THEY TWISTED FREE")
		"rise":
			var k := clampf(float(ms) / 260.0, 0.0, 1.0)
			_place_victim(pl, k, k * PI)
			if k >= 1.0:
				_phase("dive")
		"dive":
			var k2 := clampf(float(ms) / 120.0, 0.0, 1.0)
			_place_victim(pl, 1.0 - k2, PI)
			if k2 >= 1.0:
				_finish(pl)


## Held at arm's length, lifted over your head (k 0..1), turned over (flip).
func _place_victim(pl: Reaper, k: float, flip: float) -> void:
	var yaw := atan2(_fwd.x, _fwd.z)
	var right := _fwd.cross(Vector3.UP).normalized()
	var b := Basis(right, flip) * Basis(Vector3.UP, yaw + PI)
	var held := _from + _fwd * lerpf(0.9, 0.5, k) + Vector3.UP * (k * 1.9)
	var mid := Vector3.UP * 1.0
	victim.home = Transform3D(b, held + mid - b * mid)
	pl.global_position = _from
	pl.velocity = Vector3.ZERO
	pl.rotation.y = yaw + PI
	pl.head.rotation.x = deg_to_rad(-8.0 + 30.0 * k)


## Head-first into the street.
func _finish(pl: Reaper) -> void:
	var r := victim
	var at := r.home.origin
	at.y = _from.y
	_end_finisher(pl)
	Conscience.blame(r)
	r.go_physical()
	r.knock_out(3.0)
	if r.bodies.has("head"):
		r.take_hit("head", Tuning.number("clash.finisher_j", 9000.0), true, r.segment_position("head"), Vector3.DOWN, Vector3.DOWN * 25.0)
	r.take_hit("torso_upper", 2500.0, true, r.segment_position("torso_upper"), Vector3.DOWN, Vector3.DOWN * 10.0)
	var dust := get_tree().get_first_node_in_group("dust") as Dust
	if dust:
		dust.plume(at, 3.0)
	var vx := get_tree().get_first_node_in_group("voxels") as Voxels
	if vx:
		vx.burst(at, Vector3(0.6, 0.05, 0.6), Color(0.07, 0.07, 0.08), 40, Vector3.UP * 6.0, 0.12)
	pl.add_shake(0.3)
	_hitstop(120.0)
	Sfx.at(self, "impact_heavy", at, {"volume_db": 4.0})


func _end_finisher(pl: Reaper) -> void:
	_release_slow()
	if is_instance_valid(_victim_ai):
		_victim_ai.set_physics_process(true)
		if is_instance_valid(victim):
			var o := victim.home.origin
			victim.home = Transform3D(Basis(Vector3.UP, victim.home.basis.get_euler().y), Vector3(o.x, _from.y, o.z))
	victim = null
	_victim_ai = null
	kind = ""
	_phase("")
	if pl:
		pl.carried = false
		pl.mash = 0
