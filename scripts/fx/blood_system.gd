class_name BloodSystem
extends Node3D
## Blood in flight and blood leaving bodies (DESIGN §6.3).
## Droplets fly ballistically (cosmetic randomness only) and paint the room's
## BloodCanvases where they land: splats, elongated where they graze, runs on
## walls. Bleeders on wounds and stumps spray, pulse (arterial), ooze, and pool
## under bodies at rest; bodies dragged while bleeding smear.

const MAX_DROPS := 2500
const WORLD_MASK := 1

var drops: Array[Dictionary] = []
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
	if drops.is_empty():
		_mm.multimesh.set_instance_transform(0, (_mm.global_transform.affine_inverse() * xf).scaled_local(Vector3.ONE * 0.01))
		_mm.multimesh.visible_instance_count = 1


func warm_done() -> void:
	if drops.is_empty():
		_mm.multimesh.visible_instance_count = 0


func register(r: Ragdoll) -> void:
	r.wounded.connect(_on_wound.bind(r))
	r.severed.connect(_on_sever.bind(r))
	r.burst.connect(_on_burst.bind(r))
	r.hit_taken.connect(_on_hit.bind(r))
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


## The dead keep bleeding: a slow seep from the chest that pools under the
## body once it has settled, for a long time.
func _on_died(r: Ragdoll) -> void:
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
	var inv := (r.bodies[seg] as Node3D).global_transform.affine_inverse()
	bleeders.append({"r": r, "seg": seg, "p": inv * p, "n": (inv.basis * n).normalized(), "rate": rate,
		"speed": speed, "hz": pulse_hz, "life": life, "t": 0.0, "acc": 0.0, "pool": 0.0, "pool_at": Vector3.INF})


## Emit `count` drops from `p` in a cone around `dir`.
func spray(p: Vector3, dir: Vector3, count: int, v_min: float, v_max: float, cone: float, r_min: float, r_max: float) -> void:
	GameSettings.ensure()
	if GameSettings.gore == GameSettings.GORE_OFF:
		return
	if GameSettings.gore == GameSettings.GORE_REDUCED:
		count = ceili(count * 0.5)
	dir = dir.normalized() if dir.length() > 1e-4 else Vector3.UP
	for i in count:
		if drops.size() >= MAX_DROPS:
			drops.pop_front()
		var jitter := Vector3(_rng.randf_range(-1, 1), _rng.randf_range(-1, 1), _rng.randf_range(-1, 1)) * cone
		var d := (dir + jitter).normalized()
		# Skewed to slow drops: spatter is dense near the source and thins out
		# with distance; big drops are rare.
		var speed := v_min + (v_max - v_min) * pow(_rng.randf(), 1.8)
		var rad := r_min + (r_max - r_min) * pow(_rng.randf(), 2.2)
		drops.append({"p": p + d * 0.01, "v": d * speed, "r": rad, "life": 3.0})


# --- Simulation ------------------------------------------------------------

func _physics_process(dt: float) -> void:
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
	var keep: Array[Dictionary] = []
	var cam := get_viewport().get_camera_3d()
	var screen := get_tree().get_first_node_in_group("screen_blood") as ScreenBlood
	for d in drops:
		# A drop that reaches the camera lands on your view.
		if cam and screen and (d["p"] as Vector3).distance_squared_to(cam.global_position) < 0.09:
			var uv := cam.unproject_position(d["p"]) / get_viewport().get_visible_rect().size
			screen.splat(uv.clamp(Vector2(0.03, 0.03), Vector2(0.97, 0.95)), 0.008 + float(d["r"]) * 2.5)
			continue
		d["life"] = float(d["life"]) - dt
		if float(d["life"]) <= 0.0:
			continue
		var v: Vector3 = d["v"]
		v.y -= 9.81 * dt
		v *= 1.0 - 0.15 * dt  # air drag
		var p: Vector3 = d["p"]
		var to := p + v * dt
		var q := PhysicsRayQueryParameters3D.create(p, to, WORLD_MASK)
		var hit := space.intersect_ray(q)
		if hit.is_empty():
			d["p"] = to
			d["v"] = v
			keep.append(d)
			continue
		_land(hit["position"], hit["normal"], v, float(d["r"]))
	drops = keep
	var mm := _mm.multimesh
	mm.visible_instance_count = drops.size()
	for i in drops.size():
		var d: Dictionary = drops[i]
		var v: Vector3 = d["v"]
		var r: float = d["r"]
		var len := clampf(v.length() * 0.012, 1.0, 4.0)
		var basis := Basis.IDENTITY
		if v.length() > 0.1:
			var y := v.normalized()
			var x := y.cross(Vector3.UP if absf(y.y) < 0.95 else Vector3.RIGHT).normalized()
			basis = Basis(x, y, x.cross(y))
		mm.set_instance_transform(i, Transform3D(basis.scaled(Vector3(r * 2.0, r * 2.0 * len, r * 2.0)), d["p"]))


func _land(p: Vector3, n: Vector3, v: Vector3, r: float) -> void:
	var c := _canvas_at(p, n)
	if c == null:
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


func _canvas_at(p: Vector3, n: Vector3) -> BloodCanvas:
	for c: BloodCanvas in get_tree().get_nodes_in_group("blood_canvas"):
		if absf(c.normal.dot(n)) > 0.7 and c.contains(p):
			return c
	return null
