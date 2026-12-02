class_name Afflictions
extends Node
## What lingers in a body after radiation or poison (owner, 2026-12-02:
## "radiation, poison"). `add(r, kind, amount)` builds a dose; the dose then
## works on its own, even after you stop:
##   rad     the skin sickens (condition z), radiation burns blister it, they
##           retch and stagger; past `rad.lethal` it keeps eating them.
##   poison  they choke and cough, fall to their knees, lips go blue
##           (condition w); a big enough dose kills.
## Poison also hangs in the air: `gas(at, radius)` leaves a cloud that doses
## anyone inside for `poison.cloud_s`. Group "afflictions".

var _by_id: Dictionary = {}  # ragdoll id -> {r: WeakRef, rad: float, poison: float, t: float}
var _clouds: Array = []       # [GPUParticles3D, centre, radius, seconds left]
var _rng := RandomNumberGenerator.new()
var _tick := 0


func _ready() -> void:
	add_to_group("afflictions")
	_rng.seed = 2600


func add(r: Ragdoll, kind: String, amount: float) -> void:
	if r == null or not is_instance_valid(r) or float(r.get_meta("armour", 1.0)) < 1.0:
		return
	var id := r.get_instance_id()
	if not _by_id.has(id):
		_by_id[id] = {"r": weakref(r), "rad": 0.0, "poison": 0.0, "t": _rng.randf_range(0.5, 1.5)}
	_by_id[id][kind] = float(_by_id[id][kind]) + amount


func dose_of(r: Ragdoll, kind: String) -> float:
	var e: Dictionary = _by_id.get(r.get_instance_id(), {})
	return float(e.get(kind, 0.0))


func clear() -> void:
	_by_id.clear()
	for c: Array in _clouds:
		if is_instance_valid(c[0]):
			(c[0] as Node).queue_free()
	_clouds.clear()


## A cloud of poison gas at `at`.
func gas(at: Vector3, radius: float) -> void:
	for c: Array in _clouds:
		if (c[1] as Vector3).distance_to(at) < radius * 0.6:
			c[3] = Tuning.number("poison.cloud_s", 8.0)  # top up an existing cloud
			return
	if _clouds.size() >= int(Tuning.number("poison.max_clouds", 16)):
		var old: Array = _clouds.pop_front()
		if is_instance_valid(old[0]):
			(old[0] as Node).queue_free()
	var p := GPUParticles3D.new()
	p.amount = 50
	p.lifetime = 3.0
	p.local_coords = false
	p.visibility_aabb = AABB(Vector3(-8, -2, -8), Vector3(16, 8, 16))
	var pm := ParticleProcessMaterial.new()
	pm.emission_shape = ParticleProcessMaterial.EMISSION_SHAPE_SPHERE
	pm.emission_sphere_radius = radius * 0.8
	pm.direction = Vector3.UP
	pm.spread = 80.0
	pm.initial_velocity_min = 0.1
	pm.initial_velocity_max = 0.5
	pm.gravity = Vector3(0.2, 0.05, 0)
	pm.scale_min = 1.6
	pm.scale_max = 2.8
	var g := Gradient.new()
	g.colors = PackedColorArray([Color(0.55, 0.75, 0.2, 0.0), Color(0.5, 0.7, 0.15, 0.35), Color(0.4, 0.55, 0.1, 0.0)])
	g.offsets = PackedFloat32Array([0.0, 0.3, 1.0])
	var gt := GradientTexture1D.new()
	gt.gradient = g
	pm.color_ramp = gt
	p.process_material = pm
	var q := QuadMesh.new()
	var m := StandardMaterial3D.new()
	m.shading_mode = BaseMaterial3D.SHADING_MODE_UNSHADED
	m.billboard_mode = BaseMaterial3D.BILLBOARD_PARTICLES
	m.vertex_color_use_as_albedo = true
	m.transparency = BaseMaterial3D.TRANSPARENCY_ALPHA
	var rg := Gradient.new()
	rg.colors = PackedColorArray([Color(1, 1, 1, 1), Color(1, 1, 1, 0)])
	var rt := GradientTexture2D.new()
	rt.gradient = rg
	rt.fill = GradientTexture2D.FILL_RADIAL
	rt.fill_from = Vector2(0.5, 0.5)
	rt.fill_to = Vector2(0.5, 0.0)
	m.albedo_texture = rt
	q.material = m
	p.draw_pass_1 = q
	p.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
	add_child(p)
	p.global_position = at
	p.emitting = true
	_clouds.append([p, at, radius, Tuning.number("poison.cloud_s", 8.0)])


func _physics_process(dt: float) -> void:
	_tick += 1
	_clouds_step(dt)
	if _tick % 6 != 0 or _by_id.is_empty():
		return
	var step := dt * 6.0
	for id: int in _by_id.keys():
		var e: Dictionary = _by_id[id]
		var r := (e["r"] as WeakRef).get_ref() as Ragdoll
		if r == null or not is_instance_valid(r):
			_by_id.erase(id)
			continue
		var rad := float(e["rad"])
		var poison := float(e["poison"])
		if not r.is_alive():
			r.set_condition(Vector4(0, 0, minf(1.0, rad), minf(1.0, poison)))
			_by_id.erase(id)
			continue
		e["t"] = float(e["t"]) - step
		var fit := float(e["t"]) <= 0.0
		if fit:
			e["t"] = _rng.randf_range(1.2, 2.8)
		if rad > 0.05:
			r.set_condition(Vector4(0, 0, minf(1.0, rad * 0.8), 0))
			var lethal := rad >= Tuning.number("rad.lethal", 1.2)
			var j := Tuning.number("rad.j_per_s", 300.0) * minf(rad, 3.0) * step * (2.5 if lethal else 1.0)
			_burn(r, j)
			if fit:
				_retch(r, Color(0.55, 0.6, 0.15))
		if poison > 0.05:
			r.set_condition(Vector4(0, 0, 0, minf(1.0, poison * 0.7)))
			_burn(r, Tuning.number("poison.j_per_s", 260.0) * minf(poison, 3.0) * step, false)
			if fit:
				Voices.moan(r)  # coughing, choking
				if poison > 0.6:
					r.knock_out(0.9)  # down on their knees
		# Doses wear off slowly if not lethal.
		e["rad"] = maxf(0.0, rad - step * (0.0 if rad >= Tuning.number("rad.lethal", 1.2) else 0.03))
		e["poison"] = maxf(0.0, poison - step * 0.05)


func _burn(r: Ragdoll, j: float, blister := true) -> void:
	var segs := r.bodies.keys()
	if segs.is_empty():
		return
	var s: String = segs[_rng.randi() % segs.size()]
	Conscience.blame(r)
	r.take_hit(s, j, false, r.segment_position(s), Vector3.UP, Vector3.ZERO)
	if blister and _rng.randf() < 0.25:
		r.add_wound(s, r.segment_position(s), Vector3.ZERO, 0.04, Ragdoll.BLUNT)


## They double over and bring something up.
func _retch(r: Ragdoll, col: Color) -> void:
	r.knock_out(0.5)
	Voices.moan(r)
	var bs := get_tree().get_first_node_in_group("blood_system")
	if bs and bs.has_method("spray") and r.bodies.has("head"):
		bs.call("spray", r.segment_position("head"), (r.home.basis.z * -1.0 + Vector3.DOWN).normalized(), 10, 1.0, 2.5, 20.0, 0.012, 0.025)


func _clouds_step(dt: float) -> void:
	if _clouds.is_empty():
		return
	var kept: Array = []
	for c: Array in _clouds:
		c[3] = float(c[3]) - dt
		var p := c[0] as GPUParticles3D
		if float(c[3]) <= 0.0:
			if is_instance_valid(p):
				p.queue_free()
			continue
		kept.append(c)
		if _tick % 10 != 0:
			continue
		var at: Vector3 = c[1]
		var rr: float = c[2]
		for n in get_tree().get_nodes_in_group("ragdolls"):
			var r := n as Ragdoll
			if not r.is_alive():
				continue
			if r.home.origin.distance_to(at) < rr + 0.5:
				Conscience.blame(r)
				add(r, "poison", Tuning.number("poison.cloud_per_s", 0.35) * dt * 10.0)
	_clouds = kept
