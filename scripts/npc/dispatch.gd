class_name Dispatch
extends Node
## Sends the police (M4, heat 1). Keeps `police.max_per_star` officers per
## heat star alive (capped at `police.max_total`), spawning one every
## `police.spawn_every_s` at street level 55-95 m away, out of your view
## where possible. Heat back to 0 (or you go down): they stand down, walk
## off and are dropped once far. Later heat levels (SWAT, military) send
## other units from here.

var _rng := RandomNumberGenerator.new()
var _t := 0.0
var _conscience: Conscience
var officers: Array[Police] = []


func _ready() -> void:
	add_to_group("dispatch")
	_rng.seed = 4242
	DebugHook.button(self, "Morality", "Send police now (2 stars)", func() -> String:
		if _conscience:
			_conscience.heat.add(maxf(0.0, 2.0 - _conscience.heat.value))
		for i in 3:
			spawn_near()
		return "Police dispatched (%d on the way)" % alive())


func alive() -> int:
	var n := 0
	for p in officers:
		if is_instance_valid(p) and is_instance_valid(p.ragdoll) and p.ragdoll.is_alive():
			n += 1
	return n


func wanted() -> int:
	if _conscience == null:
		return 0
	return mini(_conscience.heat.stars() * int(Tuning.number("police.max_per_star", 4)), int(Tuning.number("police.max_total", 14)))


func _process(dt: float) -> void:
	if _conscience == null:
		_conscience = get_tree().get_first_node_in_group("conscience") as Conscience
		if _conscience == null:
			return
	var kept: Array[Police] = []
	for p: Variant in officers:
		if is_instance_valid(p) and is_instance_valid((p as Police).ragdoll):
			kept.append(p)
	officers = kept
	var player := get_tree().get_first_node_in_group("player") as Node3D
	if player == null:
		return
	var calm := _conscience.heat.stars() == 0 or bool(player.get("down"))
	for p in officers:
		if not p.ragdoll.is_alive():
			continue
		if calm:
			p.give_up()
		var d := p.ragdoll.home.origin.distance_to(player.global_position)
		if d > Tuning.number("police.despawn_m", 180.0) or (p.state == "leave" and d > 70.0):
			p.ragdoll.queue_free()
	_heli(calm, player)
	_roadblock_step(dt, calm, player)
	_t -= dt
	if _t > 0.0 or calm:
		return
	_t = Tuning.number("police.spawn_every_s", 2.5)
	var traffic := get_tree().get_first_node_in_group("traffic") as Traffic
	var coming := traffic.cruisers_en_route() * 3 if traffic else 0
	if alive() + coming < wanted():
		# Most arrive by car (two to a cruiser); some on foot from round a corner.
		if traffic and _rng.randf() < Tuning.number("police.cruiser_share", 0.6) and wanted() - alive() - coming >= 2:
			if send_cruiser(focus()) == null:
				spawn_near()
		else:
			spawn_near()


## One officer at street level around the player, preferably out of view.
## Where they respond to: the last report or sighting (Conscience.last_known),
## else you.
func focus() -> Vector3:
	var player := get_tree().get_first_node_in_group("player") as Node3D
	if _conscience and _conscience.last_known != Vector3.INF:
		return _conscience.last_known
	return player.global_position if player else Vector3.ZERO


func spawn_near() -> Police:
	var player := get_tree().get_first_node_in_group("player") as Node3D
	if player == null:
		return null
	var space := player.get_world_3d().direct_space_state
	var cam := get_viewport().get_camera_3d()
	var best := Vector3.INF
	for i in 12:
		var a := _rng.randf() * TAU
		var r := _rng.randf_range(Tuning.number("police.spawn_min_m", 55.0), Tuning.number("police.spawn_max_m", 95.0))
		var p := focus() + Vector3(cos(a), 0, sin(a)) * r
		var q := PhysicsRayQueryParameters3D.create(Vector3(p.x, player.global_position.y + 80.0, p.z), Vector3(p.x, -20.0, p.z), 1)
		var hit := space.intersect_ray(q)
		if hit.is_empty() or (hit["normal"] as Vector3).y < 0.9:
			continue
		var ground: Vector3 = hit["position"]
		# Street level only: not on a roof.
		if ground.y > 0.5 or not Civilian.spot_is_clear(space, ground):
			continue
		var seen := cam != null and (-cam.global_basis.z).dot((ground - cam.global_position).normalized()) > 0.4
		best = ground
		if not seen:
			break
	if best == Vector3.INF:
		return null
	var to := player.global_position - best
	var xf := Transform3D(Basis(Vector3.UP, atan2(to.x, to.z)), best + Vector3.UP * 0.05)
	var parent := get_tree().get_first_node_in_group("city") as Node
	if parent == null:
		parent = get_parent()
	var cop := _officer(parent, xf)
	officers.append(cop)
	Sfx.at(cop, "siren", best)
	return cop


## From `heli.from_stars` a helicopter circles you (one at a time); it
## flies off when things calm down.
func _heli(calm: bool, player: Node3D) -> void:
	var helis := get_tree().get_nodes_in_group("helicopters")
	var flying := 0
	for h: Helicopter in helis:
		if h.state == "flying":
			flying += 1
			if calm:
				h.leave()
	if calm or flying >= int(Tuning.number("heli.max", 1)) or _conscience.heat.stars() < int(Tuning.number("heli.from_stars", 4)):
		return
	if Voyage.is_aboard(get_tree()):
		return
	var a := _rng.randf() * TAU
	var at := player.global_position + Vector3(cos(a) * 180.0, Tuning.number("heli.altitude_m", 32.0) + 10.0, sin(a) * 180.0)
	var parent := get_tree().get_first_node_in_group("city") as Node
	Helicopter.spawn(parent if parent else get_parent(), at)


## A cruiser to `at` (an army truck at the top alert): when it stops, the
## officers (soldiers) get out beside it.
func send_cruiser(at: Vector3, truck := false) -> Object:
	var traffic := get_tree().get_first_node_in_group("traffic") as Traffic
	if traffic == null:
		return null
	if not truck and _conscience and _conscience.heat.stars() >= int(Tuning.number("police.army_from_stars", 5)):
		truck = true
	return traffic.spawn_cruiser(at, func(c: Traffic.Car) -> void: _unload_car.call_deferred(c), truck)


func _unload_car(c: Traffic.Car) -> void:
	# The car may have been dropped or freed since it stopped.
	if c == null or not is_instance_valid(c.body) or not c.body.is_inside_tree():
		return
	_unload(c.body)


func _unload(car: RigidBody3D) -> void:
	if not is_instance_valid(car) or not car.is_inside_tree():
		return
	var space := car.get_world_3d().direct_space_state
	var player := get_tree().get_first_node_in_group("player") as Node3D
	var parent := get_tree().get_first_node_in_group("city") as Node
	if parent == null:
		parent = get_parent()
	var truck := bool(car.get_meta("truck", false))
	# Two from a cruiser (the doors), four soldiers from a truck (doors, back).
	var spots: Array[Vector3] = [Vector3(-1.6, 0, 0.3), Vector3(1.6, 0, 0.3)]
	if truck:
		spots = [Vector3(-1.8, 0, -1.2), Vector3(1.8, 0, -1.2), Vector3(-0.8, 0, 3.8), Vector3(0.8, 0, 3.8)]
	for o: Vector3 in spots:
		var p := car.global_transform * o
		p.y = car.global_position.y
		if not Civilian.spot_is_clear(space, p):
			p = car.global_transform * (o * 1.5 + Vector3(0, 0, 1.0))
			p.y = car.global_position.y
		var to := (player.global_position - p) if player else -car.global_basis.z
		var xf := Transform3D(Basis(Vector3.UP, atan2(to.x, to.z)), p + Vector3.UP * 0.05)
		officers.append(_officer(parent, xf, "army" if truck else ""))


## Who answers: from `police.swat_from_stars` more and more SWAT, from
## `police.army_from_stars` mostly soldiers. `force` picks the unit.
func _officer(parent: Node, xf: Transform3D, force := "") -> Police:
	var cop := _officer_unit(parent, xf, force)
	if cop and _conscience and _conscience.last_known != Vector3.INF:
		cop.set("_last_seen", _conscience.last_known)
	return cop


func _officer_unit(parent: Node, xf: Transform3D, force := "") -> Police:
	var stars := _conscience.heat.stars() if _conscience else 0
	var unit := force
	if unit == "":
		var army_k := clampf(float(stars - int(Tuning.number("police.army_from_stars", 5)) + 1) * 0.6, 0.0, 0.8)
		var swat_k := clampf(float(stars - int(Tuning.number("police.swat_from_stars", 3)) + 1) / 3.0, 0.0, 1.0)
		var roll := _rng.randf()
		unit = "army" if roll < army_k else ("swat" if roll < army_k + swat_k * (1.0 - army_k) else "police")
	match unit:
		"army":
			return Police.spawn_officer(parent, xf, _rng, "police", Police.ARMY, "army")
		"swat":
			return Police.spawn_officer(parent, xf, _rng, "police", Police.SWAT, "swat")
	return Police.spawn_officer(parent, xf, _rng)


# --- Roadblocks (owner: "detailed police / wanted system") -----------------
## From `police.roadblock_from` stars, now and then two cruisers park nose to
## nose across a street 40-80 m from where they think you are, officers in
## cover behind them. Gone when it's calm (or when they're far behind you).

var roadblocks: Array = []  # [Array[RigidBody3D] cars, centre]
var _rb_t := 8.0


func _roadblock_step(dt: float, calm: bool, player: Node3D) -> void:
	var kept: Array = []
	for rb: Array in roadblocks:
		var cars: Array = rb[0]
		var gone := calm or (rb[1] as Vector3).distance_to(player.global_position) > Tuning.number("police.despawn_m", 180.0)
		if gone:
			for c in cars:
				if is_instance_valid(c) and (c as RigidBody3D).freeze:
					(c as Node).queue_free()
			continue
		kept.append(rb)
	roadblocks = kept
	if calm or _conscience.heat.stars() < int(Tuning.number("police.roadblock_from", 3)):
		return
	_rb_t -= dt
	if _rb_t > 0.0 or roadblocks.size() >= int(Tuning.number("police.roadblocks_max", 2)):
		return
	_rb_t = Tuning.number("police.roadblock_every_s", 25.0)
	make_roadblock(focus())


## A roadblock on the street nearest a point 40-80 m from `near`. Returns
## its centre or INF.
func make_roadblock(near: Vector3) -> Vector3:
	var city := get_tree().get_first_node_in_group("city") as City
	var chunk := CityGen.CHUNK
	for i in 12:
		var a := _rng.randf() * TAU
		var p := near + Vector3(cos(a), 0, sin(a)) * _rng.randf_range(40.0, 80.0)
		# Snap to the nearest road line, mid-block (not in a junction).
		var along_x := _rng.randf() < 0.5
		var line := roundf((p.z if along_x else p.x) / chunk) * chunk
		var t := p.x if along_x else p.z
		var m := fposmod(t, chunk)
		if m < 18.0 or m > chunk - 18.0:
			continue
		var c := Vector3(t, 0.0, line) if along_x else Vector3(line, 0.0, t)
		if city and (city.reserved_at(c) or (city.gen and not city.gen.road_at(c))):
			continue
		var dir := Vector3(1, 0, 0) if along_x else Vector3(0, 0, 1)
		var across := dir.cross(Vector3.UP)
		var cars: Array = []
		for k in 2:
			var car := Vehicles.make("police")
			car.set_meta("police_vehicle", true)
			# Across the road, angled, noses together.
			var pos := c + across * (k * 2 - 1) * 2.1
			var yaw := atan2(across.x, across.z) + (0.35 if k == 0 else PI - 0.35)
			car.transform = Transform3D(Basis(Vector3.UP, yaw), pos + Vector3.UP * 0.05)  # placed before add_child (frozen)
			get_parent().add_child(car)
			cars.append(car)
		# Officers behind the cars (away from where they think you are).
		var back := (c - near)
		back.y = 0.0
		back = back.normalized()
		for k in 3:
			var xf := Transform3D(Basis(Vector3.UP, atan2(-back.x, -back.z)), c + back * 3.0 + across * (k - 1) * 2.0 + Vector3.UP * 0.18)
			var cop := _officer(get_parent(), xf)
			if cop:
				officers.append(cop)
		roadblocks.append([cars, c])
		var hud := get_tree().get_first_node_in_group("hud") as Hud
		if hud:
			hud.toast("ROADBLOCK AHEAD", 2.0)
		return c
	return Vector3.INF


func clear() -> void:
	for p in officers:
		if is_instance_valid(p) and is_instance_valid(p.ragdoll):
			p.ragdoll.queue_free()
	officers.clear()
