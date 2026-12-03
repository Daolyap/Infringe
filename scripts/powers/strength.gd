class_name Strength
extends Node3D
## Super strength (PLAN M4, brought forward for testing). A child of the
## Reaper; reads its intent each tick.
##
##   primary    punch: a tap is a jab (strength.jab_j), holding winds up a
##              haymaker (up to strength.haymaker_j at strength.charge_s).
##              People take the blow on the part you hit: limbs tear off,
##              heads and chests burst. Cars and debris fly; building pieces
##              shatter.
##   secondary  hold to grab what you're looking at (a body part, a car, a
##              chunk of building, up to strength.grab_max_kg); let go to
##              throw it along your view. Thrown bodies hurt what they hit.
##   slam       (the Reaper's crouch-in-air) lands as a shockwave: people near
##              the impact take damage falling off with distance.
##
## All numbers are in data/tuning.json "strength".

signal punched(target: Object, energy: float, point: Vector3)

var reaper: Reaper
var held: RigidBody3D
var _charge := 0.0
var _primary_was := false
var _secondary_was := false
var _cooldown := 0.0
## Harvesting the one in your grip (hold E): 0..1.
var harvest := 0.0
signal extracted(r: Ragdoll)


func _ready() -> void:
	reaper = get_parent() as Reaper
	reaper.slammed.connect(_on_slam)
	reaper.landed.connect(_on_land)


func charge() -> float:
	return _charge


func _physics_process(dt: float) -> void:
	if reaper.power != "strength":
		if held:
			held = null
		_charge = 0.0
		_primary_was = false
		_secondary_was = false
		return
	var it := reaper.intent
	var primary := bool(it.get("primary", false))
	var secondary := bool(it.get("secondary", false))
	_cooldown = maxf(0.0, _cooldown - dt)
	# Punch: charge while held, strike on release (a tap strikes at once on release).
	if primary and held == null:
		_charge = minf(1.0, _charge + dt / maxf(Tuning.number("strength.charge_s", 0.6), 0.05))
	if _primary_was and not primary:
		if held:
			_throw()
		elif _cooldown <= 0.0:
			punch(lerpf(Tuning.number("strength.jab_j", 2500.0), Tuning.number("strength.haymaker_j", 16000.0), _charge))
			_cooldown = Tuning.number("strength.cooldown_s", 0.18)
		_charge = 0.0
	# Grab and throw.
	if secondary and not _secondary_was and held == null:
		grab()
	elif not secondary and _secondary_was and held:
		_throw()
	if held:
		_hold(dt)
		_harvest_step(dt, bool(it.get("use", false)))
	else:
		harvest = 0.0
	_primary_was = primary
	_secondary_was = secondary


func _view() -> Array:
	var cam := reaper.camera
	return [cam.global_position, -cam.global_basis.z]


## What the view ray meets within `reach`: {collider, position}. Falls back to
## a fat sphere along the ray so a near miss on a limb still connects.
func target(reach: float) -> Dictionary:
	var v := _view()
	var from: Vector3 = v[0]
	var dir: Vector3 = v[1]
	var space := get_world_3d().direct_space_state
	var q := PhysicsRayQueryParameters3D.create(from, from + dir * reach, 1 | 2 | 4 | 64)
	q.exclude = [reaper.get_rid()]
	var hit := space.intersect_ray(q)
	if not hit.is_empty() and (hit["collider"] is RigidBody3D or hit["collider"] is CityBuilding or hit["collider"] is PropBody):
		return hit
	var sq := PhysicsShapeQueryParameters3D.new()
	var sphere := SphereShape3D.new()
	sphere.radius = Tuning.number("strength.punch_radius", 0.35)
	sq.shape = sphere
	sq.collision_mask = 2 | 4 | 64 | 1
	sq.exclude = [reaper.get_rid()]
	var steps := int(reach / 0.4)
	for i in range(1, steps + 1):
		sq.transform = Transform3D(Basis(), from + dir * (i * 0.4))
		for h in space.intersect_shape(sq, 8):
			if h["collider"] is RigidBody3D:
				return {"collider": h["collider"], "position": (h["collider"] as Node3D).global_position}
	return hit


func punch(energy: float) -> bool:
	var reach := Tuning.number("strength.reach", 2.8)
	var t := target(reach)
	var dir: Vector3 = _view()[1]
	energy += comet_bonus(dir)
	reaper.add_shake(0.01 + energy / 400000.0)
	if t.is_empty():
		Sfx.at(self, "punch_whiff", reaper.camera.global_position)
		return false
	var col: Object = t["collider"]
	var at: Vector3 = t["position"]
	_wake(at)
	if col is PropBody:
		# Street furniture and trees break loose (and fly).
		if energy >= Tuning.number("strength.prop_break_j", 1500.0):
			(col as PropBody).smash(at, 0.6, dir * (4.0 + energy / 1500.0), 1)
		reaper.add_shake(0.015)
		_hitstop(Tuning.number("strength.punch_hitstop_ms", 45.0) * 0.5)
		punched.emit(col, energy, at)
		return true
	if col is CityBuilding:
		# An intact building breaks up into structure; the blow smashes through.
		if energy >= Tuning.number("strength.shatter_j", 6000.0) * 0.5:
			(col as CityBuilding).damage(at, 1.0 + energy / 8000.0, dir * 8.0)
		reaper.add_shake(0.02)
		_hitstop(Tuning.number("strength.punch_hitstop_ms", 45.0) * 0.6)
		punched.emit(col, energy, at)
		return true
	if col is SegmentBody:
		var sb := col as SegmentBody
		var r := sb.ragdoll
		if r.damage.destroyed.has(sb.segment):
			return false
		Conscience.blame(r)
		r.take_hit(sb.segment, energy, true, at, dir, dir * energy * Tuning.number("strength.body_push_per_j", 0.04))
		_hitstop(Tuning.number("strength.punch_hitstop_ms", 45.0))
	elif col is RigidBody3D:
		var rb := col as RigidBody3D
		var building := rb.get_parent() as BenchBuilding
		if building and energy >= Tuning.number("strength.shatter_j", 6000.0):
			building.shatter(rb, dir * 8.0)
			building.call("_cascade")
		else:
			if rb.mass >= 800.0:
				Sfx.at(self, "car_hit", at)
			rb.freeze = false
			rb.sleeping = false
			# Punches from eye height angle down into the ground; lift them a little
			# so heavy things fly instead of grinding along the floor.
			var pd := Vector3(dir.x, maxf(dir.y, 0.0) + 0.25, dir.z).normalized()
			rb.apply_impulse(pd * energy * Tuning.number("strength.prop_push_per_j", 1.3), at - rb.global_position)
			# A car takes the blow too (Fires: enough and it burns, then blows).
			var fires := get_tree().get_first_node_in_group("fires") as Fires
			if fires and rb.is_in_group("cars"):
				fires.hurt(rb, energy / Tuning.number("fire.punch_j_per_dmg", 450.0), at, dir)
		_hitstop(Tuning.number("strength.punch_hitstop_ms", 45.0) * 0.6)
	var cs := get_tree().get_first_node_in_group("conscience") as Conscience
	if cs:
		cs.violence(at, 4.0, 3.0)
	Sfx.at(self, "punch_hit", at)
	punched.emit(col, energy, at)
	var crowd := get_tree().get_first_node_in_group("crowd") as Crowd
	if crowd:
		crowd.alarm(at, Tuning.number("crowd.punch_m", 20.0))
	return true


func grab() -> bool:
	var t := target(Tuning.number("strength.grab_reach", 4.0))
	if not t.is_empty() and t["collider"] is PropBody:
		# Rip it out of the ground: a tree, a bench, a bin, a lamp.
		var torn := (t["collider"] as PropBody).rip(t["position"])
		if torn:
			t = {"collider": torn, "position": torn.global_position}
	elif not t.is_empty() and t["collider"] is CityBuilding:
		# Tear a lump out of the wall (the first grab breaks it into blocks).
		var lump := (t["collider"] as CityBuilding).rip(t["position"])
		if lump:
			t = {"collider": lump, "position": lump.global_position}
	if t.is_empty() or not (t["collider"] is RigidBody3D):
		return false
	var rb := t["collider"] as RigidBody3D
	if rb.mass > Tuning.number("strength.grab_max_kg", 2500.0):
		return false
	var building := rb.get_parent() as BenchBuilding
	if building and rb.freeze:
		building.break_loose(rb)
	if rb is SegmentBody:
		var r := (rb as SegmentBody).ragdoll
		Conscience.blame(r)
		r.go_physical()
		r.wake()
		_limp(r)
	_wake(rb.global_position)
	rb.freeze = false
	held = rb
	Sfx.at(self, "grab", rb.global_position)
	return true


func _hold(dt: float) -> void:
	if not is_instance_valid(held) or held.freeze and held.collision_layer == 0:
		held = null
		return
	var v := _view()
	var hand: Vector3 = (v[0] as Vector3) + (v[1] as Vector3) * Tuning.number("strength.hold_distance", 2.4) + Vector3.DOWN * 0.3
	# Whatever the view angle, held things come up to at least chest height.
	hand.y = maxf(hand.y, (v[0] as Vector3).y - 0.5)
	# People are held up by what you grabbed, high enough that they dangle.
	if held is SegmentBody:
		hand.y = maxf(hand.y, (v[0] as Vector3).y + 0.25)
	# A stiff critically damped spring: heavy things lag a little, but come.
	var w := Tuning.number("strength.hold_stiffness", 14.0)
	var err := hand - held.global_position
	var want := err * w
	var blend := clampf(dt * 12.0, 0.0, 1.0)
	held.linear_velocity = held.linear_velocity.lerp(want, blend)
	held.angular_velocity *= 0.9
	if held is SegmentBody:
		# Carry the whole body by the part you hold; the rest hangs from it.
		var r := (held as SegmentBody).ragdoll
		r.wake()
		_limp(r)
		for b: RigidBody3D in r.bodies.values():
			if b != held and not b.freeze and b.collision_layer != 0:
				b.linear_velocity = b.linear_velocity.lerp(want, blend * 0.85)


## The person in your grip, if alive (the harvest needs them living).
func held_alive() -> Ragdoll:
	if is_instance_valid(held) and held is SegmentBody:
		var r := (held as SegmentBody).ragdoll
		if is_instance_valid(r) and r.is_alive():
			return r
	return null


## Hold E with someone living in your grip: their skull gives way and what
## the harvesters want streams out of them into you (essence, more than a
## kill). Gruesome by design (owner: Destroy All Humans, more violent).
func _harvest_step(dt: float, use: bool) -> void:
	var r := held_alive()
	if r == null or not use:
		harvest = maxf(0.0, harvest - dt * 2.0)
		return
	harvest = minf(1.0, harvest + dt / maxf(Tuning.number("strength.harvest_s", 1.1), 0.1))
	reaper.add_shake(0.004)
	# They thrash in your grip as it starts.
	var hb: RigidBody3D = r.bodies.get("head")
	if hb and FxRng.randf() < 0.3:
		hb.angular_velocity += Vector3(FxRng.randf_range(-3, 3), FxRng.randf_range(-3, 3), FxRng.randf_range(-3, 3))
	if harvest >= 1.0:
		_extract(r)


func _extract(r: Ragdoll) -> void:
	harvest = 0.0
	var head := r.segment_position("head")
	Conscience.blame(r)
	r.take_hit("head", Tuning.number("strength.harvest_j", 14000.0), true, head, Vector3.UP, Vector3.UP * 20.0)
	var v := Voyage.of(get_tree())
	if v:
		v.essence += int(Tuning.number("strength.harvest_essence", 12))
		v.save_soon()
	var cs := get_tree().get_first_node_in_group("conscience") as Conscience
	if cs:
		cs.morality.act("mutilate", 3.0)  # it weighs more than a plain kill
	_essence_wisp(head)
	_hitstop(90.0)
	reaper.add_shake(0.05)
	extracted.emit(r)
	var h := get_tree().get_first_node_in_group("handler") as Handler
	if h:
		h.say("extract")


## A glowing thread from the body into you.
func _essence_wisp(from: Vector3) -> void:
	var w := MeshInstance3D.new()
	var s := SphereMesh.new()
	s.radius = 0.12
	s.height = 0.24
	w.mesh = s
	var m := StandardMaterial3D.new()
	m.emission_enabled = true
	m.emission = Color(0.6, 1.0, 0.85)
	m.emission_energy_multiplier = 6.0
	m.albedo_color = Color(0.3, 0.6, 0.5)
	w.material_override = m
	w.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
	reaper.get_parent().add_child(w)
	w.global_position = from
	var l := OmniLight3D.new()
	l.light_color = Color(0.5, 1.0, 0.8)
	l.omni_range = 4.0
	l.light_energy = 2.0
	w.add_child(l)
	var tw := w.create_tween()
	tw.tween_method(func(k: float) -> void:
		if is_instance_valid(reaper):
			var to := reaper.camera.global_position + Vector3.DOWN * 0.3
			w.global_position = from.lerp(to, k * k) + Vector3.UP * sin(k * PI) * 0.8
			w.scale = Vector3.ONE * (1.0 - k * 0.7), 0.0, 1.0, 0.55)
	tw.tween_callback(w.queue_free)


## A living person in your grip goes limp: their standing pose would fight
## the hold (a stiff body floating in a sitting pose). They can recover after.
func _limp(r: Ragdoll) -> void:
	r.knock_out(0.5)


func _throw() -> void:
	if not is_instance_valid(held):
		held = null
		return
	var dir: Vector3 = _view()[1]
	var speed := Tuning.number("strength.throw_speed", 28.0)
	held.linear_velocity = dir * speed + Vector3.UP * 1.5
	if held is SegmentBody:
		(held as SegmentBody).ragdoll.knock_out(Tuning.number("strength.thrown_ko_s", 3.0))
		(held as SegmentBody).ragdoll.boost_impacts(Tuning.number("strength.thrown_impact_k", 6.0), 2.0)
		# The whole body follows the part you hold.
		for b: RigidBody3D in (held as SegmentBody).ragdoll.bodies.values():
			if b != held and not b.freeze:
				b.linear_velocity = dir * speed * 0.8
	Sfx.at(self, "throw", held.global_position)
	held = null


func _on_slam(speed: float) -> void:
	var m := meteor_k(speed)
	shockwave(reaper.global_position, speed, 1.0 * m)
	_crater(speed, 1.0 * m)
	_meteor_fx(speed, m)


func _on_land(speed: float) -> void:
	if reaper.restrained:
		return
	if speed > Tuning.number("strength.land_shock_min", 25.0):
		var m := meteor_k(speed)
		shockwave(reaper.global_position, speed, 0.35 * m)
		_crater(speed * 0.7, 0.6 * m)
		_meteor_fx(speed, m)


## Meteor (skill tree, `flight.meteor` levels): past `flight.meteor_min_mps`
## a landing grows with the square of the speed, up to 1 + 0.75 x level.
static func meteor_k(speed: float) -> float:
	var lvl := Tuning.number("flight.meteor", 0.0)
	var lo := Tuning.number("flight.meteor_min_mps", 45.0)
	if lvl <= 0.0 or speed <= lo:
		return 1.0
	return clampf(pow(speed / lo, 2.0), 1.0, 1.0 + 0.75 * lvl)


## Comet (skill tree): a punch thrown in flight carries `flight.comet_punch_k`
## of your speed's energy along the blow (80 kg at your speed).
func comet_bonus(dir: Vector3) -> float:
	if Tuning.number("flight.comet", 0.0) <= 0.0 or not reaper.flying:
		return 0.0
	var v := maxf(0.0, reaper.velocity.dot(dir))
	return 0.5 * 80.0 * v * v * Tuning.number("flight.comet_punch_k", 0.5)


## A meteor's landing also booms (a ring along the ground) and throws dust.
func _meteor_fx(speed: float, m: float) -> void:
	if m <= 1.2:
		return
	var sb := get_tree().get_first_node_in_group("sonic_boom") as SonicBoom
	if sb:
		sb.boom(reaper.global_position + Vector3.UP * 0.3, Vector3.UP, reaper, 0.5 * m)


## The ground gives way under you (StreetDamage).
func _crater(speed: float, scale: float) -> void:
	var sd := get_tree().get_first_node_in_group("street_damage") as StreetDamage
	if sd:
		sd.crater(reaper.global_position, (Tuning.number("strength.slam_radius", 3.0) * 0.6 + speed * 0.03) * scale, speed)


## People and things around `centre` take a blast that falls off with distance.
func shockwave(centre: Vector3, speed: float, scale: float, spare: Ragdoll = null) -> void:
	var radius := (Tuning.number("strength.slam_radius", 3.0) + speed * 0.08) * sqrt(scale)
	var peak := speed * Tuning.number("strength.slam_j_per_mps", 300.0) * scale
	reaper.add_shake(0.04 * scale + speed * 0.0015 * scale)
	_wake(centre, radius)
	var space := get_world_3d().direct_space_state
	var q := PhysicsShapeQueryParameters3D.new()
	var sphere := SphereShape3D.new()
	sphere.radius = radius
	q.shape = sphere
	q.transform = Transform3D(Basis(), centre)
	q.collision_mask = 1 | 2 | 4 | 64
	q.exclude = [reaper.get_rid()]
	var nearest := {}  # ragdoll -> [segment body, distance]
	var props_hit := {}
	for h in space.intersect_shape(q, 256):
		var col: Object = h["collider"]
		if col is PropBody:
			if scale >= 0.6 and not props_hit.has(col):
				props_hit[col] = true
				(col as PropBody).smash(centre, radius * 0.7, Vector3.UP * 4.0, 4)
			continue
		if col is SegmentBody:
			var sb := col as SegmentBody
			var d := sb.global_position.distance_to(centre)
			if not nearest.has(sb.ragdoll) or float(nearest[sb.ragdoll][1]) > d:
				nearest[sb.ragdoll] = [sb, d]
		elif col is CityBuilding and scale >= 1.0:
			(col as CityBuilding).damage(centre, radius * 0.4, Vector3.UP * 3.0)
		elif col is RigidBody3D and not (col is SegmentBody):
			var rb := col as RigidBody3D
			var off := rb.global_position - centre
			var k := pow(clampf(1.0 - off.length() / radius, 0.0, 1.0), 2.0)
			rb.freeze = false
			rb.sleeping = false
			rb.apply_central_impulse((off.normalized() + Vector3.UP * 0.6).normalized() * peak * k * 0.25)
	for r: Ragdoll in nearest:
		if r == spare:
			continue
		var sb: SegmentBody = nearest[r][0]
		var d: float = nearest[r][1]
		var k := pow(clampf(1.0 - d / radius, 0.0, 1.0), 2.0)
		if k <= 0.0 or r.damage.destroyed.has(sb.segment):
			continue
		Conscience.blame(r)
		var out := (sb.global_position - centre)
		out.y = 0.0
		var dir := (out.normalized() + Vector3.UP * 0.7).normalized()
		r.take_hit(sb.segment, peak * k, false, sb.global_position, dir, dir * peak * k * 0.03)
		# The blast throws the whole body, not just the part nearest the ground.
		var throw_v := Tuning.number("strength.slam_throw_mps", 16.0) * k * scale
		r.boost_impacts(Tuning.number("strength.thrown_impact_k", 6.0) * 0.5, 1.5)
		for b: RigidBody3D in r.bodies.values():
			if b.collision_layer != 0:
				r._pending_impulses.append([b, dir * throw_v * b.mass, Vector3.ZERO])
	var cs := get_tree().get_first_node_in_group("conscience") as Conscience
	if cs:
		cs.violence(centre, radius + 3.0, 4.0)
	Sfx.at(self, "slam", centre)


func _wake(at: Vector3, radius := 1.5) -> void:
	var lod := get_tree().get_first_node_in_group("physics_lod") as PhysicsLod
	if lod:
		lod.wake_sphere(at, radius)


func _hitstop(ms: float) -> void:
	var hs := get_tree().get_first_node_in_group("hitstop") as HitStop
	if hs:
		hs.kick(ms)
