class_name Burning
extends Node
## People on fire (the fire power, exploding cars). `ignite(r)` sets a body
## alight: flames and a flickering light ride its chest, it takes scorching
## damage in random places (burn wounds, the skin chars: Ragdoll condition
## y), the living scream and run, and the fire spreads to anyone they touch.
## A body burns `pyro.burn_s`; the dead smoulder a few seconds more and stay
## charred. At most `pyro.max_burning` at once (the oldest goes out).
## Group "burning".

var _on: Array = []  # [WeakRef ragdoll, root Node3D, seconds left, scream countdown]
var _tick := 0
var _rng := RandomNumberGenerator.new()


func _ready() -> void:
	add_to_group("burning")
	_rng.seed = 1666


func is_burning(r: Ragdoll) -> bool:
	for e: Array in _on:
		if (e[0] as WeakRef).get_ref() == r:
			return true
	return false


func count() -> int:
	return _on.size()


func ignite(r: Ragdoll, seconds := -1.0) -> void:
	if r == null or not is_instance_valid(r) or is_burning(r):
		return
	if float(r.get_meta("armour", 1.0)) < 1.0:
		return  # a rival's suit doesn't catch
	var cap := int(Tuning.number("pyro.max_burning", 14))
	while _on.size() >= cap:
		_out(_on.pop_front())
	var root := Node3D.new()
	root.name = "OnFire"
	r.add_child(root)
	var fires := get_tree().get_first_node_in_group("fires") as Fires
	if fires:
		var f := fires._emitter(70, 0.7, Vector3(0, 2.4, 0), 0.25, 0.55, true)
		(f.process_material as ParticleProcessMaterial).emission_sphere_radius = 0.35
		root.add_child(f)
		var smoke := fires._emitter(30, 2.2, Vector3(0, 2.5, 0), 0.4, 1.6, false)
		(smoke.process_material as ParticleProcessMaterial).emission_sphere_radius = 0.3
		smoke.position = Vector3(0, 0.6, 0)
		root.add_child(smoke)
	var l := OmniLight3D.new()
	l.light_color = Color(1.0, 0.5, 0.15)
	l.omni_range = 5.0
	l.light_energy = 1.6
	root.add_child(l)
	_on.append([weakref(r), root, seconds if seconds > 0.0 else Tuning.number("pyro.burn_s", 9.0), 0.0])
	Voices.scream(r)
	# The living run, screaming (Civilian / Police panic).
	for c in r.get_children():
		if c is Civilian and not (c is Rival):
			(c as Civilian).alarm(r.home.origin, 0.0)


func clear() -> void:
	for e: Array in _on:
		_out(e)
	_on.clear()


func _out(e: Array) -> void:
	var root := e[1] as Node3D
	if is_instance_valid(root):
		root.queue_free()


func _physics_process(dt: float) -> void:
	if _on.is_empty():
		return
	_tick += 1
	var kept: Array = []
	for e: Array in _on:
		var r := (e[0] as WeakRef).get_ref() as Ragdoll
		if r == null or not is_instance_valid(r):
			_out(e)
			continue
		e[2] = float(e[2]) - dt
		if float(e[2]) <= 0.0:
			_out(e)
			continue
		var root := e[1] as Node3D
		if is_instance_valid(root) and r.bodies.has("torso_upper"):
			root.global_position = r.segment_position("torso_upper")
			var l := root.get_child(root.get_child_count() - 1) as OmniLight3D
			if l:
				l.light_energy = 1.3 + 0.5 * sin(Time.get_ticks_msec() * 0.03 + float(r.get_instance_id() % 17))
		if r.is_alive() and _tick % 6 == 0:
			_scorch(r, dt * 6.0)
			e[3] = float(e[3]) - dt * 6.0
			if float(e[3]) <= 0.0:
				e[3] = _rng.randf_range(1.2, 2.6)
				Voices.scream(r)
		elif not r.is_alive():
			if float(e[2]) > Tuning.number("pyro.smoulder_s", 4.0):
				e[2] = Tuning.number("pyro.smoulder_s", 4.0)  # the dead smoulder, then go out
			if _tick % 6 == 0:
				# and keep charring while they do
				r.set_condition(Vector4(0, minf(1.0, r.condition.y + dt * 6.0 * Tuning.number("pyro.char_per_s", 0.12) * 1.5), 0, 0))
		if _tick % 15 == 0:
			_spread(r)
		kept.append(e)
	_on = kept


## Burn damage in a random place, a scorched wound, the skin darker.
func _scorch(r: Ragdoll, step: float) -> void:
	var segs := r.bodies.keys()
	if segs.is_empty():
		return
	var s: String = segs[_rng.randi() % segs.size()]
	Conscience.blame(r)
	r.take_hit(s, Tuning.number("pyro.j_per_s", 900.0) * step, false, r.segment_position(s), Vector3.UP, Vector3.ZERO)
	if _rng.randf() < 0.5:
		r.add_wound(s, r.segment_position(s), Vector3.ZERO, 0.06, Ragdoll.BLUNT)
	r.set_condition(Vector4(0, minf(1.0, r.condition.y + step * Tuning.number("pyro.char_per_s", 0.12)), 0, 0))


## Fire jumps to anyone close (they bump into each other running).
func _spread(r: Ragdoll) -> void:
	var at := r.segment_position("torso_upper")
	for n in get_tree().get_nodes_in_group("ragdolls"):
		var o := n as Ragdoll
		if o == r or not o.is_alive() or is_burning(o):
			continue
		if o.segment_position("torso_upper").distance_to(at) < Tuning.number("pyro.spread_m", 1.1):
			Conscience.blame(o)
			ignite(o)
