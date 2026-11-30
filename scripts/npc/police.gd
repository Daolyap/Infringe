class_name Police
extends Civilian
## A police officer (heat 1, M4). Same body and motion as a civilian (the
## pistol clip set, a navy uniform tint), different head:
##
##   respond  run toward the Reaper (or where they were last seen)
##   engage   in range with a clear line: stop, face, aim, fire in bursts
##            (hitscan from the gun with spread: tighter close up, looser
##            the faster you move), take a breath, repeat
##   leave    heat dropped to 0: walk off and get despawned by Dispatch
##
## Police never panic. Shots alarm nearby civilians. Numbers: "police".

const UNIFORM := {"cloth": Color(0.22, 0.27, 0.42), "shoes": Color(0.25, 0.25, 0.25)}
## Heavy response (3+ stars): near-black kit, rifles.
const SWAT := {"cloth": Color(0.12, 0.13, 0.14), "shoes": Color(0.15, 0.15, 0.15)}
## A gang's colours (scenario targets, role "guilty").
const GANG := {"cloth": Color(0.42, 0.14, 0.12), "shoes": Color(0.2, 0.2, 0.2)}
## Soldiers at the top alert: olive drab, rifles, better shots, harder hits.
const ARMY := {"cloth": Color(0.33, 0.37, 0.22), "shoes": Color(0.18, 0.16, 0.12)}

## Waits where it stands until it sees you (within `police.engage_m`), is
## hurt, or hears violence nearby (a gang holding a street).
var passive := false
## "police", "swat" or "gang".
var unit := "police"
var _contact := false

var target: Node3D
## Fighting someone other than you (a rival gang, the police vs a gang:
## EventDirector). While `foe` lives it is the target; then the next of
## `foes`; with none left, back to you only if `hostile_to_player`.
var foe: Ragdoll
var foes: Array[Ragdoll] = []
var hostile_to_player := true
var _aim := 0.0
var _burst_left := 0
var _shot_t := 0.0
var _rest := 0.0
var _last_seen := Vector3.INF
var _sees := false
var _gun: Node3D
var _gun_dir := Vector3.FORWARD  ## barrel direction in the hand's frame


static func spawn_officer(parent: Node, xf: Transform3D, rng: RandomNumberGenerator, role := "police", look: Dictionary = UNIFORM, p_unit := "") -> Police:
	var p := Police.new()
	p.unit = p_unit if p_unit != "" else ("police" if role == "police" else "gang")
	p.name = p.unit.capitalize()
	p.anim_role = "swat" if p.heavy() else "police"
	p.passive = role != "police"
	# Armed units wear full clothing (a bare-midriff sports top reads wrong in uniform).
	var v := Ragdoll.random_civilian(rng)
	while v == "civ_f_sport":
		v = Ragdoll.random_civilian(rng)
	var r := Ragdoll.spawn(parent, v, xf, {"role": role, "look": look})
	p.ragdoll = r
	r.add_child(p)
	return p


## Rifle units (SWAT, the army): rifle clips, carbines, their own numbers.
func heavy() -> bool:
	return unit == "swat" or unit == "army"


## A per-unit number: "police.<unit>_<name>" for heavy units, else `base`.
func _unit_k(name: String, base: String, fallback: float) -> float:
	if heavy():
		return Tuning.number("police.%s_%s" % [unit, name], Tuning.number("police.swat_" + name, fallback))
	return Tuning.number(base, fallback)


func _ready() -> void:
	super._ready()
	add_to_group("police")
	_run_speed = Tuning.number("police.run_speed", 4.6) * _rng.randf_range(0.9, 1.1)
	_rest = _rng.randf_range(0.2, 1.0)
	_make_gun()
	# Hit by the Reaper: whatever they were doing, now they fight you.
	ragdoll.hit_taken.connect(func(_s: String, e: float, _p: Vector3, _d: Vector3) -> void:
		if e > 40.0 and ragdoll.has_meta("blame_frame") and Engine.get_physics_frames() - int(ragdoll.get_meta("blame_frame")) < 30:
			provoke())


## Police don't panic; violence only tells them where you are.
func alarm(at: Vector3, _delay: float) -> void:
	if state == "calm":
		_last_seen = at
	if passive and is_instance_valid(ragdoll) and ragdoll.home.origin.distance_to(at) < 30.0:
		_contact = true


func _physics_process(dt: float) -> void:
	var _pt := Prof.t0()
	_prof_physics_process(dt)
	Prof.add("police", _pt)


func _prof_physics_process(dt: float) -> void:
	if not is_instance_valid(ragdoll) or not ragdoll.is_alive() or anim == null:
		return
	if ragdoll.dying:
		_dying(dt)
		return
	_pick_foe()
	if foe == null and (target == null or not is_instance_valid(target)):
		target = get_tree().get_first_node_in_group("player") as Node3D
	if foe == null and not hostile_to_player:
		_walk(Vector3.ZERO, 0.0, dt)
		_drive(dt)
		return
	# You're disguised: they've lost you, but they search the area you were
	# in, walking among the people there; one close by with a clear look
	# grows suspicious (Reaper.suspicion). Keep moving, keep your distance.
	if foe == null and target is Reaper and (target as Reaper).disguised:
		var rp := target as Reaper
		var d := ragdoll.home.origin.distance_to(rp.global_position)
		var to := rp.global_position - ragdoll.home.origin
		to.y = 0.0
		if d > Tuning.number("disguise.spot_m", 7.0) * 0.6 and d < Tuning.number("disguise.search_m", 35.0):
			_walk(to.normalized(), Tuning.number("disguise.search_speed", 1.6), dt)
		else:
			_walk(Vector3.ZERO, 0.0, dt, to)
		if d < Tuning.number("disguise.spot_m", 7.0) and _line_of_sight():
			rp.suspicion += dt / maxf(Tuning.number("disguise.spot_s", 2.5), 0.1)
		_drive(dt)
		return
	var cam := get_viewport().get_camera_3d()
	var far := cam != null and cam.global_position.distance_to(ragdoll.home.origin) > Tuning.number("police.lod_m", 70.0)
	_think_acc += dt
	if far and _think_acc < 0.2:
		_drive(dt)
		return
	var step := _think_acc
	_think_acc = 0.0
	if passive and not _contact and target != null and foe == null:
		if ragdoll.home.origin.distance_to(_tpos()) < Tuning.number("police.engage_m", 32.0) and _line_of_sight():
			_contact = true
		_walk(Vector3.ZERO, 0.0, step)
	elif state == "leave" or target == null or (foe == null and bool(target.get("down"))):
		state = "leave"
		_leave(step)
	else:
		_hunt(step)
	_drive(dt)


func give_up() -> void:
	state = "leave"


func _eye() -> Vector3:
	return ragdoll.segment_position("head") if ragdoll.bodies.has("head") else ragdoll.home.origin + Vector3.UP * 1.6


func _engage_m() -> float:
	return _unit_k("engage_m", "police.engage_m", 32.0)


func _pick_foe() -> void:
	if foe != null and (not is_instance_valid(foe) or not foe.is_alive() or foe.dying):
		foe = null
	while foe == null and not foes.is_empty():
		var f: Ragdoll = foes.pop_front()
		if is_instance_valid(f) and f.is_alive() and not f.dying:
			foe = f
	if foe:
		target = foe


## Turn on the Reaper (they hit you, or you hit them).
func provoke() -> void:
	foe = null
	foes.clear()
	hostile_to_player = true
	_contact = true
	target = get_tree().get_first_node_in_group("player") as Node3D


## Where the target stands (feet).
func _tpos() -> Vector3:
	if foe:
		var p := foe.segment_position("torso_lower")
		return Vector3(p.x, foe.home.origin.y, p.z)
	return target.global_position


func _target_point() -> Vector3:
	if foe:
		return foe.segment_position("torso_upper")
	return target.global_position + Vector3.UP * 1.2


func _line_of_sight() -> bool:
	var q := PhysicsRayQueryParameters3D.create(_eye(), _target_point(), 1)
	var hit := ragdoll.get_world_3d().direct_space_state.intersect_ray(q)
	return hit.is_empty() or hit["collider"] == target


func _hunt(dt: float) -> void:
	state = "respond"
	var me := ragdoll.home.origin
	var to := _target_point() - me
	to.y = 0.0
	var d := to.length()
	_sees = d < _engage_m() * 1.5 and _line_of_sight()
	if _sees:
		_last_seen = _tpos()
	var can_fight := ragdoll.bodies.has("hand_r") and not ragdoll.damage.severed.has("hand_r") \
			and not ragdoll.damage.severed.has("forearm_r") and not ragdoll.damage.severed.has("upperarm_r") \
			and not ragdoll.damage.destroyed.has("hand_r")
	if _sees and d < _engage_m() and can_fight:
		state = "engage"
		# Close the gap a little if you're far, back off if you're on top of them.
		var keep := Tuning.number("police.keep_m", 12.0)
		var dir := Vector3.ZERO
		var spd := 0.0
		if d < keep * 0.5:
			dir = -to.normalized()
			spd = 1.4
		# Back off (or hold) while keeping the gun on you.
		_walk(dir, spd, dt, to)
		_shoot(dt, d)
		return
	_aim = 0.0
	var goal := _last_seen if _last_seen != Vector3.INF else _tpos()
	var go := goal - me
	go.y = 0.0
	if go.length() < 2.0:
		_walk(Vector3.ZERO, 0.0, dt)
		_last_seen = _tpos()  # lost them: head for where they really are
		return
	var dir := _steer(go.normalized())
	_walk(dir, _run_speed, dt)


func _leave(dt: float) -> void:
	_aim = 0.0
	if target == null:
		_walk(Vector3.ZERO, 0.0, dt)
		return
	var away := ragdoll.home.origin - _tpos()
	away.y = 0.0
	if away.length() < 0.1:
		away = Vector3.FORWARD
	_walk(_steer(away.normalized()), 1.4, dt)


## Feel ahead for walls and slide along them (same as a fleeing civilian).
func _steer(dir: Vector3) -> Vector3:
	var me := ragdoll.home.origin
	var q := PhysicsRayQueryParameters3D.create(me + Vector3.UP, me + Vector3.UP + dir * 2.5, WALL_MASK)
	var hit := ragdoll.get_world_3d().direct_space_state.intersect_ray(q)
	if hit.is_empty() or hit["collider"] == target:
		return dir
	var n: Vector3 = hit["normal"]
	n.y = 0.0
	var along := dir - n * dir.dot(n)
	return (along.normalized() if along.length() > 0.1 else n.cross(Vector3.UP)).normalized()


func _face(to: Vector3, dt: float) -> void:
	var home := ragdoll.home
	var yaw := lerp_angle(home.basis.get_euler().y, atan2(to.x, to.z), 1.0 - exp(-10.0 * dt))
	ragdoll.home = Transform3D(Basis(Vector3.UP, yaw), home.origin)


func _shoot(dt: float, dist: float) -> void:
	_aim += dt
	if _aim < Tuning.number("police.aim_s", 0.7):
		return
	if _burst_left <= 0:
		_rest -= dt
		if _rest > 0.0:
			return
		_burst_left = int(_unit_k("burst", "police.burst", 3)) - _rng.randi_range(0, 1)
		_shot_t = 0.0
	_shot_t -= dt
	if _shot_t > 0.0:
		return
	_shot_t = Tuning.number("police.burst_gap_s", 0.14) * _rng.randf_range(0.8, 1.3)
	_burst_left -= 1
	if _burst_left <= 0:
		_rest = _rng.randf_range(Tuning.number("police.rest_min_s", 0.8), Tuning.number("police.rest_max_s", 1.8))
	fire(dist)


## One round at the target (the Reaper or a foe). Returns true on a hit.
func fire(dist: float) -> bool:
	var muzzle := muzzle_point()
	var aim_at := _target_point() + Vector3.UP * _rng.randf_range(-0.4, 0.4)
	var spread := lerpf(Tuning.number("police.spread_near_deg", 0.9), Tuning.number("police.spread_far_deg", 1.8), clampf(dist / 40.0, 0.0, 1.0))
	if passive:
		spread *= Tuning.number("police.gang_spread_mult", 1.6)  # thugs, not trained shots
	elif heavy():
		spread *= _unit_k("spread_mult", "", 0.7)
	var tv: Variant = target.get("velocity") if foe == null else null
	if tv is Vector3:
		spread += (tv as Vector3).length() * 0.35
	var dir := (aim_at - muzzle).normalized()
	var side := dir.cross(Vector3.UP).normalized()
	var up := side.cross(dir).normalized()
	var r := deg_to_rad(spread) * sqrt(_rng.randf())
	var a := _rng.randf() * TAU
	dir = (dir + (side * cos(a) + up * sin(a)) * tan(r)).normalized()
	var end := muzzle + dir * 150.0
	# At the Reaper, rounds only meet the world and you; at another person
	# they hit whoever is in the way (bystanders included).
	var q := PhysicsRayQueryParameters3D.create(muzzle, end, 1 if foe == null else 1 | 2)
	var own: Array[RID] = []
	for b: RigidBody3D in ragdoll.bodies.values():
		own.append(b.get_rid())
	q.exclude = own
	var hit := ragdoll.get_world_3d().direct_space_state.intersect_ray(q)
	var struck := false
	if not hit.is_empty():
		end = hit["position"]
		if hit["collider"] is SegmentBody:
			var sb := hit["collider"] as SegmentBody
			sb.ragdoll.take_hit(sb.segment, Tuning.number("police.round_j", 700.0), true, end, dir, dir * 25.0)
			struck = sb.ragdoll == foe
		elif hit["collider"] == target and target.has_method("take_damage"):
			target.call("take_damage", Tuning.number("police.shot_damage", 7.0) * (_unit_k("damage_mult", "", 1.6) if heavy() else 1.0), muzzle)
			struck = true
	var tr := get_tree().get_first_node_in_group("tracers") as Tracers
	if tr:
		tr.shot(muzzle, end)
	Sfx.at(ragdoll, "rifle_shot" if heavy() else "police_shot", muzzle)
	var crowd := get_tree().get_first_node_in_group("crowd") as Crowd
	if crowd and _rng.randf() < 0.3:
		crowd.alarm(muzzle, 25.0)
	return struck


func muzzle_point() -> Vector3:
	if _gun and is_instance_valid(_gun):
		return _gun.global_transform * Vector3(0, 0, -0.2)
	return _eye()


func sees_target() -> bool:
	return _sees


## A plain black service pistol (or a carbine) in the right hand. Placed and
## aimed every frame (`_process`): at the Reaper while engaging, else along
## the forearm. Fixed to the hand's own axes it pointed wherever the clip
## bent the wrist (owner: "guns are held strangely").
func _make_gun() -> void:
	if not ragdoll.bodies.has("hand_r"):
		return
	_gun = Node3D.new()
	_gun.name = "Gun"
	_gun.top_level = true
	ragdoll.add_child(_gun)
	var mat := StandardMaterial3D.new()
	mat.albedo_color = Color(0.06, 0.06, 0.065)
	mat.roughness = 0.45
	mat.metallic = 0.6
	var parts: Array = [[Vector3(0.03, 0.032, 0.19), Vector3(0, 0.02, -0.07)], [Vector3(0.028, 0.1, 0.045), Vector3(0, -0.035, 0.0)]]
	if heavy():
		# A carbine: receiver, barrel, magazine, stock.
		parts = [[Vector3(0.05, 0.07, 0.36), Vector3(0, 0.02, -0.1)], [Vector3(0.025, 0.025, 0.3), Vector3(0, 0.035, -0.42)],
			[Vector3(0.035, 0.14, 0.05), Vector3(0, -0.07, -0.12)], [Vector3(0.04, 0.08, 0.2), Vector3(0, -0.005, 0.18)]]
	for part: Array in parts:
		var mi := MeshInstance3D.new()
		var bm := BoxMesh.new()
		bm.size = part[0]
		bm.material = mat
		mi.mesh = bm
		mi.position = part[1]
		mi.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
		_gun.add_child(mi)
	_place_gun()


func _process(_dt: float) -> void:
	if _gun:
		_place_gun()


func _place_gun() -> void:
	if not is_instance_valid(ragdoll) or not ragdoll.bodies.has("hand_r") or ragdoll.damage.severed.has("hand_r") \
			or ragdoll.damage.destroyed.has("hand_r") or not ragdoll.is_alive():
		# Dropped: it falls with the hand's last place, then stays hidden.
		_gun.visible = ragdoll.is_alive() if is_instance_valid(ragdoll) else false
		return
	var hand := ragdoll.segment_position("hand_r")
	var dir := hand - ragdoll.segment_position("forearm_r")
	if state == "engage" and target and is_instance_valid(target):
		dir = _target_point() - hand
	if dir.length() < 0.01:
		return
	dir = dir.normalized()
	_gun.global_transform = Transform3D(Basis.looking_at(dir, Vector3.UP if absf(dir.y) < 0.95 else Vector3.RIGHT), hand + dir * 0.05)
