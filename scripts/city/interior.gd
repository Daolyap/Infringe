class_name Interior
extends Node3D
## Walk-in ground floors (owner, 2026-12-02: "detailed interiors to some
## buildings"). CityGen marks some shop units `inside` (pubs, takeaways,
## cafes, corner shops, bookies, launderettes, barbers, arcades: `CityGen.
## INSIDE`); their building's ground floor is hollowed behind the shopfront:
## the one box collider becomes the upper floors + what's left solid of the
## ground floor + walls with a door gap where the shopfront's door is drawn
## (BuildingTrim stores `door_x`). Inside, by category: floor, wallpaper with
## a dado, a lit ceiling, and the furniture (a bar with taps and a back
## shelf, takeaway counters with fryers and a lit menu, cafe tables, shop
## aisles and fridges, bookies' screens, washing machines, barber's chairs,
## arcade cabinets). ONE vertex-coloured mesh (StreetProps' material: alpha
## < 0.5 glows) and one warm light per room (only drawn near). A shopkeeper
## and a customer or two appear when you come close. Freed with its
## building (a CityBuilding swapping to its chunked version frees children).

const WALLS := {
	"bar": [Color(0.22, 0.06, 0.05), Color(0.14, 0.08, 0.04)],
	"takeaway": [Color(0.82, 0.82, 0.78), Color(0.55, 0.1, 0.08)],
	"cafe": [Color(0.7, 0.6, 0.45), Color(0.3, 0.2, 0.12)],
	"shop": [Color(0.78, 0.78, 0.74), Color(0.2, 0.3, 0.5)],
	"bookies": [Color(0.12, 0.3, 0.18), Color(0.08, 0.1, 0.08)],
	"launderette": [Color(0.65, 0.78, 0.85), Color(0.2, 0.35, 0.55)],
	"barber": [Color(0.85, 0.85, 0.82), Color(0.08, 0.08, 0.08)],
	"arcade": [Color(0.12, 0.05, 0.18), Color(0.05, 0.02, 0.08)],
}
const FLOORS := {
	"bar": [Color(0.2, 0.12, 0.07), Color(0.17, 0.1, 0.06)],
	"takeaway": [Color(0.75, 0.74, 0.7), Color(0.12, 0.12, 0.12)],
	"cafe": [Color(0.4, 0.28, 0.16), Color(0.35, 0.24, 0.14)],
	"shop": [Color(0.6, 0.6, 0.58), Color(0.55, 0.55, 0.53)],
	"bookies": [Color(0.12, 0.14, 0.2), Color(0.1, 0.12, 0.18)],
	"launderette": [Color(0.8, 0.8, 0.78), Color(0.25, 0.4, 0.6)],
	"barber": [Color(0.9, 0.9, 0.88), Color(0.08, 0.08, 0.08)],
	"arcade": [Color(0.1, 0.06, 0.2), Color(0.18, 0.05, 0.25)],
}
const WOOD := Color(0.3, 0.18, 0.09)
const STEEL := Color(0.55, 0.57, 0.6)
const G := BuildingTrim.STOREY

var building: CityBuilding
## One per room: {a, b (along t), f0, f1 (along f, f1 = front inside), cat, type, door (along t), staff spot, customers}
var rooms: Array = []
var _st: SurfaceTool
var _body: StaticBody3D
var _rng := RandomNumberGenerator.new()
var _staffed := false
var _people: Array = []  # WeakRef ragdolls
var _lights: Array[OmniLight3D] = []
var _check := 0.0
var _f := Vector3.ZERO
var _t := Vector3.ZERO
var _c := Vector3.ZERO  # building centre at ground


## Hollow the building's ground floor for each shop marked `inside`. Returns
## the Interior (null if it has none). `main_cs`: the building's box collider.
static func make(cb: CityBuilding, main_cs: CollisionShape3D, occluder: OccluderInstance3D) -> Interior:
	var shops: Array = cb.spec.get("shops", [])
	var inside: Array = []
	for sh: Dictionary in shops:
		if bool(sh.get("inside", false)) and sh.has("door_x"):
			inside.append(sh)
	if inside.is_empty() or not cb.spec.has("front") or cb.size.y < G * 1.9:
		return null
	var it := Interior.new()
	it.name = "Interior"
	it.building = cb
	cb.add_child(it)
	it._build(inside, main_cs, occluder)
	return it


func _build(inside: Array, main_cs: CollisionShape3D, occluder: OccluderInstance3D) -> void:
	_rng.seed = absi(hash(building.global_position))
	_f = building.spec["front"]
	_t = Vector3(-_f.z, 0, _f.x)
	_c = building.global_position
	var along_x := absf(_f.z) > 0.5
	var half_d := (building.size.z if along_x else building.size.x) * 0.5
	var half_l := (building.size.x if along_x else building.size.z) * 0.5
	var depth := minf(half_d * 2.0 - 1.2, 8.5)
	for sh: Dictionary in inside:
		var off: float = sh["off"]
		var w: float = sh["w"]
		rooms.append({"a": off - w * 0.5 + 0.15, "b": off + w * 0.5 - 0.15, "f0": half_d - depth, "f1": half_d - 0.2,
			"cat": str(CityGen.INSIDE.get(str(sh["type"]), "shop")), "type": str(sh["type"]), "door": float(sh["door_x"]),
			"name": str(sh.get("name", ""))})
	# Colliders: the floors above, the ground floor behind the rooms, the
	# solid spans between them, the front walls with their door gaps.
	_body = building  # the shapes belong to the building's own static body
	if is_instance_valid(main_cs):
		main_cs.queue_free()
	var h := building.size.y
	_box_shape(Vector3(0, G + (h - G) * 0.5, 0), Vector3(half_l * 2.0, h - G, half_d * 2.0), true)
	_box_shape_tf(0.0, half_l * 2.0, (-half_d + (half_d - depth)) * 0.5, (half_d - depth) - (-half_d), 0.0, G)
	var spans: Array = []
	for r: Dictionary in rooms:
		spans.append([float(r["a"]), float(r["b"])])
	spans.sort_custom(func(p: Array, q: Array) -> bool: return float(p[0]) < float(q[0]))
	var u := -half_l
	for sp: Array in spans:
		if float(sp[0]) - u > 0.01:
			_box_shape_tf((u + float(sp[0])) * 0.5, float(sp[0]) - u, half_d - depth * 0.5, depth, 0.0, G)
		u = float(sp[1])
	if half_l - u > 0.01:
		_box_shape_tf((u + half_l) * 0.5, half_l - u, half_d - depth * 0.5, depth, 0.0, G)
	for r: Dictionary in rooms:
		var a: float = r["a"]
		var b: float = r["b"]
		var dx: float = clampf(float(r["door"]), a + 0.6, b - 0.6)
		r["door"] = dx
		var fw := half_d - 0.1
		if dx - 0.55 - a > 0.01:
			_box_shape_tf((a + dx - 0.55) * 0.5, dx - 0.55 - a, fw, 0.2, 0.0, G)
		if b - (dx + 0.55) > 0.01:
			_box_shape_tf((dx + 0.55 + b) * 0.5, b - dx - 0.55, fw, 0.2, 0.0, G)
		_box_shape_tf(dx, 1.1, fw, 0.2, 2.3, G - 2.3)  # over the door
	# Keep the occluder to the floors above (it would hide the room).
	if is_instance_valid(occluder):
		var bo := occluder.occluder as BoxOccluder3D
		if bo:
			bo.size = Vector3(building.size.x, h - G, building.size.z) * 0.98
			occluder.position.y = G + (h - G) * 0.5
	# The rooms themselves.
	_st = SurfaceTool.new()
	_st.begin(Mesh.PRIMITIVE_TRIANGLES)
	for r: Dictionary in rooms:
		_room(r)
	_st.generate_normals()
	var mi := MeshInstance3D.new()
	mi.name = "Rooms"
	mi.mesh = _st.commit()
	mi.material_override = room_material()
	mi.visibility_range_end = 70.0
	mi.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
	add_child(mi)
	mi.global_transform = Transform3D.IDENTITY
	_st = null


static var _room_mat: ShaderMaterial


## The props' vertex-colour material plus an even fill (`interior.fill`):
## rooms lit evenly by their ceiling panels, no point-light rings.
static func room_material() -> ShaderMaterial:
	if _room_mat == null:
		var base := StreetProps.materials()[0] as ShaderMaterial
		var sh := Shader.new()
		sh.code = base.shader.code.replace("\tALBEDO = c;", "\tALBEDO = c;\n\tEMISSION += c * room_fill;").replace("varying vec3 wp;", "uniform float room_fill = 0.35;\nvarying vec3 wp;")
		_room_mat = ShaderMaterial.new()
		_room_mat.shader = sh
		_room_mat.set_shader_parameter("room_fill", Tuning.number("interior.fill", 0.35))
	return _room_mat


# --- Placement helpers (t along the front, f toward the street, y up) -------

func _p(t: float, f: float, y: float) -> Vector3:
	return _c + _t * t + _f * f + Vector3.UP * y


## A box: centre (t, f, y), size along t, up, along f.
func _b(t: float, f: float, y: float, st: float, sy: float, sf: float, col: Color, solid := false) -> void:
	var size := Vector3(absf(_t.x) * st + absf(_f.x) * sf, sy, absf(_t.z) * st + absf(_f.z) * sf)
	StreetProps._box(_st, _p(t, f, y), size, 0.0, col)
	if solid:
		var cs := CollisionShape3D.new()
		var bs := BoxShape3D.new()
		bs.size = size
		cs.shape = bs
		building.add_child(cs)
		cs.global_position = _p(t, f, y)


func _box_shape(local_c: Vector3, size: Vector3, _x := false) -> void:
	var cs := CollisionShape3D.new()
	var bs := BoxShape3D.new()
	bs.size = size
	cs.shape = bs
	building.add_child(cs)
	cs.position = local_c


## A collider from (t centre, t size, f centre, f size, y bottom, y size).
func _box_shape_tf(tc: float, ts: float, fc: float, fs: float, y0: float, ys: float) -> void:
	var size := Vector3(absf(_t.x) * ts + absf(_f.x) * fs, ys, absf(_t.z) * ts + absf(_f.z) * fs)
	var cs := CollisionShape3D.new()
	var bs := BoxShape3D.new()
	bs.size = size
	cs.shape = bs
	building.add_child(cs)
	cs.global_position = _p(tc, fc, y0 + ys * 0.5)


func _glow(c: Color) -> Color:
	return Color(c.r, c.g, c.b, StreetProps.BULB_A)


# --- A room ---------------------------------------------------------------

func _room(r: Dictionary) -> void:
	var a: float = r["a"]
	var b: float = r["b"]
	var f0: float = r["f0"]
	var f1: float = r["f1"]
	var cat: String = r["cat"]
	var w := b - a
	var d := f1 - f0
	var mt := (a + b) * 0.5
	var mf := (f0 + f1) * 0.5
	var wall: Array = WALLS.get(cat, WALLS["shop"])
	var floor: Array = FLOORS.get(cat, FLOORS["shop"])
	# Floor: planks, tiles or a checker.
	var n := int(w / 0.8)
	for k in n:
		var col: Color = floor[k % 2]
		_b(a + (k + 0.5) * w / n, mf, 0.01, w / n, 0.02, d, col)
	if cat in ["takeaway", "barber", "launderette"]:
		for k in int(d / 0.8):
			if k % 2 == 0:
				_b(mt, f0 + (k + 0.5) * 0.8, 0.022, w, 0.004, 0.4, floor[1] * 1.1)
	# Walls: back, sides; a dado rail; the front's inside round the window.
	var wc: Color = wall[0]
	var lo: Color = wall[1]
	_b(mt, f0 - 0.05, G * 0.5, w, G, 0.1, wc)
	for sx: float in [a - 0.05, b + 0.05]:
		_b(sx, mf, G * 0.5, 0.1, G, d, wc)
	_b(mt, f0 + 0.02, 0.5, w, 1.0, 0.06, lo)
	for sx2: float in [a + 0.02, b - 0.02]:
		_b(sx2, mf, 0.5, 0.06, 1.0, d, lo)
	var dr: float = clampf(float(r["door"]), a + 0.6, b - 0.6)
	if dr - 0.55 - a > 0.02:
		_b((a + dr - 0.55) * 0.5, f1 + 0.02, 0.25, dr - 0.55 - a, 0.5, 0.06, lo)   # under the window
	if b - dr - 0.55 > 0.02:
		_b((dr + 0.55 + b) * 0.5, f1 + 0.02, 0.25, b - dr - 0.55, 0.5, 0.06, lo)
	_b(mt, f1 + 0.02, 2.95, w, G - 2.6 + 0.2, 0.06, wc)           # over it
	# Ceiling and its lights.
	_b(mt, mf, G - 0.03, w, 0.06, d, Color(0.85, 0.84, 0.8))
	for k in 2:
		_b(mt, f0 + d * (0.3 + 0.4 * k), G - 0.07, minf(w * 0.6, 3.0), 0.03, 0.3, _glow(Color(1.0, 0.92, 0.75)))
	r["light"] = _p(mt, mf, G - 1.0)
	r["light_range"] = maxf(w, d) * 0.9
	# The door side stays clear: furniture keeps 1.4 m from the door's line.
	var door: float = r["door"]
	match cat:
		"bar": _bar(r, a, b, f0, f1, door)
		"takeaway": _takeaway(r, a, b, f0, f1, door)
		"cafe": _cafe(r, a, b, f0, f1, door)
		"bookies": _bookies(r, a, b, f0, f1, door)
		"launderette": _launderette(r, a, b, f0, f1, door)
		"barber": _barber(r, a, b, f0, f1, door)
		"arcade": _arcade(r, a, b, f0, f1, door)
		_: _shop(r, a, b, f0, f1, door)


func _bar(r: Dictionary, a: float, b: float, f0: float, f1: float, door: float) -> void:
	# The bar along the back, taps on it, a lit back shelf of bottles.
	var w := b - a
	var bl := w * 0.7
	var bt := (a + b) * 0.5
	_b(bt, f0 + 1.5, 0.55, bl, 1.1, 0.6, WOOD * 0.9, true)
	_b(bt, f0 + 1.5, 1.12, bl + 0.1, 0.05, 0.7, WOOD * 1.3)
	for k in int(bl / 0.5):
		_b(bt - bl * 0.5 + 0.25 + k * 0.5, f0 + 1.45, 1.3, 0.05, 0.3, 0.05, Color(0.75, 0.6, 0.25))
	_b(bt, f0 + 0.08, 1.6, bl, 1.4, 0.1, Color(0.55, 0.45, 0.3))      # the mirrored back
	for row in 3:
		_b(bt, f0 + 0.3, 1.0 + row * 0.38, bl, 0.04, 0.36, WOOD * 0.6)  # its shelves
	for row in 3:
		for k in int(bl / 0.18):
			var bc: Color = [Color(0.2, 0.45, 0.2), Color(0.5, 0.3, 0.1), Color(0.75, 0.7, 0.6), Color(0.4, 0.1, 0.1)][(k + row) % 4]
			_b(bt - bl * 0.5 + 0.09 + k * 0.18, f0 + 0.3, 1.05 + row * 0.38, 0.08, 0.28, 0.08, _glow(bc * 0.8) if (k + row) % 5 == 0 else bc)
	r["staff"] = _p(bt, f0 + 0.85, 0.0)
	r["face"] = _f
	# Stools at the bar, tables with chairs out front of it.
	for k in int(bl / 0.9):
		var st := bt - bl * 0.5 + 0.45 + k * 0.9
		StreetProps._prism(_st, _p(st, f0 + 2.15, 0.0), 0.04, 0.04, 0.72, 6, Color(0.1, 0.1, 0.1))
		StreetProps._prism(_st, _p(st, f0 + 2.15, 0.72), 0.2, 0.2, 0.06, 8, Color(0.4, 0.08, 0.06))
	var spots := _free_spots(a, b, f0 + 3.2, f1 - 0.9, door, 1.8)
	for p: Vector2 in spots:
		_table(p.x, p.y, Color(0.28, 0.16, 0.08), true)
	r["customers"] = spots
	# A fruit machine and a dartboard on the side walls.
	_b(a + 0.35, f0 + 2.8, 0.85, 0.6, 1.7, 0.6, Color(0.15, 0.1, 0.25), true)
	_b(a + 0.66, f0 + 2.8, 1.2, 0.02, 0.6, 0.45, _glow(Color(1.0, 0.5, 0.2)))
	StreetProps._box(_st, _p(b - 0.06, f0 + 3.0, 1.73), Vector3(0.45, 0.45, 0.45) * Vector3(absf(_t.x) * 0.1 + absf(_f.x), 1, absf(_t.z) * 0.1 + absf(_f.z)), 0.0, Color(0.1, 0.1, 0.08))


func _takeaway(r: Dictionary, a: float, b: float, f0: float, f1: float, door: float) -> void:
	# A counter across the room, the kitchen behind, the menu board lit.
	var w := b - a
	var cf := f0 + 2.6
	_b((a + b) * 0.5, cf, 0.55, w - 0.3, 1.1, 0.7, STEEL * 0.8, true)
	_b((a + b) * 0.5, cf, 1.12, w - 0.2, 0.05, 0.8, Color(0.85, 0.85, 0.82))
	_b((a + b) * 0.5, cf + 0.1, 1.35, w * 0.5, 0.4, 0.5, _glow(Color(1.0, 0.8, 0.45)))  # the hot cabinet
	for k in int((w - 0.6) / 1.2):
		_b(a + 0.9 + k * 1.2, f0 + 0.5, 0.5, 1.0, 1.0, 0.8, STEEL, true)  # fryers, hobs
		_b(a + 0.9 + k * 1.2, f0 + 0.5, 1.02, 0.8, 0.04, 0.6, Color(0.6, 0.45, 0.15))
	_b((a + b) * 0.5, f0 + 0.04, 2.4, w * 0.8, 0.9, 0.04, _glow(Color(0.95, 0.9, 0.75)))  # menu
	for k in 6:
		_b((a + b) * 0.5 - w * 0.35 + k * w * 0.14, f0 + 0.07, 2.45 + (k % 2) * 0.2, w * 0.1, 0.06, 0.02, Color(0.15, 0.1, 0.1))
	_b(b - 0.45, f0 + 3.6, 0.95, 0.7, 1.9, 0.6, Color(0.9, 0.9, 0.9), true)      # drinks fridge
	_b(b - 0.78, f0 + 3.6, 1.0, 0.02, 1.6, 0.5, _glow(Color(0.6, 0.85, 1.0)))
	r["staff"] = _p((a + b) * 0.5, f0 + 1.5, 0.0)
	r["face"] = _f
	var spots: Array[Vector2] = []
	spots.append(Vector2(clampf(door, a + 1.0, b - 1.0), cf + 1.4))
	r["customers"] = spots
	# A ledge with stools along the window.
	_b((a + b) * 0.5, f1 - 0.3, 1.0, w - 0.4, 0.05, 0.35, WOOD)


func _cafe(r: Dictionary, a: float, b: float, f0: float, f1: float, door: float) -> void:
	var w := b - a
	_b(a + w * 0.3, f0 + 1.0, 0.55, w * 0.5, 1.1, 0.6, WOOD, true)
	_b(a + w * 0.3, f0 + 1.0, 1.25, w * 0.3, 0.3, 0.45, _glow(Color(1.0, 0.85, 0.6)))  # cakes
	_b(a + w * 0.3, f0 + 0.15, 1.6, w * 0.4, 0.5, 0.3, STEEL)                        # the machine
	r["staff"] = _p(a + w * 0.3, f0 + 0.45, 0.0)
	r["face"] = _f
	var spots := _free_spots(a, b, f0 + 2.3, f1 - 0.8, door, 1.6)
	for p: Vector2 in spots:
		_table(p.x, p.y, Color(0.8, 0.78, 0.72), false)
	r["customers"] = spots


func _shop(r: Dictionary, a: float, b: float, f0: float, f1: float, door: float) -> void:
	# Aisles running back from the street, stocked; fridges on the back
	# wall; the till by the door.
	var w := b - a
	var cols := [Color(0.8, 0.2, 0.15), Color(0.95, 0.8, 0.2), Color(0.2, 0.45, 0.8), Color(0.3, 0.65, 0.3), Color(0.9, 0.9, 0.85), Color(0.55, 0.3, 0.6)]
	var n := maxi(1, int((w - 1.6) / 2.0))
	for k in n:
		var at := a + 1.2 + k * (w - 1.6) / maxf(n, 1)
		if absf(at - door) < 1.1:
			continue
		var len := (f1 - f0) - 3.2
		var fc := f0 + 1.4 + len * 0.5
		_b(at, fc, 0.8, 0.6, 1.6, len, Color(0.85, 0.85, 0.82), true)
		for lvl in 4:
			for s in int(len / 0.35):
				var pc: Color = cols[(s * 3 + lvl + k) % cols.size()]
				for side: float in [-0.33, 0.33]:
					_b(at + side, f0 + 1.4 + 0.18 + s * 0.35, 0.25 + lvl * 0.4, 0.08, 0.26, 0.3, pc)
	_b((a + b) * 0.5, f0 + 0.4, 1.0, w - 0.4, 2.0, 0.7, Color(0.9, 0.9, 0.9), true)
	_b((a + b) * 0.5, f0 + 0.77, 1.1, w - 0.6, 1.6, 0.02, _glow(Color(0.7, 0.9, 1.0)))
	var tx := clampf(door + (1.4 if door < (a + b) * 0.5 else -1.4), a + 0.6, b - 0.6)
	_b(tx, f1 - 1.2, 0.5, 1.2, 1.0, 0.6, WOOD, true)
	_b(tx, f1 - 1.2, 1.1, 0.35, 0.2, 0.3, Color(0.1, 0.1, 0.1))
	r["staff"] = _p(tx, f1 - 1.9, 0.0)
	r["face"] = -_f
	var spots: Array[Vector2] = []
	spots.append(Vector2(a + 0.6, (f0 + f1) * 0.5))
	r["customers"] = spots


func _bookies(r: Dictionary, a: float, b: float, f0: float, f1: float, door: float) -> void:
	var w := b - a
	for k in int(w / 1.3):
		_b(a + 0.65 + k * 1.3, f0 + 0.06, 2.0, 1.1, 0.65, 0.05, _glow(Color(0.3, 0.8, 0.4) if k % 2 else Color(0.9, 0.85, 0.3)))
	_b(a + 0.35, (f0 + f1) * 0.5, 1.05, 0.5, 0.05, (f1 - f0) * 0.6, Color(0.2, 0.2, 0.22))
	_b(b - 0.6, f0 + 1.0, 0.55, 1.0, 1.1, 1.6, WOOD * 0.8, true)
	r["staff"] = _p(b - 0.6, f0 + 0.3, 0.0)
	r["face"] = _f
	var spots: Array[Vector2] = []
	spots.append(Vector2(a + 0.9, f0 + 1.6))
	spots.append(Vector2((a + b) * 0.5, f0 + 1.4))
	r["customers"] = spots
	for p: Vector2 in spots:
		StreetProps._prism(_st, _p(p.x, p.y + 0.4, 0.0), 0.03, 0.03, 0.7, 6, Color(0.1, 0.1, 0.1))


func _launderette(r: Dictionary, a: float, b: float, f0: float, f1: float, door: float) -> void:
	var d := f1 - f0
	for k in int((d - 1.6) / 0.75):
		var fc := f0 + 0.5 + k * 0.75
		_b(a + 0.4, fc, 0.45, 0.7, 0.9, 0.7, Color(0.92, 0.92, 0.9), true)
		_b(a + 0.76, fc, 0.5, 0.02, 0.42, 0.42, Color(0.1, 0.12, 0.15))
		_b(a + 0.4, fc, 1.35, 0.7, 0.85, 0.7, Color(0.85, 0.85, 0.83), true)
		_b(a + 0.76, fc, 1.4, 0.02, 0.38, 0.38, Color(0.15, 0.17, 0.2))
	_b(b - 0.35, (f0 + f1) * 0.5, 0.45, 0.45, 0.06, d * 0.5, WOOD)
	_b(b - 0.6, f0 + 0.6, 0.45, 1.0, 0.9, 0.8, Color(0.85, 0.85, 0.83), true)
	r["staff"] = _p(b - 0.6, f0 + 1.4, 0.0)
	r["face"] = -_t
	var spots: Array[Vector2] = []
	spots.append(Vector2(b - 0.5, (f0 + f1) * 0.5))
	r["customers"] = spots


func _barber(r: Dictionary, a: float, b: float, f0: float, f1: float, door: float) -> void:
	var w := b - a
	_b((a + b) * 0.5, f0 + 0.05, 1.6, w - 0.6, 1.0, 0.03, _glow(Color(0.75, 0.8, 0.85)))  # mirrors
	var spots: Array[Vector2] = []
	for k in mini(3, int((w - 0.6) / 1.3)):
		var tx := a + 0.95 + k * 1.3
		StreetProps._prism(_st, _p(tx, f0 + 0.9, 0.0), 0.25, 0.2, 0.45, 8, Color(0.1, 0.1, 0.1))
		_b(tx, f0 + 0.9, 0.55, 0.6, 0.12, 0.55, Color(0.55, 0.08, 0.06))
		_b(tx, f0 + 1.15, 0.95, 0.6, 0.7, 0.1, Color(0.55, 0.08, 0.06))
		_b(tx, f0 + 0.15, 0.9, 0.5, 0.06, 0.25, Color(0.85, 0.85, 0.85))
		spots.append(Vector2(tx, f0 + 0.9))
	r["staff"] = _p(a + 0.95, f0 + 1.6, 0.0)
	r["face"] = -_f
	r["customers"] = spots.slice(0, 1)


func _arcade(r: Dictionary, a: float, b: float, f0: float, f1: float, door: float) -> void:
	var w := b - a
	var neon := [Color(1.0, 0.2, 0.6), Color(0.2, 0.9, 1.0), Color(1.0, 0.8, 0.2), Color(0.5, 1.0, 0.4)]
	for k in int((f1 - f0 - 1.4) / 0.9):
		for sx: float in [a + 0.35, b - 0.35]:
			var fc := f0 + 0.6 + k * 0.9
			var inward := 1.0 if sx < (a + b) * 0.5 else -1.0
			_b(sx, fc, 0.85, 0.65, 1.7, 0.75, Color(0.08, 0.06, 0.12), true)
			_b(sx + inward * 0.33, fc, 1.25, 0.02, 0.5, 0.55, _glow(neon[(k + int(sx)) % 4]))
	_b((a + b) * 0.5, f0 + 0.05, 2.9, w - 0.4, 0.08, 0.04, _glow(Color(1.0, 0.2, 0.6)))
	_b((a + b) * 0.5, f0 + 0.6, 0.5, 1.4, 1.0, 0.6, Color(0.95, 0.75, 0.2), true)  # the change counter
	r["staff"] = _p((a + b) * 0.5, f0 + 0.2, 0.0)
	r["face"] = _f
	var spots: Array[Vector2] = []
	spots.append(Vector2(a + 1.1, f0 + 1.5))
	r["customers"] = spots


## A table with two chairs (or stools), centred at (t, f).
func _table(t: float, f: float, col: Color, round_top: bool) -> void:
	StreetProps._prism(_st, _p(t, f, 0.0), 0.05, 0.05, 0.72, 6, Color(0.1, 0.1, 0.1))
	if round_top:
		StreetProps._prism(_st, _p(t, f, 0.72), 0.4, 0.4, 0.04, 10, col)
	else:
		_b(t, f, 0.74, 0.7, 0.04, 0.7, col)
	for s: float in [-0.6, 0.6]:
		_b(t + s, f, 0.45, 0.4, 0.05, 0.4, WOOD)
		_b(t + s * 1.35, f, 0.7, 0.05, 0.5, 0.4, WOOD)
		for lx: float in [-0.17, 0.17]:
			_b(t + s + lx, f, 0.22, 0.04, 0.44, 0.04, WOOD * 0.7)


## Spots for tables in a rectangle, keeping the walk from the door clear.
func _free_spots(a: float, b: float, f_lo: float, f_hi: float, door: float, pitch: float) -> Array[Vector2]:
	var out: Array[Vector2] = []
	if f_hi - f_lo < 0.4:
		return out
	var t := a + 1.2
	while t < b - 1.0:
		if absf(t - door) > 1.3:
			var f := f_lo
			while f <= f_hi:
				out.append(Vector2(t, f))
				f += pitch
		t += pitch + 0.6
	return out


# --- People -------------------------------------------------------------------

func _process(dt: float) -> void:
	_check -= dt
	if _check > 0.0:
		return
	_check = 0.5
	var cam := get_viewport().get_camera_3d()
	if cam == null:
		return
	var near := cam.global_position.distance_to(_c) < Tuning.number("city.inside_people_m", 28.0)
	if near and not _staffed:
		_staffed = true
		_staff()
	elif not near and _staffed and cam.global_position.distance_to(_c) > 60.0:
		_unstaff()


func _staff() -> void:
	# No point lights: the room is lit evenly by its material's fill (a
	# light's fall-off drew rings on the walls in the banded looks).
	var city := get_tree().get_first_node_in_group("city") as City
	var parent: Node = city if city else get_parent()
	var space := building.get_world_3d().direct_space_state
	for r: Dictionary in rooms:
		if r.has("staff"):
			var p: Vector3 = r["staff"]
			p.y = _c.y + 0.02
			var face: Vector3 = r.get("face", _f)
			if Civilian.spot_is_clear(space, p):
				var who := Civilian.spawn(parent, Ragdoll.random_civilian(_rng), Transform3D(Basis(Vector3.UP, atan2(face.x, face.z)), p))
				who.set_activity("look", 99999.0, p + face * 2.0)
				who.set_meta("indoors", true)
				_people.append(weakref(who.ragdoll))
		var spots: Array = r.get("customers", [])
		for i in mini(spots.size(), _rng.randi_range(0, 2)):
			var s: Vector2 = spots[i]
			var cp := _p(s.x + (0.6 if r["cat"] in ["bar", "cafe"] else 0.0), s.y, 0.0)
			cp.y = _c.y + 0.02
			if Civilian.spot_is_clear(space, cp):
				var look := (r["staff"] as Vector3) if r.has("staff") else _c
				var who2 := Civilian.spawn(parent, Ragdoll.random_civilian(_rng), Transform3D(Basis(), cp))
				who2.set_activity("chat" if r["cat"] in ["bar", "cafe"] else "look", 99999.0, look)
				who2.set_meta("indoors", true)
				_people.append(weakref(who2.ragdoll))


func _unstaff() -> void:
	_staffed = false
	for l in _lights:
		if is_instance_valid(l):
			l.queue_free()
	_lights.clear()
	for w: WeakRef in _people:
		var rg := w.get_ref() as Ragdoll
		if rg and is_instance_valid(rg) and rg.is_alive():
			var calm := true
			for c in rg.get_children():
				if c is Civilian and (c as Civilian).state != "calm":
					calm = false
			if calm:
				rg.queue_free()
	_people.clear()


func _exit_tree() -> void:
	# The building's going (chunked, streamed out): the calm go with it.
	if _staffed:
		_unstaff()
