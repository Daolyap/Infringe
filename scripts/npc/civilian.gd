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
## Who this person is when it goes wrong (from their look seed, so the same
## face reacts the same way): bold ones shout at you, kind ones kneel by
## the dead, the rest run, freeze, dive or cower. Some drink at night.
var bold := false
var kind := false
var drunk := false
## The reaction playing out: "", "dive", "stun", "taunt", "mourn", "retch".
var _retch_due := 0.0
var _gawk_check := 2.0
var reaction := ""
var _terrified := false
var _reaction_t := 0.0
var _dive_dir := Vector3.ZERO
var _mourn_at := Vector3.INF
## Indoors (Interior): the room they're in, whether they work there; when
## it goes wrong they follow `_path` (Interior.plan) out of the door or to a
## hiding place, and crouch there (`_hiding`) until it's quiet.
var indoor: Interior
var room_i := -1
var is_staff := false
var _path: Array = []
var _plan := ""
var _spot := -1
var _hiding := false
var _hid_t := 0.0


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
	bold = _rng.randf() < Tuning.number("crowd.bold_chance", 0.07)
	kind = _rng.randf() < Tuning.number("crowd.kind_chance", 0.22)
	drunk = anim_role == "civilian" and Daylight.night > 0.6 and _rng.randf() < Tuning.number("crowd.drunk_chance", 0.15)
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
		if drunk:
			anim.set_locomotion("drunk")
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
	if not ragdoll.is_alive() or state == "brawl" or state == "thrall":
		return  # too drunk or too far gone to run
	threat = at
	_panic_t = 0.0
	if activity == "gawk" and _filming:
		film(false)
	activity = ""
	if state != "panic":
		state = "panic"
		if not _terrified and anim_role == "civilian":
			# The first time this person breaks and runs (Panic counts them).
			_terrified = true
			var cs := get_tree().get_first_node_in_group("conscience") as Conscience
			if cs:
				cs.terrified(ragdoll)
		_screamed = false
		_react = delay + _rng.randf_range(0.15, 0.6)
		_will_hide = anim_role == "civilian" and _rng.randf() < Tuning.number("crowd.hide_chance", 0.5)
		_shelter = Vector3.INF
		_flee_axis = Vector3.ZERO
		if is_instance_valid(indoor) and anim_role == "civilian":
			# Indoors: duck behind the counter or make for the door.
			reaction = ""
			cowering = 0.0
			_start_indoor(indoor.plan(room_i, ragdoll.home.origin, at, is_staff, _rng))
			return
		# Some freeze: crouched, hands to their head, before they find their legs.
		var dist := ragdoll.home.origin.distance_to(at)
		var close := dist < Tuning.number("crowd.cower_near_m", 8.0)
		reaction = ""
		if anim_role != "civilian" or anim == null or injured:
			return
		var roll := _rng.randf()
		var corpse := _corpse_near(Tuning.number("crowd.mourn_m", 7.0))
		if close and dist < 6.0 and roll < Tuning.number("crowd.dive_chance", 0.3):
			# Throw themselves out of the way, then run.
			reaction = "dive"
			var away := ragdoll.home.origin - at
			away.y = 0.0
			var side := away.normalized().cross(Vector3.UP) * (1.0 if _rng.randf() < 0.5 else -1.0)
			_dive_dir = (away.normalized() * 0.6 + side * 0.8).normalized()
			ragdoll.home = Transform3D(Basis(Vector3.UP, atan2(_dive_dir.x, _dive_dir.z)), ragdoll.home.origin)
			anim.play("roll", -1.0, "full", 0.06)
			_reaction_t = 1.0
			_react = 0.0
		elif kind and corpse != Vector3.INF and dist > 10.0:
			# Kneel by the dead, for a while, until fear wins.
			reaction = "mourn"
			_mourn_at = corpse
			anim.set_locomotion("crouch")
			_reaction_t = _rng.randf_range(4.0, 9.0)
		elif bold and dist > 12.0:
			# Shout at you. They'll run when you come close.
			reaction = "taunt"
			anim.play("taunt_battlecry" if _rng.randf() < 0.5 else "taunt_chest", -1.0, "full", 0.15)
			_reaction_t = _rng.randf_range(2.5, 4.5)
		elif corpse != Vector3.INF and ragdoll.home.origin.distance_to(corpse) < Tuning.number("crowd.retch_m", 9.0) \
				and _rng.randf() < Tuning.number("crowd.retch_chance", 0.22):
			# The sight of it: doubled over, bringing it up, then running.
			reaction = "retch"
			anim.play("hit_stomach", 1.6, "full", 0.08)
			_reaction_t = _rng.randf_range(1.4, 2.4)
			_retch_due = 0.35
		else:
			var stun := Tuning.number("crowd.stun_chance", 0.14)
			if roll < stun:
				# Frozen in shock.
				reaction = "stun"
				anim.play("stunned", -1.0, "full", 0.1)
				_reaction_t = _rng.randf_range(1.2, 2.6)
			elif roll < stun + Tuning.number("crowd.cower_chance", 0.25) * (2.0 if close else 1.0):
				cowering = _rng.randf_range(Tuning.number("crowd.cower_min_s", 2.0), Tuning.number("crowd.cower_max_s", 5.0))
				anim.set_locomotion("crouch")


## The walking set when nothing special is going on.
func _base_set() -> String:
	return "injured" if injured else ("drunk" if drunk else "plain")


## The nearest dead body within `r` metres (Vector3.INF if none).
func _corpse_near(r: float) -> Vector3:
	var me := ragdoll.home.origin
	var best := Vector3.INF
	var bd := r
	for n in get_tree().get_nodes_in_group("ragdolls"):
		var o := n as Ragdoll
		if o == ragdoll or o == null or o.is_alive():
			continue
		var p := o.segment_position("torso_upper")
		var d := Vector2(p.x - me.x, p.z - me.z).length()
		if d < bd:
			bd = d
			best = p
	return best


## A reaction plays out; true while it holds them in place (or moving).
func _react_step(dt: float) -> bool:
	if reaction == "":
		return false
	_reaction_t -= dt
	var me := ragdoll.home.origin
	match reaction:
		"dive":
			_walk(_dive_dir, 3.8, dt)
		"mourn":
			var to := _mourn_at - me
			to.y = 0.0
			if to.length() > 1.1:
				_walk(to.normalized(), 1.6, dt)
			else:
				_walk(Vector3.ZERO, 0.0, dt, to)
			# Fear wins when you come close.
			if _player_dist() < 9.0:
				_reaction_t = 0.0
		"retch":
			_walk(Vector3.ZERO, 0.0, dt)
			_retch_due -= dt
			if _retch_due <= 0.0:
				_retch_due = 0.7
				Voices.moan(ragdoll)
				var vx := get_tree().get_first_node_in_group("voxels") as Voxels
				if vx and ragdoll.bodies.has("head"):
					var fwd := ragdoll.home.basis.z
					vx.burst(ragdoll.segment_position("head") + fwd * 0.15, Vector3.ONE * 0.04, Color(0.55, 0.5, 0.18), 22, (fwd + Vector3.DOWN * 0.6) * 3.0, 0.035)
		"taunt":
			var toward := threat - me
			toward.y = 0.0
			_walk(Vector3.ZERO, 0.0, dt, toward)
			if _player_dist() < 10.0:
				_reaction_t = 0.0
		_:
			_walk(Vector3.ZERO, 0.0, dt)
	if _reaction_t <= 0.0:
		if reaction == "mourn":
			anim.set_locomotion(_base_set())
			Voices.scream(ragdoll)
		reaction = ""
		_react = 0.0
		return false
	return true


func _player_dist() -> float:
	var pl := get_tree().get_first_node_in_group("player") as Node3D
	return pl.global_position.distance_to(ragdoll.home.origin) if pl else INF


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
	if _filming and _phone and ragdoll.bodies.has("head"):
		var hd := ragdoll.segment_position("head")
		_phone.global_transform = Transform3D(ragdoll.home.basis, hd - ragdoll.home.basis.z * -0.32 + Vector3.DOWN * 0.05)
	if calling > 0.0:
		_call_step(step)
	else:
		match state:
			"calm":
				_stroll(step)
			"panic":
				_panic(step)
	_drive(dt)


## Calling 999 (Conscience reports): they stop, face what they saw, phone to
## the ear, a tag over their head so you can see who to stop. When the call
## ends (or they're interrupted) they go back to fleeing.
var calling := 0.0
var call_at := Vector3.INF
var _phone: MeshInstance3D
var _call_tag: Label3D


func start_call(seconds: float, at: Vector3) -> void:
	calling = seconds
	call_at = at
	activity = ""
	if _phone == null:
		_phone = MeshInstance3D.new()
		var bm := BoxMesh.new()
		bm.size = Vector3(0.075, 0.15, 0.012)
		_phone.mesh = bm
		var m := StandardMaterial3D.new()
		m.albedo_color = Color(0.1, 0.12, 0.16)
		m.emission_enabled = true
		m.emission = Color(0.55, 0.8, 1.0)
		m.emission_energy_multiplier = 1.6
		_phone.material_override = m
		ragdoll.add_child(_phone)
		_call_tag = Label3D.new()
		_call_tag.text = "CALLING 999"
		_call_tag.font_size = 40
		_call_tag.pixel_size = 0.006
		_call_tag.modulate = Color(1.0, 0.35, 0.3)
		_call_tag.outline_size = 8
		_call_tag.billboard = BaseMaterial3D.BILLBOARD_ENABLED
		_call_tag.no_depth_test = true
		_call_tag.fixed_size = false
		ragdoll.add_child(_call_tag)
	_phone.visible = true
	_call_tag.visible = true


## Filming something on a phone (a supe, a concert, a fight): phone held up
## in front of the face, no call tag.
func film(on: bool) -> void:
	if on and _phone == null:
		var keep := activity  # (start_call clears it; filming is an activity)
		start_call(0.0, ragdoll.home.origin)
		activity = keep
	if _phone:
		_phone.visible = on
		_call_tag.visible = false
	_filming = on


var _filming := false


func end_call() -> void:
	calling = 0.0
	if _phone:
		_phone.visible = false
		_call_tag.visible = false
	if state != "panic":
		alarm(call_at if call_at != Vector3.INF else ragdoll.home.origin, 0.0)


func _call_step(dt: float) -> void:
	var to := call_at - ragdoll.home.origin
	to.y = 0.0
	_walk(Vector3.ZERO, 0.0, dt, to if to.length() > 0.5 else Vector3.ZERO)
	var head := ragdoll.segment_position("head") if ragdoll.bodies.has("head") else ragdoll.home.origin + Vector3.UP * 1.6
	var right := ragdoll.home.basis.x
	if _phone:
		_phone.global_transform = Transform3D(ragdoll.home.basis, head + right * 0.11 + Vector3.DOWN * 0.02)
		_call_tag.global_position = head + Vector3.UP * 0.45
	calling -= dt
	if calling <= 0.0:
		calling = 0.0
		if _phone:
			_phone.visible = false
			_call_tag.visible = false


var _moan_t := 0.0
var _screamed := false
## Calm life (owner: "human unrealism"): people walk the pavements, pause,
## turn back, carry on; in parks they wander. Never into the road.
var _goal := Vector3.INF
var _pause := 0.0
var _walk_speed := 1.3


## What a calm person is doing instead of walking (owner: the world should
## feel alive): "chat" (in a knot of 2-3, facing each other), "look" (window
## shopping, facing the shopfront). `_face_at` is what they face.
var activity := ""
## 0 standing .. 1 crouched (police in cover; AnimRig blends the crouch set).
var crouch_k := 0.0
var _act_t := 0.0
var _face_at := Vector3.INF
var _fidget := 0.0


func set_activity(kind: String, seconds: float, face_at: Vector3) -> void:
	activity = kind
	_act_t = seconds
	_face_at = face_at
	_fidget = _rng.randf_range(2.0, 6.0)


func _activity_step(dt: float) -> void:
	_act_t -= dt
	if activity == "gawk":
		# Up to the body (2.5-3.5 m off), then phones out, filming it.
		var to := _face_at - ragdoll.home.origin
		to.y = 0.0
		if to.length() > 3.2:
			_walk(to.normalized(), 1.3, dt, to)
			return
		if not _filming:
			film(true)
		_walk(Vector3.ZERO, 0.0, dt, to)
		if _act_t <= 0.0:
			film(false)
			activity = ""
		return
	var face := _face_at - ragdoll.home.origin
	face.y = 0.0
	_walk(Vector3.ZERO, 0.0, dt, face if face.length() > 0.2 else Vector3.ZERO)
	# Shift weight, look about: a fresh idle every few seconds.
	_fidget -= dt
	if _fidget <= 0.0 and anim:
		_fidget = _rng.randf_range(3.0, 8.0)
		anim.reroll_idle()
	if _act_t <= 0.0:
		activity = ""
		_goal = Vector3.INF


## The shopfront side of the pavement this person stands on (toward the
## block's middle), or INF in a park.
func _shop_side(me: Vector3) -> Vector3:
	var c := CityGen.CHUNK
	var lx := fposmod(me.x, c)
	var lz := fposmod(me.z, c)
	var band_hi := CityGen.ROAD * 0.5 + CityGen.PAVEMENT
	if lx < band_hi:
		return me + Vector3(4, 0, 0)
	if lx > c - band_hi:
		return me + Vector3(-4, 0, 0)
	if lz < band_hi:
		return me + Vector3(0, 0, 4)
	if lz > c - band_hi:
		return me + Vector3(0, 0, -4)
	return Vector3.INF


func _stroll(dt: float) -> void:
	# A body in the street draws a crowd: some walk up and film it.
	_gawk_check -= dt
	if activity == "" and _gawk_check <= 0.0 and anim_role == "civilian" and not drunk:
		_gawk_check = _rng.randf_range(1.5, 3.0)
		var corpse := _corpse_near(Tuning.number("crowd.gawk_m", 16.0))
		if corpse != Vector3.INF and _rng.randf() < Tuning.number("crowd.gawk_chance", 0.35) * 0.4:
			set_activity("gawk", _rng.randf_range(8.0, 18.0), corpse)
	if activity != "":
		_activity_step(dt)
		return
	if _pause > 0.0:
		_pause -= dt
		_walk(Vector3.ZERO, 0.0, dt)
		return
	var me := ragdoll.home.origin
	if _goal == Vector3.INF or Vector2(_goal.x - me.x, _goal.z - me.z).length() < 1.0:
		if _goal != Vector3.INF:
			_pause = _rng.randf_range(Tuning.number("crowd.pause_min_s", 1.0), Tuning.number("crowd.pause_max_s", 7.0))
			_goal = Vector3.INF
			# Now and then, stop and look in a shop window.
			if _rng.randf() < Tuning.number("crowd.window_shop", 0.15):
				var shop := _shop_side(me)
				if shop != Vector3.INF:
					set_activity("look", _rng.randf_range(5.0, 15.0), shop)
			_walk(Vector3.ZERO, 0.0, dt)
			return
		_goal = _next_goal(me)
		_walk_speed = _rng.randf_range(Tuning.number("crowd.walk_min", 1.1), Tuning.number("crowd.walk_max", 1.6))
		if _goal == Vector3.INF:
			_pause = 3.0
			return
	var to := _goal - me
	to.y = 0.0
	var dir := to.normalized()
	# Feel ahead: slide along walls and furniture, give up on a blocked goal.
	var space := ragdoll.get_world_3d().direct_space_state
	var q := PhysicsRayQueryParameters3D.create(me + Vector3.UP, me + Vector3.UP + dir * 1.6, WALL_MASK)
	var hit := space.intersect_ray(q)
	if not hit.is_empty():
		var n: Vector3 = hit["normal"]
		n.y = 0.0
		var along := dir - n * dir.dot(n)
		if along.length() < 0.2:
			_goal = Vector3.INF
			_pause = 1.0
			return
		dir = along.normalized()
	_walk(dir, _walk_speed, dt)


## Somewhere to walk to: along the pavement this person is on (staying in
## its band, off the road), or a spot in a park.
func _next_goal(me: Vector3) -> Vector3:
	var c := CityGen.CHUNK
	var lx := fposmod(me.x, c)
	var lz := fposmod(me.z, c)
	var road := CityGen.ROAD * 0.5
	var band_lo := road + 0.8
	var band_hi := road + CityGen.PAVEMENT - 0.8
	var near_x_edge := lx < band_hi + 0.5 or lx > c - band_hi - 0.5   # on a pavement running along z
	var near_z_edge := lz < band_hi + 0.5 or lz > c - band_hi - 0.5   # on a pavement running along x
	var city := get_tree().get_first_node_in_group("city") as City
	if city and not near_x_edge and not near_z_edge:
		# Inside a block (a park, a plaza): wander nearby.
		var g := me + Vector3(_rng.randf_range(-18, 18), 0, _rng.randf_range(-18, 18))
		g.x = clampf(g.x, me.x - lx + band_hi + 2.0, me.x - lx + c - band_hi - 2.0)
		g.z = clampf(g.z, me.z - lz + band_hi + 2.0, me.z - lz + c - band_hi - 2.0)
		return g
	var dist := _rng.randf_range(8.0, 30.0) * (1.0 if _rng.randf() < 0.5 else -1.0)
	var g := me
	if near_x_edge and (not near_z_edge or _rng.randf() < 0.5):
		# Walk along z; keep x in the pavement band of that edge.
		var off := clampf(lx if lx < c * 0.5 else c - lx, band_lo, band_hi)
		g.x = me.x - lx + (off if lx < c * 0.5 else c - off)
		g.z = me.z + dist
	else:
		var off := clampf(lz if lz < c * 0.5 else c - lz, band_lo, band_hi)
		g.z = me.z - lz + (off if lz < c * 0.5 else c - off)
		g.x = me.x + dist
	# Stay on this block's pavement: a walk across a junction would cross
	# the road. Stop short of the corner instead.
	var lo_x := me.x - lx + band_lo
	var hi_x := me.x - lx + c - band_lo
	var lo_z := me.z - lz + band_lo
	var hi_z := me.z - lz + c - band_lo
	g.x = clampf(g.x, lo_x, hi_x)
	g.z = clampf(g.z, lo_z, hi_z)
	if Vector2(g.x - me.x, g.z - me.z).length() < 2.0:
		return Vector3.INF
	return g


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
	if _react_step(dt):
		return
	if cowering > 0.0:
		cowering -= dt
		_walk(Vector3.ZERO, 0.0, dt)
		if cowering <= 0.0:
			anim.set_locomotion(_base_set())
		return
	if _react > 0.0:
		_react -= dt
		_walk(Vector3.ZERO, 0.0, dt)
		return
	_panic_t += dt
	if _plan != "":
		_indoor_step(dt)
		return
	var me := ragdoll.home.origin
	_track_threat(dt)
	var away := me - threat
	away.y = 0.0
	if away.length() < 0.1:
		away = Vector3(_rng.randf_range(-1, 1), 0, _rng.randf_range(-1, 1))
	# A shop door close by and away from the danger: in, and hide there.
	_shelter_check -= dt
	if _will_hide and _shelter == Vector3.INF and _shelter_check <= 0.0:
		_shelter_check = 0.6
		var city := get_tree().get_first_node_in_group("city") as City
		if city:
			_shelter = city.shelter_door(me, threat, Tuning.number("crowd.shelter_m", 18.0))
	if _shelter != Vector3.INF:
		var to := _shelter - me
		to.y = 0.0
		if to.length() < 0.9:
			# A room behind the door: in, and hide there; else out of the story.
			var found := Interior.room_at_door(get_tree(), _shelter)
			if not found.is_empty():
				indoor = found[0]
				room_i = found[1]
				set_meta("indoors", true)
				_shelter = Vector3.INF
				_start_indoor((found[0] as Interior).plan_from_door(room_i, threat))
				return
			_hide()
			return
		_walk(_slide(to.normalized(), me), _run_speed, dt)
		return
	var dir := _flee_dir(away.normalized(), me)
	# Now and then a look back at what they're running from (a few steps
	# backward, facing it), then they turn and sprint.
	_glance -= dt
	var face := Vector3.ZERO
	var spd := _run_speed
	if _glance <= 0.0:
		_glance = _rng.randf_range(3.0, 7.0)
	elif _glance < 0.55 and away.length() > 8.0:
		face = -away
		spd *= 0.55
	# Scrambling away close to it, some go down.
	if away.length() < 15.0 and _rng.randf() < dt * Tuning.number("crowd.trip_per_s", 0.04):
		_trip(dir)
		return
	_walk(dir, spd, dt, face)
	if away.length() > Tuning.number("crowd.safe_m", 40.0) and _panic_t > Tuning.number("crowd.panic_min_s", 6.0):
		state = "calm"


var _shelter := Vector3.INF
var _shelter_check := 0.0
var _will_hide := false
var _flee_axis := Vector3.ZERO
var _glance := 2.0


## The danger moves: if you're close and in plain sight (not disguised),
## they run from where you are now, not from where it started.
func _track_threat(dt: float) -> void:
	var pl := get_tree().get_first_node_in_group("player") as Node3D
	if pl == null or bool(pl.get("disguised")):
		return
	var d := pl.global_position.distance_to(ragdoll.home.origin)
	if d < Tuning.number("crowd.track_m", 35.0):
		threat = threat.lerp(pl.global_position, 1.0 - exp(-4.0 * dt))


## Which way to run: down the street (the pavement axes) away from the
## danger rather than straight at a shopfront, keeping to a chosen way
## unless it turns toward the threat or a wall closes it.
func _flee_dir(away: Vector3, me: Vector3) -> Vector3:
	var best := away
	var bs := -INF
	for cand: Vector3 in [away, Vector3.RIGHT, Vector3.LEFT, Vector3.FORWARD, Vector3.BACK]:
		var sc := cand.dot(away)
		if sc < -0.1:
			continue
		if _blocked_ahead(me, cand, 4.0):
			sc -= 2.0
		if _flee_axis != Vector3.ZERO and cand.dot(_flee_axis) > 0.95:
			sc += 0.35  # keep running the way you chose
		if cand != away:
			sc += 0.15  # streets run on the axes
		if sc > bs:
			bs = sc
			best = cand
	_flee_axis = best
	return _slide(best, me)


func _blocked_ahead(me: Vector3, dir: Vector3, dist: float) -> bool:
	var q := PhysicsRayQueryParameters3D.create(me + Vector3.UP, me + Vector3.UP + dir * dist, WALL_MASK)
	return not ragdoll.get_world_3d().direct_space_state.intersect_ray(q).is_empty()


## Slide along whatever is right in front.
func _slide(dir: Vector3, me: Vector3) -> Vector3:
	var q := PhysicsRayQueryParameters3D.create(me + Vector3.UP, me + Vector3.UP + dir * 2.0, WALL_MASK)
	var hit := ragdoll.get_world_3d().direct_space_state.intersect_ray(q)
	if hit.is_empty():
		return dir
	var n: Vector3 = hit["normal"]
	n.y = 0.0
	var along := dir - n * dir.dot(n)
	return (along.normalized() if along.length() > 0.1 else n.cross(Vector3.UP)).normalized()


func _start_indoor(p: Dictionary) -> void:
	if p.is_empty():
		return
	_plan = p["mode"]
	_path = (p["path"] as Array).duplicate()
	_spot = int(p.get("spot", -1))
	_hiding = false
	if anim:
		anim.set_locomotion(_base_set())


## Following the plan: run the path, then crouch out of sight (hide) or
## carry on fleeing down the street (out). Cornered where they hide, some
## bolt for the door; when it has been quiet a while they stand again.
func _indoor_step(dt: float) -> void:
	var me := ragdoll.home.origin
	if not _path.is_empty():
		var to: Vector3 = (_path[0] as Vector3) - me
		to.y = 0.0
		if to.length() < 0.3:
			_path.pop_front()
		else:
			_walk(to.normalized(), minf(_run_speed, Tuning.number("interior.run_speed", 3.6)), dt)
		return
	if _plan == "out":
		# Out on the pavement: an ordinary runner now.
		_plan = ""
		_leave_room()
		return
	var face := threat - me
	face.y = 0.0
	if not _hiding:
		_hiding = true
		_hid_t = 0.0
		if anim:
			anim.set_locomotion("crouch")
	_hid_t += dt
	_walk(Vector3.ZERO, 0.0, dt, face)
	var pd := _player_dist()
	if pd < Tuning.number("interior.cornered_m", 1.8) and not is_staff and is_instance_valid(indoor) \
			and _rng.randf() < dt * Tuning.number("interior.bolt_per_s", 1.5):
		# Found: scream and run for the door.
		Voices.scream(ragdoll)
		indoor.release(room_i, _spot)
		_spot = -1
		var r: Dictionary = indoor.rooms[room_i]
		var ex_in: Vector2 = r["exit_in"]
		var ex_out: Vector2 = r["exit_out"]
		_start_indoor({"mode": "out", "path": [indoor._p(ex_in.x, ex_in.y, 0.0), indoor._p(ex_out.x, ex_out.y, 0.0)]})
		return
	if pd > Tuning.number("interior.calm_m", 25.0) and _hid_t > Tuning.number("interior.calm_s", 15.0):
		# Quiet again: up, and stay put looking about.
		state = "calm"
		_plan = ""
		_hiding = false
		if is_instance_valid(indoor):
			indoor.release(room_i, _spot)
		_spot = -1
		if anim:
			anim.set_locomotion(_base_set())
		set_activity("look", 99999.0, me + ragdoll.home.basis.z)


func _leave_room() -> void:
	if is_instance_valid(indoor):
		indoor.release(room_i, _spot)
	indoor = null
	room_i = -1
	_spot = -1
	_hiding = false
	remove_meta("indoors")
	_flee_axis = Vector3.ZERO
	_will_hide = false  # out of one shop: not straight into the next


## Into the shop and out of the story (City keeps the street peopled).
func _hide() -> void:
	Sfx.at(ragdoll, "punch_whiff", ragdoll.home.origin + Vector3.UP, {"pitch": 1.6, "volume_db": -12.0})
	ragdoll.queue_free()


## Down in the scramble: they sprawl forward and get up again (Ragdoll).
func _trip(dir: Vector3) -> void:
	ragdoll.go_physical()
	ragdoll.wake()
	ragdoll.knock_out(0.7)
	for seg in ["torso_upper", "head"]:
		if ragdoll.bodies.has(seg):
			var b := ragdoll.bodies[seg] as RigidBody3D
			ragdoll._pending_impulses.append([b, (dir * 3.5 + Vector3.DOWN * 0.5) * b.mass, Vector3.ZERO])
	Voices.scream(ragdoll)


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
	anim.set_move(Vector2(_vel.dot(right), _vel.dot(fwd)), crouch_k)
	anim.step(dt)
	ragdoll.pose_params = {"anim": anim.r, "anim_root": anim.root}
