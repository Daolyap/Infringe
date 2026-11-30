class_name Rival
extends Civilian
## A rival super (M9, first of them): someone with powers of their own who
## comes for you. Which one depends on you: a Destroyer gets the Paragon (a
## hero, white and blue), anyone else gets Carrion (a killer, black and
## red). It runs at superhuman speed, leaps the long gaps, throws cars and
## debris, punches up close and slams the ground where it lands.
## Its body is armoured (Ragdoll meta "armour"): blows wear down its health
## pool (a boss bar on the HUD) instead of tearing it apart. When the pool is
## gone it is broken: the armour drops and it can be killed like anyone,
## and from the body you can absorb its power (hold E: Absorption).
## Numbers: "rival".

signal defeated(r: Rival)

const KINDS := {
	"paragon": {"title": "THE PARAGON", "look": {"cloth": Color(0.85, 0.87, 0.92), "shoes": Color(0.15, 0.25, 0.6)}, "glow": Color(0.5, 0.7, 1.0)},
	"carrion": {"title": "CARRION", "look": {"cloth": Color(0.08, 0.07, 0.07), "shoes": Color(0.45, 0.05, 0.05)}, "glow": Color(1.0, 0.25, 0.15)},
}

var rival_kind := "carrion"
var health := 1.0
var max_health := 1.0
var broken := false
var _t := 0.0
var _act_cd := 2.0
var _leap: Dictionary = {}  # from, to, t, dur
var _thrown: Array = []     # [body, until, hit]
var _glow: OmniLight3D


static func kind_for(corruption: float) -> String:
	return "paragon" if corruption >= Tuning.number("rival.paragon_from", 40.0) else "carrion"


static func spawn_rival(parent: Node, at: Vector3, p_kind: String) -> Rival:
	var r := Rival.new()
	r.name = "Rival"
	r.rival_kind = p_kind
	r.anim_role = "civilian"
	var v := "civ_m_office" if p_kind == "paragon" else "civ_m_casual"
	var body := Ragdoll.spawn(parent, v, Transform3D(Basis(), at), {"role": "rival", "look": KINDS[p_kind]["look"]})
	r.ragdoll = body
	body.add_child(r)
	return r


func _ready() -> void:
	super._ready()
	remove_from_group("civilians")
	add_to_group("rivals")
	max_health = Tuning.number("rival.health_j", 160000.0)
	health = max_health
	ragdoll.set_meta("armour", Tuning.number("rival.armour", 0.06))
	ragdoll.armoured_hit.connect(_on_armoured_hit)
	ragdoll.died.connect(func() -> void: _on_dead())
	_run_speed = Tuning.number("rival.speed", 9.0)
	state = "hunt"
	_glow = OmniLight3D.new()
	_glow.light_color = KINDS[rival_kind]["glow"]
	_glow.omni_range = 5.0
	_glow.light_energy = 1.6
	ragdoll.add_child(_glow)
	var h := get_tree().get_first_node_in_group("handler") as Handler
	if h:
		h.say("rival_" + rival_kind, true)


func title() -> String:
	return KINDS[rival_kind]["title"]


func _on_armoured_hit(_seg: String, energy: float, _p: Vector3) -> void:
	if broken:
		return
	health = maxf(0.0, health - energy)
	if health <= 0.0:
		_break()


## The pool is gone: armour off, it staggers, and anything now hurts it.
func _break() -> void:
	broken = true
	ragdoll.set_meta("armour", 1.0)
	ragdoll.knock_out(2.5)
	_glow.light_energy = 0.4
	Sfx.at(self, "impact_heavy", ragdoll.segment_position("torso_upper"), {"pitch": 0.6, "volume_db": 4.0})
	var hud := get_tree().get_first_node_in_group("hud") as Hud
	if hud:
		hud.toast("%s IS BROKEN" % title(), 2.5)


func _on_dead() -> void:
	broken = true
	health = 0.0
	defeated.emit(self)


func _player() -> Reaper:
	return get_tree().get_first_node_in_group("player") as Reaper


func _prof_physics_process(dt: float) -> void:
	if not is_instance_valid(ragdoll) or not ragdoll.is_alive() or anim == null:
		return
	_t += dt
	_glow.position = ragdoll.segment_position("torso_upper") - ragdoll.global_position
	_track_thrown()
	var pl := _player()
	if pl == null or pl.down or Voyage.is_aboard(get_tree()):
		_walk(Vector3.ZERO, 0.0, dt)
		_drive(dt)
		return
	if not _leap.is_empty():
		_leap_step(dt)
		_drive(dt)
		return
	if not ragdoll.kinematic:
		# Knocked down: it gets up on its own (Ragdoll), nothing else to do.
		_drive(dt)
		return
	var me := ragdoll.home.origin
	var to := pl.global_position - me
	to.y = 0.0
	var d := to.length()
	_act_cd -= dt
	if d > Tuning.number("rival.leap_from_m", 24.0) and _act_cd <= 0.0:
		_start_leap(pl.global_position - to.normalized() * 4.0)
	elif d > 7.0 and d < 40.0 and _act_cd <= 0.0 and _rng.randf() < 0.5 and _throw(pl):
		_act_cd = Tuning.number("rival.throw_cd_s", 3.5)
	elif d < 2.6 and _act_cd <= 0.0:
		_punch(pl, to.normalized())
		_act_cd = Tuning.number("rival.punch_cd_s", 1.1)
	if d > 2.2:
		_walk(to.normalized(), _run_speed, dt)
	else:
		_walk(Vector3.ZERO, 0.0, dt, to)
	_drive(dt)


func _start_leap(to: Vector3) -> void:
	var from := ragdoll.home.origin
	to.y = from.y
	var dist := Vector2(to.x - from.x, to.z - from.z).length()
	_leap = {"from": from, "to": to, "t": 0.0, "dur": clampf(dist / 28.0, 0.6, 1.8), "h": clampf(dist * 0.35, 4.0, 18.0)}
	_act_cd = 1.0
	anim.play("roll", -1.0, "full", 0.1)
	Sfx.at(self, "tk_push", from, {"pitch": 0.6})


func _leap_step(dt: float) -> void:
	_leap["t"] = float(_leap["t"]) + dt
	var k := clampf(float(_leap["t"]) / float(_leap["dur"]), 0.0, 1.0)
	var p := (_leap["from"] as Vector3).lerp(_leap["to"], k) + Vector3.UP * sin(k * PI) * float(_leap["h"])
	var fwd := (_leap["to"] as Vector3) - (_leap["from"] as Vector3)
	ragdoll.home = Transform3D(Basis(Vector3.UP, atan2(fwd.x, fwd.z)), p)
	if k >= 1.0:
		_leap = {}
		_slam(p)


## Landing: a ring of force. You're hurt and thrown; people and loose things
## around are flung (their deaths are the rival's, not yours).
func _slam(at: Vector3) -> void:
	var radius := Tuning.number("rival.slam_m", 7.0)
	var dust := get_tree().get_first_node_in_group("dust") as Dust
	if dust:
		dust.plume(at, 8.0)
	Sfx.at(self, "slam", at)
	var pl := _player()
	if pl:
		var d := pl.global_position.distance_to(at)
		if d < radius:
			var k := 1.0 - d / radius
			pl.take_damage(Tuning.number("rival.slam_damage", 60.0) * k, at)
			var push := (pl.global_position - at).normalized() + Vector3.UP * 0.6
			pl.velocity += push.normalized() * 14.0 * k
			pl.add_shake(0.2 * k)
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


## Pick up the nearest car or loose thing and hurl it at you.
func _throw(pl: Reaper) -> bool:
	var me := ragdoll.segment_position("torso_upper")
	var best: RigidBody3D = null
	var bd := Tuning.number("rival.throw_reach_m", 14.0)
	for n in get_tree().get_nodes_in_group("cars"):
		var c := n as RigidBody3D
		var d := c.global_position.distance_to(me)
		if d < bd and not c.is_in_group("helicopters"):
			bd = d
			best = c
	if best == null:
		return false
	best.freeze = false
	best.sleeping = false
	var aim := pl.global_position + Vector3.UP * 1.0 + (pl.velocity * 0.5)
	var from := best.global_position + Vector3.UP * 3.0
	best.global_position = from
	var flight := clampf(from.distance_to(aim) / 30.0, 0.5, 1.6)
	var v := (aim - from) / flight
	v.y += 0.5 * 9.81 * flight  # an arc that lands on you
	best.linear_velocity = v
	best.angular_velocity = Vector3(_rng.randf_range(-2, 2), _rng.randf_range(-2, 2), _rng.randf_range(-2, 2))
	_thrown.append([best, _t + flight + 1.0, false])
	anim.play("throw", -1.0, "upper", 0.08)
	Sfx.at(self, "throw", me, {"pitch": 0.6, "volume_db": 4.0})
	return true


## A thrown thing that reaches you hurts (once).
func _track_thrown() -> void:
	var pl := _player()
	var kept: Array = []
	for e: Array in _thrown:
		var bv: Variant = e[0]
		if not is_instance_valid(bv) or _t > float(e[1]):
			continue
		var b := bv as RigidBody3D
		if pl and not e[2] and b.global_position.distance_to(pl.global_position + Vector3.UP) < 2.8:
			e[2] = true
			pl.take_damage(Tuning.number("rival.throw_damage", 70.0), b.global_position)
			pl.velocity += b.linear_velocity * 0.4
			pl.add_shake(0.25)
		kept.append(e)
	_thrown = kept


func _punch(pl: Reaper, dir: Vector3) -> void:
	anim.play("kick" if _rng.randf() < 0.3 else "zombie_punch", -1.0, "full", 0.06)
	pl.take_damage(Tuning.number("rival.punch_damage", 35.0), ragdoll.segment_position("torso_upper"))
	pl.velocity += (dir + Vector3.UP * 0.35).normalized() * Tuning.number("rival.punch_push", 16.0)
	pl.add_shake(0.15)
	Sfx.at(self, "punch_hit", pl.global_position + Vector3.UP)
