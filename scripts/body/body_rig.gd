class_name BodyRig
extends RefCounted
## Rest-pose data for one body variant, read once from its glTF and metadata
## and shared: segment rest transforms, joint pivots, bone rests, which
## segment owns each bone, and a parent-first bone order.

var variant: String
var plan: BodyPlan
var rest_body: Dictionary = {}   ## seg -> Transform3D (model space; shape frame)
var joint_pos: Dictionary = {}   ## seg -> Vector3 (model space; where it hinges on its parent)
var skel_rest: Array[Transform3D] = []
var bone_seg: PackedStringArray = []
var bone_order: PackedInt32Array = []

static var _cache: Dictionary = {}


static func for_variant(p_variant: String) -> BodyRig:
	if _cache.has(p_variant):
		return _cache[p_variant]
	var rig := BodyRig.new()
	rig.variant = p_variant
	rig.plan = BodyPlan.load_variant(p_variant)
	var node: Node3D = Ragdoll.scene_for(p_variant).instantiate()
	var skel: Skeleton3D = node.find_children("*", "Skeleton3D", true, false)[0]
	var b2s := {}
	for seg in rig.plan.order:
		for b: String in rig.plan.segments[seg]["bones"]:
			b2s[b] = seg
	rig.bone_seg.resize(skel.get_bone_count())
	for i in skel.get_bone_count():
		rig.skel_rest.append(skel.get_bone_global_rest(i))
		var j := i
		var seg := ""
		while j >= 0:
			if b2s.has(skel.get_bone_name(j)):
				seg = b2s[skel.get_bone_name(j)]
				break
			j = skel.get_bone_parent(j)
		rig.bone_seg[i] = seg if seg != "" else "torso_lower"
	var done := {}
	while rig.bone_order.size() < skel.get_bone_count():
		for i in skel.get_bone_count():
			if not done.has(i) and (skel.get_bone_parent(i) < 0 or done.has(skel.get_bone_parent(i))):
				rig.bone_order.append(i)
				done[i] = true
	for seg in rig.plan.order:
		rig.joint_pos[seg] = rig.skel_rest[skel.find_bone(rig.plan.segments[seg]["main_bone"])].origin
	node.free()
	for seg in rig.plan.order:
		rig.rest_body[seg] = Ragdoll.rest_transform_for(rig.plan, seg)
	_cache[p_variant] = rig
	return rig
