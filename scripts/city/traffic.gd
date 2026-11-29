class_name Traffic
extends Node3D
## Cars driving the city's streets (M3/M4: a dense reactive world). A few
## kinematic cars (`traffic.cars`) keep to the right-hand lane of the road
## grid around you, steer through junctions (straight or a turn), brake for
## whatever is ahead (you, people, other cars) and run down people who are
## in the road. Touch one with a power (anything that unfreezes it) and it is
## a wreck from then on: a normal rigid body, handed to PhysicsLod.
## Far cars are dropped and new ones join out of sight. Numbers: "traffic".
##
## Roads run along x = k * CHUNK and z = k * CHUNK (CityGen); lanes sit
## `traffic.lane_m` to the right of the centre line.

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

var cars: Array[Car] = []
var _rng := RandomNumberGenerator.new()
var _t := 0.0


func _ready() -> void:
	add_to_group("traffic")
	_rng.seed = 9090


func driving() -> int:
	var n := 0
	for c in cars:
		if not c.wrecked:
			n += 1
	return n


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
	for c in cars:
		if c.wrecked or not is_instance_valid(c.body):
			continue
		if not c.body.freeze:
			_wreck(c)  # something unfroze it: a punch, a grab, a lift, a blast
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
		var stuck := not c.wrecked and c.blocked > 6.0 and not _seen(c.body.global_position)
		if far or stuck:
			c.body.queue_free()
			continue
		kept.append(c)
	cars = kept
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
		var right := dir.cross(Vector3.UP)
		var p := (Vector3(t, 0.0, line) if along_x else Vector3(line, 0.0, t)) + right * Tuning.number("traffic.lane_m", 3.5)
		var d := Vector2(p.x - eye.x, p.z - eye.z).length()
		if d < 40.0 or d > 160.0:
			continue
		if city and city.has_method("reserved_at") and city.reserved_at(p):
			continue
		if i < 7 and _seen(p):
			continue
		if not _lane_clear(p):
			continue
		return _add(p, dir, line)
	return null


func _lane_clear(p: Vector3) -> bool:
	var q := PhysicsShapeQueryParameters3D.new()
	var box := BoxShape3D.new()
	box.size = Vector3(3.0, 1.6, 7.0)
	q.shape = box
	q.transform = Transform3D(Basis(), p + Vector3.UP * 1.0)
	q.collision_mask = 1 | 2
	# The road surface itself is in layer 1 but sits below the box.
	return get_world_3d().direct_space_state.intersect_shape(q, 1).is_empty()


func _add(p: Vector3, dir: Vector3, line: float) -> Car:
	var c := Car.new()
	c.body = CityChunk.make_car(_rng.randi())
	c.body.freeze_mode = RigidBody3D.FREEZE_MODE_KINEMATIC
	c.body.freeze = true
	c.dir = dir
	c.line = line
	c.yaw = atan2(-dir.x, -dir.z)
	c.speed = Tuning.number("traffic.speed", 11.0)
	add_child(c.body)
	c.body.global_transform = Transform3D(Basis(Vector3.UP, c.yaw), p + Vector3.UP * 0.02)
	cars.append(c)
	return c


func _lane_point(c: Car, ahead: float) -> Vector3:
	var p := c.body.global_position
	var right := c.dir.cross(Vector3.UP)
	var lane := Tuning.number("traffic.lane_m", 3.5)
	var on := p + c.dir * ahead
	if absf(c.dir.x) > 0.5:
		on.z = c.line + right.z * lane
	else:
		on.x = c.line + right.x * lane
	return on


func _drive(c: Car, dt: float) -> void:
	var p := c.body.global_position
	var chunk := CityGen.CHUNK
	var lane := Tuning.number("traffic.lane_m", 3.5)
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
	var carrot: Vector3
	if c.turn_to != c.dir and to_j < lane + 5.0:
		# Turning: aim at the far lane past the junction.
		var r2 := c.turn_to.cross(Vector3.UP)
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
