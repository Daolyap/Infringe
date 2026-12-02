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


## Add damage to a car (blasts, punches): it may catch fire or blow.
func hurt(c: RigidBody3D, amount: float) -> void:
	if not is_instance_valid(c):
		return
	var s := _st(c)
	if s["dead"]:
		return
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
			hurt(c, (dv - dv_free) * Tuning.number("fire.dv_k", 2.0))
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
				hurt(rb, k * Tuning.number("fire.chain_dmg", 60.0))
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
