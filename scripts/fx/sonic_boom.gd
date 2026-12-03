class_name SonicBoom
extends Node3D
## The sound barrier (owner, 2026-12-03: flight like Viltrumites; GB27's
## heroes): a boom where something breaks it. A white vapour ring flares
## round the flight line and spreads, a crack and rolling thunder, people
## within `sonic.radius` are knocked flat (thrown, not killed), shop glass in
## the street bursts outward, birds scatter, the crowd runs. Used by the
## player's sound barrier (Reaper, `flight.sonic`) and the Paragon's sonic
## dash (Rival). Group "sonic_boom", child of Main. Rings are pooled.

const RINGS := 4
var booms := 0  # how many so far (tests)
var _rings: Array = []  # [MeshInstance3D, StandardMaterial3D, t, size]


func _ready() -> void:
	add_to_group("sonic_boom")
	for i in RINGS:
		var mi := MeshInstance3D.new()
		var tm := TorusMesh.new()
		tm.inner_radius = 0.82
		tm.outer_radius = 1.0
		tm.rings = 32
		tm.ring_segments = 6
		mi.mesh = tm
		var m := StandardMaterial3D.new()
		m.shading_mode = BaseMaterial3D.SHADING_MODE_UNSHADED
		m.transparency = BaseMaterial3D.TRANSPARENCY_ALPHA
		m.blend_mode = BaseMaterial3D.BLEND_MODE_ADD
		m.cull_mode = BaseMaterial3D.CULL_DISABLED
		m.albedo_color = Color(0.9, 0.95, 1.0, 0.0)
		mi.material_override = m
		mi.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
		mi.visible = false
		add_child(mi)
		_rings.append([mi, m, 9.0, 1.0])


## A boom at `at`, the flight line `dir`. `who` (the one breaking it) isn't
## knocked down; `scale` widens everything (1 = `sonic.radius`).
func boom(at: Vector3, dir: Vector3, who: Node = null, scale := 1.0) -> void:
	booms += 1
	var radius := Tuning.number("sonic.radius", 22.0) * scale
	_ring(at, dir, radius)
	_sound(at)
	var pl := get_tree().get_first_node_in_group("player") as Reaper
	if pl:
		var d := pl.global_position.distance_to(at)
		pl.add_shake(clampf(0.45 - d / (radius * 2.5), 0.04, 0.45))
	_knock_down(at, radius, who)
	_glass(at, radius)
	var crowd := get_tree().get_first_node_in_group("crowd") as Crowd
	if crowd:
		crowd.alarm(at, radius * 2.5)
	var dust := get_tree().get_first_node_in_group("dust") as Dust
	if dust and _near_ground(at):
		dust.plume(at, 6.0 * scale)


func _ring(at: Vector3, dir: Vector3, radius: float) -> void:
	var best: Array = _rings[0]
	for r: Array in _rings:
		if float(r[2]) > float(best[2]):
			best = r
	var mi := best[0] as MeshInstance3D
	var d := dir.normalized() if dir.length() > 0.1 else Vector3.FORWARD
	# The ring stands across the flight line (its axis along `dir`).
	var up := d
	var side := up.cross(Vector3.UP if absf(up.y) < 0.9 else Vector3.RIGHT).normalized()
	var fwd := side.cross(up).normalized()
	mi.global_transform = Transform3D(Basis(side, up, fwd), at)
	mi.visible = true
	best[2] = 0.0
	best[3] = minf(radius * 0.35, 9.0)


func _process(dt: float) -> void:
	for r: Array in _rings:
		var t := float(r[2])
		if t > 1.0:
			continue
		t += dt / Tuning.number("sonic.ring_s", 0.55)
		r[2] = t
		var mi := r[0] as MeshInstance3D
		if t >= 1.0:
			mi.visible = false
			continue
		var s := lerpf(0.6, float(r[3]), 1.0 - pow(1.0 - t, 3.0))
		mi.scale = Vector3(s, maxf(0.4, s * 0.15), s)
		(r[1] as StandardMaterial3D).albedo_color.a = 0.85 * (1.0 - t) * (1.0 - t)


func _sound(at: Vector3) -> void:
	var p := AudioStreamPlayer3D.new()
	p.stream = Synth.boom()
	p.unit_size = 90.0
	p.max_db = 8.0
	p.pitch_scale = 1.35  # a crack more than a blast
	p.bus = "Sfx" if AudioServer.get_bus_index("Sfx") != -1 else "Master"
	p.finished.connect(p.queue_free)
	add_child(p)
	p.global_position = at
	p.play()
	Sfx.at(self, "impact_heavy", at, {"volume_db": 4.0, "pitch": 0.45})


func _near_ground(at: Vector3) -> bool:
	var q := PhysicsRayQueryParameters3D.create(at, at + Vector3.DOWN * 6.0, 1)
	return not get_world_3d().direct_space_state.intersect_ray(q).is_empty()


## Everyone near is knocked flat and thrown a little: the pressure, not a
## blow (no one bursts from a boom).
func _knock_down(at: Vector3, radius: float, who: Node) -> void:
	var q := PhysicsShapeQueryParameters3D.new()
	var sp := SphereShape3D.new()
	sp.radius = radius
	q.shape = sp
	q.transform = Transform3D(Basis(), at)
	q.collision_mask = 2 | 4 | 64
	var done := {}
	var player_did := who is Reaper
	for h in get_world_3d().direct_space_state.intersect_shape(q, 128):
		var col: Object = h["collider"]
		if not col is SegmentBody:
			continue
		var r := (col as SegmentBody).ragdoll
		if r == null or done.has(r) or r == who or not r.is_alive() or r.has_meta("armour"):
			continue
		if who is Rival and r == (who as Rival).ragdoll:
			continue
		done[r] = true
		var away := r.global_position - at
		away.y = 0.0
		var d := away.length()
		var k := clampf(1.0 - d / radius, 0.0, 1.0)
		if k <= 0.05:
			continue
		if player_did:
			Conscience.blame(r)
		r.go_physical()
		r.wake()
		r.knock_out(Tuning.number("sonic.knock_s", 2.5) * (0.5 + k))
		var v := (away.normalized() if d > 0.1 else Vector3.FORWARD) * Tuning.number("sonic.throw_mps", 5.0) * k + Vector3.UP * 2.0 * k
		for b: RigidBody3D in r.bodies.values():
			if b.collision_layer != 0:
				r._pending_impulses.append([b, v * b.mass, Vector3.ZERO])


## Shopfront glass along the street bursts outward (shards as voxels).
func _glass(at: Vector3, radius: float) -> void:
	var city := get_tree().get_first_node_in_group("city") as City
	var vx := get_tree().get_first_node_in_group("voxels") as Voxels
	if city == null or vx == null:
		return
	var cc := Vector2i(floori(at.x / CityGen.CHUNK), floori(at.z / CityGen.CHUNK))
	var n := 0
	var cap := int(Tuning.number("sonic.glass_max", 10.0))
	for dx in range(-1, 2):
		for dz in range(-1, 2):
			var ch := city.chunks.get(cc + Vector2i(dx, dz)) as CityChunk
			if ch == null:
				continue
			for door: Vector3 in ch.doors:
				if n >= cap or door.distance_to(at) > radius:
					continue
				n += 1
				var out := door - at
				out.y = 0.0
				vx.burst(door + Vector3.UP * 1.3, Vector3(1.2, 0.8, 1.2), Color(0.72, 0.86, 0.95), 18, out.normalized() * 3.0 + Vector3.UP * 1.5, 0.06)
				if n % 3 == 1:
					Sfx.at(self, "glass", door + Vector3.UP * 1.3, {"volume_db": -2.0})
