class_name City
extends Node3D
## The endless city (M3). Streams CityGen blocks around the camera: the
## blocks within `city.radius_chunks` are built (nearest first, at most one
## per frame), far ones are freed. Keeps ~`city.people` civilians on the
## pavements near you (spawned out to `city.people_near_m`, calm ones dropped
## past `city.people_far_m`). The test range's area is left empty.

## The range lives around the origin; the city keeps clear of it.
## Exactly the range's ground (TestRange.GROUND_SIZE, 600 m): any wider leaves a
## ring with no ground at all between the two, and you fall off the world.
const RESERVED := Rect2(-300, -300, 600, 600)
const START := Vector3(1000.0, 0.2, 50.0)

var gen: CityGen
var _last_block := Vector2i(999999, 999999)
var _last_district := ""
var chunks: Dictionary = {}  # Vector2i -> CityChunk
var _queue: Array[Vector2i] = []
## The block being built in stages (CityChunk.build with a budget).
var _staged: CityChunk
var _facade: ShaderMaterial
var _street: ShaderMaterial
var _t := 0.0
var _people: Array[Civilian] = []
var traffic: Traffic
var _rng := RandomNumberGenerator.new()
## Off while you're aboard the ship (Voyage): no blocks or people built
## round a camera 3 km up.
var streaming := true
## Damage blocks keep between visits (owner: persistent consequences):
## chunk coord -> CityChunk.remember(). Broken props stay broken, buildings
## brought down come back as ruins.
var memory: Dictionary = {}


func _ready() -> void:
	add_to_group("city")
	_load_memory()
	gen = CityGen.new(int(Tuning.number("city.seed", 1337)))
	_rng.seed = gen.seed_value
	_facade = ShaderMaterial.new()
	_facade.shader = preload("res://shaders/facade.gdshader")
	_street = ShaderMaterial.new()
	_street.shader = preload("res://shaders/street.gdshader")
	var rubble := Rubble.new()
	rubble.name = "Rubble"
	add_child(rubble)
	var sky := Skyline.new()
	sky.name = "Skyline"
	add_child(sky)
	var birds := Birds.new()
	birds.name = "Birds"
	add_child(birds)
	var planes := SkyTraffic.new()
	planes.name = "SkyTraffic"
	add_child(planes)
	traffic = Traffic.new()
	traffic.name = "Traffic"
	add_child(traffic)
	var perf := get_tree().get_first_node_in_group("perf_overlay") as PerfOverlay
	if perf:
		perf.add_line("City", func() -> String:
			var broken := 0
			for b in get_tree().get_nodes_in_group("city_buildings"):
				if (b as CityBuilding).chunked:
					broken += 1
			return "blocks %d (queue %d)  buildings %d broken %d  people %d  cars %d  blood decals %d" % [chunks.size(), _queue.size(),
				get_tree().get_nodes_in_group("city_buildings").size(), broken, _people.size(), traffic.driving() if traffic else 0,
				(get_tree().get_first_node_in_group("blood_system") as BloodSystem).decal_count() if get_tree().get_first_node_in_group("blood_system") else 0])


## The city's scars across sessions: memory in the profile ("city"), keyed
## "x,y". JSON makes every key a string; ruined building indices come back
## as ints.
func _load_memory() -> void:
	var saved: Dictionary = Profile.read().get("city", {})
	for k: String in saved:
		var parts := k.split(",")
		if parts.size() != 2:
			continue
		var m: Dictionary = saved[k]
		var ruined := {}
		for i: Variant in (m.get("ruined", {}) as Dictionary):
			ruined[int(str(i))] = true
		memory[Vector2i(int(parts[0]), int(parts[1]))] = {"broken": (m.get("broken", {}) as Dictionary).duplicate(), "ruined": ruined}


func save_memory() -> void:
	if not Profile.enabled:
		return
	# Blocks loaded now count too.
	for c: Vector2i in chunks:
		var m := (chunks[c] as CityChunk).remember()
		if not (m["broken"] as Dictionary).is_empty() or not (m["ruined"] as Dictionary).is_empty():
			memory[c] = m
	var out := {}
	for c: Vector2i in memory:
		out["%d,%d" % [c.x, c.y]] = memory[c]
	var prof := Profile.read()
	prof["city"] = out
	Profile.write(prof)


func _exit_tree() -> void:
	save_memory()


func _eye() -> Vector3:
	var cam := get_viewport().get_camera_3d()
	return cam.global_position if cam else START


## The nearest pavement point to `p` among built blocks (Vector3.INF if none).
func nearest_street(p: Vector3) -> Vector3:
	var best := Vector3.INF
	var bd := INF
	for c: Vector2i in chunks:
		for s: Vector3 in (chunks[c] as CityChunk).spec["spawns"]:
			var d := Vector2(s.x - p.x, s.z - p.z).length()
			if d < bd:
				bd = d
				best = s
	return best


## The nearest shop door to `p` within `max_d` that doesn't lie toward
## `threat` (people run into shops to hide), or INF.
func shelter_door(p: Vector3, threat: Vector3, max_d: float) -> Vector3:
	var best := Vector3.INF
	var bd := max_d
	var cc := Vector2i(floori(p.x / CityGen.CHUNK), floori(p.z / CityGen.CHUNK))
	var to_t := threat - p
	to_t.y = 0.0
	for dx in range(-1, 2):
		for dz in range(-1, 2):
			var ch := chunks.get(cc + Vector2i(dx, dz)) as CityChunk
			if ch == null:
				continue
			for door: Vector3 in ch.doors:
				var off := door - p
				off.y = 0.0
				var d := off.length()
				if d >= bd or d < 0.5:
					continue
				# Not toward the danger: the door must lie away from it, or to the side.
				if to_t.length() > 0.5 and off.normalized().dot(to_t.normalized()) > 0.2:
					continue
				if door.distance_to(threat) < 8.0:
					continue
				bd = d
				best = door
	return best


## Is world point `p` in the range's reserved area (no city there)?
func reserved_at(p: Vector3) -> bool:
	return RESERVED.has_point(Vector2(p.x, p.z))


static func reserved(c: Vector2i) -> bool:
	var centre := Vector2((c.x + 0.5) * CityGen.CHUNK, (c.y + 0.5) * CityGen.CHUNK)
	return RESERVED.has_point(centre)


func _process(dt: float) -> void:
	var _pt := Prof.t0()
	_prof_process(dt)
	Prof.add("city", _pt)


func _prof_process(dt: float) -> void:
	if not streaming:
		return
	_t -= dt
	if _t <= 0.0:
		_t = 0.25
		_plan()
		_population()
	# The block under you can't wait its turn (a long leap outruns the queue).
	var here := CityGen.coord_of(_eye())
	_district(here)
	if not chunks.has(here) and not reserved(here):
		_build(here)
		_queue.erase(here)
	elif chunks.has(here) and not (chunks[here] as CityChunk).built:
		(chunks[here] as CityChunk).finish()
	# Time-sliced: one block at a time, built in stages within
	# `city.build_ms` a frame.
	if is_instance_valid(_staged) and not _staged.built:
		_staged.step.emit()
		return
	_staged = null
	while not _queue.is_empty():
		var c: Vector2i = _queue.pop_front()
		if not chunks.has(c):
			_staged = _build(c, Tuning.number("city.build_ms", 4.0))
			break


## A title card when you walk (or fly) into a new district.
func _district(here: Vector2i) -> void:
	if here == _last_block:
		return
	_last_block = here
	if reserved(here):
		_last_district = ""
		return  # the range
	var nm := gen.district_name(here.x, here.y)
	if nm == "" or nm == _last_district:
		return
	_last_district = nm
	var hud := get_tree().get_first_node_in_group("hud") as Hud
	if hud and not Voyage.is_aboard(get_tree()):
		hud.place(nm, str(CityGen.plan().get("town", "")))


func _plan() -> void:
	var eye := _eye()
	var here := CityGen.coord_of(eye)
	var r := int(Tuning.number("city.radius_chunks", 3))
	var want: Array[Vector2i] = []
	for dx in range(-r, r + 1):
		for dz in range(-r, r + 1):
			var c := here + Vector2i(dx, dz)
			if not reserved(c) and not chunks.has(c):
				want.append(c)
	want.sort_custom(func(a: Vector2i, b: Vector2i) -> bool: return (a - here).length_squared() < (b - here).length_squared())
	_queue = want
	for c: Vector2i in chunks.keys():
		var d := c - here
		if absi(d.x) > r + 1 or absi(d.y) > r + 1:
			var m := (chunks[c] as CityChunk).remember()
			if not (m["broken"] as Dictionary).is_empty() or not (m["ruined"] as Dictionary).is_empty():
				memory[c] = m
			(chunks[c] as Node).queue_free()
			chunks.erase(c)


func _build(c: Vector2i, budget_ms := 0.0) -> CityChunk:
	var ch := CityChunk.new()
	ch.name = "Block_%d_%d" % [c.x, c.y]
	var _pg := Prof.t0()
	ch.spec = gen.chunk(c.x, c.y)
	Prof.add("city.gen", _pg)
	ch.street_mat = _street
	ch.facade_mat = _facade
	ch.memory = memory.get(c, {})
	add_child(ch)
	chunks[c] = ch
	ch.build(budget_ms)
	return ch


## Build everything in range now (tests, and the first frame you arrive).
func build_all_now() -> void:
	if is_instance_valid(_staged):
		_staged.finish()
	_plan()
	while not _queue.is_empty():
		var c: Vector2i = _queue.pop_front()
		if not chunks.has(c):
			_build(c)


func _population() -> void:
	var eye := _eye()
	# Freed people (cleared, or let go) drop out; a typed lambda chokes on freed objects.
	var kept: Array[Civilian] = []
	for p: Variant in _people:
		if is_instance_valid(p) and is_instance_valid((p as Civilian).ragdoll):
			kept.append(p)
	_people = kept
	# Let calm people far away go (the dead are the corpse keeper's).
	for p in _people.duplicate():
		if p.ragdoll.is_alive() and p.state == "calm" and p.ragdoll.home.origin.distance_to(eye) > Tuning.number("city.people_far_m", 120.0):
			p.ragdoll.queue_free()
			_people.erase(p)
	var alive := 0
	for p in _people:
		if p.ragdoll.is_alive():
			alive += 1
	var want := int(Tuning.number("city.people", 24) * Daylight.people_k() * Weather.people_k())
	var tries := 0
	while alive < want and tries < 4:
		tries += 1
		var spot := _spawn_spot(eye)
		if spot == Vector3.INF:
			break
		# Some come as a knot of two or three, stood talking.
		if _rng.randf() < Tuning.number("city.group_share", 0.25) and want - alive >= 2:
			alive += _spawn_group(spot, 2 + int(_rng.randf() < 0.4))
			break  # one spawn a tick (4 a second): several in one frame hitched
		var _ps := Prof.t0()
		var who := Civilian.spawn(self, Ragdoll.random_civilian(_rng), Transform3D(Basis(Vector3.UP, _rng.randf_range(-PI, PI)), spot))
		Prof.add("city.spawn", _ps)
		_people.append(who)
		alive += 1
		break


## Two or three people stood round `centre`, facing in, talking a while.
func _spawn_group(centre: Vector3, n: int) -> int:
	var space := get_world_3d().direct_space_state
	var made := 0
	var a0 := _rng.randf() * TAU
	var talk := _rng.randf_range(25.0, 70.0)
	for k in n:
		var a := a0 + TAU * k / n
		var p := centre + Vector3(cos(a), 0, sin(a)) * 0.8
		if not Civilian.spot_is_clear(space, p):
			continue
		var face := centre - p
		var _ps := Prof.t0()
		var who := Civilian.spawn(self, Ragdoll.random_civilian(_rng), Transform3D(Basis(Vector3.UP, atan2(face.x, face.z)), p))
		Prof.add("city.spawn", _ps)
		who.set_activity("chat", talk + _rng.randf_range(-5.0, 5.0), centre)
		_people.append(who)
		made += 1
	return made


func _spawn_spot(eye: Vector3) -> Vector3:
	var near := Tuning.number("city.people_near_m", 60.0)
	var cands: Array[Vector3] = []
	for c: Vector2i in chunks:
		if not (chunks[c] as CityChunk).built:
			continue  # its props have no colliders yet
		for s: Vector3 in (chunks[c] as CityChunk).spec["spawns"]:
			var d := s.distance_to(Vector3(eye.x, 0, eye.z))
			if d > 6.0 and d < near:
				cands.append(s)
	if cands.is_empty():
		return Vector3.INF
	var space := get_world_3d().direct_space_state
	for i in 4:
		var p: Vector3 = cands[_rng.randi() % cands.size()]
		p += Vector3(_rng.randf_range(-2, 2), 0.16, _rng.randf_range(-1, 1))
		if Civilian.spot_is_clear(space, p):
			return p
	return Vector3.INF


## A hit on whatever building contains `at` (punches, throws, slams).
static func damage_building(tree: SceneTree, collider: Object, at: Vector3, radius: float, push: Vector3) -> bool:
	var cb := collider as CityBuilding
	if cb == null:
		return false
	cb.damage(at, radius, push)
	return true
