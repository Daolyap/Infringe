class_name Reaper
extends CharacterBody3D
## The player: a first-person Reaper. Snappy ground movement (fast accel and
## decel, never floaty), heavier fall than rise, an instant jump on press
## (with a short buffer and coyote time), a charged super leap (hold crouch
## on the ground to charge, press jump to launch) and a ground slam (press
## crouch in the air). Every feel number is in
## data/tuning.json under "player".
##
## Input arrives as an intent each tick, so tests and the smoke run drive the
## same code as a human: set `intent_source` to a Callable returning an Intent
## dictionary, or leave it empty to read the real devices.

signal landed(impact_speed: float)
signal leapt(speed: float)
signal slammed(impact_speed: float)
## Health changed by `amount` (negative: hurt) from `from` (world, the source).
signal hurt(amount: float, from: Vector3)
## Health ran out: the Reaper is down until `revive()`.
signal downed

const EYE_HEIGHT := 1.65
const HEIGHT := 1.85
const RADIUS := 0.35
## A charge below this launches an ordinary jump instead of a leap.
const MIN_LEAP_CHARGE := 0.08
## Jump pressed this long before landing still fires; and for this long
## after walking off a ledge you can still jump (coyote time).
const JUMP_BUFFER_S := 0.1
const COYOTE_S := 0.1

## Optional scripted input: () -> Dictionary with keys move (Vector2, x right,
## y forward), look (Vector2, radians this tick), jump (bool, held),
## sprint (bool), crouch (bool), primary / secondary (bool, held: the powers).
var intent_source: Callable
## This tick's intent, for the powers (children of the Reaper run after it).
var intent: Dictionary = {}
var camera: Camera3D
var head: Node3D

var _jump_was_held := false
var _crouch_was_held := false
var _jump_buffer := 0.0
var _since_floor := 0.0
var _slamming := false
var _fall_speed := 0.0
var _shake := 0.0
var _mouse_delta := Vector2.ZERO
var _leap_charge := 0.0
## Health (M4): tough, not invulnerable. Regenerates after a quiet spell
## ("player.max_health", "regen_delay_s", "regen_per_s").
var max_health := 400.0
var health := 400.0
var down := false
var _regen_wait := 0.0
## Flight (M5, brought forward): double-tap jump to take off; fly where you
## look (Space up, Ctrl down, Shift boost); double-tap jump again or touch
## down to land. At boost speed you ram through people and buildings;
## Ctrl tapped at speed dives into a slam. Numbers: "flight".
var flying := false
signal flight_changed(on: bool)
signal rammed(target: Object, energy: float, at: Vector3)
## Broke the sound barrier (flight.sonic): the boom at `at`.
signal sound_barrier(at: Vector3)
## Supersonic strain 0..1 (`sonic.max_s` above the barrier fills it; at 1
## you drop back under it until it cools below `sonic.relight`).
var sonic_heat := 0.0
var supersonic := false
var _sonic_locked := false
var _last_boom := -99.0
var _last_jump_press := -10.0
var _last_yaw := 0.0
var _clock := 0.0
var _rammed: Dictionary = {}  # target id -> clock when last rammed (no double hits)
## The power on the mouse buttons: "strength" (1) or "telekinesis" (2).
var power := "strength"
## Aboard the ship: walk and look only (no powers, flight, leaps or slams).
var restrained := false
## A menu has the keyboard (the ship's terminal): no movement at all.
var input_locked := false
## Wearing a human form (H): the police lose you and the alert cools while
## you do nothing violent. Any power, flight, a leap or being hurt breaks
## it; an officer close by for long enough sees through it (`suspicion`).
var disguised := false
var suspicion := 0.0
var _disguise_cd := 0.0
signal disguise_changed(on: bool, why: String)
## Dodge (V / Alt): a dash along your move keys (back with none) with a
## moment you can't be hurt in (`dodge.iframe_s`). A heavy blow that lands
## in it slows time for a breath (a near miss you can read). "dodge" tuning.
signal dodged(dir: Vector3)
signal evaded(amount: float, from: Vector3)
var _dodge_t := 0.0
var _dodge_cd := 0.0
var _iframe_until := -1.0
var _dodge_roll := 0.0
## Held by a rival (its grab): you don't move yourself (it places you), you
## can look, and every press of E counts toward breaking free (`mash`).
var carried := false
## This tick's intent before carried/restrained/down filtered it (a Clash
## reads its key prompts here while you're held).
var raw_intent: Dictionary = {}
var mash := 0
var _locked_pw := 0
var _use_was_held := false
const POWERS := ["strength", "telekinesis", "beam", "laser", "frost", "lightning", "fire", "mind", "radiation", "poison"]
## Time bend (TimeBend): the world runs at Engine.time_scale while you keep
## `time_k` of your own speed back (1 = not bending).
var time_k := 1.0


func _ready() -> void:
	add_to_group("player")
	var shape := CollisionShape3D.new()
	var cap := CapsuleShape3D.new()
	cap.radius = RADIUS
	cap.height = HEIGHT
	shape.shape = cap
	shape.position.y = HEIGHT * 0.5
	add_child(shape)
	head = Node3D.new()
	head.name = "Head"
	head.position.y = EYE_HEIGHT
	add_child(head)
	camera = Camera3D.new()
	camera.name = "Eye"
	camera.near = 0.05
	camera.far = 4000.0
	camera.fov = Tuning.number("player.fov", 90.0)
	head.add_child(camera)
	max_health = Tuning.number("player.max_health", 400.0)
	health = max_health
	var strength := Strength.new()
	strength.name = "Strength"
	add_child(strength)
	var tk := Telekinesis.new()
	tk.name = "Telekinesis"
	add_child(tk)
	var beam := AbductBeam.new()
	beam.name = "AbductBeam"
	add_child(beam)
	var laser := HeatVision.new()
	laser.name = "HeatVision"
	add_child(laser)
	var frost := Frost.new()
	frost.name = "Frost"
	add_child(frost)
	var bolt := Lightning.new()
	bolt.name = "Lightning"
	add_child(bolt)
	for pw: Node in [Pyro.new(), MindControl.new(), Radiation.new(), Poison.new(), TimeBend.new()]:
		pw.name = pw.get_script().get_global_name()
		add_child(pw)
	floor_snap_length = 0.4
	floor_max_angle = deg_to_rad(50.0)


func _unhandled_input(event: InputEvent) -> void:
	if event is InputEventMouseMotion and Input.mouse_mode == Input.MOUSE_MODE_CAPTURED:
		_mouse_delta += (event as InputEventMouseMotion).relative
	elif event is InputEventMouseButton and event.pressed and Input.mouse_mode != Input.MOUSE_MODE_CAPTURED \
			and not DebugHook.is_open(self):
		Input.mouse_mode = Input.MOUSE_MODE_CAPTURED


## The current tick's input, from the script or the devices.
func read_intent() -> Dictionary:
	if intent_source.is_valid():
		return intent_source.call()
	var sens := Tuning.number("player.mouse_sensitivity", 0.0022)
	var look := -_mouse_delta * sens
	_mouse_delta = Vector2.ZERO
	var pad := Input.get_vector("look_left", "look_right", "look_down", "look_up")
	look += Vector2(-pad.x, pad.y) * 3.0 * get_physics_process_delta_time()
	var menu_open := DebugHook.is_open(self)
	return {
		"move": Vector2.ZERO if menu_open else Input.get_vector("move_left", "move_right", "move_back", "move_forward"),
		"look": Vector2.ZERO if menu_open else look,
		"jump": not menu_open and Input.is_action_pressed("jump"),
		"sprint": Input.is_action_pressed("sprint"),
		"crouch": not menu_open and Input.is_action_pressed("crouch"),
		"primary": not menu_open and Input.mouse_mode == Input.MOUSE_MODE_CAPTURED and Input.is_action_pressed("primary"),
		"secondary": not menu_open and Input.mouse_mode == Input.MOUSE_MODE_CAPTURED and Input.is_action_pressed("secondary"),
		"use": not menu_open and Input.is_action_pressed("interact"),
		"disguise": not menu_open and Input.is_action_just_pressed("disguise"),
		"dodge": not menu_open and Input.is_action_just_pressed("dodge"),
		"power": _power_pressed(),
		"time": not menu_open and Input.is_action_just_pressed("time_bend"),
	}


func _power_pressed() -> int:
	for i in POWERS.size():
		if Input.is_action_just_pressed("power_%d" % (i + 1)):
			return i + 1
	return 0


## move_and_slide with time bend: your velocity counts `time_k` times over
## while the world crawls.
func _slide() -> void:
	if time_k == 1.0:
		move_and_slide()
		return
	velocity *= time_k
	move_and_slide()
	velocity /= time_k


func _physics_process(dt: float) -> void:
	var it := read_intent()
	raw_intent = it
	if down:
		it = {"look": it.get("look", Vector2.ZERO)}
	if input_locked:
		it = {}
	elif carried:
		var use := bool(it.get("use", false))
		if use and not _use_was_held:
			mash += 1
		_use_was_held = use
		it = {"look": it.get("look", Vector2.ZERO) * 0.5}
	elif restrained:
		it = it.duplicate()
		it["primary"] = false
		it["secondary"] = false
		it["use"] = false
		it["power"] = 0
		it["crouch"] = false
	intent = it
	_disguise_step(dt, it)
	var pw := int(it.get("power", 0))
	if pw > 0 and pw <= POWERS.size() and POWERS[pw - 1] != power:
		if Voyage.power_open(get_tree(), POWERS[pw - 1]):
			power = POWERS[pw - 1]
			Sfx.at(self, "power_switch", global_position)
		elif pw != _locked_pw:
			var hud := get_tree().get_first_node_in_group("hud") as Hud
			if hud:
				hud.toast("LOCKED: unlock it in the ship's skill tree", 1.6)
	_locked_pw = pw
	_regen(dt)
	_look(it.get("look", Vector2.ZERO))
	_clock += dt
	if carried:
		# The rival moves you (Rival._carry_step); only the view is yours.
		velocity = Vector3.ZERO
		_dodge_t = 0.0
		_feel(dt, it)
		return
	var on_floor := is_on_floor()
	if _flight_toggle(it, on_floor):
		pass
	if flying:
		_fly(dt, it)
		_feel(dt, it)
		return
	if not _dodge_step(dt, it, on_floor):
		_move(dt, it, on_floor)
	_jump(dt, it, on_floor)
	var crouch := bool(it.get("crouch", false))
	if not on_floor and crouch and not _crouch_was_held and not _slamming and _since_floor > 0.15:
		_slamming = true
		velocity = Vector3(velocity.x * 0.3, -Tuning.number("player.slam_speed", 55.0), velocity.z * 0.3)
	_crouch_was_held = crouch
	_gravity(dt, on_floor)
	_fall_speed = maxf(0.0, -velocity.y)
	_slide()
	if is_on_floor() and not on_floor:
		_on_land(_fall_speed)
	_feel(dt, it)


## A second jump press soon after the first (in the air, or while flying)
## toggles flight. Returns true when it toggled.
func _flight_toggle(it: Dictionary, on_floor: bool) -> bool:
	var held := bool(it.get("jump", false))
	var pressed := held and not _jump_was_held
	if not pressed:
		return false
	var dbl := _clock - _last_jump_press < Tuning.number("flight.double_tap_s", 0.32)
	_last_jump_press = _clock
	if not dbl:
		return false
	if flying:
		set_flying(false)
		_jump_was_held = held
		return true
	if not on_floor and not restrained and Tuning.number("flight.enabled", 1.0) > 0.5:
		set_flying(true)
		_jump_was_held = held
		return true
	return false


func set_flying(on: bool) -> void:
	if on == flying:
		return
	flying = on
	_slamming = false
	_leap_charge = 0.0
	if not on:
		head.rotation.z = 0.0
	if on:
		_last_yaw = rotation.y
		velocity.y = maxf(velocity.y, 2.0)
		Sfx.at(self, "tk_push", global_position, {"volume_db": -6.0, "pitch": 0.7})
	flight_changed.emit(on)


func _fly(dt: float, it: Dictionary) -> void:
	# Weighty flight (owner: the first version was "Minecraft creative"):
	# thrust, not set speeds. Air drag sets the top speed; at speed you carve
	# arcs toward where you look instead of snapping; diving trades height for
	# speed and climbing costs it; S brakes hard; let go and you ease into a
	# hover. The view banks into turns.
	var mv: Vector2 = it.get("move", Vector2.ZERO)
	var fwd := -camera.global_basis.z
	var right := camera.global_basis.x
	var crouch := bool(it.get("crouch", false))
	var boost := bool(it.get("sprint", false))
	var speed := velocity.length()
	# Ctrl tapped while boosting: a dive, straight into a slam.
	if crouch and not _crouch_was_held and boost and speed > Tuning.number("flight.ram_min", 35.0) * 0.8:
		_crouch_was_held = crouch
		set_flying(false)
		_slamming = true
		_since_floor = 1.0
		var d := (fwd + Vector3.DOWN * 1.2).normalized()
		velocity = d * maxf(speed, Tuning.number("player.slam_speed", 55.0))
		return
	_crouch_was_held = crouch
	_jump_was_held = bool(it.get("jump", false))
	var thrust := fwd * maxf(mv.y, 0.0) + right * mv.x
	if bool(it.get("jump", false)):
		thrust += Vector3.UP
	if crouch:
		thrust += Vector3.DOWN
	var top := Tuning.number("flight.boost_speed", 72.0) if boost else Tuning.number("flight.speed", 24.0)
	var accel := Tuning.number("flight.boost_accel", 70.0) if boost else Tuning.number("flight.accel", 45.0)
	# Past the sound barrier (Sound Barrier in the skill tree): boosting
	# with the strain not maxed lifts the top speed and the thrust.
	var sonic_ok := Tuning.number("flight.sonic", 0.0) > 0.5
	if sonic_ok and boost and not _sonic_locked:
		top = Tuning.number("flight.sonic_top", 135.0)
		accel = Tuning.number("flight.sonic_accel", 95.0)
	_sonic_step(dt, speed, sonic_ok)
	if thrust.length() > 0.01:
		velocity += thrust.normalized() * accel * dt
	# S: brake (backwards only when nearly still).
	if mv.y < -0.1:
		if speed > 4.0:
			velocity = velocity.move_toward(Vector3.ZERO, Tuning.number("flight.brake", 90.0) * dt)
		else:
			velocity += -fwd * accel * 0.5 * dt
	# Carving: pushing forward turns the velocity toward the view, slower at speed.
	if mv.y > 0.1 and speed > 4.0:
		var turn := deg_to_rad(lerpf(Tuning.number("flight.turn_slow_dps", 220.0), Tuning.number("flight.turn_fast_dps", 75.0), clampf(speed / top, 0.0, 1.0)))
		var cur := velocity / maxf(speed, 0.01)
		var ang := cur.angle_to(fwd)
		if ang > 0.001:
			var k := minf(1.0, turn * dt / ang)
			velocity = cur.slerp(fwd, k) * velocity.length()
	# Gravity trade at speed: dives gain, climbs lose.
	if speed > 12.0:
		velocity += Vector3.DOWN * 9.81 * Tuning.number("flight.gravity_k", 0.6) * dt * clampf(absf(velocity.normalized().y) * 1.5, 0.0, 1.0)
	# Air drag sets the top speed (quadratic: accel = c * top^2).
	var c := accel / maxf(top * top, 1.0)
	velocity -= velocity * velocity.length() * c * dt
	# Let go: ease into a hover (quicker vertically, so you don't drift up).
	if thrust.length() < 0.01 and mv.y >= -0.1:
		velocity.x = move_toward(velocity.x, 0.0, absf(velocity.x) * Tuning.number("flight.idle_damp", 1.6) * dt)
		velocity.z = move_toward(velocity.z, 0.0, absf(velocity.z) * Tuning.number("flight.idle_damp", 1.6) * dt)
		velocity.y = move_toward(velocity.y, 0.0, maxf(absf(velocity.y) * 6.0, 12.0) * dt)
		if velocity.length() < 1.0:
			velocity.y += sin(_clock * 2.0) * 0.15
	# Bank into turns.
	var yaw_rate := wrapf(rotation.y - _last_yaw, -PI, PI) / maxf(dt, 1e-4)
	_last_yaw = rotation.y
	var bank := clampf(-yaw_rate * 0.06 * clampf(speed / 30.0, 0.0, 1.5), -0.4, 0.4)
	head.rotation.z = lerpf(head.rotation.z, bank, 1.0 - exp(-6.0 * dt))
	var before := velocity
	_slide()
	_ram(before)
	# Touch down: landing while going down ends flight.
	if is_on_floor() and before.y <= 0.5 and not boost:
		set_flying(false)


## The barrier: crossing `flight.sonic_mps` booms (SonicBoom) once per
## `sonic.boom_cd_s`; time above it strains you (`sonic_heat`).
func _sonic_step(dt: float, speed: float, sonic_ok: bool) -> void:
	var was := supersonic
	supersonic = sonic_ok and speed > Tuning.number("flight.sonic_mps", 100.0)
	if supersonic:
		sonic_heat = minf(1.0, sonic_heat + dt / maxf(Tuning.number("sonic.max_s", 7.0), 0.1))
		if sonic_heat >= 1.0:
			_sonic_locked = true
	else:
		sonic_heat = maxf(0.0, sonic_heat - dt / maxf(Tuning.number("sonic.cool_s", 5.0), 0.1))
		if _sonic_locked and sonic_heat < Tuning.number("sonic.relight", 0.35):
			_sonic_locked = false
	if supersonic and not was and _clock - _last_boom > Tuning.number("sonic.boom_cd_s", 2.5):
		_last_boom = _clock
		var sb := get_tree().get_first_node_in_group("sonic_boom") as SonicBoom
		if sb:
			sb.boom(global_position + Vector3.UP, velocity, self)
		add_shake(0.4)
		sound_barrier.emit(global_position)


## At speed, what's in front of you takes the hit: people burst, cars fly,
## buildings break. Each thing once per pass.
func _ram(v: Vector3) -> void:
	var speed := v.length()
	if speed < Tuning.number("flight.ram_min", 35.0):
		return
	var dir := v / speed
	var q := PhysicsShapeQueryParameters3D.new()
	var sph := SphereShape3D.new()
	sph.radius = Tuning.number("flight.ram_radius", 1.1)
	q.shape = sph
	q.transform = Transform3D(Basis(), global_position + Vector3.UP * 1.0 + dir * 1.2)
	q.collision_mask = 1 | 2 | 4 | 64
	q.exclude = [get_rid()]
	var e := 0.5 * Tuning.number("flight.ram_mass", 80.0) * speed * speed * Tuning.number("flight.ram_k", 1.0)
	var cs := get_tree().get_first_node_in_group("conscience") as Conscience
	var hit_any := false
	for h in get_world_3d().direct_space_state.intersect_shape(q, 32):
		var col: Object = h["collider"]
		var key: int = col.get_instance_id()
		if col is SegmentBody:
			var r := (col as SegmentBody).ragdoll
			key = r.get_instance_id()
			if _clock - float(_rammed.get(key, -9.0)) < 0.5:
				continue
			_rammed[key] = _clock
			Conscience.blame(r)
			var sb := col as SegmentBody
			# Knocked flying, not burst (owner): bones may break, the gore
			# comes from where they land (boosted impacts).
			# The blow lands on the torso, whichever part the sweep found first:
			# 2,200 J into a hand would tear it off (owner: knocked back, not burst).
			var seg := "torso_upper" if r.bodies.has("torso_upper") and not r.damage.destroyed.has("torso_upper") else sb.segment
			r.take_hit(seg, minf(e, Tuning.number("flight.ram_hit_max_j", 2200.0)), true, sb.global_position, dir, Vector3.ZERO)
			r.knock_out(3.0)
			r.boost_impacts(Tuning.number("strength.thrown_impact_k", 6.0), 2.5)
			var throw_v := dir * speed * Tuning.number("flight.ram_throw_k", 0.75) + Vector3.UP * 4.0
			for b: RigidBody3D in r.bodies.values():
				if b.collision_layer != 0:
					r._pending_impulses.append([b, throw_v * b.mass, Vector3.ZERO])
			rammed.emit(r, e, sb.global_position)
			hit_any = true
		elif col is PropBody:
			if _clock - float(_rammed.get(key, -9.0)) < 0.3:
				continue
			_rammed[key] = _clock
			if (col as PropBody).smash(global_position + dir * 1.0, 1.4, dir * speed * 0.35, 2) > 0:
				velocity *= 0.85
				hit_any = true
		elif col is CityBuilding:
			if _clock - float(_rammed.get(key, -9.0)) < 0.5:
				continue
			_rammed[key] = _clock
			(col as CityBuilding).damage(global_position + dir * 1.5, 1.5 + speed / 25.0, dir * 8.0)
			velocity *= 0.55
			rammed.emit(col, e, global_position)
			hit_any = true
		elif col is RigidBody3D:
			var rb := col as RigidBody3D
			if _clock - float(_rammed.get(key, -9.0)) < 0.5:
				continue
			_rammed[key] = _clock
			rb.freeze = false
			rb.sleeping = false
			rb.apply_central_impulse(dir * minf(e * 0.25, rb.mass * speed * 0.8))
			Sfx.at(self, "car_hit", rb.global_position)
			rammed.emit(rb, e, rb.global_position)
			hit_any = true
	if hit_any:
		add_shake(0.03)
		if cs:
			cs.violence(global_position, 6.0, 3.0)
		var hs := get_tree().get_first_node_in_group("hitstop") as HitStop
		if hs:
			hs.kick(30.0)
		Sfx.at(self, "impact_heavy", global_position)


func _look(look: Vector2) -> void:
	rotate_y(look.x)
	head.rotation.x = clampf(head.rotation.x + look.y, deg_to_rad(-89.0), deg_to_rad(89.0))


func _move(dt: float, it: Dictionary, on_floor: bool) -> void:
	var mv: Vector2 = it.get("move", Vector2.ZERO)
	var wish := (global_basis.x * mv.x - global_basis.z * mv.y)
	wish.y = 0.0
	if wish.length() > 1.0:
		wish = wish.normalized()
	var speed := Tuning.number("player.sprint_speed" if bool(it.get("sprint", false)) else "player.walk_speed", 6.0)
	if on_floor and bool(it.get("crouch", false)):
		speed *= Tuning.number("player.charge_move_mult", 0.35)
	var target := wish * speed
	var flat := Vector3(velocity.x, 0.0, velocity.z)
	var accel: float
	if on_floor:
		accel = Tuning.number("player.ground_accel", 90.0) if wish != Vector3.ZERO else Tuning.number("player.ground_decel", 70.0)
	else:
		# In the air, steer but keep leap momentum: only accelerate toward the wish.
		accel = Tuning.number("player.air_accel", 18.0)
		if wish == Vector3.ZERO or flat.length() > speed:
			target = flat
	flat = flat.move_toward(target, accel * dt)
	velocity.x = flat.x
	velocity.z = flat.z


func _jump(dt: float, it: Dictionary, on_floor: bool) -> void:
	var held := bool(it.get("jump", false))
	var pressed := held and not _jump_was_held
	_jump_was_held = held
	_since_floor = 0.0 if on_floor else _since_floor + dt
	_jump_buffer = JUMP_BUFFER_S if pressed else maxf(0.0, _jump_buffer - dt)
	var grounded := on_floor or _since_floor < COYOTE_S
	# Charge the leap by holding crouch on the ground; let go to cancel.
	if on_floor and bool(it.get("crouch", false)):
		_leap_charge = minf(1.0, _leap_charge + dt / maxf(Tuning.number("player.leap_charge_s", 0.8), 0.05))
	elif on_floor:
		_leap_charge = maxf(0.0, _leap_charge - dt * 4.0)
	if _jump_buffer > 0.0 and grounded and velocity.y <= 0.5:
		_jump_buffer = 0.0
		_since_floor = COYOTE_S
		if _leap_charge >= MIN_LEAP_CHARGE:
			_leap(_leap_charge)
		else:
			velocity.y = Tuning.number("player.jump_speed", 7.5)
		_leap_charge = 0.0


## The dash: true while it runs (walking control is off for that long).
func _dodge_step(dt: float, it: Dictionary, on_floor: bool) -> bool:
	_dodge_cd = maxf(0.0, _dodge_cd - dt)
	if bool(it.get("dodge", false)) and _dodge_cd <= 0.0 and not down and not restrained:
		var mv: Vector2 = it.get("move", Vector2.ZERO)
		var dir := global_basis.x * mv.x - global_basis.z * mv.y
		dir.y = 0.0
		if dir.length() < 0.1:
			dir = global_basis.z  # no keys: back away
			mv = Vector2(0, -1)
		dir = dir.normalized()
		var spd := Tuning.number("dodge.speed", 24.0)
		velocity.x = dir.x * spd
		velocity.z = dir.z * spd
		if on_floor:
			velocity.y = maxf(velocity.y, Tuning.number("dodge.hop", 2.2))
		_dodge_t = Tuning.number("dodge.s", 0.2)
		_dodge_cd = Tuning.number("dodge.cooldown_s", 0.6)
		_iframe_until = _clock + Tuning.number("dodge.iframe_s", 0.32)
		# The view leans into a sideways dash, dips into a back-step.
		_dodge_roll = -signf(mv.x) * deg_to_rad(Tuning.number("dodge.roll_deg", 7.0))
		set_disguised(false, "acted")
		Sfx.at(self, "punch_whiff", global_position + Vector3.UP, {"pitch": 0.7, "volume_db": -2.0})
		dodged.emit(dir)
	if _dodge_t > 0.0:
		_dodge_t -= dt
		return true
	return false


## In the dodge's untouchable moment (i-frames)?
func dodging() -> bool:
	return _clock < _iframe_until


## Leap with `charge` 0..1 along the view, lifted by `player.leap_up_bias`:
## look ahead for a long arc, up for height, straight up to go straight up.
func _leap(charge: float) -> void:
	var speed := lerpf(Tuning.number("player.jump_speed", 7.5) * 1.6, Tuning.number("player.leap_speed_max", 42.0), charge)
	var fwd := -camera.global_basis.z
	var dir := (fwd + Vector3.UP * Tuning.number("player.leap_up_bias", 0.65)).normalized()
	if dir.y < 0.25:
		dir = (dir + Vector3.UP * 0.4).normalized()
	velocity = dir * speed
	_slamming = false
	leapt.emit(speed)


func _gravity(dt: float, on_floor: bool) -> void:
	if on_floor and velocity.y <= 0.0:
		return
	var g := 9.81 * Tuning.number("player.gravity_scale", 2.2)
	if velocity.y < 0.0:
		g *= Tuning.number("player.fall_gravity_mult", 1.35)
	velocity.y -= g * dt


func _on_land(speed: float) -> void:
	_shake = maxf(_shake, speed * Tuning.number("feel.land_shake_per_mps", 0.0035))
	if _slamming:
		_slamming = false
		slammed.emit(speed)
	landed.emit(speed)


func _feel(dt: float, it: Dictionary) -> void:
	var base := Tuning.number("player.fov", 90.0)
	var flat_speed := Vector2(velocity.x, velocity.z).length()
	var sprint_add := Tuning.number("player.sprint_fov_add", 8.0) * clampf(flat_speed / maxf(Tuning.number("player.sprint_speed", 14.0), 0.1), 0.0, 1.5)
	if flying:
		# Speed reads as a wider view (up to flight.fov_add at full boost).
		sprint_add = Tuning.number("flight.fov_add", 20.0) * clampf(velocity.length() / Tuning.number("flight.boost_speed", 72.0), 0.0, 1.0)
	var dash_add := Tuning.number("dodge.fov_add", 7.0) if _dodge_t > 0.0 else 0.0
	camera.fov = lerpf(camera.fov, base + sprint_add + _leap_charge * 6.0 + dash_add, 1.0 - exp(-10.0 * dt))
	if not down and not flying:
		head.rotation.z = lerpf(head.rotation.z, _dodge_roll if _dodge_t > 0.0 else 0.0, 1.0 - exp(-16.0 * dt))
	_shake = maxf(0.0, _shake - Tuning.number("feel.shake_decay", 6.0) * _shake * dt)
	camera.h_offset = FxRng.randf_range(-1.0, 1.0) * _shake
	camera.v_offset = FxRng.randf_range(-1.0, 1.0) * _shake


## Take `amount` damage from `from` (a gunshot, a blast).
func take_damage(amount: float, from: Vector3) -> void:
	if down or amount <= 0.0:
		return
	if dodging():
		# Slipped it. A heavy blow missed by a hair slows time for a breath.
		if amount >= Tuning.number("dodge.near_miss_min", 25.0):
			var hs := get_tree().get_first_node_in_group("hitstop") as HitStop
			if hs and not hs.slowed():
				hs.slow(Tuning.number("dodge.near_miss_scale", 0.3), Tuning.number("dodge.near_miss_ms", 380.0))
		evaded.emit(amount, from)
		return
	set_disguised(false, "hurt")
	amount *= Tuning.number("player.damage_taken_k", 1.0)
	health = maxf(0.0, health - amount)
	_regen_wait = Tuning.number("player.regen_delay_s", 4.0)
	add_shake(minf(0.02 + amount / 2000.0, 0.06))
	Sfx.at(self, "player_hurt", global_position)
	hurt.emit(-amount, from)
	if health <= 0.0:
		down = true
		Sfx.at(self, "player_down", global_position)
		downed.emit()


## Put the human form on or off. `why` says what broke it.
func set_disguised(on: bool, why := "") -> void:
	if on == disguised:
		return
	if on and (_disguise_cd > 0.0 or restrained or flying):
		return
	disguised = on
	suspicion = 0.0
	if not on:
		_disguise_cd = Tuning.number("disguise.cooldown_s", 6.0)
	Sfx.at(self, "tk_push", global_position, {"pitch": 1.8 if on else 0.6, "volume_db": -8.0})
	disguise_changed.emit(on, why)


func _disguise_step(dt: float, it: Dictionary) -> void:
	_disguise_cd = maxf(0.0, _disguise_cd - dt)
	if bool(it.get("disguise", false)):
		set_disguised(not disguised, "you")
	if not disguised:
		return
	# Anything violent or inhuman gives you away.
	if bool(it.get("primary", false)) or bool(it.get("secondary", false)) or bool(it.get("use", false)) or flying \
			or _leap_charge > 0.2 or _slamming:
		set_disguised(false, "acted")
		return
	suspicion = maxf(0.0, suspicion - dt * 0.25)
	if suspicion >= 1.0:
		set_disguised(false, "spotted")


## Back on your feet with full health.
func revive() -> void:
	down = false
	health = max_health
	_regen_wait = 0.0
	head.rotation.z = 0.0


func _regen(dt: float) -> void:
	if down:
		# Slump: the view tips over while you're down.
		head.rotation.z = lerpf(head.rotation.z, deg_to_rad(70.0), 1.0 - exp(-3.0 * dt))
		return
	if _regen_wait > 0.0:
		_regen_wait -= dt
	elif health < max_health:
		health = minf(max_health, health + Tuning.number("player.regen_per_s", 40.0) * dt)


## Camera shake from outside (punch impacts, shockwaves), in metres of offset.
func add_shake(amount: float) -> void:
	_shake = maxf(_shake, amount)


func leap_charge() -> float:
	return _leap_charge
