class_name CorpseKeeper
extends Node3D
## Physics LOD for the dead (PLAN D5). A Ragdoll freezes itself once
## settled, but a frozen corpse is still 15 bodies, 14 joints and skinned
## meshes. Past `lod.budget.corpse.frozen` frozen corpses, the oldest one
## more than `lod.corpse_bake_m` from the camera is BAKED (corpses near you
## stay real, so you can keep mutilating them): its meshes become static meshes in their final pose (wounds and
## blood kept), its shapes move to one static body (you still walk over
## it), and the ragdoll is freed. Past `lod.budget.corpse.shadowed` baked
## corpses, older ones stop casting shadows; past `lod.budget.corpse.baked`
## the oldest are removed. Checked a few times a second, a few per tick.

var _frozen_order: Array[Ragdoll] = []
var _baked: Array[Node3D] = []
var _t := 0.0


func _ready() -> void:
	add_to_group("corpse_keeper")


func register(r: Ragdoll) -> void:
	if not r.is_alive():
		_frozen_order.append(r)  # a restored corpse
	r.died.connect(func() -> void:
		if not _frozen_order.has(r):
			_frozen_order.append(r))


func clear() -> void:
	for c in get_children():
		c.queue_free()
	_baked.clear()
	_frozen_order.clear()


func baked_count() -> int:
	return _baked.size()


func frozen_count() -> int:
	var n := 0
	for r in _frozen_order:
		if is_instance_valid(r) and r.frozen:
			n += 1
	return n


func _physics_process(dt: float) -> void:
	var _pt := Prof.t0()
	_prof_physics_process(dt)
	Prof.add("corpse_keeper", _pt)


func _prof_physics_process(dt: float) -> void:
	_t -= dt
	if _t > 0.0:
		return
	_t = 0.25
	# A loop, not a typed filter lambda: those error on freed objects.
	var kept: Array[Ragdoll] = []
	for rv: Variant in _frozen_order:
		if is_instance_valid(rv):
			kept.append(rv as Ragdoll)
	_frozen_order = kept
	var frozen: Array[Ragdoll] = []
	for r in _frozen_order:
		if r.frozen:
			frozen.append(r)
	var cam := get_viewport().get_camera_3d()
	var eye := cam.global_position if cam else Vector3.INF
	var far_m := Tuning.number("lod.corpse_bake_m", 30.0)
	var per := int(Tuning.number("lod.corpse_bakes_per_check", 3))
	var over := frozen.size() - int(Tuning.number("lod.budget.corpse.frozen", 24))
	var done := 0
	# Oldest first, but only those out of reach.
	for r in frozen:
		if over - done <= 0 or done >= per:
			break
		if r.segment_position("torso_lower").distance_to(eye) > far_m:
			var t3 := Prof.t0()
			bake(r)
			Prof.add("ck.bake", t3)
			done += 1
	# Hard cap: if far too many lie near you, the farthest go anyway.
	var hard := maxi(int(Tuning.number("lod.budget.corpse.frozen", 24) * Tuning.number("lod.corpse_hard_cap_k", 3.0)),
			int(Tuning.number("lod.corpse_hard_cap_min", 40)))
	if frozen.size() - done > hard:
		var rest: Array[Ragdoll] = []
		for xv: Variant in frozen:  # a loop: typed filter lambdas error on freed objects
			if is_instance_valid(xv) and not (xv as Ragdoll).is_queued_for_deletion():
				rest.append(xv as Ragdoll)
		rest.sort_custom(func(a: Ragdoll, b: Ragdoll) -> bool:
			return a.segment_position("torso_lower").distance_to(eye) > b.segment_position("torso_lower").distance_to(eye))
		for i in mini(rest.size() - hard, per):
			bake(rest[i])
	# Near corpses that have settled draw as one static mesh (they stay real).
	var stills := 0
	for r in frozen:
		if stills >= int(Tuning.number("lod.stills_per_check", 2)):
			break
		if is_instance_valid(r) and not r.is_queued_for_deletion() and r.still_view == null:
			var t0 := Prof.t0()
			var ok := r.make_still()
			Prof.add("ck.make_still", t0)
			if ok:
				stills += 1
	# Settled corpses cast shadows only up close (a shadow costs a draw per cascade).
	var sh_m := Tuning.number("lod.still_shadow_m", 20.0)
	for r in frozen:
		if is_instance_valid(r) and r.still_view:
			var near := r.still_view.global_position.distance_to(eye) < sh_m or r.segment_position("torso_lower").distance_to(eye) < sh_m
			r.still_view.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_ON if near else GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
	var t1 := Prof.t0()
	_restore_near(eye)
	Prof.add("ck.restore", t1)
	var t2 := Prof.t0()
	_shadows()
	Prof.add("ck.shadows", t2)
	var too_many := _baked.size() - int(Tuning.number("lod.budget.corpse.baked", 400))
	for i in maxi(too_many, 0):
		var b: Node3D = _baked.pop_front()
		if is_instance_valid(b):
			b.queue_free()


## Turn a settled corpse into static scenery in its final pose.
func bake(r: Ragdoll) -> Node3D:
	var root := Node3D.new()
	root.name = "Corpse%d" % _baked.size()
	add_child(root)
	r.drop_still()
	var mi2 := posed_mesh(r, root.global_transform)
	if mi2:
		root.add_child(mi2)
	root.set_meta("state", r.capture())
	root.set_meta("at", r.segment_position("torso_lower"))
	var body := StaticBody3D.new()
	body.collision_layer = 2
	body.collision_mask = 0
	root.add_child(body)
	for seg: String in r.bodies:
		if r.damage.destroyed.has(seg):
			continue
		var sb: RigidBody3D = r.bodies[seg]
		for c in sb.get_children():
			if c is CollisionShape3D:
				var cs := CollisionShape3D.new()
				cs.shape = (c as CollisionShape3D).shape
				body.add_child(cs)
				cs.global_transform = (c as CollisionShape3D).global_transform
	_frozen_order.erase(r)
	_baked.append(root)
	# Whatever lay against it must not hang in the air (gibs, guts, other dead).
	var lod := get_tree().get_first_node_in_group("physics_lod") as PhysicsLod
	r.queue_free()
	if lod:
		lod.wake_sphere(root.get_child(0).global_position if root.get_child_count() > 0 else global_position, 0.5)
	return root


## The body as it lies now, as ONE static mesh (one surface per material,
## distance LODs) in the space of `space` (world transform). Uses the body's
## own materials, so wounds and blood age keep updating. Null if nothing shows.
static func posed_mesh(r: Ragdoll, space: Transform3D, lods := true) -> MeshInstance3D:
	if r.flesh:
		return r.flesh.posed_mesh(space)
	# Pieces of the same look (texture, cloth/clip flags, shader) share ONE
	# material carrying every wound on the body in this mesh's space (the
	# wound shader works in model space): ~40 surfaces become ~8.
	var wa := r.wound_arrays(space)
	var down := (space.basis.inverse() * Vector3.DOWN).normalized()
	var shared := {}  # look key -> ShaderMaterial
	var merged := {}  # Material -> SurfaceTool
	for v: Dictionary in r.visuals:
		var node: Node3D = v["node"]
		if not node.visible:
			continue
		var skel: Skeleton3D = v["skeleton"]
		var parts: Array = v["meshes"].duplicate()
		# An uncut corpse is still one merged mesh (Ragdoll._merge_intact).
		if v.has("merged") and is_instance_valid(v["merged"]):
			parts.append(v["merged"])
		for mi: MeshInstance3D in parts:
			if not mi.visible or mi.mesh == null:
				continue
			var mesh := skin_pose(mi, skel)
			if mesh == null:
				continue
			for si in mesh.get_surface_count():
				var m := mi.material_override if mi.material_override else mi.get_active_material(si)
				if m == null:
					continue
				if m is ShaderMaterial and (m as ShaderMaterial).shader == BodyLook.WOUND:
					var sm := m as ShaderMaterial
					var tex: Variant = sm.get_shader_parameter("albedo_tex")
					var key := "%s/%s/%s/%s/%s" % [str(tex.get_rid().get_id()) if tex is Texture2D else "0", str(sm.get_shader_parameter("is_cloth")),
						str(sm.get_shader_parameter("alpha_clip")), str(sm.get_shader_parameter("tint")), sm.shader.resource_path if sm.shader else ""]
					if not shared.has(key):
						var dup := sm.duplicate() as ShaderMaterial
						dup.set_shader_parameter("wounds", wa[0])
						dup.set_shader_parameter("wound_dirs", wa[1])
						dup.set_shader_parameter("wound_count", wa[2])
						dup.set_shader_parameter("down_model", down)
						shared[key] = dup
					m = shared[key]
				_merge_surface(merged, mesh.surface_get_arrays(si), m, space.affine_inverse() * skel.global_transform)
	if merged.is_empty():
		return null
	var im := ImporterMesh.new()
	var mats: Array[Material] = []
	for m: Material in merged:
		var st: SurfaceTool = merged[m]
		im.add_surface(Mesh.PRIMITIVE_TRIANGLES, st.commit_to_arrays())
		mats.append(m)
	if lods:
		im.generate_lods(25.0, 60.0, [])  # costly: only for bakes seen from afar
	var out := MeshInstance3D.new()
	out.name = "Mesh"
	out.mesh = im.get_mesh()
	for i in mats.size():
		out.set_surface_override_material(i, mats[i])
	return out


static func _merge_surface(merged: Dictionary, arrays: Array, m: Material, xf: Transform3D) -> void:
	if not merged.has(m):
		var st0 := SurfaceTool.new()
		st0.begin(Mesh.PRIMITIVE_TRIANGLES)
		merged[m] = st0
	var st: SurfaceTool = merged[m]
	var part := ArrayMesh.new()
	part.add_surface_from_arrays(Mesh.PRIMITIVE_TRIANGLES, arrays)
	st.append_from(part, 0, xf)


## The mesh as it is posed right now, skinned on the CPU, in the skeleton's
## space. (MeshInstance3D.bake_mesh_from_current_skeleton_pose needs the
## renderer to have registered the skin, which headless runs never do.)
static func skin_pose(mi: MeshInstance3D, skel: Skeleton3D) -> ArrayMesh:
	var src := mi.mesh
	var skin := mi.skin
	if skin == null or not (src is ArrayMesh or src is Mesh):
		return null
	# Bind i -> matrix taking a rest-space vertex to its posed place (skeleton space).
	var mats: Array[Transform3D] = []
	for i in skin.get_bind_count():
		var bone := skin.get_bind_bone(i)
		if bone < 0:
			bone = skel.find_bone(skin.get_bind_name(i))
		mats.append(skel.get_bone_global_pose(maxi(bone, 0)) * skin.get_bind_pose(i))
	var out := ArrayMesh.new()
	for si in src.get_surface_count():
		var arrays := src.surface_get_arrays(si)
		var verts: PackedVector3Array = arrays[Mesh.ARRAY_VERTEX]
		var norms: PackedVector3Array = arrays[Mesh.ARRAY_NORMAL] if arrays[Mesh.ARRAY_NORMAL] != null else PackedVector3Array()
		var bones: PackedInt32Array = arrays[Mesh.ARRAY_BONES] if arrays[Mesh.ARRAY_BONES] != null else PackedInt32Array()
		var weights: PackedFloat32Array = arrays[Mesh.ARRAY_WEIGHTS] if arrays[Mesh.ARRAY_WEIGHTS] != null else PackedFloat32Array()
		var tans: PackedFloat32Array = arrays[Mesh.ARRAY_TANGENT] if arrays[Mesh.ARRAY_TANGENT] != null else PackedFloat32Array()
		if bones.is_empty() or verts.is_empty():
			continue
		var per := bones.size() / verts.size()
		for vi in verts.size():
			var p := Vector3.ZERO
			var n := Vector3.ZERO
			var tg := Vector3.ZERO
			var t0 := Vector3(tans[vi * 4], tans[vi * 4 + 1], tans[vi * 4 + 2]) if not tans.is_empty() else Vector3.ZERO
			var wsum := 0.0
			for k in per:
				var w := weights[vi * per + k]
				if w <= 0.0:
					continue
				var m: Transform3D = mats[bones[vi * per + k]]
				p += (m * verts[vi]) * w
				if not norms.is_empty():
					n += (m.basis * norms[vi]) * w
				if not tans.is_empty():
					tg += (m.basis * t0) * w
				wsum += w
			if wsum > 0.0:
				verts[vi] = p / wsum
				if not norms.is_empty():
					norms[vi] = n.normalized()
				if not tans.is_empty():
					tg = tg.normalized()
					tans[vi * 4] = tg.x
					tans[vi * 4 + 1] = tg.y
					tans[vi * 4 + 2] = tg.z
		arrays[Mesh.ARRAY_VERTEX] = verts
		if not norms.is_empty():
			arrays[Mesh.ARRAY_NORMAL] = norms
		arrays[Mesh.ARRAY_BONES] = null
		arrays[Mesh.ARRAY_WEIGHTS] = null
		if not tans.is_empty():
			arrays[Mesh.ARRAY_TANGENT] = tans
		out.add_surface_from_arrays(Mesh.PRIMITIVE_TRIANGLES, arrays)
	return out


## Baked corpses you come back to become real bodies again (frozen, as they lay).
func _restore_near(eye: Vector3) -> void:
	var near_m := Tuning.number("lod.corpse_restore_m", 18.0)
	var n := 0
	for i in range(_baked.size() - 1, -1, -1):
		if n >= int(Tuning.number("lod.corpse_restores_per_check", 2)):
			break
		var b: Node3D = _baked[i]
		if not is_instance_valid(b) or not b.has_meta("state"):
			continue
		if (b.get_meta("at") as Vector3).distance_to(eye) < near_m:
			restore(b)
			n += 1


func restore(b: Node3D) -> Ragdoll:
	var state: Dictionary = b.get_meta("state")
	_baked.erase(b)
	b.queue_free()
	var parent := get_parent()
	return Ragdoll.restore(parent, state)


func _shadows() -> void:
	var keep := int(Tuning.number("lod.budget.corpse.shadowed", 60))
	var n := _baked.size()
	for i in n:
		var b: Node3D = _baked[i]
		if not is_instance_valid(b):
			continue
		var cast := i >= n - keep
		for c in b.get_children():
			if c is MeshInstance3D:
				(c as MeshInstance3D).cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_ON if cast else GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
