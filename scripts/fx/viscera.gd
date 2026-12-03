class_name Viscera
extends Node3D
## Guts (gore priority 3, wound detail): when a torso bursts, a body is torn
## in half, or a huge blow opens a belly, intestines spill: physical ropes of
## linked segments that hang from the wound, drag on the ground and pile up.
## Each rope is a PhysicsLod item ("viscera"), so ropes settle, freeze and
## bake like everything else. Wet, pink-grey, glossy: grounded, not cartoon.

const LINK_LEN := 0.13
const LINK_R := 0.026

var _mat: StandardMaterial3D
var _mesh: CapsuleMesh
## Voxel people get guts of blocks (square links, the same rope physics).
var _box: BoxMesh
var _rng := RandomNumberGenerator.new()
var _count := 0


func _ready() -> void:
	add_to_group("viscera")
	_rng.seed = 6661
	_mat = StandardMaterial3D.new()
	_mat.albedo_color = Color(0.4, 0.15, 0.15)
	_mat.roughness = 0.12
	_mat.clearcoat_enabled = true
	_mat.clearcoat = 0.8
	_mat.clearcoat_roughness = 0.1
	_mat.subsurf_scatter_enabled = true
	_mat.subsurf_scatter_strength = 0.35
	_mesh = CapsuleMesh.new()
	_mesh.radius = LINK_R
	_mesh.height = LINK_LEN + LINK_R * 2.0
	_mesh.radial_segments = 10
	_mesh.rings = 3
	_box = BoxMesh.new()
	_box.size = Vector3(LINK_R * 1.8, LINK_LEN + LINK_R, LINK_R * 1.8)


func register(r: Ragdoll) -> void:
	r.burst.connect(func(seg: String, p: Vector3, d: Vector3, _e: float) -> void: _on_burst(r, seg, p, d))
	r.severed.connect(func(seg: String, _piece: Node3D) -> void: _on_sever(r, seg))
	r.hit_taken.connect(func(seg: String, e: float, p: Vector3, d: Vector3) -> void: _on_hit(r, seg, e, p, d))


func _on_burst(r: Ragdoll, seg: String, p: Vector3, d: Vector3) -> void:
	if not seg.begins_with("torso"):
		return
	# Spill from whatever torso is left, else hurl loose ropes from the blast.
	for t in ["torso_lower", "torso_upper"]:
		if t != seg and r.bodies.has(t) and not r.damage.destroyed.has(t):
			spill(r.bodies[t], p, (d + Vector3.UP * 0.5).normalized(), 2, 8)
			return
	spill(null, p, (d + Vector3.UP * 0.8).normalized(), 2, 6)


func _on_sever(r: Ragdoll, seg: String) -> void:
	# Torn in half at the waist: guts hang from both halves.
	if seg != "torso_upper" or r.damage.destroyed.has("torso_upper"):
		return
	var jp: Vector3 = r.global_transform * r._joint_pos(seg)
	if r.bodies.has("torso_lower"):
		spill(r.bodies["torso_lower"], jp, Vector3.UP, 2, 9)
	spill(r.bodies["torso_upper"], jp, Vector3.DOWN, 1, 6)


func _on_hit(r: Ragdoll, seg: String, e: float, p: Vector3, d: Vector3) -> void:
	if seg != "torso_lower" and seg != "torso_upper":
		return
	# A blow big enough to burst the torso is handled as the burst.
	if e < Tuning.number("gore.gut_spill_j", 4500.0) or e >= r.damage.burst_threshold(seg) or r.damage.destroyed.has(seg):
		return
	if r.has_meta("gutted_" + seg):
		return
	r.set_meta("gutted_" + seg, true)
	# The belly opens on the far side of the blow and the guts come out with it.
	r.add_wound(seg, p + d * 0.12, d, 0.11, Ragdoll.EXIT, e)
	spill(r.bodies[seg], p + d * 0.1, d, 1, 7)


func clear() -> void:
	for c in get_children():
		c.queue_free()


## `ropes` ropes of `links` segments from `at`, the first pinned to `anchor`
## (or free when null), thrown out along `dir`.
func spill(anchor: RigidBody3D, at: Vector3, dir: Vector3, ropes: int, links: int) -> void:
	GameSettings.ensure()
	if GameSettings.gore != GameSettings.GORE_FULL:
		return
	var lod := get_tree().get_first_node_in_group("physics_lod") as PhysicsLod
	# Budget: past `gore.max_gut_ropes`, the oldest ropes go.
	var ropes_now: Array[Node] = []
	for c in get_children():
		if not c.is_queued_for_deletion():
			ropes_now.append(c)
	var over := ropes_now.size() + ropes - int(Tuning.number("gore.max_gut_ropes", 16))
	for i in maxi(over, 0):
		if i < ropes_now.size():
			ropes_now[i].queue_free()
	for k in ropes:
		var root := Node3D.new()
		_count += 1
		root.name = "Guts%d" % _count
		add_child(root)
		var bodies: Array[RigidBody3D] = []
		var p := at
		var heading := (dir + Vector3(_rng.randf_range(-0.4, 0.4), _rng.randf_range(-0.2, 0.2), _rng.randf_range(-0.4, 0.4))).normalized()
		var prev: RigidBody3D = anchor
		for i in links:
			var b := RigidBody3D.new()
			b.mass = 0.12
			b.collision_layer = 4
			b.collision_mask = 1 | 2
			b.linear_damp = 1.2
			b.angular_damp = 5.0
			var cs := CollisionShape3D.new()
			var cap := CapsuleShape3D.new()
			cap.radius = LINK_R
			cap.height = LINK_LEN + LINK_R * 2.0
			cs.shape = cap
			b.add_child(cs)
			var mi := MeshInstance3D.new()
			mi.mesh = _box if VoxelFlesh.enabled() else _mesh
			mi.material_override = _mat
			mi.scale = Vector3.ONE * _rng.randf_range(0.85, 1.25)
			b.add_child(mi)
			root.add_child(b)
			# Coil a little as it goes, like gut does.
			heading = (heading + Vector3(_rng.randf_range(-0.5, 0.5), _rng.randf_range(-0.35, 0.2), _rng.randf_range(-0.5, 0.5))).normalized()
			var centre := p + heading * LINK_LEN * 0.5
			b.global_transform = Transform3D(_basis_along(heading), centre)
			b.linear_velocity = heading * _rng.randf_range(0.5, 2.5)
			if prev:
				var j := PinJoint3D.new()
				root.add_child(j)
				j.global_position = p
				j.node_a = j.get_path_to(prev)
				j.node_b = j.get_path_to(b)
			prev = b
			p += heading * LINK_LEN
			bodies.append(b)
		if lod:
			lod.track("viscera", root, bodies, false)


static func _basis_along(y: Vector3) -> Basis:
	var x := y.cross(Vector3.UP if absf(y.y) < 0.95 else Vector3.RIGHT).normalized()
	return Basis(x, y, x.cross(y))
