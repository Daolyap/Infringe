class_name SegmentBody
extends RigidBody3D
## One severable segment of a Ragdoll. Knows its segment name and owner, and
## turns hard impacts into blunt damage from the approach speed of the
## contact, never from resting contact (DESIGN §6.1), so piles stay stable.

var ragdoll: Ragdoll
var segment: String
## Shape description in this body's local frame, for analytic ray tests.
var shape_kind := ""
var cap_a := Vector3.ZERO
var cap_b := Vector3.ZERO
var radius := 0.0
var box_size := Vector3.ZERO
## Rough moment of inertia about a perpendicular axis (kg m^2), for pose control.
var inertia_scalar := 0.01

var _cooldown := 0.0
## Freshly spawned bodies don't take impact damage while they settle (a reset
## body may appear among the corpses of earlier loops).
var _grace := 0.6


func setup(p_ragdoll: Ragdoll, p_segment: String) -> void:
	ragdoll = p_ragdoll
	segment = p_segment
	contact_monitor = true
	max_contacts_reported = 4
	continuous_cd = false
	can_sleep = true


func _integrate_forces(state: PhysicsDirectBodyState3D) -> void:
	if freeze:
		# Driven by its animation (alive and standing): its velocity is the
		# pose being set, not motion (it reported 160-380 m/s "impacts" and
		# killed brawlers). Blows to the living come from the attacker's code.
		return
	# A living (kinematic) body's limbs have no mass to speak of to Jolt: one
	# walking or punching into a limp body launched it (96 kJ landings, the
	# brawl "massacres", corpses flung round crowds). Touching one caps how
	# fast this piece can be going: pushed aside, not fired off.
	for i in state.get_contact_count():
		var o := state.get_contact_collider_object(i)
		if o is SegmentBody and (o as RigidBody3D).freeze and ragdoll and ragdoll.impact_boost <= 1.0:
			var cap := Tuning.number("body.kick_cap_mps", 5.0)
			if state.linear_velocity.length() > cap:
				state.linear_velocity = state.linear_velocity.limit_length(cap)
			if state.angular_velocity.length() > 12.0:
				state.angular_velocity = state.angular_velocity.limit_length(12.0)
			break
	if _grace > 0.0:
		_grace -= state.step
		return
	if _cooldown > 0.0:
		_cooldown -= state.step
		return
	var threshold := Tuning.number("gore.blunt_speed_threshold", 7.0)
	for i in state.get_contact_count():
		# Another living body's animated limbs are moved by setting their
		# transforms: the velocity they report can be absurd (a walking crowd
		# "kicked" a limp body with 100s of kJ). Blows between people are
		# applied by the attacker's code instead.
		var other := state.get_contact_collider_object(i)
		if other is SegmentBody and (other as RigidBody3D).freeze:
			continue
		var n := state.get_contact_local_normal(i)
		var p := state.get_contact_local_position(i)
		var v_self := state.get_velocity_at_local_position(p - state.transform.origin)
		var v_other := state.get_contact_collider_velocity_at_position(i)
		# Normal component of the relative velocity (sign conventions differ between engines).
		var approach := absf((v_self - v_other).dot(n))
		if approach > threshold:
			var excess := approach - threshold
			# Superhuman throws and slams: impacts hit harder than a fall (gore.blunt_k).
			var e := 0.5 * mass * excess * excess * Tuning.number("gore.blunt_k", 3.0)
			ragdoll.on_blunt.call_deferred(segment, e, p, n.normalized(), approach)
			_cooldown = 0.2
			return


## World-space (enter, exit) distances of a ray through this segment's shape.
func ray_span(o: Vector3, d: Vector3) -> Vector2:
	var xf := global_transform
	if shape_kind == "capsule":
		return Ballistics.ray_capsule(o, d, xf * cap_a, xf * cap_b, radius)
	return Ballistics.ray_box(o, d, xf, box_size)


## The bone line (world) used to decide whether a round hits bone.
func bone_line() -> PackedVector3Array:
	var xf := global_transform
	if shape_kind == "capsule":
		return PackedVector3Array([xf * cap_a, xf * cap_b])
	return PackedVector3Array([xf * Vector3(0, -box_size.y * 0.5, 0), xf * Vector3(0, box_size.y * 0.5, 0)])
