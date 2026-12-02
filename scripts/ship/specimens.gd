class_name ShipSpecimens
extends Node3D
## The tanks' exhibits (owner, 2026-12-02: "test tubes: person, dog, unknown
## species, dolphin, octopus, and a nuke"): built in code from simple
## shapes with vertex colours (the pixel-art renderer suits them), floating
## and turning slowly in the fluid. Tank 0 keeps your latest abductee (a
## real body, Mothership.fill_tanks); the nuke has a keypad (NukePad).
## Each tank has a plaque (Label3D) in the harvesters' dry catalogue voice.

const EXHIBITS := ["person", "dog", "unknown", "dolphin", "octopus", "nuke"]
const PLAQUES := {
	"person": "SPECIMEN 001\nHOMO SAPIENS (LOCAL)\nCompliant. Mostly.",
	"dog": "SPECIMEN 002\nCANIS FAMILIARIS\nLoyal to anything that feeds it.\nNote: tail still wags.",
	"unknown": "SPECIMEN 003\nORIGIN UNKNOWN\nFound under a car park.\nDo not tap the glass.",
	"dolphin": "SPECIMEN 004\nTURSIOPS TRUNCATUS\nSmarter than the dominant species.\nRefused interview.",
	"octopus": "SPECIMEN 005\nOCTOPUS VULGARIS\nEscaped twice.\nThree hearts, all of them annoyed.",
	"nuke": "SPECIMEN 006\nTHERMONUCLEAR DEVICE (LOCAL)\nTheir finest work.\nArming code required.",
}

var _floaters: Array = []  # [node, base position, phase, spin]
var _t := 0.0


## Build the exhibits for tank centres `tanks` (ship space, floor level) in
## EXHIBITS order; index 0 (the person) is left to Mothership.fill_tanks.
func build(tanks: Array[Vector3]) -> void:
	for i in mini(tanks.size(), EXHIBITS.size()):
		var kind: String = EXHIBITS[i]
		var c: Vector3 = tanks[i]
		_plaque(kind, c)
		if kind == "person":
			continue
		var n := Node3D.new()
		n.name = "Exhibit_" + kind
		var mi := MeshInstance3D.new()
		mi.mesh = make(kind)
		mi.material_override = _material(kind)
		mi.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
		n.add_child(mi)
		add_child(n)
		var base := c + Vector3(0, 2.0, 0)
		n.position = base
		_floaters.append([n, base, float(i) * 1.7, 0.15 + 0.05 * i])


func _process(dt: float) -> void:
	_t += dt
	for f: Array in _floaters:
		var n := f[0] as Node3D
		if not is_instance_valid(n):
			continue
		var b: Vector3 = f[1]
		var ph: float = f[2]
		n.position = b + Vector3(0, sin(_t * 0.6 + ph) * 0.12, 0)
		n.rotation = Vector3(sin(_t * 0.4 + ph) * 0.08, _t * float(f[3]) + ph, cos(_t * 0.35 + ph) * 0.06)


func _plaque(kind: String, c: Vector3) -> void:
	var l := Label3D.new()
	l.text = PLAQUES[kind]
	l.font_size = 22
	l.pixel_size = 0.0045
	l.modulate = Color(0.55, 1.0, 0.75) if kind != "nuke" else Color(1.0, 0.85, 0.3)
	l.outline_size = 6
	l.outline_modulate = Color(0, 0, 0, 0.8)
	l.billboard = BaseMaterial3D.BILLBOARD_FIXED_Y
	l.position = c * 0.9 + Vector3(0, 0.75, 0)   # in front of the tank, toward the room
	add_child(l)


static func _material(kind: String) -> Material:
	if kind == "unknown":
		var m := StandardMaterial3D.new()
		m.vertex_color_use_as_albedo = true
		m.transparency = BaseMaterial3D.TRANSPARENCY_ALPHA
		m.emission_enabled = true
		m.emission = Color(0.55, 0.2, 0.9)
		m.emission_energy_multiplier = 0.6
		m.roughness = 0.2
		return m
	if kind == "octopus":
		# Tentacles curl in the vertex shader (below the mantle, by height).
		var sm := ShaderMaterial.new()
		var sh := Shader.new()
		sh.code = """shader_type spatial;
void vertex() {
	float below = clamp(-VERTEX.y / 0.9, 0.0, 1.0);
	float a = atan(VERTEX.z, VERTEX.x);
	VERTEX.x += sin(TIME * 1.3 + a * 2.0 + VERTEX.y * 5.0) * 0.14 * below * below;
	VERTEX.z += cos(TIME * 1.1 + a * 2.0 + VERTEX.y * 4.0) * 0.14 * below * below;
}
void fragment() { ALBEDO = COLOR.rgb; ROUGHNESS = 0.55; }"""
		sm.shader = sh
		return sm
	var m2 := StandardMaterial3D.new()
	m2.vertex_color_use_as_albedo = true
	m2.roughness = 0.6 if kind != "nuke" else 0.45
	m2.metallic = 0.0 if kind != "nuke" else 0.35
	return m2


# ---- shapes ------------------------------------------------------------------

## An ellipsoid (low poly) with per-vertex colour from `col` (or `col_fn`
## given the unit normal, for bellies and spots), under transform `xf`.
static func _ell(st: SurfaceTool, xf: Transform3D, r: Vector3, col: Color, seg := 10, rings := 7, col_fn := Callable()) -> void:
	var pts: Array = []
	for i in rings + 1:
		var v := PI * i / rings
		var row: Array = []
		for j in seg + 1:
			var u := TAU * j / seg
			var n := Vector3(sin(v) * cos(u), cos(v), sin(v) * sin(u))
			row.append(n)
		pts.append(row)
	for i in rings:
		for j in seg:
			var quad := [pts[i][j], pts[i + 1][j], pts[i + 1][j + 1], pts[i][j + 1]]
			for tri: Array in [[0, 1, 2], [0, 2, 3]]:
				for k: int in tri:
					var n: Vector3 = quad[k]
					var c := col_fn.call(n) as Color if col_fn.is_valid() else col
					st.set_color(c)
					st.set_normal((xf.basis * (n / r)).normalized())
					st.add_vertex(xf * (n * r))


static func _box(st: SurfaceTool, xf: Transform3D, size: Vector3, col: Color) -> void:
	var h := size * 0.5
	var faces := [
		[Vector3.RIGHT, Vector3.UP, Vector3.BACK], [Vector3.LEFT, Vector3.UP, Vector3.FORWARD],
		[Vector3.UP, Vector3.BACK, Vector3.RIGHT], [Vector3.DOWN, Vector3.FORWARD, Vector3.RIGHT],
		[Vector3.BACK, Vector3.UP, Vector3.LEFT], [Vector3.FORWARD, Vector3.UP, Vector3.RIGHT]]
	for f: Array in faces:
		var n: Vector3 = f[0]
		var a: Vector3 = f[1]
		var b: Vector3 = f[2]
		var c := n * h.abs()
		var ea := a * h.abs()
		var eb := b * h.abs()
		var q := [c - ea - eb, c + ea - eb, c + ea + eb, c - ea + eb]
		for tri: Array in [[0, 1, 2], [0, 2, 3]]:
			for k: int in tri:
				st.set_color(col)
				st.set_normal((xf.basis * n).normalized())
				st.add_vertex(xf * (q[k] as Vector3))


static func _tri(st: SurfaceTool, a: Vector3, b: Vector3, c: Vector3, col: Color) -> void:
	var n := (b - a).cross(c - a).normalized()
	for p in [a, b, c, a, c, b]:
		st.set_color(col)
		st.set_normal(n)
		st.add_vertex(p)


static func make(kind: String) -> ArrayMesh:
	var st := SurfaceTool.new()
	st.begin(Mesh.PRIMITIVE_TRIANGLES)
	match kind:
		"dog": _dog(st)
		"dolphin": _dolphin(st)
		"octopus": _octopus(st)
		"unknown": _unknown(st)
		"nuke": _nuke(st)
	return st.commit()


static func _dog(st: SurfaceTool) -> void:
	var fur := Color(0.78, 0.55, 0.28)
	var dark := Color(0.5, 0.33, 0.17)
	var belly := func(n: Vector3) -> Color: return fur.lerp(Color(0.93, 0.82, 0.6), clampf(-n.y, 0.0, 1.0))
	_ell(st, Transform3D(Basis(), Vector3(0, 0, 0)), Vector3(0.2, 0.2, 0.42), fur, 10, 7, belly)            # body
	_ell(st, Transform3D(Basis(), Vector3(0, 0.05, 0.34)), Vector3(0.18, 0.2, 0.2), fur, 10, 7, belly)       # chest
	_ell(st, Transform3D(Basis(), Vector3(0, 0.26, 0.55)), Vector3(0.13, 0.13, 0.15), fur)                   # head
	_ell(st, Transform3D(Basis(), Vector3(0, 0.21, 0.7)), Vector3(0.07, 0.065, 0.1), fur.lerp(dark, 0.2))    # snout
	_ell(st, Transform3D(Basis(), Vector3(0, 0.23, 0.79)), Vector3(0.03, 0.025, 0.02), Color(0.08, 0.06, 0.06))  # nose
	for s: float in [-1.0, 1.0]:
		_ell(st, Transform3D(Basis(Vector3.BACK, 0.4 * s), Vector3(0.11 * s, 0.25, 0.54)), Vector3(0.04, 0.11, 0.07), dark)  # ears
		_box(st, Transform3D(Basis(), Vector3(0.05 * s, 0.3, 0.66)), Vector3(0.035, 0.008, 0.01), Color(0.1, 0.07, 0.06))           # shut eyes
		for z: float in [0.28, -0.26]:
			_ell(st, Transform3D(Basis(Vector3.RIGHT, 0.25), Vector3(0.11 * s, -0.26, z)), Vector3(0.055, 0.2, 0.06), fur)  # legs
			_ell(st, Transform3D(Basis(), Vector3(0.11 * s, -0.45, z + 0.04)), Vector3(0.06, 0.04, 0.08), dark)                       # paws
	_ell(st, Transform3D(Basis(Vector3.RIGHT, -0.7), Vector3(0, 0.12, -0.5)), Vector3(0.04, 0.04, 0.2), fur)               # tail
	_box(st, Transform3D(Basis(), Vector3(0, 0.12, 0.42)), Vector3(0.3, 0.05, 0.05), Color(0.75, 0.12, 0.12))                       # a red collar


static func _dolphin(st: SurfaceTool) -> void:
	# Upright in the tank, nose to the cap (the tube is 3 m tall, 1.6 m wide).
	var grey := Color(0.45, 0.52, 0.6)
	var belly := func(n: Vector3) -> Color: return grey.lerp(Color(0.85, 0.87, 0.88), clampf(n.z, 0.0, 1.0))
	var segs := [[-0.75, 0.13], [-0.5, 0.2], [-0.2, 0.27], [0.15, 0.29], [0.45, 0.24], [0.68, 0.16], [0.82, 0.08]]
	for s: Array in segs:
		_ell(st, Transform3D(Basis(), Vector3(0, s[0], 0)), Vector3(s[1], 0.2, s[1] * 0.95), grey, 12, 7, belly)
	_ell(st, Transform3D(Basis(), Vector3(0, 0.98, 0.02)), Vector3(0.05, 0.14, 0.05), grey.lerp(Color(0.8, 0.82, 0.84), 0.3))  # beak
	_tri(st, Vector3(0, 0.1, -0.26), Vector3(0, 0.45, -0.24), Vector3(0, 0.0, -0.52), grey.darkened(0.15))                     # dorsal fin
	for s2: float in [-1.0, 1.0]:
		_tri(st, Vector3(0.2 * s2, 0.45, 0.05), Vector3(0.24 * s2, 0.25, 0.08), Vector3(0.48 * s2, 0.18, -0.05), grey.darkened(0.1))  # flippers
		_tri(st, Vector3(0, -0.85, 0), Vector3(0.32 * s2, -1.05, -0.04), Vector3(0.05 * s2, -0.95, 0), grey.darkened(0.1))            # flukes
		_box(st, Transform3D(Basis(), Vector3(0.12 * s2, 0.78, 0.13)), Vector3(0.025, 0.025, 0.01), Color(0.06, 0.06, 0.08))        # eyes


static func _octopus(st: SurfaceTool) -> void:
	var skin := Color(0.82, 0.36, 0.25)
	var spotty := func(n: Vector3) -> Color:
		var s := absf(sin(n.x * 17.0) * sin(n.y * 13.0) * sin(n.z * 11.0))
		return skin.lerp(Color(0.6, 0.2, 0.15), 1.0 if s > 0.55 else 0.0)
	_ell(st, Transform3D(Basis(), Vector3(0, 0.35, 0)), Vector3(0.28, 0.4, 0.28), skin, 12, 8, spotty)     # mantle
	_ell(st, Transform3D(Basis(), Vector3(0, 0.02, 0)), Vector3(0.24, 0.14, 0.24), skin)                    # head
	for s: float in [-1.0, 1.0]:
		_ell(st, Transform3D(Basis(), Vector3(0.17 * s, 0.08, 0.15)), Vector3(0.05, 0.04, 0.04), Color(0.95, 0.85, 0.4))  # eyes
		_box(st, Transform3D(Basis(), Vector3(0.18 * s, 0.08, 0.19)), Vector3(0.05, 0.012, 0.01), Color(0.05, 0.05, 0.05))
	for k in 8:
		var a := TAU * k / 8.0
		var d := Vector3(cos(a), 0, sin(a))
		for j in 9:
			var t := float(j) / 8.0
			var p := d * (0.14 + t * 0.32) + Vector3(0, -0.08 - t * 0.85, 0)
			var r := lerpf(0.07, 0.022, t)
			_ell(st, Transform3D(Basis(), p), Vector3(r, 0.07, r), skin.lerp(Color(0.95, 0.72, 0.6), 0.3 if j % 2 == 0 else 0.0), 6, 4)


static func _unknown(st: SurfaceTool) -> void:
	# Something from under a car park: a translucent sack, three eyes on
	# stalks, a fringe of feelers. Alpha in the vertex colour.
	var body := Color(0.55, 0.85, 0.7, 0.75)
	_ell(st, Transform3D(Basis(), Vector3.ZERO), Vector3(0.32, 0.45, 0.3), body, 12, 8,
		func(n: Vector3) -> Color: return body.lerp(Color(0.3, 0.6, 0.55, 0.85), clampf(-n.y * 0.8 + 0.2, 0.0, 1.0)))
	_ell(st, Transform3D(Basis(), Vector3(0, -0.05, 0)), Vector3(0.14, 0.2, 0.13), Color(0.75, 0.25, 0.45, 0.9))   # an organ, visible
	for k in 3:
		var a := TAU * k / 3.0 + 0.4
		var d := Vector3(cos(a), 0, sin(a))
		for j in 4:
			_ell(st, Transform3D(Basis(), d * (0.12 + j * 0.05) + Vector3(0, 0.42 + j * 0.1, 0)), Vector3(0.03, 0.06, 0.03), body, 6, 4)
		_ell(st, Transform3D(Basis(), d * 0.3 + Vector3(0, 0.84, 0)), Vector3(0.07, 0.07, 0.07), Color(0.95, 0.95, 0.6, 1.0), 8, 5)
		_ell(st, Transform3D(Basis(), d * 0.36 + Vector3(0, 0.84, 0)), Vector3(0.03, 0.04, 0.03), Color(0.05, 0.0, 0.08, 1.0), 6, 4)
	for k2 in 14:
		var a2 := TAU * k2 / 14.0
		_ell(st, Transform3D(Basis(Vector3(cos(a2), 0, sin(a2)).cross(Vector3.UP).normalized(), 0.5), Vector3(cos(a2), 0, sin(a2)) * 0.25 + Vector3(0, -0.5, 0)),
			Vector3(0.02, 0.16, 0.02), Color(0.5, 0.8, 0.75, 0.8), 5, 3)


static func _nuke(st: SurfaceTool) -> void:
	# A Cold War bomb on its tail: drum body, rounded nose, box fins, a
	# yellow band with the trefoil, stencilled code plate.
	var olive := Color(0.32, 0.36, 0.22)
	var yellow := Color(0.92, 0.78, 0.15)
	_ell(st, Transform3D(Basis(), Vector3(0, 0.1, 0)), Vector3(0.3, 0.75, 0.3), olive, 14, 8)
	_ell(st, Transform3D(Basis(), Vector3(0, 0.62, 0)), Vector3(0.29, 0.38, 0.29), olive.lightened(0.05), 14, 6)   # nose
	_ell(st, Transform3D(Basis(), Vector3(0, 0.12, 0)), Vector3(0.305, 0.09, 0.305), yellow, 14, 3)                 # band
	for k in 3:
		var a := TAU * k / 3.0
		var d := Vector3(cos(a), 0, sin(a))
		_box(st, Transform3D(Basis(Vector3.UP, -a), d * 0.3 + Vector3(0, 0.12, 0)), Vector3(0.012, 0.1, 0.1), Color(0.05, 0.05, 0.05))  # trefoil blades
	for k2 in 4:
		var a2 := TAU * k2 / 4.0 + PI * 0.25
		var d2 := Vector3(cos(a2), 0, sin(a2))
		_box(st, Transform3D(Basis(Vector3.UP, -a2), d2 * 0.36 + Vector3(0, -0.72, 0)), Vector3(0.26, 0.32, 0.02), olive.darkened(0.2))  # fins
	_box(st, Transform3D(Basis(), Vector3(0, -0.82, 0)), Vector3(0.62, 0.03, 0.62), olive.darkened(0.3))               # tail ring
	_box(st, Transform3D(Basis(), Vector3(0, -0.25, 0.3)), Vector3(0.22, 0.12, 0.01), Color(0.85, 0.85, 0.8))           # code plate
	_box(st, Transform3D(Basis(), Vector3(0, -0.25, 0.305)), Vector3(0.16, 0.025, 0.005), Color(0.1, 0.1, 0.1))
