class_name BloodSystem
extends Node3D
## Blood in flight and blood leaving bodies (DESIGN §6.3).
## Droplets fly ballistically (cosmetic randomness only) and paint the room's
## BloodCanvases where they land: splats, elongated where they graze, runs on
## walls. Bleeders on wounds and stumps spray, pulse (arterial), ooze, and pool
## under bodies at rest; bodies dragged while bleeding smear.

const MAX_DROPS := 2000
const WORLD_MASK := 1

## Drops in flight as packed arrays (a Dictionary per drop was ~4 ms a tick
## for 2,500 drops in GDScript): position, velocity, last ray-checked
## position, radius, life.
var _dp := PackedVector3Array()
var _dv := PackedVector3Array()
var _dc := PackedVector3Array()
var _dr := PackedFloat32Array()
var _dl := PackedFloat32Array()
var _tick := 0
var _buf := PackedFloat32Array()
## Read-only view for tests and counts.
var drops: PackedVector3Array:
	get:
		return _dp
var bleeders: Array[Dictionary] = []
var _mm: MultiMeshInstance3D
var _rng := RandomNumberGenerator.new()


func _ready() -> void:
	add_to_group("blood_system")
	_rng.seed = 1889
	_mm = MultiMeshInstance3D.new()
	var mm := MultiMesh.new()
	mm.transform_format = MultiMesh.TRANSFORM_3D
	var mesh := SphereMesh.new()
	mesh.radius = 0.5
	mesh.height = 1.0
	mesh.radial_segments = 6
	mesh.rings = 3
	var mat := StandardMaterial3D.new()
	mat.albedo_color = Color(0.32, 0.01, 0.01)
	mat.roughness = 0.1
	mat.metallic_specular = 0.8
	mesh.material = mat
	mm.mesh = mesh
	mm.instance_count = MAX_DROPS
	mm.visible_instance_count = 0
	_mm.multimesh = mm
	_mm.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
	add_child(_mm)


## Shader warm-up (ShaderWarmup): show one drop at `xf` until warm_done().
func warm(xf: Transform3D) -> void:
	if _dp.is_empty():
		_mm.multimesh.set_instance_transform(0, (_mm.global_transform.affine_inverse() * xf).scaled_local(Vector3.ONE * 0.01))
		_mm.multimesh.visible_instance_count = 1


func warm_done() -> void:
	if _dp.is_empty():
		_mm.multimesh.visible_instance_count = 0


## Drops in flight and bleeding wounds stop (blood already on surfaces stays).
func clear() -> void:
	_dp.clear()
	_dv.clear()
	_dc.clear()
	_dr.clear()
	_dl.clear()
	bleeders.clear()
	_mm.multimesh.visible_instance_count = 0


func register(r: Ragdoll) -> void:
	r.wounded.connect(_on_wound.bind(r))
	r.severed.connect(_on_sever.bind(r))
	r.burst.connect(_on_burst.bind(r))
	r.hit_taken.connect(_on_hit.bind(r))
	r.impacted.connect(_on_impact.bind(r))
	r.died.connect(_on_died.bind(r))


## Any heavy blow bursts blood out of the impact, more the harder it hits
## (superhuman punches are kJ). Blunt hits below ~250 J only bruise.
func _on_hit(seg: String, energy: float, point: Vector3, dir: Vector3, r: Ragdoll) -> void:
	if energy < Tuning.number("gore.hit_blood_min_j", 250.0) or r.damage.destroyed.has(seg):
		return
	var k := Tuning.number("gore.blood_amount", 2.0)
	var n := int(clampf(energy / 35.0, 6.0, 160.0) * k)
	var d := dir if dir.length() > 0.01 else (point - r.segment_position("torso_lower")).normalized()
	spray(point, d, n, 2.0, 7.0 + minf(energy / 800.0, 6.0), 0.9, 0.003, 0.014)
	spray(point, -d, int(n * 0.25), 0.8, 3.0, 0.8, 0.003, 0.01)


## A body smashed into a surface leaves a print of blood on it, sized to the
## impact, smeared along the slide, and sprays off it.
func _on_impact(seg: String, energy: float, point: Vector3, normal: Vector3, speed: float, r: Ragdoll) -> void:
	if energy < Tuning.number("gore.impact_blood_min_j", 300.0):
		return
	var k := Tuning.number("gore.blood_amount", 2.0)
	var vel := (r.bodies[seg] as RigidBody3D).linear_velocity if r.bodies.has(seg) else Vector3.ZERO
	# Find the surface the body met: the canvas whose plane is at the contact.
	for c: BloodCanvas in get_tree().get_nodes_in_group("blood_canvas"):
		if c.contains(point, 0.35):
			var on := point - c.normal * (point - c.origin).dot(c.normal)
			var size := clampf(0.06 + 0.05 * sqrt(energy / 100.0), 0.06, Tuning.number("gore.impact_print_max_m", 0.55))
			c.splat(on, size, 0.9)
			# Satellite spatter around the print: a body hitting a wall bursts
			# blood out sideways, not just one stamp.
			for i in clampi(int(energy / 600.0), 2, 10):
				var off := (c.u * _rng.randf_range(-1, 1) + c.v * _rng.randf_range(-1, 1)) * size * _rng.randf_range(0.8, 2.6)
				c.splat(on + off, size * _rng.randf_range(0.12, 0.4), 0.85, off, 1.0 + _rng.randf() * 2.0)
			var tangential := vel - c.normal * vel.dot(c.normal)
			if tangential.length() > 0.5:
				c.splat(on + tangential.normalized() * size * 0.8, size * 0.7, 0.7, tangential, 2.5 + tangential.length() * 0.2, 1)
			break
	var away := normal if normal.length() > 0.1 else Vector3.UP
	spray(point, away, int(clampf(energy / 60.0, 6.0, 120.0) * k), 1.0, 2.0 + speed * 0.25, 1.0, 0.003, 0.014)


## The dead keep bleeding: a slow seep from the chest that pools under the
## body once it has settled, for a long time.
func _on_died(r: Ragdoll) -> void:
	if _distance_k(r.segment_position("torso_lower")) < 0.5:
		return  # far corpses don't seep: nobody would see the pool form
	for seg in ["torso_upper", "torso_lower"]:
		if r.bodies.has(seg) and not r.damage.destroyed.has(seg):
			_add_bleeder(r, seg, r.segment_position(seg), Vector3.DOWN, 2.0, 0.2, 0.0,
					Tuning.number("gore.corpse_seep_s", 40.0))


# --- Sources ---------------------------------------------------------------

func _on_wound(seg: String, point: Vector3, dir: Vector3, energy: float, kind: int, r: Ragdoll) -> void:
	var k := Tuning.number("gore.blood_amount", 2.0)
	if kind == Ragdoll.EXIT:
		# Spray out of the exit along the round's path.
		spray(point, dir, int(clampf(energy / 9.0, 8, 35) * k), 2.5, 7.5, 0.55, 0.002, 0.009)
	elif kind == Ragdoll.ENTRY:
		spray(point, -dir, int(6 * k), 0.8, 2.0, 0.8, 0.003, 0.007)
	if kind == Ragdoll.ENTRY or kind == Ragdoll.EXIT:
		_add_bleeder(r, seg, point, dir * (-1.0 if kind == Ragdoll.ENTRY else 1.0), 5.0 if kind == Ragdoll.EXIT else 3.0, 0.4, 0.0, 14.0)


func _on_sever(seg: String, _piece: Node3D, r: Ragdoll) -> void:
	var parent := r.plan.parent_of(seg)
	var jp: Vector3 = r.global_transform * r._joint_pos(seg)
	var from_parent := (r.segment_position(seg) - jp).normalized()
	var k := Tuning.number("gore.blood_amount", 2.0)
	spray(jp, from_parent, int(70 * k), 2.0, 8.0, 0.8, 0.003, 0.016)
	var screen := get_tree().get_first_node_in_group("screen_blood") as ScreenBlood
	if screen:
		screen.near_event(jp, 1.5)
	spray(jp, -from_parent, int(25 * k), 1.0, 4.0, 0.9, 0.003, 0.012)
	# Arterial pumping from both stumps: the attached side pulses with the heart.
	_add_bleeder(r, parent, jp, from_parent, 70.0 * k, 3.6, 1.25, Tuning.number("gore.stump_bleed_s", 22.0))
	_add_bleeder(r, seg, jp, -from_parent, 30.0 * k, 1.6, 0.0, Tuning.number("gore.stump_bleed_s", 22.0) * 0.6)


## A body part blown apart: a wide burst of blood along the blow, mist, and
## every stump it leaves pumping hard. Scales with the part's mass.
func _on_burst(seg: String, at: Vector3, dir: Vector3, _energy: float, r: Ragdoll) -> void:
	var k := Tuning.number("gore.blood_amount", 2.0)
	var kg := r.plan.segment_mass(seg)
	var n := int(clampf(kg * 14.0, 60.0, 400.0) * k)
	var d := dir if dir.length() > 0.01 else Vector3.UP
	spray(at, d, n, 3.0, 13.0, 1.1, 0.003, 0.022)
	spray(at, Vector3.UP, int(n * 0.3), 0.5, 3.0, 1.4, 0.004, 0.015)
	var screen := get_tree().get_first_node_in_group("screen_blood") as ScreenBlood
	if screen:
		screen.near_event(at, kg)
	var mist := get_tree().get_first_node_in_group("blood_mist") as BloodMist
	if mist:
		mist.puff(at, d, clampf(kg / 8.0, 0.5, 2.0))
	for nb in r.plan.order:
		if nb == seg or r.damage.destroyed.has(nb):
			continue
		if r.plan.parent_of(nb) == seg or r.plan.parent_of(seg) == nb:
			var jp: Vector3 = r.global_transform * r._joint_pos(nb if r.plan.parent_of(nb) == seg else seg)
			var out := (jp - r.segment_position(nb)).normalized()
			_add_bleeder(r, nb, jp, out, 80.0 * k, 3.8, 1.3, 12.0)


func _add_bleeder(r: Ragdoll, seg: String, p: Vector3, n: Vector3, rate: float, speed: float, pulse_hz: float, life: float) -> void:
	if not r.bodies.has(seg):
		return
	# Far from the camera, wounds bleed briefly and lightly: nobody sees it.
	var k := _distance_k(p)
	if k < 0.3:
		life *= 0.3
	rate *= k
	# Budget: the oldest bleed stops first.
	while bleeders.size() >= int(Tuning.number("gore.max_bleeders", 48)):
		bleeders.pop_front()
	var inv := (r.bodies[seg] as Node3D).global_transform.affine_inverse()
	bleeders.append({"r": r, "seg": seg, "p": inv * p, "n": (inv.basis * n).normalized(), "rate": rate,
		"speed": speed, "hz": pulse_hz, "life": life, "t": 0.0, "acc": 0.0, "pool": 0.0, "pool_at": Vector3.INF})


## 1 near the camera, falling to ~0.15 far away: gore nobody can see up
## close costs less (fewer drops, lighter bleeds).
func _distance_k(p: Vector3) -> float:
	var cam := get_viewport().get_camera_3d() if is_inside_tree() else null
	if cam == null:
		return 1.0
	var d := cam.global_position.distance_to(p)
	var near := Tuning.number("gore.lod_near_m", 20.0)
	var far := Tuning.number("gore.lod_far_m", 60.0)
	return clampf(1.0 - (d - near) / maxf(far - near, 1.0) * 0.85, 0.15, 1.0)


## Emit `count` drops from `p` in a cone around `dir`.
func spray(p: Vector3, dir: Vector3, count: int, v_min: float, v_max: float, cone: float, r_min: float, r_max: float) -> void:
	GameSettings.ensure()
	if GameSettings.gore == GameSettings.GORE_OFF:
		return
	count = maxi(1, int(count * _distance_k(p)))
	if GameSettings.gore == GameSettings.GORE_REDUCED:
		count = ceili(count * 0.5)
	dir = dir.normalized() if dir.length() > 1e-4 else Vector3.UP
	# At the cap, new blood replaces the oldest in flight.
	var over := _dp.size() + count - MAX_DROPS
	if over > 0:
		var cut := mini(over, _dp.size())
		_dp = _dp.slice(cut)
		_dv = _dv.slice(cut)
		_dc = _dc.slice(cut)
		_dr = _dr.slice(cut)
		_dl = _dl.slice(cut)
		count = mini(count, MAX_DROPS)
	for i in count:
		var jitter := Vector3(_rng.randf_range(-1, 1), _rng.randf_range(-1, 1), _rng.randf_range(-1, 1)) * cone
		var d := (dir + jitter).normalized()
		# Skewed to slow drops: spatter is dense near the source and thins out
		# with distance; big drops are rare.
		var speed := v_min + (v_max - v_min) * pow(_rng.randf(), 1.8)
		var rad := r_min + (r_max - r_min) * pow(_rng.randf(), 2.2)
		var at := p + d * 0.01
		_dp.append(at)
		_dv.append(d * speed)
		_dc.append(at)
		_dr.append(rad)
		_dl.append(3.0)


# --- Simulation ------------------------------------------------------------

func _physics_process(dt: float) -> void:
	var _pt := Prof.t0()
	_prof_physics_process(dt)
	Prof.add("blood", _pt)


func _prof_physics_process(dt: float) -> void:
	_update_bleeders(dt)
	_update_drops(dt)


func _update_bleeders(dt: float) -> void:
	var keep: Array[Dictionary] = []
	for b in bleeders:
		# Bodies freed on rewind (the reset living) take their bleeders with them.
		if not is_instance_valid(b["r"]):
			continue
		var r: Ragdoll = b["r"]
		if not r.bodies.has(b["seg"]):
			continue
		b["life"] = float(b["life"]) - dt
		b["t"] = float(b["t"]) + dt
		if float(b["life"]) <= 0.0:
			continue
		keep.append(b)
		var body: RigidBody3D = r.bodies[b["seg"]]
		var xf := body.global_transform
		var p: Vector3 = xf * (b["p"] as Vector3)
		var n: Vector3 = (xf.basis * (b["n"] as Vector3)).normalized()
		# Pressure falls once the heart stops, and with time.
		var pressure: float = (1.0 if r.is_alive() else clampf(1.0 - float(b["t"]) / 2.5, 0.15, 1.0)) * clampf(float(b["life"]) / 4.0, 0.2, 1.0)
		var pulse := 1.0
		if float(b["hz"]) > 0.0:
			pulse = 0.25 + 0.75 * pow(maxf(0.0, sin(float(b["t"]) * TAU * float(b["hz"]))), 3.0)
		var near_floor := body.linear_velocity.length() < 0.3 and _rng.randf() < 0.25
		if near_floor:
			_grow_pool(b, p, dt * 4.0, pressure)  # checked on ~1 tick in 4
		var moving := body.linear_velocity.length()
		if moving > 0.5:
			_smear(p, body.linear_velocity, dt)
		b["acc"] = float(b["acc"]) + float(b["rate"]) * pressure * pulse * dt
		while float(b["acc"]) >= 1.0:
			b["acc"] = float(b["acc"]) - 1.0
			var speed := float(b["speed"]) * pressure * pulse
			spray(p, n + body.linear_velocity * 0.05, 1, speed * 0.6, speed * 1.1, 0.25, 0.003, 0.008)
	bleeders = keep


## The floor point under `p` (a ray down, not "y = 0": floors aren't all at 0).
func _floor_under(p: Vector3) -> Vector3:
	var q := PhysicsRayQueryParameters3D.create(p + Vector3.UP * 0.05, p + Vector3.DOWN * 1.5, WORLD_MASK)
	var hit := get_world_3d().direct_space_state.intersect_ray(q)
	return hit["position"] if not hit.is_empty() else Vector3.INF


func _grow_pool(b: Dictionary, p: Vector3, dt: float, pressure: float) -> void:
	var at := _floor_under(p)
	if at == Vector3.INF or p.y - at.y > 0.4:
		return
	var c := _canvas_at(at, Vector3.UP)
	if c == null:
		# City floors: a decal under the body that grows as the pool spreads.
		if _rng.randf() < dt * 1.5:
			_decal(at, Vector3.UP, Vector3.ZERO, 0.06)
		return
	if (b["pool_at"] as Vector3).distance_to(at) > 0.15:
		b["pool_at"] = at
		b["pool"] = 0.05
	# Pools spread for as long as the wound feeds them, up to ~1.6 m across;
	# overlapping pools from several bodies merge on the canvas.
	b["pool"] = minf(Tuning.number("gore.pool_max_m", 0.8), float(b["pool"]) + dt * Tuning.number("gore.pool_grow_mps", 0.12) * maxf(pressure, 0.3))
	if _rng.randf() < dt * 4.0:
		var jitter := Vector3(_rng.randf_range(-1, 1), 0, _rng.randf_range(-1, 1)) * float(b["pool"]) * 0.45
		c.splat(at + jitter, float(b["pool"]), Tuning.number("gore.pool_alpha", 0.4))


func _smear(p: Vector3, vel: Vector3, dt: float) -> void:
	if _rng.randf() >= dt * 20.0:
		return
	var at := _floor_under(p)
	if at == Vector3.INF or p.y - at.y > 0.3:
		return
	var c := _canvas_at(at, Vector3.UP)
	if c:
		c.splat(at, 0.045, 0.28, vel, 2.6, 1)


func _update_drops(dt: float) -> void:
	var space := get_world_3d().direct_space_state
	var cam := get_viewport().get_camera_3d()
	var screen := get_tree().get_first_node_in_group("screen_blood") as ScreenBlood
	var cam_p := cam.global_position if cam else Vector3.INF
	_tick += 1
	var n := _dp.size()
	var np := PackedVector3Array()
	var nv := PackedVector3Array()
	var nc := PackedVector3Array()
	var nr := PackedFloat32Array()
	var nl := PackedFloat32Array()
	var q := PhysicsRayQueryParameters3D.new()
	q.collision_mask = WORLD_MASK
	var drag := 1.0 - 0.15 * dt
	var g := 9.81 * dt
	for i in n:
		var p := _dp[i]
		# A drop that reaches the camera lands on your view.
		if screen and p.distance_squared_to(cam_p) < 0.09:
			var uv := cam.unproject_position(p) / get_viewport().get_visible_rect().size
			screen.splat(uv.clamp(Vector2(0.03, 0.03), Vector2(0.97, 0.95)), 0.008 + _dr[i] * 2.5)
			continue
		var life := _dl[i] - dt
		if life <= 0.0:
			continue
		var v := _dv[i]
		v.y -= g
		v *= drag
		var to := p + v * dt
		var checked := _dc[i]
		# Each drop casts its ray every third tick, over all the travel since
		# it was last checked, so nothing tunnels through.
		if (i + _tick) % 3 == 0 or life < dt * 3.0:
			q.from = checked
			q.to = to
			var hit := space.intersect_ray(q)
			if not hit.is_empty():
				_land(hit["position"], hit["normal"], v, _dr[i])
				continue
			checked = to
		np.append(to)
		nv.append(v)
		nc.append(checked)
		nr.append(_dr[i])
		nl.append(life)
	_dp = np
	_dv = nv
	_dc = nc
	_dr = nr
	_dl = nl
	_draw_drops()


## All drop transforms in one buffer upload (12 floats each: basis columns'
## x, y, z rows interleaved with the origin, as MultiMesh expects).
func _draw_drops() -> void:
	var mm := _mm.multimesh
	var n := _dp.size()
	if _buf.size() != MAX_DROPS * 12:
		_buf.resize(MAX_DROPS * 12)
	for i in n:
		var v := _dv[i]
		var r := _dr[i] * 2.0
		var sp := v.length()
		var len := clampf(sp * 0.012, 1.0, 4.0)
		var x := Vector3(r, 0, 0)
		var y := Vector3(0, r * len, 0)
		var z := Vector3(0, 0, r)
		if sp > 0.1:
			var yy := v / sp
			var xx := yy.cross(Vector3.UP if absf(yy.y) < 0.95 else Vector3.RIGHT).normalized()
			x = xx * r
			y = yy * (r * len)
			z = xx.cross(yy) * r
		var o := _dp[i]
		var k := i * 12
		_buf[k] = x.x
		_buf[k + 1] = y.x
		_buf[k + 2] = z.x
		_buf[k + 3] = o.x
		_buf[k + 4] = x.y
		_buf[k + 5] = y.y
		_buf[k + 6] = z.y
		_buf[k + 7] = o.y
		_buf[k + 8] = x.z
		_buf[k + 9] = y.z
		_buf[k + 10] = z.z
		_buf[k + 11] = o.z
	mm.buffer = _buf
	mm.visible_instance_count = n


func _land(p: Vector3, n: Vector3, v: Vector3, r: float) -> void:
	var c := _canvas_at(p, n)
	if c == null:
		_decal(p, n, v, r)
		return
	var speed := v.length()
	var tangential := v - n * v.dot(n)
	var graze := tangential.length() / maxf(speed, 1e-3)
	# Mostly small drops, a few big ones: spatter has a size gradient, not a print.
	var size := r * (1.2 + speed * 0.22) * (1.0 + 2.5 * pow(_rng.randf(), 6.0))
	if absf(n.y) < 0.5:
		# Walls: a splat, then a run of blood down the wall.
		c.splat(p, size, 0.85, tangential, 1.0 + graze * 2.0)
		# Only the heavier drops run, each a different length.
		if r > 0.007 and _rng.randf() < 0.6:
			var run := _rng.randf_range(2.0, 7.5)
			c.splat(p + Vector3.DOWN * size * run * 0.45, size * _rng.randf_range(0.4, 0.7), 0.6, Vector3.DOWN, run, 1)
	else:
		c.splat(p, size, 0.85, tangential, 1.0 + graze * 2.5)


# --- Decal blood (surfaces without a BloodCanvas: the whole city) ------------

var _decals: Array[Decal] = []
static var _decal_textures: Array[Texture2D] = []
static var _decal_orm: Array[Texture2D] = []
static var _decal_normal: Array[Texture2D] = []


## The canvas splats, with their alpha boosted: on a canvas, alpha builds up
## over many hits; a single decal has to read as wet blood on its own.
## Blood with body (owner: never a flat red smear): each splat's thickness
## (its alpha) drives the colour (thin edges a brighter arterial red, thick
## middles near-black maroon), a wet gloss (low roughness where thick) and a
## normal map from the thickness, so the rim of a pool catches the light.
static var _px_decals: Array[Texture2D] = []


static func _pixel_decals() -> Array[Texture2D]:
	if _px_decals.is_empty():
		var img := (load("res://assets/pixel/blood.png") as Texture2D).get_image()
		img.decompress()
		for i in 4:
			_px_decals.append(ImageTexture.create_from_image(img.get_region(Rect2i(i * 32, 0, 32, 32))))
	return _px_decals


static func _ensure_decal_textures() -> void:
	if not _decal_textures.is_empty():
		return
	BloodCanvas._ensure_textures()
	var thin := Color(0.62, 0.04, 0.03)
	var thick := Color(0.24, 0.012, 0.01)
	for t: Texture2D in BloodCanvas._splat_textures:
		var img := t.get_image()
		img.convert(Image.FORMAT_RGBA8)
		var w := img.get_width()
		var h := img.get_height()
		var depth := PackedFloat32Array()
		depth.resize(w * h)
		for y in h:
			for x in w:
				depth[y * w + x] = clampf(img.get_pixel(x, y).a * 2.6, 0.0, 1.0)
		var alb := Image.create(w, h, false, Image.FORMAT_RGBA8)
		var orm := Image.create(w, h, false, Image.FORMAT_RGBA8)
		var nrm := Image.create(w, h, false, Image.FORMAT_RGBA8)
		for y in h:
			for x in w:
				var a := depth[y * w + x]
				var k := smoothstep(0.25, 1.0, a)
				var c := thin.lerp(thick, k)
				alb.set_pixel(x, y, Color(c.r, c.g, c.b, a))
				# AO 1, roughness: wet and glossy where thick, tackier at the edges.
				orm.set_pixel(x, y, Color(1.0, lerpf(0.45, 0.08, k), 0.0, a))
				var dx := depth[y * w + mini(x + 1, w - 1)] - depth[y * w + maxi(x - 1, 0)]
				var dy := depth[mini(y + 1, h - 1) * w + x] - depth[maxi(y - 1, 0) * w + x]
				var n := Vector3(-dx * 2.5, -dy * 2.5, 1.0).normalized()
				nrm.set_pixel(x, y, Color(n.x * 0.5 + 0.5, n.y * 0.5 + 0.5, n.z * 0.5 + 0.5, a))
		for im: Image in [alb, orm, nrm]:
			im.generate_mipmaps()
		_decal_textures.append(ImageTexture.create_from_image(alb))
		_decal_orm.append(ImageTexture.create_from_image(orm))
		_decal_normal.append(ImageTexture.create_from_image(nrm))
var _decal_next := 0


## A splat projected onto whatever was hit. Pooled and capped
## (gore.max_decals); a splat landing on a recent one nearby grows it instead
## of stacking another (pools build up, the count doesn't).
func _decal(p: Vector3, n: Vector3, v: Vector3, r: float) -> void:
	# Decals are bigger and fewer than canvas splats: drops near a recent decal
	# grow it into a pool instead of adding dots (the cap is for count, and
	# tiny dark dots on asphalt don't read at all).
	var size := clampf(r * (6.0 + v.length() * 0.8) * (1.0 + 2.0 * pow(_rng.randf(), 5.0)), 0.12, 1.0)
	var recent := mini(_decals.size(), 40)
	for k in recent:
		var d: Decal = _decals[(_decal_next - 1 - k + _decals.size()) % _decals.size()]
		var reach := maxf(d.size.x, size) * 0.7
		if d.visible and d.global_position.distance_squared_to(p) < reach * reach:
			var grow := minf(d.size.x + size * 0.18, Tuning.number("gore.decal_max_m", 2.2))
			d.size = Vector3(grow, d.size.y, maxf(d.size.z, grow))
			return
	_ensure_decal_textures()
	var cap := int(Tuning.number("gore.max_decals", 300))
	var d: Decal
	if _decals.size() < cap:
		d = Decal.new()
		d.cull_mask = 1
		d.upper_fade = 0.2
		d.lower_fade = 0.2
		d.distance_fade_enabled = true
		d.distance_fade_begin = 60.0
		d.distance_fade_length = 20.0
		# Colour, gloss and relief come from the textures (_ensure_decal_textures).
		d.modulate = Color(1, 1, 1, 1)
		d.albedo_mix = 1.0
		d.normal_fade = 0.3
		add_child(d)
		_decals.append(d)
	else:
		d = _decals[_decal_next % _decals.size()]
	_decal_next = (_decal_next + 1) % maxi(_decals.size(), 1)
	d.visible = true
	var ti := _rng.randi() % _decal_textures.size()
	if Stylise.pixel:
		# Pixel art: the authored pixel splats (assets/pixel/blood.png), flat.
		var px := _pixel_decals()
		d.texture_albedo = px[_rng.randi() % px.size()]
		d.texture_orm = null
		d.texture_normal = null
	else:
		d.texture_albedo = _decal_textures[ti]
		d.texture_orm = _decal_orm[ti]
		d.texture_normal = _decal_normal[ti]
	var tang := v - n * v.dot(n)
	var stretch := 1.0 + clampf(tang.length() * 0.08, 0.0, 1.5)
	d.size = Vector3(size, 0.4, size * stretch)
	# Decals project along their local -Y: point Y out of the surface.
	var y := n.normalized()
	var z := tang.normalized() if tang.length() > 0.05 else y.cross(Vector3.RIGHT if absf(y.x) < 0.9 else Vector3.FORWARD).normalized()
	var x := y.cross(z).normalized()
	z = x.cross(y)
	d.global_transform = Transform3D(Basis(x, y, z), p + y * 0.05)


func decal_count() -> int:
	return _decals.size()


func _canvas_at(p: Vector3, n: Vector3) -> BloodCanvas:
	for c: BloodCanvas in get_tree().get_nodes_in_group("blood_canvas"):
		if absf(c.normal.dot(n)) > 0.7 and c.contains(p):
			return c
	return null
