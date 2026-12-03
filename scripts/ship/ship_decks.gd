class_name ShipDecks
extends Node3D
## The ship as a place (owner, 2026-12-03: "work on the ship as a place").
## Behind the beam pad a door leads off the bridge into a ribbed corridor,
## and off it:
##   - the specimen lab (left): two opened bodies on slabs under surgical
##     arms and a red scan, organs in jars, a turning hologram of a person;
##   - the crew hold (right): sleep pods in the walls, some occupied, round
##     a veined pillar;
##   - the hangar gallery (left): a window over the bay where the lander
##     sits, disguised as a man-made craft when it flies;
##   - the reliquary (right): empty plinths for what is left of your lost
##     peers (STORY: recovering them is your own goal);
##   - the drive core at the end: a catwalk round a deep shaft with the core
##     turning in its rings below.
## Robed attendants walk between them. The handler remarks once on each room
## the first time you walk in (data/handler.json "deck_*").
## Child of the Mothership, in ship space (floor at y 0). Static boxes are
## unit-cube MultiMeshes per material; colliders go on one body, filled
## before it enters the world.

const CW := 4.6       ## corridor width
const CH := 4.4       ## corridor height
const Z0 := 13.2      ## corridor start (inside the bridge wall)
const Z1 := 46.0      ## corridor end (the core's rim)
const DOOR_H := 3.1
const ROOM_H := 5.0
const LAB := Vector3(-7.4, 0, 23.0)
const HOLD := Vector3(7.4, 0, 23.0)
const GALLERY := Vector3(-7.4, 0, 36.0)
const RELIQUARY := Vector3(7.4, 0, 36.0)
const CORE := Vector3(0, 0, 55.0)
const CORE_R := 9.0
const PIT_R := 4.6
const CORE_Y := -1.6  ## the core's centre: it rises into view over the rail
const ROOM := Vector2(10.2, 10.0)  ## room size (x across, z along)

var ship: Mothership
var _hull: ShaderMaterial
var _dark: StandardMaterial3D
var _body: StaticBody3D
var _boxes := {}  # Material -> Array[Transform3D]
var _rng := RandomNumberGenerator.new()
var _t := 0.0
var _core: MeshInstance3D
var _core_mat: StandardMaterial3D
var _core_light: OmniLight3D
var _rings: Array[Node3D] = []
var _scan: MeshInstance3D
var _holo_body: Node3D
var _pods: Array[StandardMaterial3D] = []
var _crew: Array = []  # [node, path: Array[Vector3], wait]
var _hum: AudioStreamPlayer3D
## Rooms the handler has spoken about this boarding.
var _remarked := {}


func _ready() -> void:
	ship = get_parent() as Mothership
	_rng.seed = 4242
	_hull = ShaderMaterial.new()
	_hull.shader = preload("res://shaders/ship_hull.gdshader")
	_hull.set_shader_parameter("centre", Mothership.ORIGIN)
	_hull.set_shader_parameter("box_map", true)
	_hull.set_shader_parameter("plate", 1.2)
	# Straight walls show many more seams than the round bridge: fewer glow.
	_hull.set_shader_parameter("seam_share", 0.9)
	_hull.set_shader_parameter("glow_k", 1.4)
	_dark = StandardMaterial3D.new()
	_dark.albedo_color = Color(0.07, 0.07, 0.09)
	_dark.metallic = 0.7
	_dark.roughness = 0.4
	_body = StaticBody3D.new()
	_body.name = "DeckHull"
	_corridor()
	_lab()
	_hold()
	_gallery()
	_reliquary()
	_core_room()
	_flush_boxes()
	add_child(_body)  # filled first: shapes added in the world rebuild it each time
	_crew_build()
	_hum_build()


# --- Building blocks --------------------------------------------------------

func _box(size: Vector3, centre: Vector3, mat: Material, solid := true, yaw := 0.0) -> void:
	var b := Basis(Vector3.UP, yaw)
	if not _boxes.has(mat):
		_boxes[mat] = []
	(_boxes[mat] as Array).append(Transform3D(b.scaled_local(size), centre))
	if solid:
		var cs := CollisionShape3D.new()
		var sh := BoxShape3D.new()
		sh.size = size
		cs.shape = sh
		cs.transform = Transform3D(b, centre)
		_body.add_child(cs)


## An invisible wall (railings you can't jump over).
func _block(size: Vector3, centre: Vector3, yaw := 0.0) -> void:
	var cs := CollisionShape3D.new()
	var sh := BoxShape3D.new()
	sh.size = size
	cs.shape = sh
	cs.transform = Transform3D(Basis(Vector3.UP, yaw), centre)
	_body.add_child(cs)


func _flush_boxes() -> void:
	var cube := BoxMesh.new()
	for mat: Material in _boxes:
		var xfs: Array = _boxes[mat]
		var mm := MultiMesh.new()
		mm.transform_format = MultiMesh.TRANSFORM_3D
		mm.mesh = cube
		mm.instance_count = xfs.size()
		for i in xfs.size():
			mm.set_instance_transform(i, xfs[i])
		var mmi := MultiMeshInstance3D.new()
		mmi.multimesh = mm
		mmi.material_override = mat
		if mat is StandardMaterial3D and (mat as StandardMaterial3D).emission_enabled:
			mmi.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
		add_child(mmi)
	_boxes.clear()


func _mesh(m: Mesh, xf: Transform3D, mat: Material, shadow := true) -> MeshInstance3D:
	var mi := MeshInstance3D.new()
	mi.mesh = m
	mi.transform = xf
	mi.material_override = mat
	if not shadow:
		mi.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
	add_child(mi)
	return mi


func _light(at: Vector3, col: Color, rng: float, energy: float) -> OmniLight3D:
	var l := OmniLight3D.new()
	l.light_color = col
	l.omni_range = rng
	l.light_energy = energy
	l.position = at
	add_child(l)
	return l


func _glass(col: Color, a: float) -> StandardMaterial3D:
	var m := StandardMaterial3D.new()
	m.transparency = BaseMaterial3D.TRANSPARENCY_ALPHA
	m.albedo_color = Color(col.r, col.g, col.b, a)
	m.metallic = 0.3
	m.roughness = 0.05
	m.cull_mode = BaseMaterial3D.CULL_DISABLED
	return m


## A wall along z at `x` from z0 to z1, with door gaps [[za, zb], ...] and a
## lintel over each.
func _wall_z(x: float, z0: float, z1: float, h: float, gaps: Array, thick := 0.3) -> void:
	var cuts: Array = [z0]
	for g: Array in gaps:
		cuts.append(float(g[0]))
		cuts.append(float(g[1]))
	cuts.append(z1)
	for i in range(0, cuts.size(), 2):
		var a: float = cuts[i]
		var b: float = cuts[i + 1]
		if b - a > 0.01:
			_box(Vector3(thick, h, b - a), Vector3(x, h * 0.5, (a + b) * 0.5), _hull)
	for g: Array in gaps:
		var a2: float = g[0]
		var b2: float = g[1]
		_box(Vector3(thick, h - DOOR_H, b2 - a2), Vector3(x, (h + DOOR_H) * 0.5, (a2 + b2) * 0.5), _hull)
		# A lit frame round the opening and a glyph plate over it.
		var em := ship._emissive(Mothership.TEAL, 2.4)
		for z: float in [a2, b2]:
			_box(Vector3(thick + 0.12, DOOR_H, 0.08), Vector3(x, DOOR_H * 0.5, z), em, false)
		_box(Vector3(thick + 0.12, 0.08, b2 - a2), Vector3(x, DOOR_H, (a2 + b2) * 0.5), em, false)
		_sign(Vector3(x, DOOR_H + 0.45, (a2 + b2) * 0.5), signf(-x) if absf(x) > 0.01 else 1.0, true)


## A wall along x at `z` from x0 to x1 (no doors).
func _wall_x(z: float, x0: float, x1: float, h: float, thick := 0.3) -> void:
	_box(Vector3(x1 - x0, h, thick), Vector3((x0 + x1) * 0.5, h * 0.5, z), _hull)


## A plate of living glyphs (the room's name, in their script).
func _sign(at: Vector3, facing: float, along_z: bool) -> void:
	var pm := PlaneMesh.new()
	pm.size = Vector2(1.8, 0.5)
	pm.orientation = PlaneMesh.FACE_X if along_z else PlaneMesh.FACE_Z
	var xf := Transform3D(Basis(), at + (Vector3(0.2 * facing, 0, 0) if along_z else Vector3(0, 0, 0.2 * facing)))
	_mesh(pm, xf, ShipDetail.screen_material(Mothership.TEAL), false)


## A room: floor, ceiling, three walls (the corridor wall is its fourth),
## a rib frame and a light.
func _room(c: Vector3, light: Color) -> void:
	var side := signf(c.x)
	var inner := side * CW * 0.5
	var outer := side * (CW * 0.5 + ROOM.x)
	var xs := Vector2(minf(inner, outer), maxf(inner, outer))
	var z0 := c.z - ROOM.y * 0.5
	var z1 := c.z + ROOM.y * 0.5
	_box(Vector3(ROOM.x, 0.5, ROOM.y), Vector3((xs.x + xs.y) * 0.5, -0.25, c.z), _hull)
	_box(Vector3(ROOM.x, 0.4, ROOM.y), Vector3((xs.x + xs.y) * 0.5, ROOM_H + 0.2, c.z), _hull)
	_wall_z(outer, z0, z1, ROOM_H, [])
	_wall_x(z0, xs.x, xs.y, ROOM_H)
	_wall_x(z1, xs.x, xs.y, ROOM_H)
	# The corridor wall's part above the corridor's ceiling.
	_box(Vector3(0.3, ROOM_H - CH, ROOM.y), Vector3(inner, (ROOM_H + CH) * 0.5, c.z), _hull)
	# Ribs up the walls and across the ceiling.
	for k in 4:
		var z := z0 + (k + 0.5) * ROOM.y / 4.0
		_box(Vector3(0.35, ROOM_H, 0.3), Vector3(outer - side * 0.25, ROOM_H * 0.5, z), _dark, false)
		_box(Vector3(ROOM.x, 0.3, 0.3), Vector3((xs.x + xs.y) * 0.5, ROOM_H - 0.15, z), _dark, false)
	# A floor channel of light round the room.
	var ch := ship._emissive(light, 1.4)
	_box(Vector3(ROOM.x - 0.6, 0.03, 0.12), Vector3((xs.x + xs.y) * 0.5, 0.015, z0 + 0.4), ch, false)
	_box(Vector3(ROOM.x - 0.6, 0.03, 0.12), Vector3((xs.x + xs.y) * 0.5, 0.015, z1 - 0.4), ch, false)
	var l := _light(Vector3(c.x, ROOM_H - 1.2, c.z), light, 9.0, 1.6)
	l.light_volumetric_fog_energy = 0.6


# --- The corridor -----------------------------------------------------------

func _corridor() -> void:
	var len := Z1 - Z0
	var mid := (Z0 + Z1) * 0.5
	# (Exactly the corridor's width: the rooms' floors start at its walls,
	# and coplanar overlaps flicker.)
	_box(Vector3(CW, 0.5, len), Vector3(0, -0.25, mid), _hull)
	_box(Vector3(CW + 0.3, 0.4, len), Vector3(0, CH + 0.2, mid), _hull)
	var door := func(c: Vector3) -> Array: return [c.z - 1.5, c.z + 1.5]
	_wall_z(-CW * 0.5, Z0, Z1, CH, [door.call(LAB), door.call(GALLERY)])
	_wall_z(CW * 0.5, Z0, Z1, CH, [door.call(HOLD), door.call(RELIQUARY)])
	# Ribs every 2 m: two posts and a beam, the beam bowed by a centre block.
	var z := Z0 + 1.2
	while z < Z1 - 0.5:
		var near_door := false
		for c: Vector3 in [LAB, GALLERY, HOLD, RELIQUARY]:
			if absf(z - c.z) < 1.8:
				near_door = true
		if not near_door:
			for sx: float in [-1.0, 1.0]:
				_box(Vector3(0.3, CH, 0.32), Vector3(sx * (CW * 0.5 - 0.18), CH * 0.5, z), _dark, false)
				_box(Vector3(0.5, 0.5, 0.34), Vector3(sx * (CW * 0.5 - 0.3), CH - 0.3, z), _dark, false)
		_box(Vector3(CW, 0.22, 0.34), Vector3(0, CH - 0.11, z), _dark, false)
		z += 2.0
	# Pipes along the upper corners, a glowing channel down the floor.
	for sx: float in [-1.0, 1.0]:
		_box(Vector3(0.16, 0.16, len), Vector3(sx * (CW * 0.5 - 0.35), CH - 0.65, mid), _dark, false)
		_box(Vector3(0.1, 0.1, len), Vector3(sx * (CW * 0.5 - 0.6), CH - 0.5, mid), _dark, false)
	_box(Vector3(0.16, 0.03, len - 1.0), Vector3(0, 0.015, mid), ship._emissive(Mothership.TEAL, 1.8), false)
	for sx2: float in [-1.0, 1.0]:
		_box(Vector3(0.05, 0.03, len - 1.0), Vector3(sx2 * 1.4, 0.015, mid), ship._emissive(Mothership.VIOLET, 1.2), false)
	# Two lights down its length (no shadows: the haze does the work).
	for lz: float in [Z0 + 6.0, Z1 - 12.0]:
		var l := _light(Vector3(0, CH - 0.8, lz), Color(0.6, 0.7, 1.0), 9.0, 1.1)
		l.light_volumetric_fog_energy = 0.8
	# A frame round the bridge door.
	var em := ship._emissive(Mothership.VIOLET, 2.2)
	for sx3: float in [-1.0, 1.0]:
		_box(Vector3(0.14, CH, 0.14), Vector3(sx3 * CW * 0.5, CH * 0.5, Z0 + 0.9), em, false)
	_box(Vector3(CW, 0.14, 0.14), Vector3(0, CH, Z0 + 0.9), em, false)
	# The bridge's dome is higher than the corridor: close the gap above
	# the door up to the bridge wall's height.
	_box(Vector3(CW + 0.6, Mothership.WALL_H - CH, 0.4), Vector3(0, (Mothership.WALL_H + CH) * 0.5, Z0 + 0.9), _hull)


# --- The specimen lab -------------------------------------------------------

func _lab() -> void:
	_room(LAB, Color(1.0, 0.35, 0.4))
	var slab_top := ship._emissive(Color(0.9, 0.95, 1.0), 0.35)
	for k in 2:
		var c := LAB + Vector3(0.6, 0, -2.0 + k * 4.0)
		_box(Vector3(1.1, 0.85, 2.3), c + Vector3(0, 0.425, 0), _dark)
		_box(Vector3(1.0, 0.04, 2.2), c + Vector3(0, 0.87, 0), slab_top, false)
		_box(Vector3(0.5, 0.75, 0.5), c + Vector3(0, 0.375, 0), _hull, false)
		_opened_body(c + Vector3(0, 0.9, 0), k)
		# A hard white surgical light straight down on it.
		var spot := SpotLight3D.new()
		spot.light_color = Color(0.92, 0.96, 1.0)
		spot.spot_range = 5.0
		spot.spot_angle = 30.0
		spot.light_energy = 16.0
		spot.light_volumetric_fog_energy = 1.2
		spot.transform = Transform3D(Basis(Vector3.RIGHT, -PI * 0.5), c + Vector3(0, ROOM_H - 0.4, 0))
		add_child(spot)
		var lamp := CylinderMesh.new()
		lamp.top_radius = 0.3
		lamp.bottom_radius = 0.45
		lamp.height = 0.2
		_mesh(lamp, Transform3D(Basis(), c + Vector3(0, ROOM_H - 0.35, 0)), ship._emissive(Color(0.92, 0.96, 1.0), 4.0), false)
		# Surgical arms from the ceiling: a mount, two limbs and a head.
		for sx: float in [-0.7, 0.7]:
			var mount := c + Vector3(sx, ROOM_H, 0.2 * sx)
			var elbow := c + Vector3(sx * 0.9, 2.9, 0.4 * sx)
			var hand := c + Vector3(sx * 0.35, 1.45, 0.1 * sx)
			_limb(mount, elbow, 0.09)
			_limb(elbow, hand, 0.07)
			_box(Vector3(0.12, 0.2, 0.12), hand + Vector3(0, -0.06, 0), ship._emissive(Mothership.CRIMSON, 3.0), false)
	# The red scan sweeping the first slab.
	var sp := PlaneMesh.new()
	sp.size = Vector2(1.3, 0.05)
	var sm := ship._emissive(Mothership.CRIMSON, 5.0)
	sm.transparency = BaseMaterial3D.TRANSPARENCY_ALPHA
	sm.albedo_color.a = 0.6
	_scan = _mesh(sp, Transform3D(Basis(), LAB + Vector3(0.6, 1.25, -2.0)), sm, false)
	# Shelves of jars along the outer wall, each holding an organ.
	_jars()
	# A turning hologram of a person over a pedestal.
	var ped := LAB + Vector3(-3.0, 0, 3.2)
	_box(Vector3(0.9, 0.6, 0.9), ped + Vector3(0, 0.3, 0), _dark)
	_box(Vector3(0.8, 0.03, 0.8), ped + Vector3(0, 0.615, 0), ship._emissive(Mothership.TEAL, 2.0), false)
	_holo_body = Node3D.new()
	_holo_body.position = ped + Vector3(0, 0.65, 0)
	add_child(_holo_body)
	var holo := _person_mesh(Transform3D(Basis(), Vector3.ZERO), -1)
	if holo:
		var hm := ShaderMaterial.new()
		hm.shader = preload("res://shaders/hologram.gdshader")
		hm.set_shader_parameter("colour", Mothership.TEAL)
		holo.material_override = hm
		holo.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
		_holo_body.add_child(holo)
	# Workstation screens on the back wall.
	var scr := PlaneMesh.new()
	scr.size = Vector2(2.2, 1.0)
	scr.orientation = PlaneMesh.FACE_Z
	for k2 in 2:
		_mesh(scr, Transform3D(Basis(), LAB + Vector3(-2.4 + k2 * 3.0, 2.2, -ROOM.y * 0.5 + 0.2)), ShipDetail.screen_material(Mothership.CRIMSON), false)


func _limb(a: Vector3, b: Vector3, r: float) -> void:
	var cyl := CylinderMesh.new()
	cyl.top_radius = r
	cyl.bottom_radius = r
	cyl.height = a.distance_to(b)
	cyl.radial_segments = 8
	var y := (b - a).normalized()
	var x := y.cross(Vector3.FORWARD if absf(y.z) < 0.9 else Vector3.RIGHT).normalized()
	_mesh(cyl, Transform3D(Basis(x, y, x.cross(y)), (a + b) * 0.5), _dark)


## A person as one static mesh in ship space, standing at `xf` (feet at the
## origin). `open` >= 0 opens the chest and belly first (voxel people show
## ribs, lungs, heart and guts). Built from a real body, then freed.
func _person_mesh(xf: Transform3D, open: int) -> MeshInstance3D:
	var variant: String = Ragdoll.CIVILIANS[(absi(open) * 3 + 1) % Ragdoll.CIVILIANS.size()]
	var r := Ragdoll.new()
	r.variant = variant
	r.look_seed = 77 + open * 13
	add_child(r)
	r.position = Vector3(0, -200, 0)  # out of sight while it is built
	r.build(false)
	if open >= 0 and r.flesh:
		# Studied in parts: the arms are off (they lay over the chest), the
		# chest and belly opened.
		for seg: String in ["upperarm_l", "forearm_l", "hand_l", "upperarm_r", "forearm_r", "hand_r"]:
			(r.flesh.mis[seg] as Node3D).visible = false
		for side: String in ["upperarm_l", "upperarm_r"]:
			r.flesh.tear("torso_upper", r.segment_position(side), 0.07)
		var f := r.segment_position("torso_upper")
		r.flesh.carve("torso_upper", f + Vector3(0, -0.04, 0.17), Vector3.FORWARD, 0.2)
		r.flesh.carve("torso_lower", r.segment_position("torso_lower") + Vector3(0, 0.04, 0.16), Vector3.FORWARD, 0.16)
		r.flesh.rebuild_now()
	var mi := CorpseKeeper.posed_mesh(r, Transform3D(Basis(), r.global_position - Vector3(0, 0.0, 0)))
	r.queue_free()
	if mi == null:
		return null
	mi.transform = xf
	return mi


## An opened body lying on its back on a slab (head toward -Z).
func _opened_body(top: Vector3, k: int) -> void:
	# Standing bodies face +Z; tip over backwards to lie face up.
	var lie := Basis(Vector3.RIGHT, -PI * 0.5)
	var xf := Transform3D(lie, top + Vector3(0, 0.12, 0.9))
	var mi := _person_mesh(xf, k)
	if mi:
		add_child(mi)


func _jars() -> void:
	var organs: Array[Mesh] = []
	var scene := load("res://assets/gore/organs.glb") as PackedScene
	if scene:
		var root := scene.instantiate()
		for m in root.find_children("*", "MeshInstance3D", true, false):
			organs.append((m as MeshInstance3D).mesh)
		root.free()
	var shelf_x := LAB.x - ROOM.x * 0.5 + 0.35
	var glass := _glass(Color(0.4, 0.9, 0.6), 0.22)
	glass.emission_enabled = true
	glass.emission = Color(0.2, 0.6, 0.35)
	glass.emission_energy_multiplier = 0.5
	var jar := CylinderMesh.new()
	jar.top_radius = 0.17
	jar.bottom_radius = 0.17
	jar.height = 0.42
	jar.radial_segments = 14
	var flesh := StandardMaterial3D.new()
	flesh.albedo_color = Color(0.45, 0.1, 0.12)
	flesh.roughness = 0.25
	flesh.vertex_color_use_as_albedo = true
	for row in 3:
		var y := 0.6 + row * 0.95
		_box(Vector3(0.55, 0.06, ROOM.y - 1.2), Vector3(shelf_x + 0.1, y, LAB.z), _dark, false)
		for k in 8:
			var z := LAB.z - ROOM.y * 0.5 + 1.2 + k * 1.05
			var c := Vector3(shelf_x + 0.1, y + 0.24, z)
			_mesh(jar, Transform3D(Basis(), c), glass, false)
			if not organs.is_empty():
				var om := _mesh(organs[(row * 8 + k) % organs.size()], Transform3D(Basis(Vector3.UP, k * 0.9).scaled(Vector3.ONE * 1.3), c), flesh, false)
				om.name = "Organ"


# --- The crew hold ----------------------------------------------------------

func _hold() -> void:
	_room(HOLD, Mothership.VIOLET)
	var outer := HOLD.x + ROOM.x * 0.5 - 0.9
	var capsule := CapsuleMesh.new()
	capsule.radius = 0.55
	capsule.height = 2.3
	var spots: Array[Transform3D] = []
	for k in 4:
		spots.append(Transform3D(Basis(Vector3.UP, -PI * 0.5), Vector3(outer, 1.25, HOLD.z - 3.6 + k * 2.4)))
	for k2 in 2:
		var x := HOLD.x - 1.6 + k2 * 3.2
		spots.append(Transform3D(Basis(), Vector3(x, 1.25, HOLD.z - ROOM.y * 0.5 + 0.9)))
		spots.append(Transform3D(Basis(Vector3.UP, PI), Vector3(x, 1.25, HOLD.z + ROOM.y * 0.5 - 0.9)))
	for i in spots.size():
		var xf := spots[i]
		var m := StandardMaterial3D.new()
		m.transparency = BaseMaterial3D.TRANSPARENCY_ALPHA
		m.albedo_color = Color(0.45, 0.25, 0.7, 0.28)
		m.emission_enabled = true
		m.emission = Mothership.VIOLET
		m.emission_energy_multiplier = 0.6
		m.roughness = 0.1
		m.rim_enabled = true
		m.cull_mode = BaseMaterial3D.CULL_DISABLED
		_pods.append(m)
		_mesh(capsule, xf, m, false)
		# A ring base and a hood over each pod.
		_box(Vector3(1.3, 0.12, 1.3), xf.origin + Vector3(0, -1.19, 0), _dark, false)
		_box(Vector3(1.3, 0.25, 1.3), xf.origin + Vector3(0, 1.3, 0), _dark, false)
		if i % 2 == 0:
			var a := ShipDetail.attendant(ship, Mothership.TEAL.darkened(0.5))
			a.transform = Transform3D(xf.basis, xf.origin + Vector3(0, -1.15, 0))
			a.scale = Vector3.ONE * 0.95
			add_child(a)
	# The pillar in the middle, veined with light.
	var pil := CylinderMesh.new()
	pil.top_radius = 0.55
	pil.bottom_radius = 0.8
	pil.height = ROOM_H
	pil.radial_segments = 16
	_mesh(pil, Transform3D(Basis(), HOLD + Vector3(0, ROOM_H * 0.5, 0)), _hull)
	_block(Vector3(1.4, ROOM_H, 1.4), HOLD + Vector3(0, ROOM_H * 0.5, 0))
	var vein := ship._emissive(Mothership.VIOLET, 3.0)
	for k3 in 10:
		var a3 := k3 * TAU / 10.0
		var r := 0.66
		_box(Vector3(0.05, ROOM_H * 0.9, 0.05), HOLD + Vector3(sin(a3) * r, ROOM_H * 0.45, cos(a3) * r), vein, false, a3)


# --- The hangar gallery -----------------------------------------------------

func _gallery() -> void:
	# This room's outer wall is glass over the bay.
	var side := -1.0
	var inner := side * CW * 0.5
	var outer := side * (CW * 0.5 + ROOM.x)
	var cx := (inner + outer) * 0.5
	var z0 := GALLERY.z - ROOM.y * 0.5
	var z1 := GALLERY.z + ROOM.y * 0.5
	_box(Vector3(ROOM.x, 0.5, ROOM.y), Vector3(cx, -0.25, GALLERY.z), _hull)
	_box(Vector3(ROOM.x, 0.4, ROOM.y), Vector3(cx, ROOM_H + 0.2, GALLERY.z), _hull)
	_wall_x(z0, outer, inner, ROOM_H)
	_wall_x(z1, outer, inner, ROOM_H)
	_box(Vector3(0.3, ROOM_H - CH, ROOM.y), Vector3(inner, (ROOM_H + CH) * 0.5, GALLERY.z), _hull)
	_box(Vector3(0.4, 0.25, ROOM.y), Vector3(outer, 0.125, GALLERY.z), _hull)  # a low lip: look down into the bay
	_box(Vector3(0.4, 0.5, ROOM.y), Vector3(outer, ROOM_H - 0.25, GALLERY.z), _hull)
	var pane := BoxMesh.new()
	pane.size = Vector3(0.06, ROOM_H - 0.75, ROOM.y)
	_mesh(pane, Transform3D(Basis(), Vector3(outer, 0.25 + (ROOM_H - 0.75) * 0.5, GALLERY.z)), _glass(Color(0.55, 0.75, 0.95), 0.05), false)
	_block(Vector3(0.3, ROOM_H, ROOM.y), Vector3(outer, ROOM_H * 0.5, GALLERY.z))
	for k in 5:
		_box(Vector3(0.25, ROOM_H, 0.25), Vector3(outer, ROOM_H * 0.5, z0 + k * ROOM.y / 4.0), _dark, false)
	# A rail to lean on and a console.
	_box(Vector3(0.12, 0.12, ROOM.y - 0.6), Vector3(outer + 0.6, 1.05, GALLERY.z), _dark, false)
	var l := _light(Vector3(cx, ROOM_H - 1.0, GALLERY.z), Color(0.6, 0.7, 1.0), 7.0, 0.8)
	l.light_volumetric_fog_energy = 0.4
	_hangar(outer)


## The bay beyond the glass: a deep box with the lander on its pad.
func _hangar(wall_x: float) -> void:
	var x0 := wall_x - 0.2
	var x1 := wall_x - 34.0
	var y0 := -9.0
	var y1 := 9.0
	var z0 := GALLERY.z - 16.0
	var z1 := GALLERY.z + 16.0
	var cx := (x0 + x1) * 0.5
	_box(Vector3(x0 - x1, 0.5, z1 - z0), Vector3(cx, y0 - 0.25, GALLERY.z), _hull, false)
	_box(Vector3(x0 - x1, 0.5, z1 - z0), Vector3(cx, y1 + 0.25, GALLERY.z), _hull, false)
	_box(Vector3(0.5, y1 - y0, z1 - z0), Vector3(x1, (y0 + y1) * 0.5, GALLERY.z), _hull, false)
	for z: float in [z0, z1]:
		_box(Vector3(x0 - x1, y1 - y0, 0.5), Vector3(cx, (y0 + y1) * 0.5, z), _hull, false)
	# The wall under the gallery, down to the bay floor.
	_box(Vector3(0.5, -y0, z1 - z0), Vector3(x0, y0 * 0.5, GALLERY.z), _hull, false)
	# Landing lights in the floor and a ring of light round the pad.
	var pad := Vector3(cx + 2.0, y0, GALLERY.z)
	var lights := ship._emissive(Mothership.TEAL, 2.5)
	for k in 7:
		var z := z0 + 3.0 + k * (z1 - z0 - 6.0) / 6.0
		_box(Vector3(1.4, 0.04, 0.18), Vector3(x1 + 3.0, y0 + 0.02, z), lights, false)
		_box(Vector3(1.4, 0.04, 0.18), Vector3(x0 - 3.0, y0 + 0.02, z), lights, false)
	var ring := TorusMesh.new()
	ring.inner_radius = 9.0
	ring.outer_radius = 9.25
	ring.rings = 64
	_mesh(ring, Transform3D(Basis().scaled(Vector3(1, 0.1, 1)), pad + Vector3(0, 0.03, 0)), ship._emissive(Mothership.VIOLET, 2.5), false)
	# The lander: a flattened lens with a dome, a lit rim and three legs.
	var hull := SphereMesh.new()
	hull.radius = 7.0
	hull.height = 3.2
	hull.radial_segments = 48
	hull.rings = 16
	var body := pad + Vector3(0, 3.0, 0)
	_mesh(hull, Transform3D(Basis(), body), _hull)
	var dome := SphereMesh.new()
	dome.radius = 2.4
	dome.height = 2.4
	dome.is_hemisphere = true
	_mesh(dome, Transform3D(Basis(), body + Vector3(0, 1.1, 0)), _glass(Color(0.4, 0.9, 0.8), 0.35), false)
	var rim := TorusMesh.new()
	rim.inner_radius = 6.6
	rim.outer_radius = 6.95
	rim.rings = 64
	_mesh(rim, Transform3D(Basis().scaled(Vector3(1, 0.4, 1)), body), ship._emissive(Mothership.TEAL, 3.0), false)
	for k2 in 3:
		var a := k2 * TAU / 3.0 + 0.3
		var foot := pad + Vector3(sin(a) * 4.6, 0.0, cos(a) * 4.6)
		_box(Vector3(0.35, 2.4, 0.35), foot + Vector3(0, 1.2, 0), _dark, false, a)
		_box(Vector3(1.0, 0.15, 1.0), foot + Vector3(0, 0.07, 0), _dark, false, a)
	# A gantry over it and two hanging work lights.
	_box(Vector3(x0 - x1 - 1.0, 0.6, 0.6), Vector3(cx, y1 - 2.0, GALLERY.z - 5.0), _dark, false)
	_box(Vector3(x0 - x1 - 1.0, 0.6, 0.6), Vector3(cx, y1 - 2.0, GALLERY.z + 5.0), _dark, false)
	for lz: float in [GALLERY.z - 8.0, GALLERY.z + 8.0]:
		var l := _light(Vector3(cx, y0 + 9.0, lz), Color(0.65, 0.75, 1.0), 22.0, 3.0)
		l.light_volumetric_fog_energy = 1.0
	var l2 := _light(pad + Vector3(0, 0.6, 0), Mothership.TEAL, 12.0, 1.4)
	l2.light_volumetric_fog_energy = 0.8


# --- The reliquary ----------------------------------------------------------

func _reliquary() -> void:
	_room(RELIQUARY, Color(0.95, 0.75, 0.45))
	# Six plinths in a crescent, each under its own shaft of light, all empty
	# but for the glyph plate naming who should lie there.
	var gold := ship._emissive(Color(1.0, 0.8, 0.5), 1.6)
	for k in 6:
		var a := lerpf(-1.1, 1.1, k / 5.0)
		var c := RELIQUARY + Vector3(cos(a) * 3.4 - 0.6, 0, sin(a) * 3.4)
		_box(Vector3(0.8, 1.0, 0.8), c + Vector3(0, 0.5, 0), _dark)
		_box(Vector3(0.7, 0.04, 0.7), c + Vector3(0, 1.02, 0), gold, false)
		var cone := CylinderMesh.new()
		cone.top_radius = 0.15
		cone.bottom_radius = 0.45
		cone.height = ROOM_H - 1.1
		var beam := StandardMaterial3D.new()
		beam.shading_mode = BaseMaterial3D.SHADING_MODE_UNSHADED
		beam.transparency = BaseMaterial3D.TRANSPARENCY_ALPHA
		beam.blend_mode = BaseMaterial3D.BLEND_MODE_ADD
		beam.albedo_color = Color(1.0, 0.8, 0.5, 0.018)
		beam.cull_mode = BaseMaterial3D.CULL_DISABLED
		_mesh(cone, Transform3D(Basis(), c + Vector3(0, 1.05 + (ROOM_H - 1.1) * 0.5, 0)), beam, false)
		var plate := PlaneMesh.new()
		plate.size = Vector2(0.6, 0.18)
		plate.orientation = PlaneMesh.FACE_Z
		var face := (RELIQUARY - c)
		face.y = 0.0
		var b := Basis(Vector3.UP, atan2(face.x, face.z))
		_mesh(plate, Transform3D(b, c + Vector3(0, 0.78, 0) + b.z * 0.41), ShipDetail.screen_material(Color(1.0, 0.8, 0.5)), false)


# --- The drive core ---------------------------------------------------------

func _core_room() -> void:
	var n := 24
	var depth := 22.0
	# The catwalk: a ring of floor between the pit and the wall, and the wall.
	for i in n:
		var a := (i + 0.5) * TAU / n
		var out := Vector3(sin(a), 0, cos(a))
		var mid_r := (PIT_R + CORE_R) * 0.5
		var w := TAU * CORE_R / n + 0.2
		_box(Vector3(w, 0.5, CORE_R - PIT_R), CORE + out * mid_r + Vector3(0, -0.25, 0), _hull, true, a)
		var entry := absf(wrapf(a - PI, -PI, PI)) < 0.2  # the corridor comes in at -Z
		if not entry:
			_box(Vector3(w, 8.0, 0.4), CORE + out * (CORE_R + 0.2) + Vector3(0, 4.0, 0), _hull, true, a)
		else:
			_box(Vector3(w, 8.0 - CH, 0.4), CORE + out * (CORE_R + 0.2) + Vector3(0, (8.0 + CH) * 0.5, 0), _hull, true, a)
		# Railing posts on the pit's edge, a rail, and an invisible fence.
		var edge := CORE + out * (PIT_R + 0.1)
		_box(Vector3(0.08, 1.1, 0.08), edge + Vector3(0, 0.55, 0), _dark, false)
		_box(Vector3(TAU * PIT_R / n + 0.05, 0.07, 0.07), edge + Vector3(0, 1.1, 0), ship._emissive(Mothership.TEAL, 1.5), false, a)
		_block(Vector3(TAU * PIT_R / n + 0.1, 3.5, 0.2), edge + Vector3(0, 1.75, 0), a)
		# The pit's wall going down.
		_box(Vector3(TAU * PIT_R / n + 0.1, depth, 0.4), CORE + out * (PIT_R + 0.2) + Vector3(0, -depth * 0.5, 0), _hull, false, a)
	# A domed ceiling.
	var dome := SphereMesh.new()
	dome.radius = CORE_R + 0.4
	dome.height = (CORE_R + 0.4) * 0.8
	dome.is_hemisphere = true
	dome.radial_segments = 48
	_mesh(dome, Transform3D(Basis(), CORE + Vector3(0, 7.8, 0)), _hull)
	_block(Vector3(CORE_R * 2.2, 0.5, CORE_R * 2.2), CORE + Vector3(0, 8.6, 0))
	# The floor of the shaft glows far below.
	var floor_disc := CylinderMesh.new()
	floor_disc.top_radius = PIT_R
	floor_disc.bottom_radius = PIT_R
	floor_disc.height = 0.2
	_mesh(floor_disc, Transform3D(Basis(), CORE + Vector3(0, -depth, 0)), ship._emissive(Mothership.VIOLET, 2.0), false)
	# The core: a pulsing heart in three turning rings.
	var sph := SphereMesh.new()
	sph.radius = 2.0
	sph.height = 4.0
	_core_mat = ship._emissive(Color(0.85, 0.5, 1.0), 4.0)
	_core = _mesh(sph, Transform3D(Basis(), CORE + Vector3(0, CORE_Y, 0)), _core_mat, false)
	for k in 3:
		var pivot := Node3D.new()
		pivot.position = CORE + Vector3(0, CORE_Y, 0)
		add_child(pivot)
		var tor := TorusMesh.new()
		tor.inner_radius = 2.6 + k * 0.6
		tor.outer_radius = 2.8 + k * 0.6
		tor.rings = 48
		var mi := MeshInstance3D.new()
		mi.mesh = tor
		mi.material_override = ship._emissive(Mothership.TEAL if k != 1 else Mothership.VIOLET, 2.5)
		mi.rotation = Vector3(0.6 * (k + 1), 0.0, 0.4 * k)
		mi.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
		pivot.add_child(mi)
		_rings.append(pivot)
	# A column of light up the shaft.
	var col := CylinderMesh.new()
	col.top_radius = 1.1
	col.bottom_radius = 0.6
	col.height = depth + 7.0
	var beam := StandardMaterial3D.new()
	beam.shading_mode = BaseMaterial3D.SHADING_MODE_UNSHADED
	beam.transparency = BaseMaterial3D.TRANSPARENCY_ALPHA
	beam.blend_mode = BaseMaterial3D.BLEND_MODE_ADD
	beam.albedo_color = Color(0.7, 0.45, 1.0, 0.06)
	beam.cull_mode = BaseMaterial3D.CULL_DISABLED
	_mesh(col, Transform3D(Basis(), CORE + Vector3(0, -depth * 0.5 + 3.5, 0)), beam, false)
	_core_light = _light(CORE + Vector3(0, CORE_Y + 3.0, 0), Color(0.75, 0.5, 1.0), 16.0, 3.0)
	_core_light.light_volumetric_fog_energy = 1.5


# --- The crew walking the decks ----------------------------------------------

## Places they go, and the corridor point each is reached through.
func _places() -> Array:
	return [
		[Vector3(0, 0, 9.5), Vector3(0, 0, Z0 + 2.0)],  # the bridge, behind the pad
		[LAB + Vector3(-1.5, 0, 0.0), Vector3(0, 0, LAB.z)],
		[LAB + Vector3(-0.4, 0, -2.0), Vector3(0, 0, LAB.z)],  # at a slab
		[HOLD + Vector3(-2.4, 0, 2.0), Vector3(0, 0, HOLD.z)],
		[GALLERY + Vector3(-3.6, 0, 1.0), Vector3(0, 0, GALLERY.z)],  # at the glass
		[RELIQUARY + Vector3(-1.5, 0, 0.0), Vector3(0, 0, RELIQUARY.z)],
		[CORE + Vector3(0, 0, -6.6), Vector3(0, 0, Z1 - 1.0)],  # the core's rim
		[Vector3(0, 0, (Z0 + Z1) * 0.5), Vector3(0, 0, (Z0 + Z1) * 0.5)],
	]


func _crew_build() -> void:
	var places := _places()
	for i in 3:
		var a := ShipDetail.attendant(ship, Mothership.CRIMSON if i == 1 else Mothership.TEAL)
		a.name = "DeckAttendant%d" % i
		add_child(a)
		var p: Vector3 = places[(i * 3 + 1) % places.size()][0]
		a.position = p
		_crew.append([a, [] as Array, _rng.randf_range(0.5, 4.0), (i * 3 + 1) % places.size()])


func _crew_step(dt: float) -> void:
	var places := _places()
	for c: Array in _crew:
		var n: Node3D = c[0]
		var path: Array = c[1]
		if path.is_empty():
			c[2] = float(c[2]) - dt
			if float(c[2]) <= 0.0:
				var from: int = c[3]
				var to := _rng.randi() % places.size()
				if to == from:
					to = (to + 1) % places.size()
				c[1] = [places[from][1], places[to][1], places[to][0]]
				c[3] = to
			n.position.y = 0.12 + sin(_t * 1.3 + n.get_index()) * 0.04
			continue
		var goal: Vector3 = path[0]
		var d := Vector3(goal.x - n.position.x, 0, goal.z - n.position.z)
		var step := 1.35 * dt
		if d.length() <= step:
			n.position = Vector3(goal.x, n.position.y, goal.z)
			path.pop_front()
			if path.is_empty():
				c[2] = _rng.randf_range(3.0, 9.0)
			continue
		n.position += d.normalized() * step
		n.position.y = 0.15 + sin(_t * 1.3) * 0.05
		n.rotation.y = lerp_angle(n.rotation.y, atan2(d.x, d.z), 1.0 - exp(-6.0 * dt))


# --- Life -------------------------------------------------------------------

func _hum_build() -> void:
	_hum = AudioStreamPlayer3D.new()
	_hum.stream = Synth.hum()
	_hum.unit_size = 10.0
	_hum.volume_db = -8.0
	_hum.pitch_scale = 0.7
	_hum.position = CORE + Vector3(0, -3.0, 0)
	_hum.bus = "Sfx" if AudioServer.get_bus_index("Sfx") != -1 else "Master"
	add_child(_hum)


func set_active(on: bool) -> void:
	if _hum:
		if on and not _hum.playing and is_inside_tree():
			_hum.play()
		elif not on:
			_hum.stop()
	if not on:
		_remarked.clear()


func _process(dt: float) -> void:
	if not ship.visible:
		return
	_t += dt
	var beat := 0.5 + 0.5 * sin(_t * 2.1)
	if _core_mat:
		_core_mat.emission_energy_multiplier = 3.0 + 2.5 * beat * beat
		_core_light.light_energy = 2.4 + 1.4 * beat
		for k in _rings.size():
			_rings[k].rotate_y(dt * (0.4 + 0.3 * k) * (1.0 if k % 2 == 0 else -1.0))
	if _scan:
		_scan.position.z = LAB.z - 2.0 + sin(_t * 0.9) * 0.95
	if _holo_body:
		_holo_body.rotate_y(dt * 0.5)
	for i in _pods.size():
		_pods[i].emission_energy_multiplier = 0.45 + 0.35 * (0.5 + 0.5 * sin(_t * 0.7 + i * 1.3))
	_crew_step(dt)
	_remark()


## Where you are, in ship space ("" if not in one of the rooms).
func room_at(local: Vector3) -> String:
	if local.distance_to(CORE) < CORE_R + 0.5 and local.y > -2.0:
		return "core"
	var rooms := {"lab": LAB, "hold": HOLD, "hangar": GALLERY, "reliquary": RELIQUARY}
	for k: String in rooms:
		var c: Vector3 = rooms[k]
		var cx := signf(c.x) * (CW * 0.5 + ROOM.x * 0.5)
		if absf(local.x - cx) < ROOM.x * 0.5 and absf(local.z - c.z) < ROOM.y * 0.5:
			return k
	if absf(local.x) < CW * 0.5 and local.z > Z0 + 0.5 and local.z < Z1:
		return "corridor"
	return ""


## The handler remarks once on each room, the first time in a boarding.
func _remark() -> void:
	var pl := get_tree().get_first_node_in_group("player") as Node3D
	if pl == null:
		return
	var room := room_at(pl.global_position - ship.global_position)
	if room == "" or room == "corridor" or _remarked.has(room):
		return
	_remarked[room] = true
	var h := get_tree().get_first_node_in_group("handler")
	if h and h.has_method("say"):
		h.call("say", "deck_" + room, true)
