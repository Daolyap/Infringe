class_name Vehicles
extends RefCounted
## The town's vehicles (owner: "proper vehicle models"): built by
## pipeline/blender/make_vehicles.py into assets/vehicles/<kind>.glb with
## assets/vehicles/vehicles.json (size [W, H, L], wheel radius, mass).
## `make(kind)` gives a frozen RigidBody3D in group "cars" (front = -Z,
## origin on the ground) with box colliders for body and cabin, the model,
## and meta "kind" / "wheels" (spun by `spin`). Civilian cars get a paint
## from a palette of ordinary car colours (the model's "paint" material).

## Civilian traffic and parked cars, by weight.
const CIVIL := {"hatch": 30, "saloon": 20, "estate": 15, "suv": 14, "van": 11, "cab": 8}
const PAINTS := [Color(0.62, 0.63, 0.65), Color(0.3, 0.31, 0.33), Color(0.03, 0.03, 0.035), Color(0.9, 0.9, 0.88),
	Color(0.06, 0.13, 0.35), Color(0.5, 0.04, 0.04), Color(0.06, 0.2, 0.12), Color(0.04, 0.05, 0.12), Color(0.3, 0.05, 0.08),
	Color(0.55, 0.5, 0.42)]

static var _meta: Dictionary = {}
static var _scenes: Dictionary = {}
static var _paints: Array[StandardMaterial3D] = []


static func meta() -> Dictionary:
	if _meta.is_empty():
		var d: Variant = JSON.parse_string(FileAccess.get_file_as_string("res://assets/vehicles/vehicles.json"))
		_meta = d if d is Dictionary else {}
	return _meta


static func scene(kind: String) -> PackedScene:
	if not _scenes.has(kind):
		_scenes[kind] = load("res://assets/vehicles/%s.glb" % kind)
	return _scenes[kind]


## A civilian car for `seed` (its kind and paint follow from it).
static func civilian(seed_value: int) -> RigidBody3D:
	var rng := RandomNumberGenerator.new()
	rng.seed = seed_value
	var total := 0
	for k: String in CIVIL:
		total += int(CIVIL[k])
	var x := rng.randi_range(0, total - 1)
	var kind := "hatch"
	for k: String in CIVIL:
		x -= int(CIVIL[k])
		if x < 0:
			kind = k
			break
	return make(kind, rng.randi_range(0, PAINTS.size() - 1) if kind != "cab" else -1)


static func make(kind: String, paint := -1) -> RigidBody3D:
	var m: Dictionary = meta().get(kind, {})
	var sz: Array = m.get("size", [1.8, 1.5, 4.4])
	var w := float(sz[0])
	var h := float(sz[1])
	var l := float(sz[2])
	var car := RigidBody3D.new()
	car.name = kind.capitalize()
	car.add_to_group("cars")  # Fires: wrecks burn and blow
	car.mass = float(m.get("mass", 1400.0))
	car.freeze_mode = RigidBody3D.FREEZE_MODE_STATIC
	car.freeze = true
	var boxes: Array = []
	if str(m.get("kind", "car")) == "car":
		boxes = [[Vector3(w, h * 0.55, l), Vector3(0, h * 0.3, 0)], [Vector3(w * 0.84, h * 0.42, l * 0.5), Vector3(0, h * 0.77, l * 0.05)]]
	else:
		boxes = [[Vector3(w, h * 0.92, l), Vector3(0, h * 0.5, 0)]]
	for b: Array in boxes:
		var cs := CollisionShape3D.new()
		var box := BoxShape3D.new()
		box.size = b[0]
		cs.shape = box
		cs.position = b[1]
		car.add_child(cs)
	var ps := scene(kind)
	if ps:
		var inst := ps.instantiate()
		inst.name = "Model"
		car.add_child(inst)
		if paint >= 0:
			_repaint(inst, paint)
		_detail(inst)
		var wl: Array = []
		for n in inst.find_children("wheel_*", "Node3D", true, false):
			wl.append(n)
		car.set_meta("wheels", wl)
	car.set_meta("kind", kind)
	car.set_meta("wheel_r", float(m.get("wheel_r", 0.32)))
	car.set_meta("length", l)
	return car


static func _repaint(root: Node, paint: int) -> void:
	if _paints.is_empty():
		for c: Color in PAINTS:
			var pm := StandardMaterial3D.new()
			pm.albedo_color = c
			pm.metallic = 0.45
			pm.roughness = 0.28
			_paints.append(pm)
	for n in root.find_children("*", "MeshInstance3D", true, false):
		var mi := n as MeshInstance3D
		if mi.mesh == null:
			continue
		for i in mi.mesh.get_surface_count():
			var sm := mi.mesh.surface_get_material(i)
			if sm and sm.resource_name == "paint":
				mi.set_surface_override_material(i, _paints[paint % _paints.size()])


## Swap each part's material for the vehicle shader (the same colour, metal
## and gloss) so pixel-art mode can lay the authored detail for its kind on
## it: paint, glass, tyre, chrome. Cached per source material.
static var _detailed: Dictionary = {}
const TILES := {"paint": 0, "glass": 1, "tyre": 2, "chrome": 3, "rim": 3, "trim": 0, "grey": 0, "white": 0}


static func _detail(root: Node) -> void:
	for n in root.find_children("*", "MeshInstance3D", true, false):
		var mi := n as MeshInstance3D
		if mi.mesh == null:
			continue
		for i in mi.mesh.get_surface_count():
			var src := mi.get_surface_override_material(i)
			var nm := ""
			var base := mi.mesh.surface_get_material(i)
			if base:
				nm = base.resource_name
			if src == null:
				src = base
			var sm := src as StandardMaterial3D
			if sm == null:
				continue
			mi.set_surface_override_material(i, detail_material(sm, nm))


static func detail_material(sm: StandardMaterial3D, kind: String) -> Material:
	var key := sm.get_instance_id()
	if _detailed.has(key):
		return _detailed[key]
	if sm.transparency != BaseMaterial3D.TRANSPARENCY_DISABLED:
		_detailed[key] = sm
		return sm
	var m := ShaderMaterial.new()
	m.shader = preload("res://shaders/vehicle.gdshader")
	m.set_shader_parameter("albedo", sm.albedo_color)
	m.set_shader_parameter("metallic", sm.metallic)
	m.set_shader_parameter("roughness", sm.roughness)
	if sm.emission_enabled:
		m.set_shader_parameter("emission", sm.emission)
		m.set_shader_parameter("emission_k", sm.emission_energy_multiplier)
	m.set_shader_parameter("tile", int(TILES.get(kind, -1)))
	_detailed[key] = m
	return m


## Turn the wheels for `dist` metres travelled.
static func spin(car: Node, dist: float) -> void:
	if dist == 0.0 or not car.has_meta("wheels"):
		return
	var a := -dist / maxf(float(car.get_meta("wheel_r", 0.32)), 0.05)
	for w: Variant in car.get_meta("wheels"):
		if is_instance_valid(w):
			(w as Node3D).rotate_object_local(Vector3.RIGHT, a)
