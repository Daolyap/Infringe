class_name PosedBody
extends Node3D
## A body visual posed directly (no physics): the present player and echoes.
## Echoes are kinematic replays of what you did (DESIGN §2.1), so their bodies
## must never be pushed around by the world.

var variant := "townsperson"
var rig: BodyRig
var poser: BodyPoser
var skeleton: Skeleton3D
var visual: Node3D
var meshes: Array = []
var params := {}
var last_delta := {}
## Motion capture for this body (optional): drive with drive_anim().
var anim: AnimRig


func setup(p_variant: String) -> void:
	variant = p_variant
	rig = BodyRig.for_variant(variant)
	poser = BodyPoser.new(rig.plan, rig.joint_pos)
	poser.grip_rest = {"l": (rig.rest_body["hand_l"] as Transform3D).origin, "r": (rig.rest_body["hand_r"] as Transform3D).origin}
	visual = Ragdoll.scene_for(variant).instantiate()
	add_child(visual)
	skeleton = visual.find_children("*", "Skeleton3D", true, false)[0]
	meshes = visual.find_children("*", "MeshInstance3D", true, false)
	for mi: MeshInstance3D in meshes:
		var n := String(mi.name)
		# Intact body: no caps, stubs or interior.
		mi.visible = not (n.contains("_cap_") or n.contains("_stub_") or n.ends_with("_shell"))
	apply_pose()


func apply_pose() -> void:
	last_delta = poser.pose(params)
	for i in rig.bone_order:
		var d: Transform3D = last_delta[rig.bone_seg[i]]
		skeleton.set_bone_global_pose(i, d * rig.skel_rest[i])
	for side: String in ["l", "r"]:
		if params.has("curl_" + side):
			_curl(side, params["curl_" + side])


## Fingers closing round a grip: each finger joint bends about the hand's
## width axis. `k` is 0..1, or a Dictionary per finger (index, middle, ring,
## pinky, thumb) so a trigger finger can stay straighter.
const FINGERS := ["index", "middle", "ring", "pinky", "thumb"]
const CURL_DEG := [62.0, 78.0, 48.0]
var _finger_cache := {}


func _curl(side: String, k: Variant) -> void:
	if not _finger_cache.has(side):
		var chains := {}
		for f in FINGERS:
			var ids: Array[int] = []
			for j in 3:
				var b := skeleton.find_bone("%s_0%d_%s" % [f, j + 1, side])
				if b >= 0:
					ids.append(b)
			chains[f] = ids
		# Width axis of the hand in rest (model space): index knuckle to pinky knuckle.
		var w := Vector3.RIGHT
		var bi := skeleton.find_bone("index_01_" + side)
		var bp := skeleton.find_bone("pinky_01_" + side)
		if bi >= 0 and bp >= 0:
			w = ((rig.skel_rest[bi] as Transform3D).origin - (rig.skel_rest[bp] as Transform3D).origin).normalized()
		_finger_cache[side] = {"chains": chains, "w": w}
	var c: Dictionary = _finger_cache[side]
	var sign_k := 1.0 if side == "r" else -1.0
	for f: String in FINGERS:
		var amt := float((k as Dictionary).get(f, 1.0)) if k is Dictionary else float(k)
		if amt <= 0.0:
			continue
		var ids: Array = c["chains"][f]
		for j in ids.size():
			var b: int = ids[j]
			var parent := skeleton.get_bone_parent(b)
			var rest_local: Transform3D = (rig.skel_rest[parent] as Transform3D).affine_inverse() * (rig.skel_rest[b] as Transform3D)
			var axis_local := ((rig.skel_rest[b] as Transform3D).basis.inverse() * (c["w"] as Vector3)).normalized()
			var deg: float = CURL_DEG[j] * amt * (0.55 if f == "thumb" else 1.0)
			var bend := Basis(axis_local, deg_to_rad(deg) * sign_k * Tuning.number("feel.curl_sign", 1.0))
			skeleton.set_bone_global_pose(b, skeleton.get_bone_global_pose(parent) * rest_local * Transform3D(bend, Vector3.ZERO))


## Use the motion-captured clips (if the library is there) in `role`.
func enable_anim(role: String) -> void:
	if not AnimRig.available():
		return
	var pelvis_y := 0.95
	for i in rig.bone_order:
		if rig.bone_seg[i] == "torso_lower":
			pelvis_y = (rig.skel_rest[i] as Transform3D).origin.y
			break
	anim = AnimRig.new(rig.plan, role, pelvis_y)


## One tick of the clips for a body moving at `world_vel` while facing `yaw`.
## Writes the pose into params (keeping the other keys: pitch, crouch, IK).
func drive_anim(dt: float, world_vel: Vector3, yaw: float, crouch := 0.0) -> void:
	if anim == null:
		return
	var fwd := Vector3(sin(yaw), 0, cos(yaw))
	var right := Vector3(-cos(yaw), 0, sin(yaw))
	anim.set_move(Vector2(world_vel.dot(right), world_vel.dot(fwd)), crouch)
	anim.step(dt)
	params["anim"] = anim.r
	params["anim_root"] = anim.root


func hand_point(side := "r") -> Vector3:
	return BodyPoser.hand_point(last_delta, rig, global_transform, side)
