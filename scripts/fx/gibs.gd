class_name Gibs
extends Node3D
## Gibs (DESIGN §6.4): meat chunks, bone shards, teeth, and for Tallymen brass
## gears and springs. They bounce, roll, splat blood where they land, then
## freeze into static pieces after a few seconds. They belong to the dead: they
## are never removed on rewind.

const MAX_LIVE := 300
const FREEZE_AFTER := 4.0

var live: Array[RigidBody3D] = []
var frozen_count := 0
var _rested: Array[int] = []  # batcher ids of gibs at rest
var _pool: Array[RigidBody3D] = []
var _bouncy := PhysicsMaterial.new()
var _dull := PhysicsMaterial.new()
var _meshes := {}
var _mats := {}
var _rng := RandomNumberGenerator.new()


## Organs thrown when a part bursts (Blender: pipeline/blender/make_organs.py).
const ORGANS_IN := {
	"torso_upper": ["heart", "lung_l", "lung_r"],
	"torso_lower": ["liver", "stomach", "kidney", "kidney"],
	"head": ["brain_l", "brain_r", "eye", "eye"],
}
const ORGAN_COLS := {
	"heart": Color(0.42, 0.05, 0.06), "lung_l": Color(0.62, 0.3, 0.32), "lung_r": Color(0.62, 0.3, 0.32),
	"liver": Color(0.26, 0.05, 0.04), "stomach": Color(0.55, 0.3, 0.28), "kidney": Color(0.33, 0.07, 0.06),
	"brain_l": Color(0.7, 0.55, 0.55), "brain_r": Color(0.7, 0.55, 0.55), "eye": Color(1, 1, 1),
}


func _ready() -> void:
	add_to_group("gibs")
	_bouncy.bounce = 0.25
	_bouncy.friction = 0.8
	_dull.bounce = 0.05
	_dull.friction = 0.8
	_rng.seed = 451
	_build_meshes()


func register(r: Ragdoll) -> void:
	r.severed.connect(func(seg: String, _p: Node3D) -> void: _on_sever(r, seg))
	r.wounded.connect(func(seg: String, p: Vector3, d: Vector3, e: float, k: int) -> void: _on_wound(r, seg, p, d, e, k))
	r.burst.connect(func(seg: String, p: Vector3, d: Vector3, _e: float) -> void:
		if r.flesh:
			return  # voxel people throw chunks of blocks (VoxelFlesh.burst)
		# Chunks by mass: ~4 per kg, 8 to 70; a head throws teeth and skull.
		var n := clampi(int(r.plan.segment_mass(seg) * 2.5), 6, 40)
		var bs := get_tree().get_first_node_in_group("blood_system") as BloodSystem
		if bs:
			n = maxi(3, int(n * bs.call("_distance_k", p)))
		var dd := d if d.length() > 0.01 else Vector3.UP
		burst(p, dd, n, false, seg == "head", 7.0)
		# Big pieces: chunks of flesh, and ribs from a chest.
		if GameSettings.gore != GameSettings.GORE_FULL:
			return
		for i in clampi(int(r.plan.segment_mass(seg) / 4.0), 1, 6):
			spawn("chunk", p, (dd + Vector3(_rng.randf_range(-0.7, 0.7), _rng.randf_range(0.1, 0.8), _rng.randf_range(-0.7, 0.7))).normalized() * _rng.randf_range(3.0, 8.0))
		if seg == "torso_upper":
			for i in 5:
				spawn("rib", p, (dd + Vector3(_rng.randf_range(-0.8, 0.8), _rng.randf_range(0.0, 0.9), _rng.randf_range(-0.8, 0.8))).normalized() * _rng.randf_range(3.0, 9.0))
		# What was inside, recognisable (owner: "organs"): what each part holds.
		for o: String in ORGANS_IN.get(seg, []):
			if _meshes.has(o):
				spawn(o, p, (dd + Vector3(_rng.randf_range(-0.7, 0.7), _rng.randf_range(0.2, 1.0), _rng.randf_range(-0.7, 0.7))).normalized() * _rng.randf_range(2.5, 7.0)))


func _on_sever(r: Ragdoll, seg: String) -> void:
	if r.flesh:
		return
	var jp: Vector3 = r.global_transform * r._joint_pos(seg)
	var dir := (r.segment_position(seg) - jp).normalized()
	burst(jp, dir, 5 + _rng.randi_range(0, 4), r.plan.tallyman, seg == "head", 2.5)


func _on_wound(r: Ragdoll, seg: String, p: Vector3, d: Vector3, e: float, kind: int) -> void:
	if kind != Ragdoll.EXIT or e < 140.0 or r.flesh:
		return
	var n := int(clampf(e / 90.0, 1, 5))
	burst(p, d, n, r.plan.tallyman, seg == "head", 4.0)


## Throw `count` gibs from `p` roughly along `dir`.
func burst(p: Vector3, dir: Vector3, count: int, tallyman: bool, head: bool, speed: float) -> void:
	GameSettings.ensure()
	if Tuning.number("gore.gibs_off", 0.0) > 0.5:
		return
	if GameSettings.gore != GameSettings.GORE_FULL:
		return
	for i in count:
		var kind := "meat"
		var roll := _rng.randf()
		if tallyman and roll < 0.45:
			kind = "gear" if _rng.randf() < 0.6 else "spring"
		elif roll < 0.25:
			kind = "bone"
		elif head and roll < 0.45:
			kind = "tooth"
		elif roll < 0.35:
			kind = "organ"
		var v := (dir + Vector3(_rng.randf_range(-0.6, 0.6), _rng.randf_range(0.0, 0.8), _rng.randf_range(-0.6, 0.6))).normalized() * speed * _rng.randf_range(0.5, 1.2)
		spawn(kind, p, v)


func spawn(kind: String, p: Vector3, v: Vector3) -> RigidBody3D:
	var mesh_list: Array = _meshes[kind]
	var mesh: Mesh = mesh_list[_rng.randi() % mesh_list.size()]
	# Pooled: creating a body and its nodes per gib was the massacre's spike.
	var b: RigidBody3D = _pool.pop_back() if not _pool.is_empty() else _new_body()
	var cs := b.get_child(0) as CollisionShape3D
	var mi := b.get_child(1) as MeshInstance3D
	var r := maxf(0.004, mesh.get_aabb().size.length() * 0.3)
	(cs.shape as SphereShape3D).radius = r
	mi.mesh = mesh
	mi.material_override = _mats[kind]
	b.mass = clampf(r * r * r * 4000.0 * (8.0 if kind == "gear" else 1.0), 0.003, 0.4)
	b.physics_material_override = _bouncy if kind in ["gear", "bone", "tooth"] else _dull
	b.set_meta("kind", kind)
	b.set_meta("age", 0.0)
	b.set_meta("splats", 0)
	b.set_meta("still", 0.0)
	b.set_meta("landed", false)
	b.freeze = false
	b.sleeping = false
	add_child(b)
	b.global_position = p
	b.linear_velocity = v
	b.angular_velocity = Vector3(_rng.randf_range(-15, 15), _rng.randf_range(-15, 15), _rng.randf_range(-15, 15))
	live.append(b)
	# Over the cap: the oldest goes to rest if it has landed, else it is
	# removed. (Freezing it in place left gibs hanging in the sky.)
	while live.size() > MAX_LIVE:
		var old: RigidBody3D = live.pop_front()
		if is_instance_valid(old) and bool(old.get_meta("landed")):
			_freeze(old)
		elif is_instance_valid(old):
			_recycle(old)
	return b


func _new_body() -> RigidBody3D:
	var b := RigidBody3D.new()
	b.collision_layer = 4
	b.collision_mask = 1 | 2 | 4 | 64
	var cs := CollisionShape3D.new()
	cs.shape = SphereShape3D.new()
	b.add_child(cs)
	var mi := MeshInstance3D.new()
	mi.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF  # small and fast: shadows cost draws, nobody sees them
	b.add_child(mi)
	b.angular_damp = 1.5
	b.linear_damp = 0.1
	b.contact_monitor = true
	b.max_contacts_reported = 1
	b.body_entered.connect(_on_gib_contact.bind(b))
	return b


## Back to the pool (out of the tree), or freed if the pool is full.
func _recycle(b: RigidBody3D) -> void:
	if b.get_parent() == self:
		remove_child(b)
	if _pool.size() < 400:
		_pool.append(b)
	else:
		b.free()


func _on_gib_contact(_other: Node, b: RigidBody3D) -> void:
	b.set_meta("landed", true)
	var k: String = b.get_meta("kind")
	if k == "gear" or int(b.get_meta("splats")) > 2:
		return
	b.set_meta("splats", int(b.get_meta("splats")) + 1)
	for c: BloodCanvas in get_tree().get_nodes_in_group("blood_canvas"):
		if c.contains(b.global_position, 0.1):
			c.splat(b.global_position, 0.025 + 0.02 * _rng.randf(), 0.7, b.linear_velocity, 1.5 + b.linear_velocity.length() * 0.3)
			break


func _physics_process(dt: float) -> void:
	var _pt := Prof.t0()
	_prof_physics_process(dt)
	Prof.add("gibs", _pt)


func _prof_physics_process(dt: float) -> void:
	var keep: Array[RigidBody3D] = []
	for b in live:
		if not is_instance_valid(b):
			continue
		var age := float(b.get_meta("age")) + dt
		b.set_meta("age", age)
		# Rest only once it has touched something and stayed still a moment:
		# a gib at the top of its arc is slow too.
		var still := float(b.get_meta("still"))
		still = still + dt if b.linear_velocity.length() < 0.2 else 0.0
		b.set_meta("still", still)
		if bool(b.get_meta("landed")) and still > 0.35 and age > 0.5:
			_freeze(b)
		elif age > 30.0 and b.global_position.y < -50.0:
			_recycle(b)  # fell out of the world
		else:
			keep.append(b)
	live = keep


## A gib at rest becomes an instance in the shared MultiMesh batcher (no
## node, no body: thousands cost a few draws); the oldest go past the cap.
func _freeze(b: RigidBody3D) -> void:
	if not is_instance_valid(b):
		return
	var lod := get_tree().get_first_node_in_group("physics_lod") as PhysicsLod
	var mi: MeshInstance3D
	for c in b.get_children():
		if c is MeshInstance3D:
			mi = c
	if lod and mi:
		_rested.append(lod.batcher.add(mi.mesh, mi.material_override, mi.global_transform, false))
		while _rested.size() > int(Tuning.number("gore.max_rested_gibs", 4000)):
			lod.batcher.remove(_rested.pop_front())
		_recycle(b)
	else:
		b.freeze_mode = RigidBody3D.FREEZE_MODE_STATIC
		b.freeze = true
		b.contact_monitor = false
	frozen_count += 1


## Remove every gib, flying or resting.
func clear() -> void:
	for b in live:
		if is_instance_valid(b):
			_recycle(b)
	live.clear()
	var lod := get_tree().get_first_node_in_group("physics_lod") as PhysicsLod
	if lod:
		for id in _rested:
			lod.batcher.remove(id)
	_rested.clear()
	for c in get_children():
		if c is RigidBody3D:
			c.queue_free()


## A rewind fixes every gib where it lies.
func settle_all() -> void:
	for b in live:
		_freeze(b)
	live.clear()


func total() -> int:
	return get_child_count()


# --- Procedural gib meshes --------------------------------------------------

func _build_meshes() -> void:
	var flesh := ShaderMaterial.new()
	flesh.shader = preload("res://shaders/gib_flesh.gdshader")
	var bone := ShaderMaterial.new()
	bone.shader = preload("res://shaders/bone.gdshader")
	var tooth := StandardMaterial3D.new()
	tooth.albedo_color = Color(0.86, 0.82, 0.7)
	tooth.roughness = 0.3
	var organ := StandardMaterial3D.new()
	organ.albedo_color = Color(0.22, 0.03, 0.04)
	organ.roughness = 0.15
	var brass := StandardMaterial3D.new()
	brass.albedo_color = Color(0.82, 0.6, 0.3)
	brass.metallic = 1.0
	brass.roughness = 0.32
	var ice := StandardMaterial3D.new()
	ice.albedo_color = Color(0.75, 0.86, 0.96, 0.9)
	ice.transparency = BaseMaterial3D.TRANSPARENCY_ALPHA
	ice.roughness = 0.06
	ice.metallic = 0.15
	_mats = {"ice": ice, "meat": flesh, "organ": organ, "bone": bone, "tooth": tooth, "gear": brass, "spring": brass, "chunk": flesh, "rib": bone}
	_meshes = {
		"meat": [_lump(0.025, 1), _lump(0.035, 2), _lump(0.02, 3), _lump(0.03, 4)],
		"organ": [_lump(0.045, 5, Vector3(1.4, 0.6, 1.0)), _lump(0.04, 6, Vector3(1.0, 0.7, 1.6))],
		"bone": [_shard(0.035, 7), _shard(0.025, 8), _shard(0.045, 9)],
		"chunk": [_lump(0.07, 11, Vector3(1.3, 0.8, 1.0)), _lump(0.09, 12, Vector3(1.0, 0.7, 1.4)), _lump(0.06, 13)],
		"rib": [_shard(0.16, 14), _shard(0.2, 15), _shard(0.13, 16)],
		"tooth": [_lump(0.006, 10, Vector3(0.8, 1.3, 0.8))],
		"gear": [_gear(0.022, 12), _gear(0.016, 10), _gear(0.03, 16)],
		"spring": [_spring(0.008, 0.04, 6)],
		"ice": [_shard(0.14, 21), _lump(0.07, 22, Vector3(1.3, 0.7, 1.0)), _shard(0.2, 23), _lump(0.05, 24)],
	}
	# The organs: sculpted meshes with vertex-coloured detail (fat, folds,
	# the iris), in a wet material each.
	var org := load("res://assets/gore/organs.glb") as PackedScene
	if org:
		var root := org.instantiate()
		for mi in root.find_children("*", "MeshInstance3D", true, false):
			var nm := String(mi.name)
			if not ORGAN_COLS.has(nm):
				continue
			var m := StandardMaterial3D.new()
			m.vertex_color_use_as_albedo = true
			m.albedo_color = ORGAN_COLS[nm] * 1.6 if nm != "eye" else Color(1, 1, 1)
			m.roughness = 0.12
			m.clearcoat_enabled = true
			m.clearcoat = 0.6
			_meshes[nm] = [(mi as MeshInstance3D).mesh]
			_mats[nm] = m
		root.free()


func _lump(radius: float, seed_value: int, scale := Vector3.ONE) -> Mesh:
	var noise := FastNoiseLite.new()
	noise.seed = seed_value
	noise.frequency = 2.2 / radius * 0.02
	var sphere := SphereMesh.new()
	sphere.radius = radius
	sphere.height = radius * 2.0
	sphere.radial_segments = 14
	sphere.rings = 8
	var arr := sphere.get_mesh_arrays()
	var verts: PackedVector3Array = arr[Mesh.ARRAY_VERTEX]
	var rng := RandomNumberGenerator.new()
	rng.seed = seed_value
	# Torn, flattened chunks: stretched, one side sheared off, lumpy.
	var squash := Vector3(rng.randf_range(0.8, 1.6), rng.randf_range(0.45, 0.8), rng.randf_range(0.7, 1.3))
	var cut := Vector3(rng.randf_range(-1, 1), rng.randf_range(-1, 1), rng.randf_range(-1, 1)).normalized()
	for i in verts.size():
		var p := verts[i]
		var n := noise.get_noise_3dv(p / radius * 2.1)
		var q := p * (1.0 + n * 0.8) * squash
		var dc := q.dot(cut)
		if dc > radius * 0.35:
			q -= cut * (dc - radius * 0.35)
		verts[i] = q * scale
	arr[Mesh.ARRAY_VERTEX] = verts
	return _rebuild(arr)


func _shard(length: float, seed_value: int) -> Mesh:
	var rng := RandomNumberGenerator.new()
	rng.seed = seed_value
	var cyl := CylinderMesh.new()
	cyl.top_radius = length * 0.12
	cyl.bottom_radius = length * 0.2
	cyl.height = length
	cyl.radial_segments = 6
	cyl.rings = 2
	var arr := cyl.get_mesh_arrays()
	var verts: PackedVector3Array = arr[Mesh.ARRAY_VERTEX]
	for i in verts.size():
		var p := verts[i]
		verts[i] = p + Vector3(rng.randf_range(-1, 1), rng.randf_range(-1, 1) * 2.0, rng.randf_range(-1, 1)) * length * 0.06
	arr[Mesh.ARRAY_VERTEX] = verts
	return _rebuild(arr)


func _gear(radius: float, teeth: int) -> Mesh:
	var st := SurfaceTool.new()
	st.begin(Mesh.PRIMITIVE_TRIANGLES)
	var h := radius * 0.25
	var pts: Array[Vector2] = []
	for i in teeth * 4:
		var a := float(i) / (teeth * 4) * TAU
		var r := radius if (i % 4) < 2 else radius * 0.8
		pts.append(Vector2(cos(a), sin(a)) * r)
	var n := pts.size()
	for i in n:
		var a := pts[i]
		var b := pts[(i + 1) % n]
		var hub := radius * 0.25
		var ah := a.normalized() * hub
		var bh := b.normalized() * hub
		for y: float in [h * 0.5, -h * 0.5]:
			var up := 1.0 if y > 0.0 else -1.0
			st.set_normal(Vector3(0, up, 0))
			if up > 0.0:
				_tri(st, Vector3(ah.x, y, ah.y), Vector3(a.x, y, a.y), Vector3(b.x, y, b.y))
				_tri(st, Vector3(ah.x, y, ah.y), Vector3(b.x, y, b.y), Vector3(bh.x, y, bh.y))
			else:
				_tri(st, Vector3(ah.x, y, ah.y), Vector3(b.x, y, b.y), Vector3(a.x, y, a.y))
				_tri(st, Vector3(ah.x, y, ah.y), Vector3(bh.x, y, bh.y), Vector3(b.x, y, b.y))
		var out := Vector3((a + b).x, 0, (a + b).y).normalized()
		st.set_normal(out)
		_tri(st, Vector3(a.x, h * 0.5, a.y), Vector3(a.x, -h * 0.5, a.y), Vector3(b.x, -h * 0.5, b.y))
		_tri(st, Vector3(a.x, h * 0.5, a.y), Vector3(b.x, -h * 0.5, b.y), Vector3(b.x, h * 0.5, b.y))
	return st.commit()


func _spring(radius: float, length: float, turns: int) -> Mesh:
	var st := SurfaceTool.new()
	st.begin(Mesh.PRIMITIVE_TRIANGLES)
	var steps := turns * 12
	var wire := radius * 0.22
	for i in steps:
		var t0 := float(i) / steps
		var t1 := float(i + 1) / steps
		var p0 := Vector3(cos(t0 * turns * TAU) * radius, t0 * length - length * 0.5, sin(t0 * turns * TAU) * radius)
		var p1 := Vector3(cos(t1 * turns * TAU) * radius, t1 * length - length * 0.5, sin(t1 * turns * TAU) * radius)
		var fwd := (p1 - p0).normalized()
		var side := fwd.cross(Vector3.UP).normalized()
		var up := side.cross(fwd).normalized()
		for k in 6:
			var a0 := float(k) / 6.0 * TAU
			var a1 := float(k + 1) / 6.0 * TAU
			var o0 := (side * cos(a0) + up * sin(a0)) * wire
			var o1 := (side * cos(a1) + up * sin(a1)) * wire
			st.set_normal(o0.normalized())
			_tri(st, p0 + o0, p1 + o0, p1 + o1)
			_tri(st, p0 + o0, p1 + o1, p0 + o1)
	return st.commit()


func _tri(st: SurfaceTool, a: Vector3, b: Vector3, c: Vector3) -> void:
	st.add_vertex(a)
	st.add_vertex(b)
	st.add_vertex(c)


func _rebuild(arr: Array) -> Mesh:
	var m := ArrayMesh.new()
	arr[Mesh.ARRAY_NORMAL] = null
	arr[Mesh.ARRAY_TANGENT] = null
	m.add_surface_from_arrays(Mesh.PRIMITIVE_TRIANGLES, arr)
	var st := SurfaceTool.new()
	st.create_from(m, 0)
	st.generate_normals()
	return st.commit()


func _exit_tree() -> void:
	for b in _pool:
		if is_instance_valid(b):
			b.free()
	_pool.clear()
