class_name Mothership
extends Node3D
## The harvesters' ship (PLAN D25, owner: "an alien ship, where we're given
## our assignment"; Destroy All Humans). One round bridge, built in code:
##   - a plated hull with breathing seams, ribs, a dome and a long window
##     onto the world below (a planet shader, space sky, the sun);
##   - the holo-table in the middle (a hologram of the city) where you take
##     assignments, and above it the Eye: the handler's presence, which
##     pulses as it speaks;
##   - the beam pad at the back that takes you down;
##   - specimen tanks round the walls holding the people you abducted,
##     floating (real bodies: Specimen assignments fill them).
## Far above the city (ORIGIN) with its own environment; the Voyage swaps
## the world over when you board or descend. A low hum is synthesised here.

const ORIGIN := Vector3(0.0, 3000.0, 0.0)
const R := 14.0           ## room radius
const WALL_H := 10.0
const WINDOW_HALF := 0.95 ## half the window's arc (rad), centred on -Z
const TABLE := Vector3(0.0, 0.0, 0.0)
const PAD := Vector3(0.0, 0.0, 9.0)
const SPAWN := Vector3(0.0, 0.1, 6.0)
const SUN := Vector3(0.8, 0.3, 0.45)
const TANKS := [0.9, 1.5, 2.1, -0.9, -1.5, -2.1]  ## tank angles (rad from +Z)
const TANK_R := 11.6
const TEAL := Color(0.3, 1.0, 0.85)
const VIOLET := Color(0.62, 0.4, 1.0)
const CRIMSON := Color(1.0, 0.25, 0.3)
## Half the arc (rad) of the wall left open at +Z for the decks' corridor.
const DOOR_HALF := 0.1

var env: Environment
var pad_beam: Beam
var specimens: Array[Ragdoll] = []
var specimens_node: ShipSpecimens
var nuke_pad: NukePad
var decks: ShipDecks
var _hull: ShaderMaterial
var _holo: ShaderMaterial
var _eye: Node3D
var _eye_core: MeshInstance3D
var _eye_mat: StandardMaterial3D
var _eye_light: OmniLight3D
var _rings: Array[MeshInstance3D] = []
var _city_holo: MultiMeshInstance3D
var _body: StaticBody3D
var _hum: AudioStreamPlayer3D
var _t := 0.0
## Little drones that tend the bridge: [node, from, to, t, dur, scan_t, beam].
var _drones: Array = []
var _readouts: Array[Label3D] = []
var _read_t := 0.0


func _ready() -> void:
	add_to_group("mothership")
	position = ORIGIN
	_hull = ShaderMaterial.new()
	_hull.shader = preload("res://shaders/ship_hull.gdshader")
	_hull.set_shader_parameter("centre", ORIGIN)
	_hull.set_shader_parameter("radius", R)
	_holo = ShaderMaterial.new()
	_holo.shader = preload("res://shaders/hologram.gdshader")
	_holo.set_shader_parameter("colour", TEAL)
	_body = StaticBody3D.new()
	_body.name = "Hull"
	add_child(_body)
	_floor()
	_walls()
	_dome()
	_table()
	_eye_build()
	_pad()
	_tanks()
	specimens_node = ShipSpecimens.new()
	specimens_node.name = "Specimens"
	add_child(specimens_node)
	var centres: Array[Vector3] = []
	for a: float in TANKS:
		centres.append(Vector3(sin(a), 0, cos(a)) * TANK_R)
	specimens_node.build(centres)
	nuke_pad = NukePad.new()
	nuke_pad.name = "NukePad"
	add_child(nuke_pad)
	nuke_pad.armed.connect(func() -> void: NukeEnding.play(self))
	_keypad_stand()
	_lights()
	_planet()
	_environment()
	_hum_build()
	_drones_build()
	_readouts_build()
	var detail := ShipDetail.new()
	detail.name = "Detail"
	add_child(detail)
	decks = ShipDecks.new()
	decks.name = "Decks"
	add_child(decks)


## World position of a point given in ship space.
func at(local: Vector3) -> Vector3:
	return ORIGIN + local


func spawn_transform() -> Transform3D:
	# Facing the table, the Eye and the window beyond.
	return Transform3D(Basis(), at(SPAWN))


func near_table(p: Vector3) -> bool:
	var d := p - at(TABLE)
	return Vector2(d.x, d.z).length() < 3.4 and absf(d.y) < 3.0


## The nuke's tank (the last of TANKS) and its keypad stand, toward the room.
func nuke_at() -> Vector3:
	var a: float = TANKS[TANKS.size() - 1]
	return at(Vector3(sin(a), 0, cos(a)) * (TANK_R - 1.9))


func near_nuke(p: Vector3) -> bool:
	var d := p - nuke_at()
	return Vector2(d.x, d.z).length() < 1.6 and absf(d.y) < 3.0


## Which exhibit's tank you're standing at ("" if none).
func exhibit_near(p: Vector3) -> String:
	for i in TANKS.size():
		var a: float = TANKS[i]
		var d := p - at(Vector3(sin(a), 0, cos(a)) * (TANK_R - 1.9))
		if Vector2(d.x, d.z).length() < 1.8 and absf(d.y) < 3.0:
			return ShipSpecimens.EXHIBITS[i] if i < ShipSpecimens.EXHIBITS.size() else ""
	return ""


## A waist-high console in front of the nuke's tank with an amber keypad.
func _keypad_stand() -> void:
	var stand := BoxMesh.new()
	stand.size = Vector3(0.6, 1.05, 0.4)
	var c := nuke_at() - ORIGIN
	var a: float = TANKS[TANKS.size() - 1]
	var face := Basis(Vector3.UP, a)
	_mesh(stand, Transform3D(face, c + Vector3(0, 0.52, 0)), _hull)
	var pad := BoxMesh.new()
	pad.size = Vector3(0.42, 0.3, 0.04)
	var amber := StandardMaterial3D.new()
	amber.albedo_color = Color(0.25, 0.18, 0.05)
	amber.emission_enabled = true
	amber.emission = Color(1.0, 0.75, 0.2)
	amber.emission_energy_multiplier = 1.2
	_mesh(pad, Transform3D(face * Basis(Vector3.RIGHT, -0.6), c + Vector3(0, 1.08, 0) - face.z * 0.12), amber, false)
	_box_shape(Vector3(0.6, 1.05, 0.4), Transform3D(face, c + Vector3(0, 0.52, 0)))


func on_pad(p: Vector3) -> bool:
	var d := p - at(PAD)
	return Vector2(d.x, d.z).length() < 1.9 and absf(d.y) < 3.0


## The pad's beam shows whether an assignment waits (crimson) or not (teal).
func set_pad_armed(armed: bool) -> void:
	if pad_beam:
		pad_beam.set_colour(CRIMSON if armed else TEAL)
		pad_beam.target = 1.0 if armed else 0.45


func _mesh(m: Mesh, xf: Transform3D, mat: Material, shadow := true) -> MeshInstance3D:
	var mi := MeshInstance3D.new()
	mi.mesh = m
	mi.transform = xf
	mi.material_override = mat
	if not shadow:
		mi.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
	add_child(mi)
	return mi


func _box_shape(size: Vector3, xf: Transform3D) -> void:
	var cs := CollisionShape3D.new()
	var b := BoxShape3D.new()
	b.size = size
	cs.shape = b
	cs.transform = xf
	_body.add_child(cs)


func _emissive(c: Color, k: float) -> StandardMaterial3D:
	var m := StandardMaterial3D.new()
	m.albedo_color = c * 0.3
	m.emission_enabled = true
	m.emission = c
	m.emission_energy_multiplier = k
	return m


func _floor() -> void:
	var cyl := CylinderMesh.new()
	cyl.top_radius = R + 0.6
	cyl.bottom_radius = R + 0.6
	cyl.height = 0.5
	cyl.radial_segments = 64
	_mesh(cyl, Transform3D(Basis(), Vector3(0, -0.25, 0)), _hull)
	var cs := CollisionShape3D.new()
	var shape := CylinderShape3D.new()
	shape.radius = R + 0.6
	shape.height = 0.5
	cs.shape = shape
	cs.position.y = -0.25
	_body.add_child(cs)
	# Glowing rings in the floor around the table.
	for r: float in [3.6, 8.0, 12.6]:
		var tor := TorusMesh.new()
		tor.inner_radius = r - 0.06
		tor.outer_radius = r + 0.06
		tor.rings = 96
		var mi := _mesh(tor, Transform3D(Basis().scaled(Vector3(1, 0.15, 1)), Vector3(0, 0.0, 0)), _emissive(TEAL, 1.6), false)
		mi.name = "FloorRing"
	# The ceiling, as a collider (charged leaps don't leave the room).
	_box_shape(Vector3(R * 2.2, 0.5, R * 2.2), Transform3D(Basis(), Vector3(0, WALL_H + 0.6, 0)))


## Panels and ribs round the wall, with the window arc glazed and a console
## bank under it. MultiMeshes: one draw for each kind.
func _walls() -> void:
	var n := 36
	var step := TAU / n
	var panel := BoxMesh.new()
	panel.size = Vector3(2 * PI * R / n + 0.08, WALL_H, 0.6)
	var rib := CylinderMesh.new()
	rib.top_radius = 0.16
	rib.bottom_radius = 0.24
	rib.height = WALL_H + 1.2
	rib.radial_segments = 8
	var glass := BoxMesh.new()
	glass.size = Vector3(2 * PI * R / n + 0.02, WALL_H - 2.4, 0.06)
	var sill := BoxMesh.new()
	sill.size = Vector3(2 * PI * R / n + 0.1, 1.15, 1.2)
	var panels: Array[Transform3D] = []
	var ribs: Array[Transform3D] = []
	var panes: Array[Transform3D] = []
	var sills: Array[Transform3D] = []
	var screens: Array[Transform3D] = []
	for i in n:
		var a := (i + 0.5) * step
		var face := Basis(Vector3.UP, a)  # local -Z points... toward the centre after the flip below
		var out := Vector3(sin(a), 0, cos(a))
		var window := absf(wrapf(a - PI, -PI, PI)) < WINDOW_HALF
		var lean := Basis(Vector3.RIGHT, deg_to_rad(-6.0))
		var ra := i * step
		var rout := Vector3(sin(ra), 0, cos(ra))
		if absf(wrapf(ra, -PI, PI)) > 0.01:
			ribs.append(Transform3D(Basis(Vector3.UP, ra) * Basis(Vector3.RIGHT, deg_to_rad(-6.0)), rout * (R - 0.05) + Vector3.UP * (WALL_H * 0.5)))
		if absf(wrapf(a, -PI, PI)) < DOOR_HALF:
			continue  # the door to the decks (ShipDecks), behind the pad
		if window:
			var pb := face * lean
			panes.append(Transform3D(pb, out * (R + 0.1) + Vector3.UP * (1.2 + (WALL_H - 2.4) * 0.5)))
			sills.append(Transform3D(face, out * (R - 0.35) + Vector3.UP * 0.575))
			# A screen on the console, angled up at whoever stands there.
			screens.append(Transform3D(face * Basis(Vector3.RIGHT, deg_to_rad(-55.0)), out * (R - 0.75) + Vector3.UP * 1.18))
			_box_shape(Vector3(panel.size.x, WALL_H, 0.3), Transform3D(face, out * (R + 0.15) + Vector3.UP * WALL_H * 0.5))
		else:
			var pb2 := face * lean
			panels.append(Transform3D(pb2, out * (R + 0.3) + Vector3.UP * WALL_H * 0.5))
			_box_shape(Vector3(panel.size.x, WALL_H, 0.6), Transform3D(face, out * (R + 0.3) + Vector3.UP * WALL_H * 0.5))
	_multi(panel, panels, _hull)
	_multi(rib, ribs, _hull)
	var gm := StandardMaterial3D.new()
	gm.transparency = BaseMaterial3D.TRANSPARENCY_ALPHA
	gm.albedo_color = Color(0.5, 0.75, 0.9, 0.06)
	gm.metallic = 0.4
	gm.roughness = 0.02
	gm.cull_mode = BaseMaterial3D.CULL_DISABLED
	var g := _multi(glass, panes, gm)
	g.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
	_multi(sill, sills, _hull)
	var scr := PlaneMesh.new()  # full 0..1 UVs for the glyph screens (a box splits them)
	scr.size = Vector2(1.6, 0.6)
	var sm := _multi(scr, screens, ShipDetail.screen_material(TEAL))
	sm.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
	# A glowing band along the top of the wall.
	var band := TorusMesh.new()
	band.inner_radius = R - 0.5
	band.outer_radius = R - 0.25
	band.rings = 96
	_mesh(band, Transform3D(Basis().scaled(Vector3(1, 0.4, 1)), Vector3(0, WALL_H - 0.2, 0)), _emissive(VIOLET, 2.0), false)


func _multi(m: Mesh, xfs: Array[Transform3D], mat: Material) -> MultiMeshInstance3D:
	var mm := MultiMesh.new()
	mm.transform_format = MultiMesh.TRANSFORM_3D
	mm.mesh = m
	mm.instance_count = xfs.size()
	for i in xfs.size():
		mm.set_instance_transform(i, xfs[i])
	var mmi := MultiMeshInstance3D.new()
	mmi.multimesh = mm
	mmi.material_override = mat
	add_child(mmi)
	return mmi


func _dome() -> void:
	var s := SphereMesh.new()
	s.radius = R + 0.6
	s.height = (R + 0.6) * 0.7
	s.is_hemisphere = true
	s.radial_segments = 64
	s.rings = 16
	_mesh(s, Transform3D(Basis().scaled(Vector3(1, 0.55, 1)), Vector3(0, WALL_H, 0)), _hull)
	# The Eye hangs from a spine in the dome's centre.
	var spine := CylinderMesh.new()
	spine.top_radius = 0.5
	spine.bottom_radius = 0.18
	spine.height = 3.0
	_mesh(spine, Transform3D(Basis(), Vector3(0, WALL_H + 1.0, 0)), _hull)


## The holo-table: a pedestal with a hologram of the city turning on it.
func _table() -> void:
	var ped := CylinderMesh.new()
	ped.top_radius = 2.1
	ped.bottom_radius = 1.4
	ped.height = 1.0
	ped.radial_segments = 32
	_mesh(ped, Transform3D(Basis(), TABLE + Vector3(0, 0.5, 0)), _hull)
	var cs := CollisionShape3D.new()
	var shape := CylinderShape3D.new()
	shape.radius = 2.1
	shape.height = 1.05
	cs.shape = shape
	cs.position = TABLE + Vector3(0, 0.52, 0)
	_body.add_child(cs)
	var top := CylinderMesh.new()
	top.top_radius = 1.95
	top.bottom_radius = 1.95
	top.height = 0.04
	top.radial_segments = 48
	_mesh(top, Transform3D(Basis(), TABLE + Vector3(0, 1.02, 0)), _emissive(TEAL, 0.7), false)
	# The city: blocks of towers from the real generator's look (random
	# heights in a grid with streets), as one additive MultiMesh.
	var rng := RandomNumberGenerator.new()
	rng.seed = 7
	var box := BoxMesh.new()
	box.size = Vector3.ONE
	var xfs: Array[Transform3D] = []
	for gx in range(-6, 7):
		for gz in range(-6, 7):
			if gx % 3 == 0 or gz % 3 == 0:
				continue  # streets
			var p := Vector2(gx, gz) * 0.24
			if p.length() > 1.6:
				continue
			var h := rng.randf_range(0.05, 0.25) * (1.6 - p.length()) * 1.6 + 0.04
			if rng.randf() < 0.1:
				h *= 2.2
			xfs.append(Transform3D(Basis().scaled(Vector3(0.18, h, 0.18)), Vector3(p.x, h * 0.5, p.y)))
	_city_holo = MultiMeshInstance3D.new()
	var mm := MultiMesh.new()
	mm.transform_format = MultiMesh.TRANSFORM_3D
	mm.mesh = box
	mm.instance_count = xfs.size()
	for i in xfs.size():
		mm.set_instance_transform(i, xfs[i])
	_city_holo.multimesh = mm
	_city_holo.material_override = _holo
	_city_holo.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
	_city_holo.position = TABLE + Vector3(0, 1.08, 0)
	add_child(_city_holo)


## The Eye: the handler's presence. A white-violet core inside three rings
## that turn on their own axes; it brightens and swells as it speaks.
func _eye_build() -> void:
	_eye = Node3D.new()
	_eye.name = "Eye"
	_eye.position = Vector3(0, 6.2, 0)
	add_child(_eye)
	var core := SphereMesh.new()
	core.radius = 0.5
	core.height = 1.0
	_eye_mat = _emissive(Color(0.85, 0.75, 1.0), 4.0)
	_eye_core = MeshInstance3D.new()
	_eye_core.mesh = core
	_eye_core.material_override = _eye_mat
	_eye_core.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
	_eye.add_child(_eye_core)
	var halo := SphereMesh.new()
	halo.radius = 0.9
	halo.height = 1.8
	var hm := ShaderMaterial.new()
	hm.shader = _holo.shader
	hm.set_shader_parameter("colour", VIOLET)
	hm.set_shader_parameter("scan", 30.0)
	var h := MeshInstance3D.new()
	h.mesh = halo
	h.material_override = hm
	_eye.add_child(h)
	var ring_mat := _hull.duplicate() as ShaderMaterial
	ring_mat.set_shader_parameter("glow", VIOLET)
	ring_mat.set_shader_parameter("seam_share", 0.3)
	ring_mat.set_shader_parameter("plate", 0.5)
	for r: float in [1.25, 1.65, 2.1]:
		var t := TorusMesh.new()
		t.inner_radius = r - 0.07
		t.outer_radius = r + 0.07
		t.rings = 64
		t.ring_segments = 8
		var mi := MeshInstance3D.new()
		mi.mesh = t
		mi.material_override = ring_mat
		_eye.add_child(mi)
		_rings.append(mi)
		# A bright inner edge on each ring.
		var e := TorusMesh.new()
		e.inner_radius = r - 0.085
		e.outer_radius = r - 0.06
		e.rings = 64
		e.ring_segments = 4
		var em := MeshInstance3D.new()
		em.mesh = e
		em.material_override = _emissive(VIOLET, 3.0)
		em.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
		mi.add_child(em)
	_eye_light = OmniLight3D.new()
	_eye_light.light_color = VIOLET
	_eye_light.omni_range = 16.0
	_eye_light.light_energy = 1.2
	_eye.add_child(_eye_light)


func _pad() -> void:
	var disc := CylinderMesh.new()
	disc.top_radius = 1.7
	disc.bottom_radius = 1.9
	disc.height = 0.12
	disc.radial_segments = 48
	_mesh(disc, Transform3D(Basis(), PAD + Vector3(0, 0.06, 0)), _hull)
	var ring := TorusMesh.new()
	ring.inner_radius = 1.5
	ring.outer_radius = 1.65
	ring.rings = 64
	_mesh(ring, Transform3D(Basis().scaled(Vector3(1, 0.3, 1)), PAD + Vector3(0, 0.13, 0)), _emissive(TEAL, 3.0), false)
	pad_beam = Beam.new()
	pad_beam.name = "PadBeam"
	pad_beam.position = PAD + Vector3(0, 0.12, 0)
	add_child(pad_beam)
	pad_beam.setup(WALL_H + 2.0, 1.45, TEAL, -1.0)
	pad_beam.target = 0.45


## Specimen tanks: glass, a green fluid glow, a base and a cap; a ring of
## box colliders keeps you out (and them in).
func _tanks() -> void:
	var fluid := ShaderMaterial.new()
	fluid.shader = _holo.shader
	fluid.set_shader_parameter("colour", Color(0.25, 0.9, 0.35))
	fluid.set_shader_parameter("strength", 0.16)
	fluid.set_shader_parameter("scan", 6.0)
	var cap := CylinderMesh.new()
	cap.top_radius = 0.95
	cap.bottom_radius = 1.05
	cap.height = 0.45
	var tube := CylinderMesh.new()
	tube.top_radius = 0.82
	tube.bottom_radius = 0.82
	tube.height = 3.1
	tube.cap_top = false
	tube.cap_bottom = false
	tube.radial_segments = 32
	for a: float in TANKS:
		var c := Vector3(sin(a), 0, cos(a)) * TANK_R
		_mesh(cap, Transform3D(Basis(), c + Vector3(0, 0.22, 0)), _hull)
		_mesh(cap, Transform3D(Basis(Vector3.RIGHT, PI), c + Vector3(0, 3.78, 0)), _hull)
		var mi := _mesh(tube, Transform3D(Basis(), c + Vector3(0, 2.0, 0)), fluid, false)
		mi.name = "Tank"
		var l := OmniLight3D.new()
		l.light_color = Color(0.3, 1.0, 0.4)
		l.omni_range = 3.2
		l.light_energy = 0.8
		l.position = c + Vector3(0, 0.6, 0)
		add_child(l)
		for k in 10:
			var ka := TAU * k / 10.0
			var off := Vector3(cos(ka), 0, sin(ka)) * 0.9
			_box_shape(Vector3(0.6, 3.6, 0.12), Transform3D(Basis(Vector3.UP, -ka + PI * 0.5), c + off + Vector3(0, 2.0, 0)))
		_box_shape(Vector3(1.9, 0.45, 1.9), Transform3D(Basis(), c + Vector3(0, 0.22, 0)))
		_box_shape(Vector3(1.9, 0.45, 1.9), Transform3D(Basis(), c + Vector3(0, 3.78, 0)))


## Put the abducted in the tanks (the profile's "specimens", newest first).
## A body floats: no strength, almost no gravity, heavy damping.
func fill_tanks(list: Array) -> void:
	for s: Variant in specimens:  # untyped: Clear may have freed them
		if is_instance_valid(s):
			(s as Node).queue_free()
	specimens.clear()
	# Tank 0 holds your latest abductee; the rest are the exhibits (ShipSpecimens).
	for i in mini(list.size(), 1):
		var d: Dictionary = list[i]
		var a: float = TANKS[i]
		var c := at(Vector3(sin(a), 0, cos(a)) * TANK_R)
		var variant := str(d.get("variant", Ragdoll.CIVILIANS[0]))
		if not Ragdoll.CIVILIANS.has(variant):
			continue
		var xf := Transform3D(Basis(Vector3.UP, a + PI), c + Vector3(0, 0.62, 0))
		var r := Ragdoll.spawn(self, variant, xf, {"role": "specimen", "look_seed": int(d.get("look", 0))})
		r.go_physical()
		r.knock_out(1.0e9)
		for b: RigidBody3D in r.bodies.values():
			b.gravity_scale = 0.04
			b.linear_damp = 2.5
			b.angular_damp = 3.0
		specimens.append(r)


func _lights() -> void:
	for i in 6:
		var a := TAU * (i + 0.5) / 6.0
		var l := OmniLight3D.new()
		l.light_color = VIOLET if i % 2 == 0 else TEAL
		l.omni_range = 11.0
		l.light_energy = 1.4
		l.position = Vector3(sin(a), 0, cos(a)) * (R - 2.5) + Vector3(0, 7.0, 0)
		add_child(l)
	# Light down onto the table from the Eye, the one shadow caster.
	var spot := SpotLight3D.new()
	spot.light_color = Color(0.8, 0.85, 1.0)
	spot.spot_range = 12.0
	spot.spot_angle = 40.0
	spot.light_energy = 2.0
	spot.shadow_enabled = true
	spot.light_volumetric_fog_energy = 2.5
	spot.transform = Transform3D(Basis(Vector3.RIGHT, -PI * 0.5), Vector3(0, 9.2, 0))
	add_child(spot)
	# Earthshine through the window: cold blue on everything facing it.
	var earth := DirectionalLight3D.new()
	earth.light_color = Color(0.45, 0.6, 1.0)
	earth.light_energy = 0.35
	earth.light_volumetric_fog_energy = 4.0
	earth.rotation = Vector3(deg_to_rad(25.0), 0.0, 0.0)  # from -Z, low
	earth.sky_mode = DirectionalLight3D.SKY_MODE_LIGHT_ONLY
	earth.name = "Earthshine"
	add_child(earth)


func _planet() -> void:
	var s := SphereMesh.new()
	s.radius = 1400.0
	s.height = 2800.0
	s.radial_segments = 128
	s.rings = 64
	var pm := ShaderMaterial.new()
	pm.shader = preload("res://shaders/planet.gdshader")
	pm.set_shader_parameter("sun_dir", SUN)
	var p := _mesh(s, Transform3D(Basis(Vector3.UP, 0.6), Vector3(0, -1000.0, -2150.0)), pm, false)
	p.name = "Planet"
	var a := SphereMesh.new()
	a.radius = 1460.0
	a.height = 2920.0
	a.radial_segments = 96
	a.rings = 48
	var am := ShaderMaterial.new()
	am.shader = preload("res://shaders/atmosphere.gdshader")
	am.set_shader_parameter("sun_dir", SUN)
	_mesh(a, Transform3D(Basis(), Vector3(0, -1000.0, -2150.0)), am, false)


func _environment() -> void:
	env = Environment.new()
	var sky := Sky.new()
	var sm := ShaderMaterial.new()
	sm.shader = preload("res://shaders/space_sky.gdshader")
	sm.set_shader_parameter("sun_dir", SUN)
	sky.sky_material = sm
	env.background_mode = Environment.BG_SKY
	env.sky = sky
	env.ambient_light_source = Environment.AMBIENT_SOURCE_COLOR
	env.ambient_light_color = Color(0.2, 0.19, 0.3)
	env.ambient_light_energy = 1.0
	env.reflected_light_source = Environment.REFLECTION_SOURCE_SKY
	env.tonemap_mode = Environment.TONE_MAPPER_AGX
	env.glow_enabled = true
	env.glow_intensity = 0.9
	env.glow_bloom = 0.08
	env.glow_hdr_threshold = 0.9
	env.ssao_enabled = OS.get_environment("INF_FAST_RENDER") == ""
	env.fog_enabled = false
	# Haze in the air: light from the window and the Eye falls in shafts.
	if Tuning.number("render.ship_haze", 1.0) > 0.5:
		env.volumetric_fog_enabled = true
		env.volumetric_fog_density = 0.018
		env.volumetric_fog_albedo = Color(0.55, 0.6, 0.8)
		env.volumetric_fog_emission = Color(0.04, 0.03, 0.07)
		env.volumetric_fog_anisotropy = 0.5
		env.volumetric_fog_length = 40.0


## A low hum for the bridge (Synth).
func _hum_build() -> void:
	_hum = AudioStreamPlayer3D.new()
	_hum.stream = Synth.hum()
	_hum.unit_size = 12.0
	_hum.volume_db = -14.0
	_hum.position = Vector3(0, 3.0, 0)
	_hum.bus = "Sfx" if AudioServer.get_bus_index("Sfx") != -1 else "Master"
	add_child(_hum)


## Places a drone visits: consoles under the window, the tanks, the table,
## up near the Eye.
func _stops() -> Array[Vector3]:
	var out: Array[Vector3] = []
	for a: float in TANKS:
		out.append(Vector3(sin(a), 0, cos(a)) * (TANK_R - 1.6) + Vector3(0, 2.2, 0))
	for k in 5:
		var a := PI + (k - 2) * 0.35
		out.append(Vector3(sin(a), 0, cos(a)) * (R - 1.8) + Vector3(0, 1.8, 0))
	out.append(TABLE + Vector3(1.6, 2.4, 0.6))
	out.append(TABLE + Vector3(-1.4, 2.6, -1.0))
	out.append(Vector3(2.0, 7.5, -1.0))
	return out


func _drones_build() -> void:
	var rng := RandomNumberGenerator.new()
	rng.seed = 31
	var stops := _stops()
	var shell := _hull.duplicate() as ShaderMaterial
	shell.set_shader_parameter("plate", 0.18)
	shell.set_shader_parameter("seam_share", 0.5)
	for i in 5:
		var d := Node3D.new()
		d.name = "Drone%d" % i
		add_child(d)
		var body := SphereMesh.new()
		body.radius = 0.22
		body.height = 0.36
		var mi := MeshInstance3D.new()
		mi.mesh = body
		mi.material_override = shell
		d.add_child(mi)
		var eye := SphereMesh.new()
		eye.radius = 0.07
		eye.height = 0.14
		var em := MeshInstance3D.new()
		em.mesh = eye
		em.material_override = _emissive(TEAL if i % 2 == 0 else VIOLET, 5.0)
		em.position = Vector3(0, -0.02, -0.2)
		em.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
		d.add_child(em)
		var ring := TorusMesh.new()
		ring.inner_radius = 0.26
		ring.outer_radius = 0.3
		var rm := MeshInstance3D.new()
		rm.mesh = ring
		rm.material_override = _emissive(TEAL, 1.5)
		rm.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
		d.add_child(rm)
		var l := OmniLight3D.new()
		l.light_color = TEAL if i % 2 == 0 else VIOLET
		l.omni_range = 2.5
		l.light_energy = 0.6
		d.add_child(l)
		# A thin scanning beam, shown while it studies something.
		var beam := MeshInstance3D.new()
		var bc := CylinderMesh.new()
		bc.top_radius = 0.01
		bc.bottom_radius = 0.35
		bc.height = 1.4
		bc.cap_top = false
		bc.cap_bottom = false
		beam.mesh = bc
		beam.material_override = _holo
		beam.position = Vector3(0, -0.8, 0)
		beam.visible = false
		d.add_child(beam)
		var a: Vector3 = stops[rng.randi() % stops.size()]
		d.position = a
		_drones.append([d, a, stops[rng.randi() % stops.size()], 0.0, rng.randf_range(3.0, 6.0), 0.0, beam, rng])


func _drones_step(dt: float) -> void:
	var stops := _stops()
	for dr: Array in _drones:
		var d: Node3D = dr[0]
		var rng: RandomNumberGenerator = dr[7]
		if float(dr[5]) > 0.0:
			# Scanning: hover, the beam on, swaying a little.
			dr[5] = float(dr[5]) - dt
			(dr[6] as Node3D).visible = true
			(dr[6] as Node3D).rotation.z = sin(_t * 2.0) * 0.3
			d.position.y += sin(_t * 3.0 + d.position.x) * 0.002
			if float(dr[5]) <= 0.0:
				(dr[6] as Node3D).visible = false
				dr[1] = d.position
				dr[2] = stops[rng.randi() % stops.size()]
				dr[3] = 0.0
				dr[4] = rng.randf_range(3.0, 6.5)
			continue
		dr[3] = float(dr[3]) + dt
		var k := smoothstep(0.0, 1.0, clampf(float(dr[3]) / float(dr[4]), 0.0, 1.0))
		var from: Vector3 = dr[1]
		var to: Vector3 = dr[2]
		# An arc over the room, not a straight line through the table.
		var p := from.lerp(to, k) + Vector3.UP * sin(k * PI) * 1.2
		var heading := (to - from)
		if heading.length() > 0.1:
			d.rotation.y = lerp_angle(d.rotation.y, atan2(-heading.x, -heading.z), 1.0 - exp(-dt * 3.0))
		d.position = p + Vector3.UP * sin(_t * 2.3 + float(dr[4])) * 0.05
		if k >= 1.0:
			dr[5] = rng.randf_range(2.0, 4.5)


## The table's readouts: a ring of floating lines turning over the hologram.
func _readouts_build() -> void:
	for i in 3:
		var l := Label3D.new()
		l.font_size = 40
		l.pixel_size = 0.0065
		l.modulate = Color(TEAL * 1.4, 1.0)
		l.outline_size = 0
		l.shaded = false
		l.double_sided = true
		l.no_depth_test = false
		var a := TAU * i / 3.0
		l.position = TABLE + Vector3(sin(a) * 2.25, 2.0, cos(a) * 2.25)
		l.rotation.y = a
		add_child(l)
		_readouts.append(l)


## The terminal's pane replaces the table's projection (the city and the
## floating readouts) while it is open.
func show_readouts(on: bool) -> void:
	for l in _readouts:
		l.visible = on
	if _city_holo:
		_city_holo.visible = on


func _readouts_step(dt: float) -> void:
	_read_t -= dt
	for i in _readouts.size():
		var a := TAU * i / 3.0 + _t * 0.08
		_readouts[i].position = TABLE + Vector3(sin(a) * 2.25, 2.0 + sin(_t + i) * 0.05, cos(a) * 2.25)
		_readouts[i].rotation.y = a
	if _read_t > 0.0:
		return
	_read_t = 1.0
	var h := get_tree().get_first_node_in_group("handler") as Handler
	var v := Voyage.of(get_tree())
	var cs := get_tree().get_first_node_in_group("conscience") as Conscience
	var lines := [
		"HARVESTED  %d" % (h.harvested if h else 0),
		"SPARED  %d      SPECIMENS  %d" % [h.spared if h else 0, specimens.size()],
		"ESSENCE  %d      RESONANCE  %+.0f" % [v.essence if v else 0, cs.morality.value if cs else 0.0],
	]
	for i in _readouts.size():
		_readouts[i].text = lines[i]


## Hum on while you're aboard.
func set_active(on: bool) -> void:
	visible = on
	if decks:
		decks.set_active(on)
	if _hum:
		if on and not _hum.playing:
			_hum.play()
		elif not on:
			_hum.stop()


func _process(dt: float) -> void:
	if not visible:
		return
	_t += dt
	var h := get_tree().get_first_node_in_group("handler") as Handler
	var lvl := h.level() if h else 0.0
	_eye.position.y = 6.2 + sin(_t * 0.7) * 0.12
	var axes := [Vector3(1, 0.2, 0).normalized(), Vector3(0.1, 0, 1).normalized(), Vector3(0.6, 1, 0.3).normalized()]
	for i in _rings.size():
		_rings[i].rotate(axes[i], dt * (0.25 + 0.15 * i) * (1.0 + lvl * 2.5))
	var s := 1.0 + lvl * 0.35
	_eye_core.scale = _eye_core.scale.lerp(Vector3.ONE * s, 1.0 - exp(-dt * 18.0))
	_eye_mat.emission_energy_multiplier = 3.0 + lvl * 9.0 + sin(_t * 1.3) * 0.5
	_eye_light.light_energy = 1.0 + lvl * 3.0
	_city_holo.rotate_y(dt * 0.1)
	_drones_step(dt)
	_readouts_step(dt)


func _exit_tree() -> void:
	if _hum:
		_hum.stop()
