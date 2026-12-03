class_name BodyPoser
extends RefCounted
## Procedural poses (no animation assets yet): standing, a walk/run gait,
## aiming one- or two-handed, a Tallyman's lunge, a Butcher's cleaver swing,
## a kick. Returns, per segment, the model-space transform that carries the
## rest pose to the posed one. Active ragdolls use it as their target pose;
## the player and echoes are posed with it directly.
##
## Model space: Y up, the body faces +Z, its left is +X. "Flex" means the limb
## swings forward (toward +Z).

var joint_pos: Dictionary
var order: PackedStringArray
var parents: Dictionary = {}
## Rest grip point of each hand (model space), for IK: {"l": Vector3, "r": Vector3}.
var grip_rest: Dictionary = {}


func _init(plan: BodyPlan, p_joint_pos: Dictionary) -> void:
	joint_pos = p_joint_pos
	order = plan.order
	for s in order:
		parents[s] = plan.parent_of(s)


static func flex(deg: float) -> Basis:
	return Basis(Vector3.RIGHT, -deg_to_rad(deg))


## p: {gait: 0..1, phase: rad, aim: 0..1, two_hand: bool, lean: deg, twist: deg,
##     claw: 0..1, swing: deg (right arm flex, overrides aim), kick: 0..1}
func pose(p: Dictionary) -> Dictionary:
	var gait := float(p.get("gait", 0.0))
	var ph := float(p.get("phase", 0.0))
	var aim := float(p.get("aim", 0.0))
	var two := bool(p.get("two_hand", false))
	var claw := float(p.get("claw", 0.0))
	var kick := float(p.get("kick", 0.0))
	var lean := float(p.get("lean", 0.0)) + gait * 8.0 + claw * 22.0
	var twist := float(p.get("twist", 0.0)) - aim * (12.0 if not two else 25.0)
	# View pitch (deg, up positive): the head looks, the chest follows a little,
	# and aiming arms follow the rest.
	var look := clampf(float(p.get("pitch", 0.0)), -80.0, 80.0)
	# Stance: crouch (0..1) bends hips and knees; lean (-1..1) rolls the chest sideways.
	var crouch := clampf(float(p.get("crouch", 0.0)), 0.0, 1.0)
	var side_lean := clampf(float(p.get("lean_side", 0.0)), -1.0, 1.0)
	var s := sin(ph)
	var hip := 34.0 * gait
	var r := {}
	# Legs: hips swing, knees bend on the forward swing, feet stay roughly level.
	var leg := {"l": s, "r": -s}
	for side: String in ["l", "r"]:
		var swing: float = leg[side]
		var thigh := hip * swing * (1.0 - 0.4 * crouch) + (70.0 * kick if side == "r" else 0.0) + 78.0 * crouch
		var knee := 55.0 * gait * maxf(0.0, sin(ph + (0.0 if side == "l" else PI) + 1.1)) + 4.0 + (12.0 * kick if side == "r" else 0.0) + 110.0 * crouch
		r["thigh_" + side] = flex(thigh)
		r["shin_" + side] = flex(-knee)
		r["foot_" + side] = flex(-(thigh - knee) * 0.6)
	r["torso_upper"] = Basis(Vector3.BACK, deg_to_rad(side_lean * 16.0)) * Basis(Vector3.UP, deg_to_rad(twist)) * Basis(Vector3.RIGHT, deg_to_rad(lean - look * 0.3 + 18.0 * crouch))
	r["head"] = Basis(Vector3.RIGHT, deg_to_rad(-lean * 0.6 - look * 0.7))
	# Arms hang from the A-pose, swing against the legs, or come up to aim.
	var arm_l := -26.0 * gait * s
	var arm_r := 26.0 * gait * s
	var hang_l := Basis(Vector3.BACK, deg_to_rad(-38.0))
	var hang_r := Basis(Vector3.BACK, deg_to_rad(38.0))
	var fl := lerpf(arm_l, 62.0, claw)
	var fr := lerpf(arm_r, 62.0, claw)
	fr = lerpf(fr, 84.0 + look * 0.7, aim)
	if two:
		fl = lerpf(fl, 70.0 + look * 0.7, aim)
	r["upperarm_l"] = flex(fl) * hang_l * (Basis(Vector3.UP, deg_to_rad(-28.0 * aim)) if two else Basis.IDENTITY)
	r["upperarm_r"] = flex(fr) * hang_r
	if p.has("swing"):
		r["upperarm_r"] = flex(float(p["swing"])) * hang_r
	var bend := lerpf(14.0 + 10.0 * gait, 4.0, maxf(aim, claw * 0.8))
	r["forearm_l"] = flex(lerpf(bend, 25.0, aim) if two else bend)
	r["forearm_r"] = flex(bend if not p.has("swing") else 18.0)
	# Motion capture (AnimRig): its rotations replace the procedural ones; the
	# view pitch and the sideways lean are layered on top.
	var anim_root := Vector3.ZERO
	var animated := p.has("anim")
	if animated:
		var ar: Dictionary = p["anim"]
		for seg: String in ar:
			r[seg] = ar[seg]
		anim_root = p.get("anim_root", Vector3.ZERO)
		if absf(look) > 0.01:
			r["head"] = Basis(Vector3.RIGHT, deg_to_rad(-look * 0.55)) * (r.get("head", Basis.IDENTITY) as Basis)
			r["torso_upper"] = Basis(Vector3.RIGHT, deg_to_rad(-look * 0.35)) * (r.get("torso_upper", Basis.IDENTITY) as Basis)
		if absf(side_lean) > 0.01:
			r["torso_upper"] = Basis(Vector3.BACK, deg_to_rad(side_lean * 16.0)) * (r.get("torso_upper", Basis.IDENTITY) as Basis)
	# Hierarchical composition about each joint. Hands with an IK target
	# ("ik_r"/"ik_l": model-space grip points) override the arm angles above.
	var delta := {}
	for seg in order:
		var parent: String = parents[seg]
		var d: Transform3D = delta[parent] if parent != "" else Transform3D.IDENTITY
		for side: String in ["l", "r"]:
			if not p.has("ik_" + side) or not grip_rest.has(side):
				continue
			var target: Vector3 = p["ik_" + side]
			if seg == "upperarm_" + side:
				r[seg] = _ik_upper(d, side, target, p.get("ik_pole_" + side, Vector3(-1.0 if side == "r" else 1.0, -1.2, -0.6)))
			elif seg == "forearm_" + side:
				r[seg] = _ik_lower(d, side, target)
				# Turn the forearm (and the hand with it) about its own axis: the
				# grip stays put while the palm comes round to face it.
				var tw := float(p.get("ik_twist_" + side, 0.0))
				if absf(tw) > 0.01:
					var e := d * (joint_pos["forearm_" + side] as Vector3)
					var ax := (target - e).normalized()
					r[seg] = Basis(ax, deg_to_rad(tw)) * (r[seg] as Basis)
			elif seg == "hand_" + side and p.has("ik_hand_" + side):
				r[seg] = (p["ik_hand_" + side] as Basis) * d.basis.inverse()
		if r.has(seg):
			var pivot := d * (joint_pos[seg] as Vector3)
			d = Transform3D(Basis.IDENTITY, pivot) * Transform3D(r[seg], Vector3.ZERO) * Transform3D(Basis.IDENTITY, -pivot) * d
		delta[seg] = d
	# A little vertical bob with the gait.
	var bob := Transform3D(Basis.IDENTITY, anim_root if animated else Vector3(0, -0.035 * gait * absf(cos(ph)) - 0.5 * crouch, 0))
	for seg in order:
		delta[seg] = bob * (delta[seg] as Transform3D)
	return delta


## Two-bone IK, upper arm: aim the upper arm so the elbow sits where the
## shoulder-to-target triangle (bent toward `pole`) puts it. Rotations here
## are model-space, applied after the parent's delta (see pose()).
func _ik_upper(d: Transform3D, side: String, target: Vector3, pole: Vector3) -> Basis:
	var s := d * (joint_pos["upperarm_" + side] as Vector3)
	var e0 := d * (joint_pos["forearm_" + side] as Vector3)
	var g0 := d * (grip_rest[side] as Vector3)
	var a := s.distance_to(e0)
	var b := e0.distance_to(g0)
	var to := target - s
	var dist := clampf(to.length(), absf(a - b) + 0.01, a + b - 0.005)
	var dn := to.normalized()
	var cos_a := clampf((a * a + dist * dist - b * b) / (2.0 * a * dist), -1.0, 1.0)
	var n := dn.cross(pole.normalized())
	if n.length() < 1e-4:
		n = dn.cross(Vector3.UP)
	n = n.normalized()
	var toward_pole := n.cross(dn).normalized()
	var e_dir := (dn * cos_a + toward_pole * sqrt(1.0 - cos_a * cos_a)).normalized()
	return Basis(Quaternion((e0 - s).normalized(), e_dir))


## Two-bone IK, forearm: swing the forearm (with the hand) so the grip lands on the target.
func _ik_lower(d: Transform3D, side: String, target: Vector3) -> Basis:
	var e := d * (joint_pos["forearm_" + side] as Vector3)
	var g := d * (grip_rest[side] as Vector3)
	var want := target - e
	if want.length() < 1e-4:
		return Basis.IDENTITY
	return Basis(Quaternion((g - e).normalized(), want.normalized()))


## The world position of the right hand's grip for a pose (for muzzles).
static func hand_point(delta: Dictionary, rig: BodyRig, xf: Transform3D, side := "r") -> Vector3:
	var seg := "hand_" + side
	return xf * ((delta[seg] as Transform3D) * (rig.rest_body[seg] as Transform3D).origin)
