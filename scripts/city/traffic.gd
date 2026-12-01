class_name Traffic
extends Node3D
## Cars driving the city's streets (M3/M4: a dense reactive world). A few
## kinematic cars (`traffic.cars`) keep to their side of the road (the left: a British town)
## grid around you, steer through junctions (straight or a turn), brake for
## whatever is ahead (you, people, other cars) and run down people who are
## in the road. Touch one with a power (anything that unfreezes it) and it is
## a wreck from then on: a normal rigid body, handed to PhysicsLod.
## Far cars are dropped and new ones join out of sight. Numbers: "traffic".
##
## Police cruisers (Dispatch) are cars too: `goal` set, they drive faster,
## turn toward it at junctions, stop short of it (`police.cruiser_stop_m`)
## and call `on_arrive` (officers get out); then they stay parked, lights
## flashing, until dropped far away or wrecked.
##
## Roads run along x = k * CHUNK and z = k * CHUNK (CityGen); lanes sit
## `traffic.lane_m` to the kerb side of the centre line (`kerb_side`).

class Car:
	var body: RigidBody3D
	var dir := Vector3.FORWARD   ## the lane's axis direction (unit, along x or z)
	var line := 0.0              ## the road's fixed coordinate (z for x-roads, x for z-roads)
	var speed := 0.0
	var yaw := 0.0
	var turn_to := Vector3.ZERO  ## the next direction, chosen nearing a junction
	var junction := Vector3.INF
	var blocked := 0.0
	var wrecked := false
	var goal := Vector3.INF      ## a cruiser's destination
	var arrived := false
	var on_arrive: Callable

var cars: Array[Car] = []
var _rng := RandomNumberGenerator.new()
var _t := 0.0


func _ready() -> void:
	add_to_group("traffic")
	_rng.seed = 9090


func driving() -> int:
	var n := 0
	for c in cars:
		if not c.wrecked and c.goal == Vector3.INF:
			n += 1
	return n


## Cruisers on their way (not yet arrived or wrecked).
func cruisers_en_route() -> int:
	var n := 0
	for c in cars:
		if c.goal != Vector3.INF and not c.wrecked and not c.arrived and is_instance_valid(c.body):
			n += 1
	return n


## A police cruiser on a lane 80-150 m from `goal`, out of view where
## possible, driving to it. `arrive` is called with the car when it stops.
func spawn_cruiser(goal: Vector3, arrive: Callable, truck := false) -> Car:
	var city := get_parent() as City
	var chunk := CityGen.CHUNK
	for i in 16:
		var along_x := _rng.randf() < 0.5
		var k := roundi((goal.z if along_x else goal.x) / chunk) + _rng.randi_range(-1, 1)
		var line := k * chunk
		var t := (goal.x if along_x else goal.z) + (1.0 if _rng.randf() < 0.5 else -1.0) * _rng.randf_range(80.0, 150.0)
		var m := fposmod(t, chunk)
		if m < 14.0 or m > chunk - 14.0:
			continue
		var toward := signf((goal.x if along_x else goal.z) - t)
		var dir := Vector3(toward, 0, 0) if along_x else Vector3(0, 0, toward)
		var p := (Vector3(t, 0.0, line) if along_x else Vector3(line, 0.0, t)) + kerb_side(dir) * Tuning.number("traffic.lane_m", 1.9)
		if city and city.reserved_at(p):
			continue
		if i < 10 and _seen(p):
			continue
		if not _lane_clear(p, dir):
			continue
		var c := _add(p, dir, line, make_truck() if truck else make_cruiser())
		c.goal = goal
		c.on_arrive = arrive
		c.speed = Tuning.number("police.cruiser_speed", 17.0)
		c.body.add_to_group("siren_car")
		return c
	return null


## An army truck (the top alert): olive drab cab and covered cargo bed,
## an amber beacon; heavy. Same driving as a cruiser.
static func make_truck() -> RigidBody3D:
	var car := RigidBody3D.new()
	car.name = "Truck"
	car.add_to_group("cars")
	car.mass = 7000.0
	car.freeze_mode = RigidBody3D.FREEZE_MODE_STATIC
	car.freeze = true
	var olive := StandardMaterial3D.new()
	olive.albedo_color = Color(0.2, 0.23, 0.14)
	olive.roughness = 0.75
	var canvas := StandardMaterial3D.new()
	canvas.albedo_color = Color(0.27, 0.28, 0.19)
	canvas.roughness = 0.95
	var black := StandardMaterial3D.new()
	black.albedo_color = Color(0.05, 0.05, 0.05)
	black.roughness = 0.8
	# [size, position, material, collides]
	var parts := [[Vector3(2.4, 1.0, 6.6), Vector3(0, 0.95, 0.4), olive, true],
		[Vector3(2.3, 1.4, 2.2), Vector3(0, 2.1, -1.9), olive, true],
		[Vector3(2.4, 1.8, 4.2), Vector3(0, 2.35, 1.5), canvas, true]]
	for wz: float in [-2.2, 0.9, 2.5]:
		for wx: float in [-1.15, 1.15]:
			parts.append([Vector3(0.35, 1.0, 1.0), Vector3(wx, 0.5, wz), black, false])
	for part: Array in parts:
		var mi := MeshInstance3D.new()
		var bm := BoxMesh.new()
		bm.size = part[0]
		mi.mesh = bm
		mi.material_override = part[2]
		mi.position = part[1]
		car.add_child(mi)
		if part[3]:
			var cs := CollisionShape3D.new()
			var box := BoxShape3D.new()
			box.size = part[0]
			cs.shape = box
			cs.position = part[1]
			car.add_child(cs)
	var beacon := MeshInstance3D.new()
	var bb := BoxMesh.new()
	bb.size = Vector3(0.25, 0.18, 0.25)
	beacon.mesh = bb
	var bm2 := StandardMaterial3D.new()
	bm2.albedo_color = Color(1.0, 0.6, 0.1)
	bm2.emission_enabled = true
	bm2.emission = Color(1.0, 0.55, 0.1)
	bm2.emission_energy_multiplier = 4.0
	beacon.material_override = bm2
	beacon.position = Vector3(0, 2.9, -1.9)
	car.add_child(beacon)
	var l := OmniLight3D.new()
	l.name = "Flash"
	l.omni_range = 12.0
	l.light_energy = 0.0
	l.position = Vector3(0, 3.2, -1.9)
	car.add_child(l)
	car.set_meta("cruiser", true)
	car.set_meta("truck", true)
	car.set_meta("police_vehicle", true)
	return car


## A cruiser: dark blue body, white cabin, a red/blue light bar that flashes
## (and lights the street round it).
static func make_cruiser() -> RigidBody3D:
	var car := CityChunk.make_car(0)
	var body_m := StandardMaterial3D.new()
	body_m.albedo_color = Color(0.05, 0.07, 0.14)
	body_m.metallic = 0.6
	body_m.roughness = 0.3
	var cab_m := StandardMaterial3D.new()
	cab_m.albedo_color = Color(0.85, 0.86, 0.88)
	cab_m.metallic = 0.4
	cab_m.roughness = 0.35
	var meshes := car.find_children("*", "MeshInstance3D", false, false)
	if meshes.size() >= 2:
		(meshes[0] as MeshInstance3D).material_override = body_m
		(meshes[1] as MeshInstance3D).material_override = cab_m
	var sh := preload("res://shaders/lightbar.gdshader")
	for side in 2:
		var bm := BoxMesh.new()
		bm.size = Vector3(0.55, 0.16, 0.3)
		var mi := MeshInstance3D.new()
		mi.mesh = bm
		var m := ShaderMaterial.new()
		m.shader = sh
		m.set_shader_parameter("side", float(side))
		mi.material_override = m
		mi.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
		mi.position = Vector3(-0.3 + side * 0.6, 1.66, -0.2)
		car.add_child(mi)
	var l := OmniLight3D.new()
	l.name = "Flash"
	l.omni_range = 14.0
	l.light_energy = 0.0
	l.position = Vector3(0, 2.0, -0.2)
	car.add_child(l)
	car.set_meta("cruiser", true)
	car.set_meta("police_vehicle", true)
	return car


func _eye() -> Vector3:
	var cam := get_viewport().get_camera_3d()
	return cam.global_position if cam else City.START


func _physics_process(dt: float) -> void:
	var _pt := Prof.t0()
	_prof_physics_process(dt)
	Prof.add("traffic", _pt)


func _prof_physics_process(dt: float) -> void:
	_t -= dt
	if _t <= 0.0:
		_t = 0.5
		_manage()
	var flash := fmod(RealClock.ms() / 1000.0 * 2.2, 1.0)
	for c in cars:
		if c.wrecked or not is_instance_valid(c.body):
			continue
		if c.goal != Vector3.INF:
			var fl := c.body.get_node_or_null("Flash") as OmniLight3D
			if fl and c.body.get_meta("truck", false):
				fl.light_color = Color(1.0, 0.55, 0.1)
				fl.light_energy = 2.5 if fmod(flash, 0.5) < 0.25 else 0.3
			elif fl:
				fl.light_color = Color(1.0, 0.1, 0.08) if flash < 0.5 else Color(0.15, 0.3, 1.0)
				fl.light_energy = 3.0 if fmod(flash, 0.5) < 0.22 else 0.4
		if not c.body.freeze:
			_wreck(c)  # something unfroze it: a punch, a grab, a lift, a blast
			continue
		if c.arrived:
			continue
		_drive(c, dt)


func _manage() -> void:
	var eye := _eye()
	var kept: Array[Car] = []
	for c in cars:
		if not is_instance_valid(c.body):
			continue
		var d := c.body.global_position.distance_to(eye)
		var far := d > Tuning.number("traffic.drop_m", 190.0)
		var stuck := not c.wrecked and not c.arrived and c.goal == Vector3.INF and c.blocked > 6.0 and not _seen(c.body.global_position)
		if far or stuck:
			c.body.queue_free()
			continue
		kept.append(c)
	cars = kept
	# Cruisers chase where you are now.
	var pl := get_tree().get_first_node_in_group("player") as Node3D
	for c in cars:
		if c.goal != Vector3.INF and not c.arrived and pl:
			c.goal = pl.global_position
	var want := int(Tuning.number("traffic.cars", 14))
	var tries := 0
	while driving() < want and tries < 8:
		tries += 1
		spawn_near(eye)


func _seen(p: Vector3) -> bool:
	var cam := get_viewport().get_camera_3d()
	if cam == null:
		return false
	return (-cam.global_basis.z).dot((p - cam.global_position).normalized()) > 0.35 and cam.global_position.distance_to(p) < 120.0


## One car on a lane 40-150 m from `eye`, out of view where possible.
func spawn_near(eye: Vector3) -> Car:
	var city := get_parent() as City
	var chunk := CityGen.CHUNK
	for i in 10:
		var along_x := _rng.randf() < 0.5
		var k := roundi((eye.z if along_x else eye.x) / chunk) + _rng.randi_range(-1, 1)
		var line := k * chunk
		var t := (eye.x if along_x else eye.z) + _rng.randf_range(-150.0, 150.0)
		# Stay clear of junction boxes.
		var m := fposmod(t, chunk)
		if m < 14.0 or m > chunk - 14.0:
			continue
		var s := 1.0 if _rng.randf() < 0.5 else -1.0
		var dir := Vector3(s, 0, 0) if along_x else Vector3(0, 0, s)
		var p := (Vector3(t, 0.0, line) if along_x else Vector3(line, 0.0, t)) + kerb_side(dir) * Tuning.number("traffic.lane_m", 1.9)
		var d := Vector2(p.x - eye.x, p.z - eye.z).length()
		if d < 40.0 or d > 160.0:
			continue
		if city and city.has_method("reserved_at") and city.reserved_at(p):
			continue
		if i < 7 and _seen(p):
			continue
		if not _lane_clear(p, dir):
			continue
		return _add(p, dir, line)
	return null


## Room for a car at `p` heading `dir`: a car-sized box along the lane (a
## British road is narrow: anything wider reaches the kerbside lamps).
func _lane_clear(p: Vector3, dir: Vector3) -> bool:
	var q := PhysicsShapeQueryParameters3D.new()
	var box := BoxShape3D.new()
	box.size = Vector3(2.2, 1.6, 7.0)
	q.shape = box
	q.transform = Transform3D(Basis(Vector3.UP, atan2(dir.x, dir.z)), p + Vector3.UP * 1.0)
	q.collision_mask = 1 | 2
	# The road surface itself is in layer 1 but sits below the box.
	return get_world_3d().direct_space_state.intersect_shape(q, 1).is_empty()


func _add(p: Vector3, dir: Vector3, line: float, body: RigidBody3D = null) -> Car:
	var c := Car.new()
	c.body = body if body else CityChunk.make_car(_rng.randi())
	c.body.freeze_mode = RigidBody3D.FREEZE_MODE_KINEMATIC
	c.body.freeze = true
	c.dir = dir
	c.line = line
	c.yaw = atan2(-dir.x, -dir.z)
	c.speed = Tuning.number("traffic.speed", 11.0)
	# Placed before entering the tree (Traffic sits at the origin): a frozen
	# kinematic body moved after add_child sweeps from the origin (Helicopter).
	c.body.transform = Transform3D(Basis(Vector3.UP, c.yaw), p + Vector3.UP * 0.02)
	add_child(c.body)
	cars.append(c)
	return c


## The side of the road a car heading `dir` keeps to: the left (a British
## town, `traffic.drive_left` 1), else the right.
static func kerb_side(dir: Vector3) -> Vector3:
	var right := dir.cross(Vector3.UP)
	return -right if Tuning.number("traffic.drive_left", 1.0) > 0.5 else right


func _lane_point(c: Car, ahead: float) -> Vector3:
	var p := c.body.global_position
	var side := kerb_side(c.dir)
	var lane := Tuning.number("traffic.lane_m", 1.9)
	var on := p + c.dir * ahead
	if absf(c.dir.x) > 0.5:
		on.z = c.line + side.z * lane
	else:
		on.x = c.line + side.x * lane
	return on


func _drive(c: Car, dt: float) -> void:
	var p := c.body.global_position
	var chunk := CityGen.CHUNK
	var lane := Tuning.number("traffic.lane_m", 1.9)
	# The next junction along the lane, and what to do there.
	var along := p.x if absf(c.dir.x) > 0.5 else p.z
	var sgn := signf(c.dir.x + c.dir.z)
	var next_k := ceilf(along / chunk + 0.0001) if sgn > 0.0 else floorf(along / chunk - 0.0001)
	var jx := next_k * chunk
	var junction := Vector3(jx, 0.0, c.line) if absf(c.dir.x) > 0.5 else Vector3(c.line, 0.0, jx)
	var to_j := absf(jx - along)
	if junction != c.junction:
		c.junction = junction
		var roll := _rng.randf()
		var right := c.dir.cross(Vector3.UP)
		c.turn_to = c.dir if roll < 0.55 else (right if roll < 0.8 else -right)
		if c.goal != Vector3.INF:
			# A cruiser turns toward its goal once it is level with it.
			var to := c.goal - junction
			var ahead := to.dot(c.dir)
			var side := to.dot(right)
			c.turn_to = c.dir if ahead > absf(side) * 0.5 + 10.0 or absf(side) < 20.0 else (right if side > 0.0 else -right)
	var carrot: Vector3
	if c.turn_to != c.dir and to_j < lane + 5.0:
		# Turning: aim at the far lane past the junction.
		var r2 := kerb_side(c.turn_to)
		carrot = junction + r2 * lane + c.turn_to * 9.0
		var dd := Vector2(carrot.x - p.x, carrot.z - p.z)
		if (Vector2(c.turn_to.x, c.turn_to.z)).dot(Vector2(p.x - junction.x, p.z - junction.z)) > lane - 0.5 or dd.length() < 2.0:
			# Through the turn: the new road.
			c.line = jx
			c.dir = c.turn_to
			c.junction = Vector3.INF
	else:
		carrot = _lane_point(c, 8.0)
	# Brake for what's ahead (you, people, cars, wrecks, rubble).
	var cruise := Tuning.number("traffic.speed", 11.0)
	if c.goal != Vector3.INF:
		cruise = Tuning.number("police.cruiser_speed", 17.0)
		var left := Vector2(c.goal.x - p.x, c.goal.z - p.z).length()
		var stop := Tuning.number("police.cruiser_stop_m", 26.0)
		cruise *= clampf((left - stop) / 25.0, 0.0, 1.0)
		if left < stop + 1.0 or c.blocked > 1.5:
			c.speed = 0.0
			c.arrived = true
			if c.on_arrive.is_valid():
				c.on_arrive.call(c)
			return
	var fwd := Vector3(-sin(c.yaw), 0.0, -cos(c.yaw))
	var gap := _clear_ahead(c, fwd)
	var target := cruise if gap > 14.0 else cruise * clampf((gap - 4.0) / 10.0, 0.0, 1.0)
	c.blocked = c.blocked + dt if target < 0.5 else 0.0
	c.speed = move_toward(c.speed, target, (8.0 if target < c.speed else 3.0) * dt)
	# Steer toward the carrot, turning no tighter than a car can.
	var want_yaw := atan2(-(carrot.x - p.x), -(carrot.z - p.z))
	var max_turn := maxf(c.speed, 2.0) / 5.0 * dt
	c.yaw += clampf(wrapf(want_yaw - c.yaw, -PI, PI), -max_turn, max_turn)
	fwd = Vector3(-sin(c.yaw), 0.0, -cos(c.yaw))
	var np := p + fwd * c.speed * dt
	np.y = p.y
	c.body.global_transform = Transform3D(Basis(Vector3.UP, c.yaw), np)
	if c.speed > 3.0:
		_run_down(c, fwd)


## Distance to the nearest thing in the lane ahead (up to 20 m).
func _clear_ahead(c: Car, fwd: Vector3) -> float:
	var space := get_world_3d().direct_space_state
	var from := c.body.global_position + Vector3.UP * 0.8 + fwd * 2.3
	var best := 20.0
	for side: float in [-0.7, 0.0, 0.7]:
		var o := from + fwd.cross(Vector3.UP) * side
		var q := PhysicsRayQueryParameters3D.create(o, o + fwd * 20.0, 1 | 2)
		q.exclude = [c.body.get_rid()]
		var hit := space.intersect_ray(q)
		if not hit.is_empty():
			best = minf(best, o.distance_to(hit["position"]))
	return best


## Someone in front of a moving car gets hit (kinematic bodies don't push
## the healthy, kinematic people, so the blow is applied here).
func _run_down(c: Car, fwd: Vector3) -> void:
	var q := PhysicsShapeQueryParameters3D.new()
	var box := BoxShape3D.new()
	box.size = Vector3(2.0, 1.4, 0.8)
	q.shape = box
	q.transform = Transform3D(Basis(Vector3.UP, c.yaw), c.body.global_position + Vector3.UP * 0.9 + fwd * 2.5)
	q.collision_mask = 2
	var done := {}
	for h in get_world_3d().direct_space_state.intersect_shape(q, 16):
		var sb := h["collider"] as SegmentBody
		if sb == null or done.has(sb.ragdoll) or not sb.ragdoll.is_alive():
			continue
		done[sb.ragdoll] = true
		var r := sb.ragdoll
		var e := 0.5 * 75.0 * c.speed * c.speed * Tuning.number("traffic.hit_k", 0.6)
		var push := (fwd + Vector3.UP * 0.35).normalized()
		r.take_hit(sb.segment, e, true, sb.global_position, push, push * 75.0 * c.speed * 0.5)
		r.knock_out(2.0)
		Sfx.at(self, "car_hit", sb.global_position)
		Sfx.at(self, "body_fall", sb.global_position, {"volume_db": 6.0})
		c.speed *= 0.6


func _wreck(c: Car) -> void:
	c.wrecked = true
	c.body.remove_from_group("siren_car")
	var lod := get_tree().get_first_node_in_group("physics_lod") as PhysicsLod
	if lod:
		var one: Array[RigidBody3D] = [c.body]
		lod.track("car", c.body, one, true)
	# It keeps the speed it was driving at.
	var fwd := Vector3(-sin(c.yaw), 0.0, -cos(c.yaw))
	c.body.linear_velocity += fwd * c.speed
	c.body.sleeping = false


func clear() -> void:
	for c in cars:
		if is_instance_valid(c.body):
			c.body.queue_free()
	cars.clear()
