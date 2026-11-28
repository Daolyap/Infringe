class_name BenchRagdoll
extends RefCounted
## A physics-only test body for the M1 stress bench: 11 rigid segments
## (75 kg total, real proportions) joined by cone-twist and hinge joints, the
## same body count and joint layout the real severable bodies will have.
## Capsules are a measuring stick, not content: real bodies (skinned MPFB
## meshes from Second-Hand's pipeline) replace them in M2.

## name: [parent, size (radius, length) or box, kg, offset from pelvis (m)]
const SEGMENTS := {
	"pelvis":      ["",          Vector2(0.15, 0.30), 11.0, Vector3(0, 0.98, 0)],
	"chest":       ["pelvis",    Vector2(0.17, 0.45), 26.0, Vector3(0, 1.30, 0)],
	"head":        ["chest",     Vector2(0.11, 0.24),  5.0, Vector3(0, 1.66, 0)],
	"upper_arm_l": ["chest",     Vector2(0.055, 0.30), 2.0, Vector3(-0.32, 1.38, 0)],
	"lower_arm_l": ["upper_arm_l", Vector2(0.05, 0.30), 1.6, Vector3(-0.62, 1.38, 0)],
	"upper_arm_r": ["chest",     Vector2(0.055, 0.30), 2.0, Vector3(0.32, 1.38, 0)],
	"lower_arm_r": ["upper_arm_r", Vector2(0.05, 0.30), 1.6, Vector3(0.62, 1.38, 0)],
	"thigh_l":     ["pelvis",    Vector2(0.08, 0.42),  8.5, Vector3(-0.11, 0.66, 0)],
	"shin_l":      ["thigh_l",   Vector2(0.06, 0.42),  4.2, Vector3(-0.11, 0.24, 0)],
	"thigh_r":     ["pelvis",    Vector2(0.08, 0.42),  8.5, Vector3(0.11, 0.66, 0)],
	"shin_r":      ["thigh_r",   Vector2(0.06, 0.42),  4.2, Vector3(0.11, 0.24, 0)],
}
const HORIZONTAL := ["upper_arm_l", "lower_arm_l", "upper_arm_r", "lower_arm_r"]
const HINGES := ["lower_arm_l", "lower_arm_r", "shin_l", "shin_r"]

static var _mesh_cache: Dictionary = {}
static var _mat: StandardMaterial3D


## Builds a ragdoll at `xform` (pelvis-relative layout, feet at y=0 of the
## transform). Returns the root; its bodies are in root.get_meta("bodies").
static func build(xform: Transform3D) -> Node3D:
	if _mat == null:
		_mat = StandardMaterial3D.new()
		_mat.albedo_color = Color(0.62, 0.5, 0.44)
		_mat.roughness = 0.8
	var root := Node3D.new()
	root.name = "BenchRagdoll"
	var bodies: Dictionary = {}
	var list: Array[RigidBody3D] = []
	for seg: String in SEGMENTS:
		var d: Array = SEGMENTS[seg]
		var size: Vector2 = d[1]
		var b := RigidBody3D.new()
		b.name = seg
		b.mass = d[2]
		b.transform = xform * Transform3D(Basis(), d[3])
		if seg in HORIZONTAL:
			b.transform.basis = xform.basis * Basis(Vector3.BACK, PI * 0.5)
		var cs := CollisionShape3D.new()
		var cap := CapsuleShape3D.new()
		cap.radius = size.x
		cap.height = maxf(size.y, size.x * 2.0 + 0.01)
		cs.shape = cap
		b.add_child(cs)
		var mi := MeshInstance3D.new()
		mi.mesh = _capsule_mesh(size)
		mi.material_override = _mat
		b.add_child(mi)
		b.linear_damp = 0.05
		b.angular_damp = 0.6
		b.can_sleep = true
		root.add_child(b)
		bodies[seg] = b
		list.append(b)
	for seg: String in SEGMENTS:
		var parent: String = SEGMENTS[seg][0]
		if parent == "":
			continue
		var j: Joint3D
		if seg in HINGES:
			var h := HingeJoint3D.new()
			h.set_flag(HingeJoint3D.FLAG_USE_LIMIT, true)
			h.set_param(HingeJoint3D.PARAM_LIMIT_LOWER, deg_to_rad(-5.0))
			h.set_param(HingeJoint3D.PARAM_LIMIT_UPPER, deg_to_rad(140.0))
			j = h
		else:
			var c := ConeTwistJoint3D.new()
			c.set_param(ConeTwistJoint3D.PARAM_SWING_SPAN, deg_to_rad(50.0 if seg == "head" else 70.0))
			c.set_param(ConeTwistJoint3D.PARAM_TWIST_SPAN, deg_to_rad(30.0))
			j = c
		var a: RigidBody3D = bodies[parent]
		var b: RigidBody3D = bodies[seg]
		root.add_child(j)
		# Joint at the end of the child that meets the parent.
		var pa: Vector3 = (SEGMENTS[parent][3] as Vector3)
		var pb: Vector3 = (SEGMENTS[seg][3] as Vector3)
		j.transform = xform * Transform3D(Basis(), (pa + pb) * 0.5)
		j.node_a = j.get_path_to(a)
		j.node_b = j.get_path_to(b)
	root.set_meta("bodies", list)
	return root


static func _capsule_mesh(size: Vector2) -> CapsuleMesh:
	var key := "%.3f/%.3f" % [size.x, size.y]
	if not _mesh_cache.has(key):
		var m := CapsuleMesh.new()
		m.radius = size.x
		m.height = maxf(size.y, size.x * 2.0 + 0.01)
		m.radial_segments = 12
		m.rings = 4
		_mesh_cache[key] = m
	return _mesh_cache[key]
