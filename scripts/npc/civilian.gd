class_name Civilian
extends Node
## A person in the street (A3). Drives its Ragdoll the way Second-Hand's
## enemies do: moves `ragdoll.home` and feeds an AnimRig (mocap clips), and
## the body follows physically, so you can still punch, grab or burst
## someone mid-stride.
##
##   calm    idle clips where they stand
##   panic   heard violence (Crowd.alarm): after a reaction delay that grows
##           with distance, run away from it at their own sprint speed,
##           turning along walls; calm again once far enough and long enough
##
## Distant civilians think less often (AI LOD). Dead or limp: hands off.

const WALL_MASK := 1

var ragdoll: Ragdoll
var anim: AnimRig
var state := "calm"
var threat := Vector3.ZERO
var _react := 0.0          ## seconds until they start running
var _panic_t := 0.0
var _speed := 0.0
var _vel := Vector3.ZERO
var _think_acc := 0.0
var _run_speed := 5.0
var _rng := RandomNumberGenerator.new()
## The AnimRig role (data/animations.json): which clip set the body moves with.
var anim_role := "civilian"
## Hurt but alive: limps (the injured clip set) and runs slower.
var injured := false
## Seconds left crouched in place, frozen by fear, before they run.
var cowering := 0.0


static func spawn(parent: Node, variant: String, xf: Transform3D) -> Civilian:
	var c := Civilian.new()
	c.name = "Civilian"
	var r := Ragdoll.spawn(parent, variant, xf, {"role": "civilian"})
	c.ragdoll = r
	r.add_child(c)
	return c


func _ready() -> void:
	if anim_role == "civilian":
		add_to_group("civilians")
	_rng.seed = ragdoll.look_seed
	_run_speed = _rng.randf_range(Tuning.number("crowd.run_min", 3.8), Tuning.number("crowd.run_max", 5.6))
	ragdoll.follow = 1.0
	if AnimRig.available():
		var rig := BodyRig.for_variant(ragdoll.variant)
		var pelvis_i := 0
		for i in rig.bone_order:
			if rig.bone_seg[i] == "torso_lower":
				pelvis_i = i
				break
		anim = AnimRig.new(rig.plan, anim_role, (rig.skel_rest[pelvis_i] as Transform3D).origin.y)
		ragdoll.hit_taken.connect(func(_s: String, e: float, p: Vector3, _d: Vector3) -> void:
			if ragdoll.is_alive() and e > 40.0:
				anim.play("hit", -1.0, "upper", 0.06)
				if e > Tuning.number("crowd.injure_j", 250.0):
					hurt()
				alarm(p, 0.0))
		ragdoll.bone_broken.connect(func(seg: String) -> void:
			if ragdoll.is_alive() and (seg.begins_with("thigh") or seg.begins_with("shin") or seg.begins_with("foot")):
				hurt())
		ragdoll.wants_get_up.connect(func() -> void:
			if anim:
				anim.play("get_up", -1.0, "full", 0.05))


## True if a person can stand at `p` (feet) without being inside a body, a
## car or a wall: a 0.45 m sphere at chest height against world and bodies.
static func spot_is_clear(space: PhysicsDirectSpaceState3D, p: Vector3) -> bool:
	var q := PhysicsShapeQueryParameters3D.new()
	var sph := SphereShape3D.new()
	sph.radius = 0.45
	q.shape = sph
	q.transform = Transform3D(Basis(), p + Vector3.UP * 1.1)
	q.collision_mask = 1 | 2
	return space.intersect_shape(q, 1).is_empty()


## Hurt but alive: limp away from now on.
func hurt() -> void:
	if injured or anim_role != "civilian":
		return
	injured = true
	_run_speed = minf(_run_speed, Tuning.number("crowd.injured_speed", 2.3))
	if anim and cowering <= 0.0:
		anim.set_locomotion("injured")


## Violence at `at`, heard after `delay` seconds.
func alarm(at: Vector3, delay: float) -> void:
	if not ragdoll.is_alive():
		return
	threat = at
	_panic_t = 0.0
	if state != "panic":
		state = "panic"
		_screamed = false
		_react = delay + _rng.randf_range(0.15, 0.6)
		# Some freeze: crouched, hands to their head, before they find their legs.
		var close := ragdoll.home.origin.distance_to(at) < Tuning.number("crowd.cower_near_m", 8.0)
		if anim_role == "civilian" and anim and not injured and _rng.randf() < Tuning.number("crowd.cower_chance", 0.25) * (2.0 if close else 1.0):
			cowering = _rng.randf_range(Tuning.number("crowd.cower_min_s", 2.0), Tuning.number("crowd.cower_max_s", 5.0))
			anim.set_locomotion("crouch")


func _physics_process(dt: float) -> void:
	var _pt := Prof.t0()
	_prof_physics_process(dt)
	Prof.add("civilian", _pt)


func _prof_physics_process(dt: float) -> void:
	if not is_instance_valid(ragdoll) or not ragdoll.is_alive() or anim == null:
		return
	if ragdoll.dying:
		_dying(dt)
		return
	# AI LOD: far away, think in coarse steps.
	var cam := get_viewport().get_camera_3d()
	var far := cam != null and cam.global_position.distance_to(ragdoll.home.origin) > Tuning.number("crowd.lod_m", 45.0)
	_think_acc += dt
	if far and _think_acc < 0.2:
		_drive(dt)
		return
	var step := _think_acc
	_think_acc = 0.0
	match state:
		"calm":
			_walk(Vector3.ZERO, 0.0, step)
		"panic":
			_panic(step)
	_drive(dt)


var _moan_t := 0.0
var _screamed := false


## Down and bleeding out (Ragdoll.dying): no more AI, just pain: cries that
## grow weaker and further apart. The body writhes and crawls by itself.
func _dying(dt: float) -> void:
	state = "dying"
	var pl := get_tree().get_first_node_in_group("player") as Node3D
	if pl:
		ragdoll.crawl_from = pl.global_position
	_moan_t -= dt
	if _moan_t <= 0.0:
		_moan_t = _rng.randf_range(1.6, 4.0)
		Sfx.at(ragdoll, "pain_" + Voices.gender(ragdoll), ragdoll.segment_position("head") if Voices.has_head(ragdoll) else ragdoll.segment_position("torso_upper"),
			{"volume_db": -2.0, "pitch": _rng.randf_range(0.85, 1.0)})
		if not Voices.has_head(ragdoll):
			_moan_t = 999.0


func _panic(dt: float) -> void:
	if not _screamed and anim_role == "civilian" and (cowering > 0.0 or _react <= 0.0):
		_screamed = true
		if _rng.randf() < Tuning.number("crowd.scream_chance", 0.6):
			Voices.scream(ragdoll)
	if injured:
		_moan_t -= dt
		if _moan_t <= 0.0:
			_moan_t = _rng.randf_range(3.0, 7.0)
			Voices.moan(ragdoll)
	if cowering > 0.0:
		cowering -= dt
		_walk(Vector3.ZERO, 0.0, dt)
		if cowering <= 0.0:
			anim.set_locomotion("injured" if injured else "plain")
		return
	if _react > 0.0:
		_react -= dt
		_walk(Vector3.ZERO, 0.0, dt)
		return
	_panic_t += dt
	var me := ragdoll.home.origin
	var away := me - threat
	away.y = 0.0
	if away.length() < 0.1:
		away = Vector3(_rng.randf_range(-1, 1), 0, _rng.randf_range(-1, 1))
	var dir := away.normalized()
	# Don't run into walls: feel ahead, and slide along what's there.
	var space := ragdoll.get_world_3d().direct_space_state
	var q := PhysicsRayQueryParameters3D.create(me + Vector3.UP, me + Vector3.UP + dir * 2.5, WALL_MASK)
	var hit := space.intersect_ray(q)
	if not hit.is_empty():
		var n: Vector3 = hit["normal"]
		n.y = 0.0
		var along := dir - n * dir.dot(n)
		dir = (along.normalized() if along.length() > 0.1 else n.cross(Vector3.UP)).normalized()
	_walk(dir, _run_speed, dt)
	if away.length() > Tuning.number("crowd.safe_m", 40.0) and _panic_t > Tuning.number("crowd.panic_min_s", 6.0):
		state = "calm"


## Move along `dir` at `spd`; turn to walk that way, or to keep facing
## `face` (non-zero) while moving: backing off, strafing.
func _walk(dir: Vector3, spd: float, dt: float, face := Vector3.ZERO) -> void:
	var home := ragdoll.home
	var me := ragdoll.segment_position("torso_lower")
	var step_v := dir * spd * dt
	var o := home.origin + step_v
	# Never let the target run away from a body that was knocked back.
	var lag := (o - me) * Vector3(1, 0, 1)
	if lag.length() > 0.6:
		o = me + lag.normalized() * 0.6
	o.y = home.origin.y
	var yaw := home.basis.get_euler().y
	if face.length() > 0.1:
		yaw = lerp_angle(yaw, atan2(face.x, face.z), 1.0 - exp(-10.0 * dt))
	elif dir.length() > 0.1:
		yaw = lerp_angle(yaw, atan2(dir.x, dir.z), 1.0 - exp(-8.0 * dt))
	ragdoll.home = Transform3D(Basis(Vector3.UP, yaw), o)
	_speed = lerpf(_speed, step_v.length() / maxf(dt, 1e-4), 0.25)
	_vel = _vel.lerp(step_v / maxf(dt, 1e-4), 0.25)


var _anim_acc := 0.0


func _drive(dt: float) -> void:
	# Animation LOD: sample the clips only on ticks the body is driven.
	_anim_acc += dt
	if not ragdoll.lod_due():
		return
	dt = _anim_acc
	_anim_acc = 0.0
	var yaw := ragdoll.home.basis.get_euler().y
	var fwd := Vector3(sin(yaw), 0, cos(yaw))
	var right := Vector3(-cos(yaw), 0, sin(yaw))
	anim.set_move(Vector2(_vel.dot(right), _vel.dot(fwd)), 0.0)
	anim.step(dt)
	ragdoll.pose_params = {"anim": anim.r, "anim_root": anim.root}
