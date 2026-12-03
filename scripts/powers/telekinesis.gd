class_name Telekinesis
extends Node3D
## Telekinesis (M4, power 2). A child of the Reaper; acts while
## `reaper.power == "telekinesis"`. Reads the Reaper's intent.
##
##   secondary (hold)  lift: what's under the crosshair (out to tk.reach) and
##                     whatever loose is around it (tk.cluster_m, up to
##                     tk.max_items) float up in front of you; let go to drop
##   primary tap       fling everything held at what you're aiming at
##   primary hold      (while lifting) squeeze: held people are pulled apart,
##                     arms first, then legs, and at the end their bodies burst
##   primary tap, empty-handed: a push, a cone of force that throws people
##                     and things away from you
##
## Numbers: data/tuning.json "tk".

signal flung(count: int)
signal squeezed(people: int)

var reaper: Reaper
## Held things: {rb, ragdoll (or null), slot (Vector2, in the view plane)}.
var held: Array[Dictionary] = []
var _primary_was := false
var _secondary_was := false
var _press_t := 0.0
var _squeeze := 0.0
var _torn := {}  # ragdoll id -> stage reached (0 none, 1 arms, 2 legs, 3 burst)
var _cooldown := 0.0


func _ready() -> void:
	reaper = get_parent() as Reaper


func active() -> bool:
	return reaper.power == "telekinesis"


func squeeze() -> float:
	return _squeeze


func holding() -> bool:
	return not held.is_empty()


func _physics_process(dt: float) -> void:
	_cooldown = maxf(0.0, _cooldown - dt)
	if not active() or reaper.down:
		if not held.is_empty():
			drop()
		_primary_was = false
		_secondary_was = false
		return
	var it := reaper.intent
	var primary := bool(it.get("primary", false))
	var secondary := bool(it.get("secondary", false))
	if secondary and not _secondary_was:
		lift()
	elif not secondary and _secondary_was and not held.is_empty():
		drop()
	_prune()
	if primary:
		_press_t += dt
		if not held.is_empty() and _press_t > Tuning.number("tk.squeeze_after_s", 0.3):
			_squeeze = minf(1.0, _squeeze + dt / maxf(Tuning.number("tk.squeeze_s", 1.2), 0.05))
			_tear()
	if _primary_was and not primary:
		if _squeeze > 0.0:
			_finish_squeeze()
		elif not held.is_empty():
			fling()
		elif _cooldown <= 0.0:
			push()
			_cooldown = Tuning.number("tk.push_cooldown_s", 0.5)
		_press_t = 0.0
		_squeeze = 0.0
	if not held.is_empty():
		_hold(dt)
	_primary_was = primary
	_secondary_was = secondary


func _view() -> Array:
	var cam := reaper.camera
	return [cam.global_position, -cam.global_basis.z]


## Where the crosshair lands (world), out to `reach`.
func aim_point(reach: float) -> Vector3:
	var v := _view()
	var q := PhysicsRayQueryParameters3D.create(v[0], (v[0] as Vector3) + (v[1] as Vector3) * reach, 1 | 2 | 4 | 64)
	q.exclude = [reaper.get_rid()]
	var hit := get_world_3d().direct_space_state.intersect_ray(q)
	return hit["position"] if not hit.is_empty() else (v[0] as Vector3) + (v[1] as Vector3) * reach


## Pick up what's under the crosshair and the loose things around it.
func lift() -> int:
	var reach := Tuning.number("tk.reach", 45.0)
	var v := _view()
	var space := get_world_3d().direct_space_state
	var q := PhysicsRayQueryParameters3D.create(v[0], (v[0] as Vector3) + (v[1] as Vector3) * reach, 1 | 2 | 4 | 64)
	q.exclude = [reaper.get_rid()]
	var hit := space.intersect_ray(q)
	var centre: Vector3 = hit["position"] if not hit.is_empty() else Vector3.INF
	# A near miss still picks up what's beside the line (a fat probe along the view).
	if hit.is_empty() or not (hit["collider"] is RigidBody3D):
		var sq := PhysicsShapeQueryParameters3D.new()
		var s := SphereShape3D.new()
		s.radius = 0.8
		sq.shape = s
		sq.collision_mask = 2 | 4 | 64 | 1
		sq.exclude = [reaper.get_rid()]
		var end := centre if centre != Vector3.INF else (v[0] as Vector3) + (v[1] as Vector3) * reach
		var n := int((end - (v[0] as Vector3)).length() / 0.8)
		for i in range(2, n + 1):
			sq.transform = Transform3D(Basis(), (v[0] as Vector3) + (v[1] as Vector3) * (i * 0.8))
			var found := false
			for h in space.intersect_shape(sq, 8):
				if h["collider"] is RigidBody3D:
					centre = (h["collider"] as Node3D).global_position
					found = true
					break
			if found:
				break
	if centre == Vector3.INF:
		return 0
	var sq2 := PhysicsShapeQueryParameters3D.new()
	var sph := SphereShape3D.new()
	sph.radius = Tuning.number("tk.cluster_m", 2.5)
	sq2.shape = sph
	sq2.transform = Transform3D(Basis(), centre)
	sq2.collision_mask = 2 | 4 | 64 | 1
	sq2.exclude = [reaper.get_rid()]
	var cands: Array = []
	for h in space.intersect_shape(sq2, 64):
		if h["collider"] is RigidBody3D:
			cands.append(h["collider"])
	cands.sort_custom(func(a: Object, b: Object) -> bool:
		return (a as Node3D).global_position.distance_squared_to(centre) < (b as Node3D).global_position.distance_squared_to(centre))
	var people := {}
	var max_items := int(Tuning.number("tk.max_items", 6))
	var max_kg := Tuning.number("tk.max_kg", 3000.0)
	for c: Object in cands:
		if held.size() >= max_items:
			break
		var rb := c as RigidBody3D
		if rb.mass > max_kg or (rb.freeze and rb.collision_layer == 0):
			continue
		if rb is SegmentBody:
			var r := (rb as SegmentBody).ragdoll
			if people.has(r) or r.damage.destroyed.has((rb as SegmentBody).segment):
				continue
			people[r] = true
			# Lift a person by the chest (or what's left of them).
			var grip: RigidBody3D = rb
			if r.bodies.has("torso_upper") and not r.damage.destroyed.has("torso_upper") and not r.damage.severed.has("torso_upper"):
				grip = r.bodies["torso_upper"]
			r.go_physical()
			r.wake()
			r.knock_out(1.0)
			Conscience.blame(r)
			held.append({"rb": grip, "ragdoll": r})
		else:
			var building := rb.get_parent() as BenchBuilding
			if building and rb.freeze:
				building.break_loose(rb)
			rb.freeze = false
			rb.sleeping = false
			held.append({"rb": rb, "ragdoll": null})
	var lod := get_tree().get_first_node_in_group("physics_lod") as PhysicsLod
	if lod:
		lod.wake_sphere(centre, sph.radius + 1.0)
	_place_slots()
	if not held.is_empty():
		Sfx.at(self, "tk_lift", centre)
	return held.size()


## Spread what's held around a point in front of you (in the view plane).
func _place_slots() -> void:
	var n := held.size()
	for i in n:
		var a := TAU * i / maxf(n, 1)
		var r := 0.0 if n == 1 else 1.1 + 0.25 * n
		held[i]["slot"] = Vector2(cos(a), sin(a) * 0.6) * r


func _prune() -> void:
	var kept: Array[Dictionary] = []
	for h in held:
		var rb: Variant = h["rb"]
		if is_instance_valid(rb) and not ((rb as RigidBody3D).freeze and (rb as RigidBody3D).collision_layer == 0):
			if h["ragdoll"] == null or is_instance_valid(h["ragdoll"]):
				kept.append(h)
	if kept.size() != held.size():
		held = kept


func _hold(dt: float) -> void:
	var v := _view()
	var cam := reaper.camera
	var t := Time.get_ticks_msec() / 1000.0
	var pull := 1.0 - _squeeze * 0.85  # squeezing draws everything into one point
	var front: Vector3 = (v[0] as Vector3) + (v[1] as Vector3) * Tuning.number("tk.hold_m", 5.5)
	# Raised: what you lift hangs at about eye height, people dangling from the chest.
	front.y = maxf(front.y, (v[0] as Vector3).y + 0.3)
	var w := Tuning.number("tk.hold_stiffness", 9.0)
	var blend := clampf(dt * 10.0, 0.0, 1.0)
	for i in held.size():
		var h: Dictionary = held[i]
		var rb := h["rb"] as RigidBody3D
		var slot: Vector2 = h.get("slot", Vector2.ZERO)
		var goal := front + (cam.global_basis.x * slot.x + cam.global_basis.y * slot.y) * pull
		goal.y += sin(t * 2.0 + i) * 0.12 * (1.0 - _squeeze)
		var want := (goal - rb.global_position) * w
		# Squeezing shakes them in the grip.
		if _squeeze > 0.0:
			want += Vector3(FxRng.randf_range(-1, 1), FxRng.randf_range(-1, 1), FxRng.randf_range(-1, 1)) * _squeeze * 3.0
		rb.linear_velocity = rb.linear_velocity.lerp(want, blend)
		rb.angular_velocity = rb.angular_velocity * 0.92 + Vector3(0.0, 0.6, 0.0) * (1.0 - _squeeze) * dt
		if h["ragdoll"] != null:
			var r := h["ragdoll"] as Ragdoll
			r.knock_out(0.5)
			r.wake()
			# The rest of the body hangs from the grip, but lighter than gravity: they float.
			for b: RigidBody3D in r.bodies.values():
				if b != rb and not b.freeze and b.collision_layer != 0:
					b.linear_velocity = b.linear_velocity.lerp(want, blend * 0.55)
	if _squeeze > 0.0:
		reaper.add_shake(0.004 + 0.01 * _squeeze)


## Let go: everything falls.
func drop() -> void:
	held.clear()
	_squeeze = 0.0


## Throw everything held at the crosshair.
func fling() -> int:
	var n := held.size()
	var target := aim_point(Tuning.number("tk.reach", 45.0) * 2.0)
	var speed := Tuning.number("tk.fling_speed", 42.0)
	for h in held:
		var rb := h["rb"] as RigidBody3D
		var dir := (target - rb.global_position).normalized()
		if h["ragdoll"] != null:
			var r := h["ragdoll"] as Ragdoll
			r.knock_out(Tuning.number("strength.thrown_ko_s", 3.0))
			r.boost_impacts(Tuning.number("strength.thrown_impact_k", 6.0), 2.5)
			for b: RigidBody3D in r.bodies.values():
				if not b.freeze and b.collision_layer != 0:
					b.linear_velocity = dir * speed * (1.0 if b == rb else 0.85)
		else:
			rb.linear_velocity = dir * speed
			rb.angular_velocity = Vector3(FxRng.randf_range(-3, 3), FxRng.randf_range(-3, 3), FxRng.randf_range(-3, 3))
	if n > 0:
		Sfx.at(self, "tk_fling", target)
		var c := get_tree().get_first_node_in_group("conscience") as Conscience
		if c:
			c.violence(target, 10.0, 6.0)
	held.clear()
	flung.emit(n)
	return n


## Pull the held apart as the squeeze builds: arms, then legs, then the body bursts.
func _tear() -> void:
	for h in held:
		if h["ragdoll"] == null:
			continue
		var r := h["ragdoll"] as Ragdoll
		var id := r.get_instance_id()
		var stage := int(_torn.get(id, 0))
		var want := 0
		if _squeeze >= 0.35:
			want = 1
		if _squeeze >= 0.7:
			want = 2
		if _squeeze >= 1.0:
			want = 3
		while stage < want:
			stage += 1
			match stage:
				1: _rip(r, ["upperarm_l", "upperarm_r"])
				2: _rip(r, ["thigh_l", "thigh_r"])
				3: _burst(r)
		_torn[id] = stage


func _rip(r: Ragdoll, segs: Array) -> void:
	var centre := r.segment_position("torso_upper") if r.bodies.has("torso_upper") else r.global_position
	for seg: String in segs:
		if not r.joints.has(seg):
			continue
		r.sever(seg)
		var out := r.segment_position(seg) - centre
		out = (out.normalized() if out.length() > 0.05 else Vector3.UP) * Tuning.number("tk.rip_speed", 9.0)
		for s in r.plan.subtree(seg):
			if r.bodies.has(s):
				var b := r.bodies[s] as RigidBody3D
				if not b.freeze:
					b.linear_velocity = out + Vector3.UP * 2.0
	reaper.add_shake(0.02)
	var hs := get_tree().get_first_node_in_group("hitstop") as HitStop
	if hs:
		hs.kick(Tuning.number("feel.hitstop_sever_ms", 110.0) * 0.6)


func _burst(r: Ragdoll) -> void:
	for seg in ["torso_upper", "head"]:
		if r.bodies.has(seg) and not r.damage.destroyed.has(seg):
			r.take_hit(seg, Tuning.number("tk.burst_j", 30000.0), true, r.segment_position(seg), Vector3.UP, Vector3.ZERO)


func _finish_squeeze() -> void:
	var people := 0
	for h in held:
		if h["ragdoll"] != null:
			people += 1
	squeezed.emit(people)
	# What's left falls (or, fully squeezed, is already in pieces).
	held.clear()
	_torn.clear()


## Empty-handed: a cone of force away from you.
func push() -> int:
	var v := _view()
	var from: Vector3 = v[0]
	var dir: Vector3 = v[1]
	var reach := Tuning.number("tk.push_m", 14.0)
	var cone := cos(deg_to_rad(Tuning.number("tk.push_cone_deg", 28.0)))
	var space := get_world_3d().direct_space_state
	var q := PhysicsShapeQueryParameters3D.new()
	var sph := SphereShape3D.new()
	sph.radius = reach
	q.shape = sph
	q.transform = Transform3D(Basis(), from)
	q.collision_mask = 2 | 4 | 64 | 1
	q.exclude = [reaper.get_rid()]
	var lod := get_tree().get_first_node_in_group("physics_lod") as PhysicsLod
	if lod:
		lod.wake_sphere(from + dir * reach * 0.5, reach * 0.6)
	var people := {}
	var n := 0
	var speed := Tuning.number("tk.push_speed", 22.0)
	for h in space.intersect_shape(q, 256):
		var rb := h["collider"] as RigidBody3D
		if rb == null:
			continue
		var off := rb.global_position - from
		var d := off.length()
		if d < 0.1 or off.normalized().dot(dir) < cone:
			continue
		var k := clampf(1.0 - d / reach, 0.2, 1.0)
		var push_dir := (off.normalized() + Vector3.UP * 0.35).normalized()
		if rb is SegmentBody:
			var r := (rb as SegmentBody).ragdoll
			if people.has(r):
				continue
			people[r] = true
			Conscience.blame(r)
			r.take_hit((rb as SegmentBody).segment, Tuning.number("tk.push_j", 900.0) * k, false, rb.global_position, push_dir, Vector3.ZERO)
			r.knock_out(1.5)
			r.boost_impacts(Tuning.number("strength.thrown_impact_k", 6.0) * 0.6, 1.5)
			for b: RigidBody3D in r.bodies.values():
				if b.collision_layer != 0:
					r._pending_impulses.append([b, push_dir * speed * k * b.mass, Vector3.ZERO])
			n += 1
		elif rb.mass <= Tuning.number("tk.max_kg", 3000.0) * 2.0:
			if rb.freeze and rb.get_parent() is BenchBuilding:
				continue  # standing structure: a push doesn't uproot columns
			rb.freeze = false
			rb.sleeping = false
			rb.apply_central_impulse(push_dir * speed * k * rb.mass * 0.6)
			n += 1
	reaper.add_shake(0.015)
	Sfx.at(self, "tk_push", from + dir * 3.0)
	var c := get_tree().get_first_node_in_group("conscience") as Conscience
	if c:
		c.violence(from + dir * reach * 0.6, reach, 6.0)
	var crowd := get_tree().get_first_node_in_group("crowd") as Crowd
	if crowd and n > 0:
		crowd.alarm(from + dir * 6.0, Tuning.number("crowd.punch_m", 20.0))
	return n
