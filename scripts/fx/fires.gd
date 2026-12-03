class_name Fires
extends Node3D
## Cars burn and blow up (Destroy All Humans' chain reactions). Every car
## (group "cars": parked, traffic, cruisers, trucks, the helicopter) that is
## loose (unfrozen: a wreck) collects damage from crashes: each tick its loss
## of speed beyond `fire.dv_free` adds up (slowing hard, not being thrown;
## punches add damage directly, Strength). Past `fire.ignite` it
## burns (flames, smoke, a flickering light) and after `fire.burn_s` (or at
## once past `fire.explode`) it explodes: a flash, a dark plume, a blast that
## throws people and loose things, breaks street furniture, sets other cars
## burning, hurts you if you're close, and is blamed on you. What's left is
## a charred shell that smokes a while.
## Budgets: `fire.max_burning` burning at once; F1 > World > Ignite nearest car.

const FIRE_COL := [Color(1.0, 0.85, 0.4), Color(1.0, 0.45, 0.1), Color(0.6, 0.12, 0.04)]

var _state: Dictionary = {}  # car id -> {car, dmg, last_v, burn, fx}
var _tex: Texture2D
var _charred: StandardMaterial3D
var _boom_player_pool: Array[AudioStreamPlayer3D] = []


func _ready() -> void:
	add_to_group("fires")
	var g := Gradient.new()
	g.colors = PackedColorArray([Color(1, 1, 1, 1), Color(1, 1, 1, 0)])
	var gt := GradientTexture2D.new()
	gt.gradient = g
	gt.fill = GradientTexture2D.FILL_RADIAL
	gt.fill_from = Vector2(0.5, 0.5)
	gt.fill_to = Vector2(0.5, 0.0)
	gt.width = 64
	gt.height = 64
	_tex = gt
	_charred = StandardMaterial3D.new()
	_charred.albedo_color = Color(0.05, 0.045, 0.04)
	_charred.roughness = 0.95
	DebugHook.button(self, "World", "Ignite the nearest car", func() -> String:
		var c := _nearest_car()
		if c == null:
			return "No car near"
		ignite(c)
		return "Burning")


func _nearest_car() -> RigidBody3D:
	var cam := get_viewport().get_camera_3d()
	if cam == null:
		return null
	var best: RigidBody3D = null
	var bd := 60.0
	for n in get_tree().get_nodes_in_group("cars"):
		var c := n as RigidBody3D
		var d := c.global_position.distance_to(cam.global_position)
		if d < bd:
			bd = d
			best = c
	return best


func _st(c: RigidBody3D) -> Dictionary:
	var id := c.get_instance_id()
	if not _state.has(id):
		_state[id] = {"car": c, "dmg": 0.0, "last_v": c.linear_velocity, "burn": -1.0, "fx": null, "dead": false}
	return _state[id]


## Add damage to a car (blasts, punches): it may catch fire or blow. With
## a point (and the blow's direction), the body dents there and a hard blow
## knocks chunks of panel off.
func hurt(c: RigidBody3D, amount: float, at := Vector3.INF, dir := Vector3.ZERO) -> void:
	if not is_instance_valid(c):
		return
	var s := _st(c)
	if s["dead"]:
		return
	if at != Vector3.INF:
		dent(c, at, dir, amount)
	s["dmg"] = float(s["dmg"]) + amount
	if float(s["dmg"]) >= Tuning.number("fire.explode", 70.0):
		_explode.call_deferred(c)
	elif float(s["dmg"]) >= Tuning.number("fire.ignite", 28.0) and float(s["burn"]) < 0.0:
		ignite(c)


func ignite(c: RigidBody3D) -> void:
	var s := _st(c)
	if float(s["burn"]) >= 0.0 or s["dead"]:
		return
	if burning() >= int(Tuning.number("fire.max_burning", 6)):
		_explode.call_deferred(c)  # over budget: skip straight to the end
		return
	s["burn"] = Tuning.number("fire.burn_s", 8.0) * randf_range(0.8, 1.3)
	s["fx"] = _flames(c)
	Sfx.at(c, "impact_heavy", c.global_position, {"volume_db": -6.0, "pitch": 0.7})


func burning() -> int:
	var n := 0
	for id: int in _state:
		if float(_state[id]["burn"]) >= 0.0 and not _state[id]["dead"]:
			n += 1
	return n


## Flames, smoke and a flickering light on the car.
func _flames(c: RigidBody3D) -> Node3D:
	var root := Node3D.new()
	root.name = "Fire"
	c.add_child(root)
	root.position = Vector3(0, 1.0, -1.2)
	var flames := _emitter(160, 0.9, Vector3(0, 3.5, 0), 0.6, 1.4, true)
	flames.name = "Flames"
	root.add_child(flames)
	var smoke := _emitter(90, 3.5, Vector3(0, 4.0, 0), 1.2, 4.5, false)
	smoke.position = Vector3(0, 1.0, 0)
	root.add_child(smoke)
	var l := OmniLight3D.new()
	l.name = "Light"
	l.light_color = Color(1.0, 0.5, 0.15)
	l.omni_range = 11.0
	l.light_energy = 2.5
	l.position = Vector3(0, 1.0, 0)
	root.add_child(l)
	return root


func _emitter(amount: int, life: float, vel: Vector3, size0: float, size1: float, fire: bool) -> GPUParticles3D:
	var p := GPUParticles3D.new()
	p.amount = amount
	p.lifetime = life
	p.local_coords = false
	p.visibility_aabb = AABB(Vector3(-8, -2, -8), Vector3(16, 20, 16))
	var pm := ParticleProcessMaterial.new()
	pm.emission_shape = ParticleProcessMaterial.EMISSION_SHAPE_SPHERE
	pm.emission_sphere_radius = 0.9 if fire else 0.6
	pm.direction = Vector3.UP
	pm.spread = 18.0 if fire else 25.0
	pm.initial_velocity_min = vel.y * 0.6
	pm.initial_velocity_max = vel.y
	pm.gravity = Vector3(0.4, 1.5 if fire else 0.6, 0)
	pm.damping_min = 1.0
	pm.damping_max = 2.0
	var curve := Curve.new()
	curve.add_point(Vector2(0, size0 / size1))
	curve.add_point(Vector2(1, 1.0))
	var ct := CurveTexture.new()
	ct.curve = curve
	pm.scale_curve = ct
	pm.scale_min = size1 * 0.8
	pm.scale_max = size1
	var grad := Gradient.new()
	if fire:
		grad.colors = PackedColorArray([Color(FIRE_COL[0], 0.9), Color(FIRE_COL[1], 0.8), Color(FIRE_COL[2], 0.0)])
		grad.offsets = PackedFloat32Array([0.0, 0.4, 1.0])
	else:
		grad.colors = PackedColorArray([Color(0.12, 0.11, 0.1, 0.0), Color(0.1, 0.09, 0.09, 0.55), Color(0.2, 0.2, 0.2, 0.0)])
		grad.offsets = PackedFloat32Array([0.0, 0.2, 1.0])
	var gt := GradientTexture1D.new()
	gt.gradient = grad
	pm.color_ramp = gt
	p.process_material = pm
	var q := QuadMesh.new()
	q.size = Vector2(0.75, 1.35) if fire else Vector2.ONE  # tongues of flame, round smoke
	var m := StandardMaterial3D.new()
	m.shading_mode = BaseMaterial3D.SHADING_MODE_UNSHADED
	m.billboard_mode = BaseMaterial3D.BILLBOARD_PARTICLES
	m.vertex_color_use_as_albedo = true
	m.albedo_texture = _tex
	m.transparency = BaseMaterial3D.TRANSPARENCY_ALPHA
	if fire:
		m.blend_mode = BaseMaterial3D.BLEND_MODE_ADD
	m.disable_receive_shadows = true
	q.material = m
	p.draw_pass_1 = q
	p.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
	p.emitting = true
	return p


func _physics_process(dt: float) -> void:
	var dv_free := Tuning.number("fire.dv_free", 7.0)
	# Loose cars take damage from hard knocks (their own change in velocity).
	for n in get_tree().get_nodes_in_group("cars"):
		var c := n as RigidBody3D
		if c.freeze:
			continue
		var s := _st(c)
		if s["dead"]:
			continue
		var v := c.linear_velocity
		var dv := (s["last_v"] as Vector3).length() - v.length()  # slowing down: a crash
		s["last_v"] = v
		if dv > dv_free:
			# A crash: the end it was travelling toward crumples.
			var lv := s["last_hit_v"] as Vector3 if s.has("last_hit_v") else Vector3.ZERO
			var mv := (lv if lv.length() > 0.1 else c.linear_velocity).normalized()
			var front := c.global_position + Vector3.UP * 0.6 + mv * float(c.get_meta("length", 4.0)) * 0.5
			hurt(c, (dv - dv_free) * Tuning.number("fire.dv_k", 2.0), front, -mv)
		s["last_hit_v"] = v
	# Burning ones count down; flicker the light.
	for id: int in _state.keys():
		var s: Dictionary = _state[id]
		var cv: Variant = s["car"]
		if not is_instance_valid(cv):
			_state.erase(id)
			continue
		if float(s["burn"]) >= 0.0 and not s["dead"]:
			s["burn"] = float(s["burn"]) - dt
			var fx: Variant = s["fx"]
			if is_instance_valid(fx):
				var l := (fx as Node).get_node_or_null("Light") as OmniLight3D
				if l:
					l.light_energy = 2.0 + randf() * 1.5
			if float(s["burn"]) <= 0.0:
				_explode(cv as RigidBody3D)


# --- Dents ---------------------------------------------------------------------

var _dents_frame := -1
var _dents_left := 0


## The panels round `at` pushed in along `dir`, the deeper the harder the
## blow (`fire.dent_k` m per damage point, at most `fire.dent_max` a blow),
## with a little crumple. The car gets its own copy of its meshes on its
## first dent. At most `fire.dents_per_frame` cars a frame (a pile-up).
func dent(c: RigidBody3D, at: Vector3, dir: Vector3, amount: float) -> void:
	var f := Engine.get_process_frames()
	if f != _dents_frame:
		_dents_frame = f
		_dents_left = int(Tuning.number("fire.dents_per_frame", 3))
	if _dents_left <= 0 or amount < Tuning.number("fire.dent_min", 1.5):
		return
	var now := RealClock.ms()
	if now - int(c.get_meta("dent_ms", -100000)) < 120:
		return
	c.set_meta("dent_ms", now)
	_dents_left -= 1
	if dir.length() < 0.01:
		dir = (c.global_position - at).normalized()
	var depth := minf(amount * Tuning.number("fire.dent_k", 0.006), Tuning.number("fire.dent_max", 0.2))
	var radius := clampf(0.35 + amount * 0.012, 0.35, 0.95)
	var model := c.get_node_or_null("Model")
	if model:
		for mi in model.find_children("*", "MeshInstance3D", true, false):
			if _in_wheel(mi, model):
				continue
			_dent_mesh(mi as MeshInstance3D, at, dir.normalized(), radius, depth)
	# A hard blow knocks bits of panel off, in its paint, and a spray.
	if amount >= Tuning.number("fire.chunk_dmg", 8.0):
		var rng := RandomNumberGenerator.new()
		rng.seed = now + c.get_instance_id()
		var paint := paint_of(c)
		var n := 1 + int(amount >= Tuning.number("fire.chunk_dmg", 8.0) * 2.5)
		for i in n:
			var size := Vector3(rng.randf_range(0.22, 0.45), rng.randf_range(0.05, 0.09), rng.randf_range(0.18, 0.38))
			var p := at - dir * 0.25 + Vector3(rng.randf_range(-0.2, 0.2), rng.randf_range(-0.1, 0.2), rng.randf_range(-0.2, 0.2))
			var vel := c.linear_velocity - dir * rng.randf_range(1.5, 4.0) + Vector3.UP * rng.randf_range(1.5, 4.0)
			var pc := Blocks.piece(c.get_parent(), Transform3D(c.global_transform.basis, p), size, 0.08, paint, size.x * size.y * size.z * 900.0, vel, rng, 0.4, 0.0)
			pc.collision_layer = 4
			pc.collision_mask = 1 | 4 | 64
		var vx := get_tree().get_first_node_in_group("voxels") as Voxels
		if vx:
			vx.burst(at - dir * 0.15, Vector3(0.25, 0.2, 0.25), paint, 24, -dir * 4.0 + Vector3.UP * 2.0, 0.05)


static func _in_wheel(n: Node, stop: Node) -> bool:
	var p := n
	while p and p != stop:
		if String(p.name).begins_with("wheel_"):
			return true
		p = p.get_parent()
	return false


## Dents run on a worker thread (local tessellation is ~30 ms of GDScript
## here): [task id, result holder, MeshInstance (weak), source mesh, frame].
var _dent_jobs: Array = []


func _dent_mesh(mi: MeshInstance3D, at: Vector3, dir: Vector3, radius: float, depth: float) -> void:
	if mi.mesh == null or mi.has_meta("denting"):
		return  # (one dent in flight per mesh; blows are throttled anyway)
	var inv := mi.global_transform.affine_inverse()
	var lp := inv * at
	var ld := (inv.basis * dir)
	var scale := ld.length()
	if scale < 1e-6:
		return
	ld /= scale
	var lr := radius * scale  # into the mesh's own units
	var src := mi.mesh
	if not src.get_aabb().grow(lr).has_point(lp):
		return
	# Arrays to the worker; materials stay here (resources held by a task
	# outlived the RenderingServer at exit).
	var surfaces: Array = []
	var mats: Array = []
	for si in src.get_surface_count():
		surfaces.append([src.surface_get_primitive_type(si), src.surface_get_arrays(si)])
		mats.append(src.surface_get_material(si))
	var edge := Tuning.number("fire.dent_edge_m", 0.12) * scale
	var dd := depth * scale
	var holder: Array = [null]
	var id := WorkerThreadPool.add_task(func() -> void: holder[0] = Fires.dented_surfaces(surfaces, lp, ld, lr, dd, edge))
	mi.set_meta("denting", true)
	_dent_jobs.append([id, holder, weakref(mi), src, Engine.get_process_frames(), mats])


## Finished dents handed over (a job two frames old is waited for).
func _poll_dents() -> void:
	if _dent_jobs.is_empty():
		return
	var f := Engine.get_process_frames()
	var keep: Array = []
	for j: Array in _dent_jobs:
		if not WorkerThreadPool.is_task_completed(int(j[0])) and f - int(j[4]) < 2:
			keep.append(j)
			continue
		WorkerThreadPool.wait_for_task_completion(int(j[0]))
		var mi := (j[2] as WeakRef).get_ref() as MeshInstance3D
		if mi == null or not is_instance_valid(mi):
			continue
		mi.remove_meta("denting")
		var res: Variant = (j[1] as Array)[0]
		if res == null or mi.mesh != j[3]:
			continue
		var out := ArrayMesh.new()
		var mats: Array = j[5]
		for si in (res as Array).size():
			var sf: Array = res[si]
			out.add_surface_from_arrays(int(sf[0]), sf[1])
			out.surface_set_material(si, mats[si])
		mi.mesh = out
		mi.set_meta("dented", true)
	_dent_jobs = keep


func _process(_dt: float) -> void:
	_poll_dents()


func _exit_tree() -> void:
	for j: Array in _dent_jobs:
		WorkerThreadPool.wait_for_task_completion(int(j[0]))
	_dent_jobs.clear()


## The dent itself, on plain arrays (thread-safe): `surfaces` is
## [[primitive, arrays, material], ...]; returns the same, dented, or null
## if nothing moved.
static func dented_surfaces(surfaces: Array, lp: Vector3, ld: Vector3, lr: float, dd: float, edge: float) -> Variant:
	var any := false
	var out: Array = []
	for sf: Array in surfaces:
		var arr: Array = sf[1]
		if int(sf[0]) == Mesh.PRIMITIVE_TRIANGLES:
			arr = _tessellate(arr, lp, lr * 1.5, edge)
		var v: PackedVector3Array = arr[Mesh.ARRAY_VERTEX]
		var nrm: PackedVector3Array = arr[Mesh.ARRAY_NORMAL] if arr[Mesh.ARRAY_NORMAL] != null else PackedVector3Array()
		for i in v.size():
			var d := v[i].distance_to(lp)
			if d < lr:
				var k := 1.0 - d / lr
				var s3 := k * k * (3.0 - 2.0 * k)
				# Crumple by position (split vertices on hard edges share a
				# position and must move together, or the panel cracks open).
				var jit := 0.75 + 0.5 * fposmod(sin(v[i].dot(Vector3(12.9898, 78.233, 37.719))) * 43758.5453, 1.0)
				if not nrm.is_empty():
					# The bowl's slope tilts the normal toward its centre, so
					# the dent shades as a hollow.
					var radial := v[i] - lp
					radial -= ld * radial.dot(ld)
					if radial.length() > 1e-5:
						var slope := dd * jit * 6.0 * k * (1.0 - k) / lr
						nrm[i] = (nrm[i] - radial.normalized() * slope).normalized()
				v[i] += ld * dd * s3 * jit
				any = true
		arr[Mesh.ARRAY_VERTEX] = v
		if not nrm.is_empty():
			arr[Mesh.ARRAY_NORMAL] = nrm
		# Imported surfaces may carry LOD and compression data; a plain copy.
		out.append([sf[0], arr])
	return out if any else null


## Splits the triangles near `centre` (within `reach`) until their edges are
## under `edge`, so a dent has vertices to move (car panels are a few big
## triangles). Midpoints are shared between neighbours; past `reach` nothing
## splits, and the dent stops short of it, so no seam opens.
static func _tessellate(arr: Array, centre: Vector3, reach: float, edge: float) -> Array:
	var v: PackedVector3Array = arr[Mesh.ARRAY_VERTEX]
	var idx: PackedInt32Array
	if arr[Mesh.ARRAY_INDEX] != null:
		idx = arr[Mesh.ARRAY_INDEX]
	else:
		idx = PackedInt32Array()
		idx.resize(v.size())
		for i in v.size():
			idx[i] = i
	var nrm: PackedVector3Array = arr[Mesh.ARRAY_NORMAL] if arr[Mesh.ARRAY_NORMAL] != null else PackedVector3Array()
	var tan: PackedFloat32Array = arr[Mesh.ARRAY_TANGENT] if arr[Mesh.ARRAY_TANGENT] != null else PackedFloat32Array()
	var col: PackedColorArray = arr[Mesh.ARRAY_COLOR] if arr[Mesh.ARRAY_COLOR] != null else PackedColorArray()
	var uv: PackedVector2Array = arr[Mesh.ARRAY_TEX_UV] if arr[Mesh.ARRAY_TEX_UV] != null else PackedVector2Array()
	var uv2: PackedVector2Array = arr[Mesh.ARRAY_TEX_UV2] if arr[Mesh.ARRAY_TEX_UV2] != null else PackedVector2Array()
	var mids := {}
	var e2 := edge * edge
	var limit := v.size() + 6000  # a cap on new vertices per dent
	var out := PackedInt32Array()
	var stack := PackedInt32Array(idx)
	var touched := false
	while not stack.is_empty():
		var n := stack.size()
		var c := stack[n - 1]
		var b := stack[n - 2]
		var a := stack[n - 3]
		stack.resize(n - 3)
		var pa := v[a]
		var pb := v[b]
		var pc := v[c]
		var near := (pa + pb + pc) / 3.0
		var rad := maxf(maxf(pa.distance_to(near), pb.distance_to(near)), pc.distance_to(near))
		var longest := maxf(maxf(pa.distance_squared_to(pb), pb.distance_squared_to(pc)), pc.distance_squared_to(pa))
		if near.distance_to(centre) - rad > reach or longest <= e2 or v.size() >= limit:
			out.append(a)
			out.append(b)
			out.append(c)
			continue
		touched = true
		var m: Array[int] = []
		for pair: Vector2i in [Vector2i(a, b), Vector2i(b, c), Vector2i(c, a)]:
			var key := Vector2i(mini(pair.x, pair.y), maxi(pair.x, pair.y))
			if mids.has(key):
				m.append(mids[key])
				continue
			var i := v.size()
			v.append((v[pair.x] + v[pair.y]) * 0.5)
			if not nrm.is_empty():
				nrm.append((nrm[pair.x] + nrm[pair.y]).normalized())
			if not tan.is_empty():
				for t in 4:
					tan.append((tan[pair.x * 4 + t] + tan[pair.y * 4 + t]) * 0.5)
			if not col.is_empty():
				col.append(col[pair.x].lerp(col[pair.y], 0.5))
			if not uv.is_empty():
				uv.append((uv[pair.x] + uv[pair.y]) * 0.5)
			if not uv2.is_empty():
				uv2.append((uv2[pair.x] + uv2[pair.y]) * 0.5)
			mids[key] = i
			m.append(i)
		# Four children, same winding.
		stack.append_array(PackedInt32Array([a, m[0], m[2], m[0], b, m[1], m[2], m[1], c, m[0], m[1], m[2]]))
	if not touched:
		return arr
	arr[Mesh.ARRAY_VERTEX] = v
	arr[Mesh.ARRAY_INDEX] = out
	if not nrm.is_empty():
		arr[Mesh.ARRAY_NORMAL] = nrm
	if not tan.is_empty():
		arr[Mesh.ARRAY_TANGENT] = tan
	if not col.is_empty():
		arr[Mesh.ARRAY_COLOR] = col
	if not uv.is_empty():
		arr[Mesh.ARRAY_TEX_UV] = uv
	if not uv2.is_empty():
		arr[Mesh.ARRAY_TEX_UV2] = uv2
	# Other channels (bones, custom) don't apply to car bodies.
	for k in [Mesh.ARRAY_BONES, Mesh.ARRAY_WEIGHTS, Mesh.ARRAY_CUSTOM0, Mesh.ARRAY_CUSTOM1, Mesh.ARRAY_CUSTOM2, Mesh.ARRAY_CUSTOM3]:
		arr[k] = null
	return arr


## The blast.
func _explode(c: RigidBody3D) -> void:
	if not is_instance_valid(c):
		return
	var s := _st(c)
	if s["dead"]:
		return
	s["dead"] = true
	var at := c.global_position + Vector3.UP * 0.8
	var radius := Tuning.number("fire.blast_m", 9.0)
	var cs := get_tree().get_first_node_in_group("conscience") as Conscience
	if cs:
		cs.violence(at, radius + 2.0, 6.0)  # whoever this kills is on you
		if c.has_meta("police_vehicle"):
			cs.vehicle_destroyed(at)
	var vx := get_tree().get_first_node_in_group("voxels") as Voxels
	if vx:
		vx.burst(at, Vector3(0.9, 0.5, 2.0), Color(0.08, 0.08, 0.09), 110, Vector3.UP * 12.0, 0.14)
		vx.burst(at + Vector3.UP * 0.4, Vector3(0.8, 0.3, 1.6), Color(0.55, 0.7, 0.75), 60, Vector3.UP * 9.0, 0.08)
	# The shell: charred, thrown up and over.
	c.remove_from_group("cars")
	c.remove_from_group("siren_car")
	if c.freeze:
		c.freeze = false
	c.apply_central_impulse(Vector3(randf_range(-0.3, 0.3), 1.0, randf_range(-0.3, 0.3)) * c.mass * Tuning.number("fire.lift_mps", 7.0))
	c.apply_torque_impulse(Vector3(randf_range(-1, 1), 0, randf_range(-1, 1)) * c.mass * 2.0)
	_shed_panels(c, at)
	for mi in c.find_children("*", "MeshInstance3D", true, false):
		var m := mi as MeshInstance3D
		if m.get_parent() == c:
			m.material_override = _charred
	var fx: Variant = s["fx"]
	if is_instance_valid(fx):
		var fl := (fx as Node).get_node_or_null("Flames") as GPUParticles3D
		if fl:
			fl.amount_ratio = 0.35  # embers
		var l := (fx as Node).get_node_or_null("Light") as OmniLight3D
		if l:
			l.light_energy = 0.8
	else:
		s["fx"] = _flames(c)
	_flash(at)
	var dust := get_tree().get_first_node_in_group("dust") as Dust
	if dust:
		dust.plume(at, 16.0)
	_boom(at)
	_blast(at, radius, c)


## Option 3: the blast tears the bonnet, boot, roof and doors off as pieces
## made of blocks in the car's paint, scorched, flung out from the centre.
func _shed_panels(c: RigidBody3D, at: Vector3) -> void:
	var box := car_box(c)
	if box.size == Vector3.ZERO:
		return
	var paint := paint_of(c)
	var rng := RandomNumberGenerator.new()
	rng.seed = c.get_instance_id()
	var n := int(Tuning.number("fire.panels", 5))
	var panels := Blocks.car_panels(box.position, box.end)
	panels.shuffle()
	var parent := c.get_parent()
	for i in mini(n, panels.size()):
		var pc: Vector3 = panels[i][0]
		var ps: Vector3 = panels[i][1]
		var wp := c.global_transform * pc
		var out := (wp - at)
		out.y = maxf(out.y, 0.4)
		var vel := c.linear_velocity + out.normalized() * rng.randf_range(9.0, 15.0) + Vector3.UP * rng.randf_range(4.0, 8.0)
		var mass := ps.x * ps.y * ps.z * 900.0  # pressed steel and trim, roughly
		Blocks.piece(parent, Transform3D(c.global_transform.basis, wp), ps, 0.16, paint, mass, vel, rng, 0.3, 0.35)


## A car's box collider in its own space (zero size if it has none).
static func car_box(c: RigidBody3D) -> AABB:
	for ch in c.get_children():
		var cs := ch as CollisionShape3D
		if cs and cs.shape is BoxShape3D:
			var sz := (cs.shape as BoxShape3D).size
			return AABB(cs.position - sz * 0.5, sz)
	return AABB()


## The car's paint colour (its "paint" material), else a dull grey.
static func paint_of(c: RigidBody3D) -> Color:
	for mi in c.find_children("*", "MeshInstance3D", true, false):
		var m := mi as MeshInstance3D
		if m.mesh == null:
			continue
		for i in m.mesh.get_surface_count():
			var sm := m.get_surface_override_material(i)
			if sm == null:
				sm = m.mesh.surface_get_material(i)
			if sm is StandardMaterial3D and (sm.resource_name == "paint" or m.mesh.surface_get_material(i) != null and m.mesh.surface_get_material(i).resource_name == "paint"):
				return (sm as StandardMaterial3D).albedo_color
	return Color(0.4, 0.4, 0.42)


func _flash(at: Vector3) -> void:
	var l := OmniLight3D.new()
	l.light_color = Color(1.0, 0.7, 0.35)
	l.omni_range = 30.0
	l.light_energy = 16.0
	add_child(l)
	l.global_position = at + Vector3.UP
	var tw := l.create_tween()
	tw.tween_property(l, "light_energy", 0.0, 0.6)
	tw.tween_callback(l.queue_free)


func _boom(at: Vector3) -> void:
	var p := AudioStreamPlayer3D.new()
	p.stream = Synth.boom()
	p.unit_size = 60.0
	p.max_db = 6.0
	p.bus = "Sfx" if AudioServer.get_bus_index("Sfx") != -1 else "Master"
	p.finished.connect(p.queue_free)
	add_child(p)
	p.global_position = at
	p.play()
	Sfx.at(self, "impact_heavy", at, {"volume_db": 6.0, "pitch": 0.6})
	Sfx.at(self, "glass", at, {"volume_db": 0.0})


## People and loose things around `at` are thrown; furniture breaks; other
## cars take damage; you get hurt if you're close.
func _blast(at: Vector3, radius: float, own: RigidBody3D) -> void:
	var space := get_world_3d().direct_space_state
	var q := PhysicsShapeQueryParameters3D.new()
	var sp := SphereShape3D.new()
	sp.radius = radius
	q.shape = sp
	q.transform = Transform3D(Basis(), at)
	q.collision_mask = 1 | 2 | 4 | 64
	var peak := Tuning.number("fire.blast_j", 9000.0)
	var people := {}
	var props := {}
	for h in space.intersect_shape(q, 128):
		var col: Object = h["collider"]
		if col == own:
			continue
		if col is SegmentBody:
			var sb := col as SegmentBody
			var d := sb.global_position.distance_to(at)
			if not people.has(sb.ragdoll) or float(people[sb.ragdoll][1]) > d:
				people[sb.ragdoll] = [sb, d]
		elif col is PropBody:
			if not props.has(col):
				props[col] = true
				(col as PropBody).smash(at, radius * 0.5, Vector3.UP * 6.0, 3)
		elif col is RigidBody3D:
			var rb := col as RigidBody3D
			var off := rb.global_position - at
			var k := pow(clampf(1.0 - off.length() / radius, 0.0, 1.0), 1.5)
			if rb.is_in_group("cars"):
				var side := rb.global_position - at
				hurt(rb, k * Tuning.number("fire.chain_dmg", 60.0), rb.global_position - side.normalized() * 1.0 + Vector3.UP * 0.5, side.normalized())
			if rb.get_parent() is BenchBuilding:
				continue
			rb.freeze = false
			rb.sleeping = false
			rb.apply_central_impulse((off.normalized() + Vector3.UP * 0.8).normalized() * rb.mass * 14.0 * k)
		elif col is CharacterBody3D and col.has_method("take_damage"):
			var d2 := (col as Node3D).global_position.distance_to(at)
			var k2 := clampf(1.0 - d2 / radius, 0.0, 1.0)
			col.call("take_damage", Tuning.number("fire.player_damage", 90.0) * k2, at)
			if col.has_method("add_shake"):
				col.call("add_shake", 0.25 * k2 + 0.05)
	for r: Ragdoll in people:
		var sb: SegmentBody = people[r][0]
		var d: float = people[r][1]
		var k := pow(clampf(1.0 - d / radius, 0.0, 1.0), 1.5)
		if k <= 0.0:
			continue
		var dir := ((sb.global_position - at).normalized() + Vector3.UP * 0.9).normalized()
		# A blast hits the whole body: the chest takes it (a limb-only hit
		# could leave someone standing two metres from an exploding car).
		var seg := "torso_upper" if r.bodies.has("torso_upper") and not r.damage.destroyed.has("torso_upper") else sb.segment
		r.take_hit(seg, peak * k, false, sb.global_position, dir, dir * peak * k * 0.03)
		r.boost_impacts(3.0, 1.5)
		for b: RigidBody3D in r.bodies.values():
			if b.collision_layer != 0:
				r._pending_impulses.append([b, dir * 14.0 * k * b.mass, Vector3.ZERO])
	var lod := get_tree().get_first_node_in_group("physics_lod") as PhysicsLod
	if lod:
		lod.wake_sphere(at, radius + 3.0)
	var crowd := get_tree().get_first_node_in_group("crowd") as Crowd
	if crowd:
		crowd.alarm(at, 60.0)
