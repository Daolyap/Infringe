class_name Interior
extends Node3D
## Walk-in ground floors (owner, 2026-12-02: "detailed interiors to some
## buildings"; 2026-12-03: "most shops are just plain walls ... dynamic
## interiors for each genre: pubs with bars, TVs, beer; chippies with food
## counters and seating; people hide behind counters if they're scared, or
## try to run out"). CityGen marks most shop units `inside` (`CityGen.INSIDE`
## maps a shop type to a room kind, `INSIDE_SHARE` how many are open); their
## building's ground floor is hollowed behind the shopfront: the one box
## collider becomes the upper floors + what's left solid of the ground floor
## + walls with a door gap where the shopfront's door is drawn (BuildingTrim
## stores `door_x`). Inside, by kind and by shop type: a pub (bar with pumps,
## pints, optics, TVs with the match on, booths, a pool table), takeaways
## (counter, hot cabinet, the type's kitchen: fryers, a doner spit, a pizza
## oven, woks, chillers; tables), cafes, corner shops (aisles, a till with
## the cigarette gantry), clothes rails, display counters, offices, a
## florist, bookies, launderettes, barbers, arcades.
##
## Boxes are unit-cube instances in one MultiMesh, the rest (cylinders) one
## vertex-coloured mesh, both in `room_material()` (alpha < 0.5 glows), no
## lights. Furniture that blocks collides on one StaticBody3D, filled before
## it enters the world. A shopkeeper and customers appear when you come
## close (`city.inside_people_m`).
##
## Panic indoors (`plan()`, used by Civilian): the staff duck behind their
## counter; customers run out of the door unless the danger is at the door
## or in the room (or they lose their nerve: `interior.out_chance`), then
## they hide: behind the counter (round its end, through the flap), under
## tables, behind booths. Each room keeps `hides` [{at, via}] in room
## coordinates (t along the front, f toward the street) and its door lane.
## People fleeing in the street who reach a door with a room behind it come
## in and hide too (`room_at_door`).

const WALLS := {
	"bar": [Color(0.22, 0.06, 0.05), Color(0.14, 0.08, 0.04)],
	"takeaway": [Color(0.82, 0.82, 0.78), Color(0.55, 0.1, 0.08)],
	"cafe": [Color(0.7, 0.6, 0.45), Color(0.3, 0.2, 0.12)],
	"shop": [Color(0.78, 0.78, 0.74), Color(0.2, 0.3, 0.5)],
	"rails": [Color(0.75, 0.72, 0.68), Color(0.25, 0.22, 0.2)],
	"counter": [Color(0.6, 0.62, 0.66), Color(0.15, 0.16, 0.2)],
	"office": [Color(0.82, 0.82, 0.8), Color(0.35, 0.4, 0.45)],
	"florist": [Color(0.75, 0.8, 0.7), Color(0.25, 0.35, 0.22)],
	"bookies": [Color(0.12, 0.3, 0.18), Color(0.08, 0.1, 0.08)],
	"launderette": [Color(0.65, 0.78, 0.85), Color(0.2, 0.35, 0.55)],
	"barber": [Color(0.85, 0.85, 0.82), Color(0.08, 0.08, 0.08)],
	"arcade": [Color(0.12, 0.05, 0.18), Color(0.05, 0.02, 0.08)],
}
const FLOORS := {
	"bar": [Color(0.32, 0.05, 0.06), Color(0.12, 0.08, 0.2)],
	"takeaway": [Color(0.75, 0.74, 0.7), Color(0.12, 0.12, 0.12)],
	"cafe": [Color(0.4, 0.28, 0.16), Color(0.35, 0.24, 0.14)],
	"shop": [Color(0.6, 0.6, 0.58), Color(0.55, 0.55, 0.53)],
	"rails": [Color(0.42, 0.3, 0.2), Color(0.38, 0.27, 0.18)],
	"counter": [Color(0.3, 0.3, 0.32), Color(0.27, 0.27, 0.29)],
	"office": [Color(0.25, 0.3, 0.38), Color(0.23, 0.28, 0.35)],
	"florist": [Color(0.5, 0.48, 0.44), Color(0.46, 0.44, 0.4)],
	"bookies": [Color(0.12, 0.14, 0.2), Color(0.1, 0.12, 0.18)],
	"launderette": [Color(0.8, 0.8, 0.78), Color(0.25, 0.4, 0.6)],
	"barber": [Color(0.9, 0.9, 0.88), Color(0.08, 0.08, 0.08)],
	"arcade": [Color(0.1, 0.06, 0.2), Color(0.18, 0.05, 0.25)],
}
const WOOD := Color(0.3, 0.18, 0.09)
const STEEL := Color(0.55, 0.57, 0.6)
const BRASS := Color(0.72, 0.55, 0.22)
const BLACK := Color(0.04, 0.04, 0.045)
const AMBER := Color(0.6, 0.32, 0.05)
const CREAM := Color(0.92, 0.88, 0.78)
const G := BuildingTrim.STOREY
## Goods on shelves.
const GOODS := [Color(0.8, 0.2, 0.15), Color(0.95, 0.8, 0.2), Color(0.2, 0.45, 0.8), Color(0.3, 0.65, 0.3),
	Color(0.9, 0.9, 0.85), Color(0.55, 0.3, 0.6), Color(0.95, 0.5, 0.15)]
const CLOTHES := [Color(0.15, 0.15, 0.18), Color(0.55, 0.12, 0.12), Color(0.2, 0.3, 0.55), Color(0.7, 0.66, 0.58),
	Color(0.3, 0.42, 0.25), Color(0.85, 0.85, 0.82), Color(0.5, 0.35, 0.22), Color(0.6, 0.5, 0.7)]
const SARIS := [Color(0.9, 0.2, 0.45), Color(0.95, 0.65, 0.1), Color(0.2, 0.7, 0.55), Color(0.55, 0.2, 0.75),
	Color(0.9, 0.35, 0.1), Color(0.2, 0.4, 0.9)]
const FLOWERS := [Color(0.9, 0.15, 0.2), Color(0.95, 0.85, 0.2), Color(0.95, 0.5, 0.7), Color(0.6, 0.3, 0.85),
	Color(0.98, 0.95, 0.9), Color(0.95, 0.45, 0.1)]

var building: CityBuilding
## One per room: {a, b (along t), f0, f1 (along f, f1 = front inside), cat,
## type, door (along t), staff spot, customers, hides, lane_lo, claimed}
var rooms: Array = []
var _st: SurfaceTool
var _boxes: Array = []
var _furn: StaticBody3D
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
	it.add_to_group("interiors")
	it._main_cs = main_cs
	it._occluder = occluder
	cb.add_child(it)
	it._plan_rooms(inside)
	return it


var built := false
var _main_cs: CollisionShape3D
var _occluder: OccluderInstance3D
var _half_d := 0.0
var _half_l := 0.0
var _depth := 0.0
static var _built_frame := -1


## The rooms as data (kinds, spans, doors): cheap, at block build. The
## hollowing and the furniture wait until you come near (`ensure_built`).
func _plan_rooms(inside: Array) -> void:
	_rng.seed = absi(hash(building.global_position))
	_f = building.spec["front"]
	_t = Vector3(-_f.z, 0, _f.x)
	_c = building.global_position
	var along_x := absf(_f.z) > 0.5
	_half_d = (building.size.z if along_x else building.size.x) * 0.5
	_half_l = (building.size.x if along_x else building.size.z) * 0.5
	_depth = minf(_half_d * 2.0 - 1.2, 8.5)
	for sh: Dictionary in inside:
		var off: float = sh["off"]
		var w: float = sh["w"]
		var a := off - w * 0.5 + 0.15
		var b := off + w * 0.5 - 0.15
		rooms.append({"a": a, "b": b, "f0": _half_d - _depth, "f1": _half_d - 0.2,
			"cat": str(CityGen.INSIDE.get(str(sh["type"]), "shop")), "type": str(sh["type"]),
			"door": clampf(float(sh["door_x"]), a + 0.6, b - 0.6),
			"name": str(sh.get("name", "")), "hides": [], "claimed": {}})


## Hollow it and furnish it now (tests, and the first visit).
func ensure_built() -> void:
	if built or not is_instance_valid(building) or building.chunked != null:
		return
	built = true
	var _pt := Prof.t0()
	_build()
	Prof.add("city.interior", _pt)


func _build() -> void:
	var main_cs := _main_cs
	var occluder := _occluder
	var half_d := _half_d
	var half_l := _half_l
	var depth := _depth
	# Colliders: the floors above, the ground floor behind the rooms, the
	# solid spans between them, the front walls with their door gaps.
	if is_instance_valid(main_cs):
		main_cs.queue_free()
	var h := building.size.y
	_box_shape(Vector3(0, G + (h - G) * 0.5, 0), Vector3(half_l * 2.0, h - G, half_d * 2.0))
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
		var dx: float = r["door"]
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
	# The rooms themselves: boxes as instances, the rest one mesh.
	_st = SurfaceTool.new()
	_st.begin(Mesh.PRIMITIVE_TRIANGLES)
	StreetProps._sinks[_st] = _boxes
	_furn = StaticBody3D.new()
	_furn.name = "Furniture"
	for r: Dictionary in rooms:
		_room(r)
	StreetProps._sinks.erase(_st)
	_st.generate_normals()
	var mi := MeshInstance3D.new()
	mi.name = "Rooms"
	mi.mesh = _st.commit()
	mi.material_override = room_material()
	mi.visibility_range_end = 70.0
	mi.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
	add_child(mi)
	mi.global_transform = Transform3D.IDENTITY
	if not _boxes.is_empty():
		var mm := MultiMesh.new()
		mm.transform_format = MultiMesh.TRANSFORM_3D
		mm.use_colors = true
		mm.mesh = _unit_cube()
		mm.instance_count = _boxes.size()
		for i in _boxes.size():
			mm.set_instance_transform(i, _boxes[i][0])
			mm.set_instance_color(i, _boxes[i][1])
		var mmi := MultiMeshInstance3D.new()
		mmi.name = "RoomBoxes"
		mmi.multimesh = mm
		mmi.material_override = room_material()
		mmi.visibility_range_end = 70.0
		mmi.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
		add_child(mmi)
		mmi.global_transform = Transform3D.IDENTITY
	_boxes = []
	_st = null
	# Furniture colliders: all in place before the body enters the world.
	if _furn.get_child_count() > 0:
		add_child(_furn)
	else:
		_furn.free()
		_furn = null


static var _cube: BoxMesh


static func _unit_cube() -> BoxMesh:
	if _cube == null:
		_cube = BoxMesh.new()
	return _cube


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


## Room coordinates (t, f) of a world point.
func local_tf(p: Vector3) -> Vector2:
	var d := p - _c
	return Vector2(d.dot(_t), d.dot(_f))


## A box: centre (t, f, y), size along t, up, along f.
func _b(t: float, f: float, y: float, st: float, sy: float, sf: float, col: Color, solid := false) -> void:
	var size := Vector3(absf(_t.x) * st + absf(_f.x) * sf, sy, absf(_t.z) * st + absf(_f.z) * sf)
	StreetProps._box(_st, _p(t, f, y), size, 0.0, col)
	if solid:
		var cs := CollisionShape3D.new()
		var bs := BoxShape3D.new()
		bs.size = size
		cs.shape = bs
		_furn.add_child(cs)
		cs.position = _p(t, f, y)


## A cylinder (or cone) standing at (t, f, y).
func _cyl(t: float, f: float, y: float, r0: float, r1: float, h: float, sides: int, col: Color) -> void:
	StreetProps._prism(_st, _p(t, f, y), r0, r1, h, sides, col)


func _box_shape(local_c: Vector3, size: Vector3) -> void:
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


## A place to hide at (t, f), reached through `via` (room coordinates).
func _hide(r: Dictionary, t: float, f: float, via: Array = []) -> void:
	if t < float(r["a"]) + 0.25 or t > float(r["b"]) - 0.25 or f < float(r["f0"]) + 0.25 or f > float(r["f1"]) - 0.25:
		return
	(r["hides"] as Array).append({"at": Vector2(t, f), "via": via})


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
	# Floor: planks, tiles, a checker or (pubs) a patterned carpet.
	if cat == "bar":
		var n0 := int(w / 0.55)
		var m0 := int(d / 0.55)
		_b(mt, mf, 0.008, w, 0.016, d, floor[0])
		for i in n0:
			for j in m0:
				var at := _p(a + (i + 0.5) * w / n0, f0 + (j + 0.5) * d / m0, 0.018)
				StreetProps._box(_st, at, Vector3(0.2, 0.004, 0.2), PI * 0.25, floor[1] if (i + j) % 2 == 0 else BRASS * 0.6)
	else:
		var n := int(w / 0.8)
		for k in n:
			var col: Color = floor[k % 2]
			_b(a + (k + 0.5) * w / n, mf, 0.01, w / n, 0.02, d, col)
		if cat in ["takeaway", "barber", "launderette"]:
			# A checker of small tiles.
			var ni := int(w / 0.4)
			var nj := int(d / 0.4)
			_b(mt, mf, 0.021, w, 0.002, d, floor[0])
			for i in ni:
				for j in nj:
					if (i + j) % 2 == 0:
						_b(a + (i + 0.5) * w / ni, f0 + (j + 0.5) * d / nj, 0.023, w / ni, 0.003, d / nj, floor[1])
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
	# Ceiling and its lights (pubs and cafes hang shades over the tables).
	_b(mt, mf, G - 0.03, w, 0.06, d, Color(0.85, 0.84, 0.8) if cat != "bar" else Color(0.55, 0.45, 0.3))
	if cat not in ["bar", "cafe"]:
		for k in 2:
			_b(mt, f0 + d * (0.3 + 0.4 * k), G - 0.07, minf(w * 0.6, 3.0), 0.03, 0.3, _glow(Color(1.0, 0.92, 0.75)))
	r["light"] = _p(mt, mf, G - 1.0)
	r["light_range"] = maxf(w, d) * 0.9
	# The door's lane (a strip in from the door) stays clear.
	var door: float = r["door"]
	r["lane_lo"] = f0 + 1.0
	r["exit_in"] = Vector2(door, f1 - 0.7)
	r["exit_out"] = Vector2(door, f1 + 1.9)
	match cat:
		"bar": _bar(r, a, b, f0, f1, door)
		"takeaway": _takeaway(r, a, b, f0, f1, door)
		"cafe": _cafe(r, a, b, f0, f1, door)
		"rails": _rails(r, a, b, f0, f1, door)
		"counter": _counter_shop(r, a, b, f0, f1, door)
		"office": _office(r, a, b, f0, f1, door)
		"florist": _florist(r, a, b, f0, f1, door)
		"bookies": _bookies(r, a, b, f0, f1, door)
		"launderette": _launderette(r, a, b, f0, f1, door)
		"barber": _barber(r, a, b, f0, f1, door)
		"arcade": _arcade(r, a, b, f0, f1, door)
		_: _shop(r, a, b, f0, f1, door)
	if not r.has("staff_hide") and r.has("staff"):
		r["staff_hide"] = local_tf(r["staff"])
	_wall_art(r)


## Pictures, posters and signs on the side walls, by kind (owner: "most
## shops are just plain walls").
func _wall_art(r: Dictionary) -> void:
	var a: float = r["a"]
	var b: float = r["b"]
	var f0: float = r["f0"]
	var f1: float = r["f1"]
	var cat: String = r["cat"]
	var sd := _sides(a, b, float(r["door"]))
	var far: float = sd[0]
	var near: float = sd[2]
	var walls: Array = []
	match cat:
		"bar": walls = [far]
		"cafe", "barber": walls = [near, far]
		"office": walls = [far]
		"shop": walls = [near]
		"launderette": walls = [near]
		"arcade": walls = []
		_: walls = [near]
	for wall_t: float in walls:
		var inward := signf((a + b) * 0.5 - wall_t)
		var f := f0 + 1.9
		var k := 0
		while f < f1 - 0.9:
			var y := 1.65 + (0.12 if k % 2 else 0.0)
			var sz := Vector2(0.55, 0.7) if k % 3 != 2 else Vector2(0.9, 0.6)
			match cat:
				"bar":
					# Brewery mirrors and old photos in dark frames.
					_b(wall_t + inward * 0.03, f, y, 0.04, sz.y + 0.08, sz.x + 0.08, Color(0.12, 0.07, 0.03))
					_b(wall_t + inward * 0.05, f, y, 0.01, sz.y, sz.x, Color(0.55, 0.6, 0.62) if k % 2 else Color(0.75, 0.68, 0.5))
					_b(wall_t + inward * 0.056, f, y + 0.12, 0.005, 0.1, sz.x * 0.7, BRASS if k % 2 else Color(0.3, 0.2, 0.12))
				"takeaway", "shop", "counter":
					# Offers and food pictures: bright, starred.
					var pc: Color = [Color(0.95, 0.85, 0.15), Color(0.9, 0.2, 0.15), Color(0.95, 0.95, 0.92)][k % 3]
					_b(wall_t + inward * 0.02, f, y, 0.01, sz.y, sz.x, pc)
					_b(wall_t + inward * 0.026, f, y + sz.y * 0.2, 0.004, sz.y * 0.25, sz.x * 0.8, GOODS[(k * 3) % GOODS.size()])
					_b(wall_t + inward * 0.026, f, y - sz.y * 0.25, 0.004, 0.05, sz.x * 0.6, Color(0.1, 0.1, 0.1))
				"barber":
					# Haircut charts.
					_b(wall_t + inward * 0.02, f, y, 0.01, 0.8, 0.6, CREAM)
					for i in 4:
						_cyl(wall_t + inward * 0.03, f - 0.15 + (i % 2) * 0.3, y + 0.15 - (i / 2) * 0.35, 0.07, 0.07, 0.01, 8, CLOTHES[i])
				_:
					# Framed prints.
					_b(wall_t + inward * 0.025, f, y, 0.03, sz.y + 0.06, sz.x + 0.06, WOOD * 0.6)
					_b(wall_t + inward * 0.042, f, y, 0.005, sz.y, sz.x, CLOTHES[(k * 5 + int(f)) % CLOTHES.size()].lerp(CREAM, 0.3))
					_b(wall_t + inward * 0.046, f + 0.08, y - 0.05, 0.004, sz.y * 0.4, sz.x * 0.5, GOODS[(k + 2) % GOODS.size()] * 0.8)
			f += 1.6 + (k % 2) * 0.4
			k += 1


## The side away from the door: `far` wall, `s` the sign from the door side
## toward it, `near` the door-side wall.
func _sides(a: float, b: float, door: float) -> Array:
	var far := b if door < (a + b) * 0.5 else a
	var s := signf(far - (a + b) * 0.5)
	var near := a if far == b else b
	return [far, s, near]


## A counter along t from `t_from` toward `s` for `length`, at `f`; its
## open end (the flap) faces the door. Returns the flap's t.
func _counter(t_from: float, s: float, length: float, f: float, depth: float, front: Color, top: Color, h := 1.06) -> float:
	var tc := t_from + s * length * 0.5
	_b(tc, f, h * 0.5, length, h, depth, front, true)
	_b(tc, f, h + 0.02, length + 0.04, 0.04, depth + 0.08, top)
	return t_from - s * 0.45


func _bar(r: Dictionary, a: float, b: float, f0: float, f1: float, door: float) -> void:
	var sd := _sides(a, b, door)
	var far: float = sd[0]
	var s: float = sd[1]
	var near: float = sd[2]
	var w := b - a
	var d := f1 - f0
	# The bar along the back from the far wall; the flap at the door side.
	var bl := clampf(w * 0.7, 2.0, w - 1.6)
	var bar_f := f0 + 1.55
	var t_end := far - s * (0.15 + bl)
	var bt := far - s * (0.15 + bl * 0.5)
	var flap := _counter(t_end, s, bl, bar_f, 0.55, WOOD * 0.75, WOOD * 1.4)
	for k in int(bl / 0.55):
		_b(t_end + s * (0.28 + k * 0.55), bar_f + 0.285, 0.52, 0.05, 0.85, 0.02, WOOD * 0.5)  # panelling
	_b(bt, bar_f + 0.36, 0.2, bl, 0.04, 0.04, BRASS)  # the foot rail
	_b(bt, bar_f + 0.05, 1.105, bl * 0.85, 0.02, 0.2, STEEL * 0.5)  # drip tray
	# Hand pumps and the lager fonts.
	var clips := [Color(0.9, 0.2, 0.15), Color(0.95, 0.8, 0.3), Color(0.2, 0.5, 0.9), Color(0.25, 0.7, 0.35), Color(0.95, 0.95, 0.9)]
	var np := mini(7, int(bl / 0.45))
	for k in np:
		var tp := t_end + s * (0.35 + k * (bl - 0.5) / maxf(np - 1, 1))
		if k % 3 == 2:
			_b(tp, bar_f - 0.12, 1.3, 0.1, 0.42, 0.1, STEEL)                           # a font
			_b(tp, bar_f - 0.05, 1.38, 0.08, 0.1, 0.02, _glow(clips[(k + 1) % clips.size()]))
		else:
			_b(tp, bar_f - 0.12, 1.16, 0.08, 0.1, 0.08, BRASS)
			_b(tp, bar_f - 0.12, 1.42, 0.04, 0.42, 0.04, Color(0.12, 0.06, 0.03))   # handle
			_b(tp, bar_f - 0.09, 1.52, 0.09, 0.12, 0.014, _glow(clips[k % clips.size()]))  # the clip
	# Pints on the bar, a few half drunk.
	for k in _rng.randi_range(3, 6):
		var tq := t_end + s * _rng.randf_range(0.3, bl - 0.3)
		var full := _rng.randf_range(0.06, 0.15)
		_cyl(tq, bar_f + 0.18, 1.1, 0.038, 0.044, full, 7, AMBER if _rng.randf() < 0.75 else Color(0.08, 0.05, 0.03))
		_cyl(tq, bar_f + 0.18, 1.1 + full, 0.044, 0.045, 0.02, 7, CREAM)
	# The back bar: fridges glowing under a mirror, shelves of bottles, optics.
	_b(bt, f0 + 0.35, 0.45, bl, 0.9, 0.6, BLACK, true)
	_b(bt, f0 + 0.66, 0.45, bl * 0.92, 0.6, 0.02, _glow(Color(0.85, 0.6, 0.3) * 0.7))
	_b(bt, f0 + 0.08, 1.85, bl, 1.2, 0.05, Color(0.5, 0.55, 0.6))
	for row in 2:
		_b(bt, f0 + 0.22, 1.25 + row * 0.42, bl, 0.03, 0.26, WOOD * 0.6)
		for k in int(bl / 0.16):
			var bc: Color = [Color(0.2, 0.45, 0.2), Color(0.5, 0.3, 0.1), Color(0.75, 0.7, 0.6), Color(0.4, 0.1, 0.1), Color(0.15, 0.2, 0.45)][(k * 3 + row) % 5]
			var tb := t_end + s * (0.1 + k * 0.16)
			_cyl(tb, f0 + 0.22, 1.265 + row * 0.42, 0.035, 0.035, 0.22, 6, _glow(bc * 0.8) if (k + row) % 6 == 0 else bc)
			_cyl(tb, f0 + 0.22, 1.485 + row * 0.42, 0.035, 0.012, 0.07, 6, bc)
	for k in mini(6, int(bl / 0.3)):  # optics, upside down on the wall
		var to := t_end + s * (0.3 + k * 0.3)
		_cyl(to, f0 + 0.15, 2.18, 0.012, 0.05, 0.14, 6, Color(0.6, 0.6, 0.55))
		_cyl(to, f0 + 0.15, 2.32, 0.05, 0.05, 0.22, 6, Color(0.7, 0.55, 0.3) if k % 2 else Color(0.85, 0.85, 0.8))
	r["staff"] = _p(bt, f0 + 1.0, 0.0)
	r["face"] = _f
	r["lane_lo"] = bar_f + 0.8
	# Behind the bar: through the flap.
	for k in 3:
		_hide(r, t_end + s * (0.4 + k * bl / 3.0), f0 + 0.95, [Vector2(flap, bar_f + 0.9), Vector2(flap, f0 + 0.95)])
	# Stools along the bar.
	for k in int(bl / 0.75):
		var st := t_end + s * (0.4 + k * 0.75)
		_cyl(st, bar_f + 0.62, 0.0, 0.04, 0.04, 0.72, 6, BLACK)
		_cyl(st, bar_f + 0.62, 0.72, 0.19, 0.19, 0.06, 8, Color(0.4, 0.08, 0.06))
	# Booths down the far wall: high backs to hide behind.
	var fb := bar_f + 1.3
	var booths := 0
	while fb + 1.9 < f1 - 1.2 and w >= 4.0 and booths < 3:
		var fc := fb + 0.95
		var tt := far - s * 0.6
		_b(tt, fc, 0.74, 0.7, 0.04, 0.9, WOOD * 1.2)
		_b(tt, fc, 0.37, 0.08, 0.74, 0.08, BLACK)
		for e: float in [-1.0, 1.0]:
			_b(far - s * 0.55, fc + e * 0.65, 0.42, 1.0, 0.1, 0.45, Color(0.35, 0.06, 0.05))
			_b(far - s * 0.55, fc + e * 0.92, 0.6, 1.0, 1.2, 0.08, WOOD * 0.7, true)
			_b(far - s * 0.55, fc + e * 0.9, 0.85, 0.95, 0.5, 0.04, Color(0.35, 0.06, 0.05))
		_cyl(tt + s * 0.1, fc - 0.2, 0.76, 0.038, 0.044, 0.14, 7, AMBER)
		_cyl(tt - s * 0.1, fc + 0.25, 0.76, 0.038, 0.044, 0.09, 7, AMBER)
		_b(tt, fc, G - 0.5, 0.01, 0.8, 0.01, BLACK)      # a shade on its flex
		_cyl(tt, fc, G - 1.05, 0.22, 0.08, 0.25, 8, _glow(Color(0.9, 0.6, 0.3)))
		_hide(r, far - s * 0.55, fc + 0.6)
		_hide(r, tt, fc)
		fb += 1.9
		booths += 1
	# The fruit machine by the window on the far side.
	_b(far - s * 0.35, f1 - 0.6, 0.85, 0.6, 1.7, 0.6, Color(0.15, 0.1, 0.25), true)
	_b(far - s * 0.66, f1 - 0.6, 1.2, 0.02, 0.6, 0.45, _glow(Color(1.0, 0.5, 0.2)))
	_b(far - s * 0.66, f1 - 0.6, 1.62, 0.02, 0.14, 0.45, _glow(Color(0.3, 0.8, 1.0)))
	# TVs with the match on, high on both side walls.
	for wall_t: float in [near, far]:
		var inward := signf((a + b) * 0.5 - wall_t)
		var ft := bar_f + 1.0 + (0.8 if wall_t == far else 1.6)
		if ft > f1 - 0.6:
			continue
		_b(wall_t + inward * 0.07, ft, 2.35, 0.08, 0.62, 1.05, BLACK)
		_b(wall_t + inward * 0.115, ft, 2.35, 0.01, 0.52, 0.94, _glow(Color(0.2, 0.55, 0.2)))
		_b(wall_t + inward * 0.12, ft, 2.35, 0.01, 0.52, 0.015, _glow(Color(0.9, 0.95, 0.9)))
		_b(wall_t + inward * 0.12, ft, 2.13, 0.01, 0.06, 0.4, _glow(Color(0.1, 0.1, 0.35)))  # the score bar
		for k in 6:
			_b(wall_t + inward * 0.122, ft + _rng.randf_range(-0.4, 0.4), 2.35 + _rng.randf_range(-0.2, 0.2), 0.01, 0.03, 0.02,
				_glow(Color(0.9, 0.15, 0.1) if k % 2 else Color(0.95, 0.95, 0.95)))
	# The dartboard on the near wall (above the lane), and tables or a pool table.
	_b(near + signf(far - near) * 0.06, bar_f + 2.6, 1.73, 0.04, 0.46, 0.46, Color(0.1, 0.1, 0.08))
	_b(near + signf(far - near) * 0.085, bar_f + 2.6, 1.73, 0.01, 0.3, 0.3, Color(0.6, 0.15, 0.1))
	_b(near + signf(far - near) * 0.09, bar_f + 2.6, 1.73, 0.01, 0.06, 0.06, Color(0.15, 0.5, 0.2))
	# Tables between the door's side and the booths.
	var t_lo := near if near < far else far + 1.1
	var t_hi := far - 1.1 if near < far else near
	var spots: Array[Vector2] = []
	if w >= 6.4 and d >= 7.0:
		var pt := (t_lo + t_hi) * 0.5
		var pf := bar_f + 2.6
		_b(pt, pf, 0.72, 1.1, 0.12, 2.0, WOOD * 0.8, true)
		_b(pt, pf, 0.785, 0.94, 0.02, 1.84, Color(0.1, 0.38, 0.18))
		for e: float in [-1.0, 1.0]:
			for e2: float in [-1.0, 1.0]:
				_b(pt + e * 0.45, pf + e2 * 0.85, 0.33, 0.12, 0.66, 0.12, WOOD * 0.7)
		for k in 7:
			_cyl(pt + _rng.randf_range(-0.35, 0.35), pf + _rng.randf_range(-0.7, 0.7), 0.795, 0.028, 0.028, 0.05, 6,
				[Color(0.9, 0.2, 0.15), Color(0.95, 0.85, 0.2), CREAM][k % 3])
		_b(pt + 0.3, pf + 0.2, 0.81, 0.02, 0.02, 1.3, WOOD * 1.5)  # a cue left on it
		_b(pt, pf, G - 0.4, 0.5, 0.08, 1.4, _glow(Color(0.95, 0.85, 0.6)))
		_hide(r, pt, pf + 1.3)
		spots.append(Vector2(pt + 0.9, pf))
	else:
		spots = _free_spots(t_lo, t_hi, bar_f + 1.4, f1 - 0.9, door, 1.8)
		for p: Vector2 in spots:
			_table(p.x, p.y, Color(0.28, 0.16, 0.08), true)
			_cyl(p.x + 0.1, p.y - 0.1, 0.76, 0.038, 0.044, 0.13, 7, AMBER)
			_b(p.x, p.y, G - 0.5, 0.01, 0.8, 0.01, BLACK)
			_cyl(p.x, p.y, G - 1.05, 0.22, 0.08, 0.25, 8, _glow(Color(0.9, 0.6, 0.3)))
			_hide(r, p.x, p.y)
	var seats: Array = []
	for p2: Vector2 in spots:
		seats.append(Vector2(p2.x + 0.6, p2.y))
	r["customers"] = seats + [Vector2(t_end + s * 0.8, bar_f + 0.75), Vector2(t_end + s * 1.6, bar_f + 0.75)]


func _takeaway(r: Dictionary, a: float, b: float, f0: float, f1: float, door: float) -> void:
	var sd := _sides(a, b, door)
	var far: float = sd[0]
	var s: float = sd[1]
	var w := b - a
	var ty: String = r["type"]
	var cf := f0 + 2.3
	# The counter right across, from the far wall to the flap by the door.
	var cl := w - 0.15 - 1.0
	var t_end := far - s * (0.15 + cl)
	var front := Color(0.2, 0.36, 0.62) if ty == "chippy" else (Color(0.55, 0.1, 0.08) if ty in ["chicken", "kebab", "pizza"] else STEEL * 0.8)
	var flap := _counter(t_end, s, cl, cf, 0.7, front, Color(0.88, 0.88, 0.85))
	for k in int(cl / 0.3):  # tiles on its front
		_b(t_end + s * (0.15 + k * 0.3), cf + 0.355, 0.55, 0.01, 0.9, 0.005, front * (1.15 if k % 2 else 0.95))
	# The hot cabinet (chips, pies, battered fish) or the chiller (ice cream).
	var hc := t_end + s * cl * 0.62
	var hw := minf(cl * 0.5, 2.2)
	if ty in ["icecream", "bubbletea", "bakery"]:
		_b(hc, cf, 1.28, hw, 0.36, 0.6, Color(0.75, 0.85, 0.95, 0.85))
		for k in int(hw / 0.3):
			for j in 2:
				var tub: Color = [Color(0.95, 0.85, 0.75), Color(0.4, 0.22, 0.12), Color(0.95, 0.6, 0.7), Color(0.6, 0.85, 0.5), Color(0.95, 0.9, 0.5)][(k + j * 2) % 5]
				if ty == "bakery":
					tub = Color(0.75, 0.5, 0.22) * (1.0 + 0.2 * ((k + j) % 2))
				_b(hc - s * hw * 0.5 + s * (0.15 + k * 0.3), cf - 0.15 + j * 0.3, 1.16, 0.26, 0.08, 0.26, tub)
	else:
		_b(hc, cf - 0.02, 1.34, hw, 0.48, 0.5, STEEL * 0.6)
		_b(hc, cf + 0.235, 1.34, hw - 0.1, 0.4, 0.01, _glow(Color(1.0, 0.75, 0.4)))
		for k in int(hw / 0.35):
			var food := Color(0.85, 0.62, 0.25) if ty in ["chippy", "chicken"] else Color(0.6, 0.32, 0.12)
			_b(hc - s * hw * 0.5 + s * (0.2 + k * 0.35), cf - 0.02, 1.16, 0.28, 0.06, 0.3, food)
	_b(t_end + s * 0.4, cf, 1.2, 0.34, 0.2, 0.3, BLACK)                   # the till
	_cyl(t_end + s * 0.9, cf + 0.2, 1.1, 0.03, 0.03, 0.12, 6, Color(0.95, 0.95, 0.95))  # salt
	_cyl(t_end + s * 1.0, cf + 0.2, 1.1, 0.035, 0.03, 0.18, 6, Color(0.35, 0.18, 0.06))  # vinegar
	_cyl(t_end + s * 1.1, cf + 0.2, 1.1, 0.035, 0.03, 0.16, 6, Color(0.75, 0.1, 0.08))   # sauce
	# The kitchen along the back wall, by type.
	var kl := w - 0.6
	var kt := (a + b) * 0.5
	match ty:
		"kebab":
			# The spits by the pass, where the queue can see them turn.
			for k in mini(2, int(kl / 1.6)):
				var tk := t_end + s * (0.7 + k * 0.75)
				_b(tk, cf - 0.75, 0.55, 0.6, 1.1, 0.5, STEEL, true)
				_b(tk, cf - 1.0, 1.55, 0.5, 0.9, 0.05, _glow(Color(1.0, 0.35, 0.08)))
				_cyl(tk, cf - 0.72, 1.1, 0.012, 0.012, 1.0, 6, STEEL)
				_cyl(tk, cf - 0.72, 1.15, 0.13, 0.21, 0.72, 10, Color(0.42, 0.22, 0.1))
				_cyl(tk, cf - 0.72, 1.87, 0.08, 0.08, 0.04, 8, STEEL)
			_fryers(far - s * 0.3, -s, f0, minf(2.2, kl - 2.0))
		"pizza":
			var to := far - s * 1.0
			_b(to, f0 + 0.6, 0.5, 1.6, 1.0, 1.1, Color(0.45, 0.2, 0.12), true)
			_cyl(to, f0 + 0.6, 1.0, 0.75, 0.25, 0.75, 12, Color(0.55, 0.25, 0.15))
			_b(to, f0 + 1.13, 1.2, 0.5, 0.3, 0.02, _glow(Color(1.0, 0.45, 0.1)))
			_b(to - s * 1.4, f0 + 0.4, 0.45, 1.0, 0.9, 0.7, STEEL, true)  # the prep bench
			for k in 3:
				_cyl(to - s * (1.1 + k * 0.3), f0 + 0.4, 0.9, 0.14, 0.14, 0.02, 10, Color(0.9, 0.7, 0.35))
		"chinese", "curry", "dimsum":
			_b(kt, f0 + 0.45, 0.45, kl, 0.9, 0.8, STEEL, true)
			for k in int(kl / 0.8):
				_cyl(a + 0.7 + k * 0.8, f0 + 0.45, 0.9, 0.09, 0.24, 0.12, 10, BLACK)
				_b(a + 0.7 + k * 0.8, f0 + 0.45, 0.905, 0.12, 0.01, 0.12, _glow(Color(0.3, 0.5, 1.0)))
			_b(kt, f0 + 0.45, 2.35, kl, 0.4, 0.9, STEEL * 0.9)
			if ty != "curry":
				for k in 3:  # red lanterns
					_cyl(a + w * (0.25 + k * 0.25), (cf + f1) * 0.5, G - 0.65, 0.2, 0.2, 0.32, 10, _glow(Color(0.95, 0.15, 0.08)))
		"icecream", "bubbletea", "bakery":
			_b(kt, f0 + 0.3, 0.45, kl, 0.9, 0.6, CREAM, true)
			for row in 3:
				_b(kt, f0 + 0.15, 1.3 + row * 0.35, kl, 0.03, 0.28, WOOD)
				for k in int(kl / 0.25):
					var gc: Color = GOODS[(k + row * 2) % GOODS.size()]
					if ty == "bakery":
						gc = Color(0.7, 0.45, 0.2) * (0.9 + 0.2 * ((k + row) % 2))
					_cyl(a + 0.45 + k * 0.25, f0 + 0.15, 1.315 + row * 0.35, 0.07, 0.06, 0.18, 6, gc)
		"jerk", "patty":
			var tj := far - s * 1.0
			_b(tj, f0 + 0.5, 0.45, 1.4, 0.9, 0.8, BLACK, true)  # the drum grill
			_cyl(tj, f0 + 0.5, 0.9, 0.4, 0.4, 0.06, 12, Color(0.15, 0.15, 0.15))
			_b(tj, f0 + 0.5, 0.96, 1.0, 0.02, 0.5, _glow(Color(1.0, 0.3, 0.05)))
			_fryers(t_end + s * 0.8, s, f0, minf(2.2, kl - 2.0))
		_:
			_fryers(far - s * 0.3, -s, f0, kl - 0.3)
			if ty == "chippy":
				# The range's glass gantry: the chips and fish keeping warm.
				var gl := minf(kl - 0.4, 3.2)
				var gt := far - s * (0.3 + gl * 0.5)
				_b(gt, f0 + 0.55, 1.32, gl, 0.42, 0.35, Color(0.75, 0.85, 0.9, 0.85))
				_b(gt, f0 + 0.55, 1.15, gl * 0.95, 0.06, 0.3, Color(0.85, 0.62, 0.25))
				_b(gt, f0 + 0.55, 1.52, gl, 0.02, 0.3, _glow(Color(1.0, 0.75, 0.4)))
	# Above the counter's height: a steel splashback, a shelf of boxes and
	# tubs, heat lamps glowing over the pass.
	_b(kt, f0 + 0.03, 1.45, w - 0.3, 0.9, 0.03, STEEL * 1.1)
	_b(kt, f0 + 0.2, 1.75, w - 0.4, 0.03, 0.3, STEEL)
	for k in int((w - 0.6) / 0.35):
		var bx := a + 0.45 + k * 0.35
		if k % 3 == 0:
			_b(bx, f0 + 0.2, 1.84, 0.3, 0.15, 0.28, Color(0.92, 0.9, 0.85) if ty == "pizza" else Color(0.85, 0.8, 0.72))
		else:
			_cyl(bx, f0 + 0.2, 1.765, 0.07, 0.07, 0.14, 8, GOODS[(k + 3) % GOODS.size()] if k % 2 else STEEL)
	if ty not in ["icecream", "bubbletea", "bakery"]:
		_b(hc, cf - 0.05, 1.95, hw, 0.05, 0.25, STEEL * 0.7)
		_b(hc, cf - 0.05, 1.91, hw * 0.9, 0.02, 0.18, _glow(Color(1.0, 0.45, 0.15)))
		_b(hc - s * hw * 0.45, cf - 0.05, 1.6, 0.03, 0.7, 0.03, STEEL)
		_b(hc + s * hw * 0.45, cf - 0.05, 1.6, 0.03, 0.7, 0.03, STEEL)
	# The menu board, lit, with pictures.
	_b(kt, f0 + 0.04, 2.45, w * 0.8, 0.8, 0.04, _glow(Color(0.95, 0.9, 0.75)))
	for k in 6:
		_b(kt - w * 0.35 + k * w * 0.14, f0 + 0.07, 2.62, w * 0.11, 0.26, 0.02, _glow(GOODS[(k * 2) % GOODS.size()] * 0.8))
		_b(kt - w * 0.35 + k * w * 0.14, f0 + 0.07, 2.3, w * 0.1, 0.05, 0.02, Color(0.15, 0.1, 0.1))
	r["staff"] = _p(t_end + s * cl * 0.5, cf - 0.8, 0.0)
	r["face"] = _f
	r["lane_lo"] = cf + 0.8
	for k in 3:
		_hide(r, t_end + s * (0.5 + k * cl / 3.0), cf - 0.65, [Vector2(flap, cf + 0.9), Vector2(flap, cf - 0.7)])
	# The drinks fridge, then the seating along the far wall: bolted tables
	# and benches, a ledge with stools under the window.
	_b(far - s * 0.4, cf + 0.85, 0.95, 0.7, 1.9, 0.6, Color(0.9, 0.9, 0.9), true)
	_b(far - s * 0.76, cf + 0.85, 1.0, 0.02, 1.6, 0.5, _glow(Color(0.6, 0.85, 1.0)))
	var spots: Array[Vector2] = []
	spots.append(Vector2(clampf(door + s * 0.9, a + 0.8, b - 0.8), cf + 1.0))
	var fs := cf + 1.75
	while fs + 1.2 < f1 - 0.5:
		var tt := far - s * 0.5
		_b(tt, fs + 0.55, 0.74, 0.65, 0.04, 0.7, Color(0.85, 0.3, 0.15) if ty != "chippy" else Color(0.2, 0.45, 0.75))
		_cyl(tt, fs + 0.55, 0.0, 0.05, 0.05, 0.74, 6, STEEL)
		for e: float in [0.0, 1.1]:
			_b(far - s * 0.45, fs + e, 0.44, 0.75, 0.06, 0.32, Color(0.85, 0.3, 0.15) if ty != "chippy" else Color(0.2, 0.45, 0.75))
			_b(far - s * 0.45, fs + e, 0.22, 0.05, 0.44, 0.05, STEEL)
		_hide(r, tt, fs + 0.55)
		spots.append(Vector2(far - s * 0.9, fs + 0.55))
		fs += 1.5
	var ll := (far - s * 1.2 - door - s * 0.9) * s  # room for a ledge between the door and the tables
	if ll > 0.8:
		var lt := (door + s * 0.9 + far - s * 1.2) * 0.5
		if true:
			_b(lt, f1 - 0.3, 1.0, ll, 0.05, 0.35, WOOD)
			for k in int(ll / 0.7):
				_cyl(lt - ll * 0.5 + 0.35 + k * 0.7, f1 - 0.6, 0.0, 0.03, 0.03, 0.72, 6, BLACK)
				_cyl(lt - ll * 0.5 + 0.35 + k * 0.7, f1 - 0.6, 0.72, 0.17, 0.17, 0.05, 8, front)
	r["customers"] = spots


## A range of fryers from `t0` toward `s` along the back wall, `length` long.
func _fryers(t0: float, s: float, f0: float, length: float) -> void:
	if length < 1.0:
		return
	var n := int(length / 1.05)
	for k in n:
		var tu := t0 + s * (0.55 + k * 1.05)
		_b(tu, f0 + 0.45, 0.45, 1.0, 0.9, 0.8, STEEL, true)
		for e: float in [-0.24, 0.24]:
			_b(tu + e, f0 + 0.45, 0.905, 0.4, 0.012, 0.5, Color(0.55, 0.38, 0.08))  # oil
			_b(tu + e, f0 + 0.3, 1.0, 0.3, 0.12, 0.25, Color(0.4, 0.4, 0.42))       # a basket
			_b(tu + e, f0 + 0.6, 1.02, 0.03, 0.03, 0.3, BLACK)                       # its handle
	_b(t0 + s * (0.05 + n * 0.525), f0 + 0.45, 2.35, n * 1.05, 0.4, 0.9, STEEL * 0.9)  # the hood


func _cafe(r: Dictionary, a: float, b: float, f0: float, f1: float, door: float) -> void:
	var sd := _sides(a, b, door)
	var far: float = sd[0]
	var s: float = sd[1]
	var w := b - a
	var cl := clampf(w * 0.55, 1.8, w - 1.8)
	var cf := f0 + 1.4
	var t_end := far - s * (0.15 + cl)
	var flap := _counter(t_end, s, cl, cf, 0.6, WOOD, Color(0.85, 0.82, 0.75))
	var cc := t_end + s * cl * 0.35
	_b(cc, cf, 1.3, cl * 0.4, 0.4, 0.5, Color(0.8, 0.88, 0.95, 0.9))     # the cake display
	for k in int(cl * 0.4 / 0.25):
		_cyl(cc - s * cl * 0.2 + s * (0.13 + k * 0.25), cf, 1.12, 0.1, 0.1, 0.1, 8, [Color(0.55, 0.3, 0.15), Color(0.95, 0.85, 0.7), Color(0.85, 0.4, 0.5)][k % 3])
	_b(cc, cf - 0.02, 1.48, cl * 0.4, 0.02, 0.4, _glow(Color(1.0, 0.9, 0.7)))
	# The back counter: the machine, the grinder, cups.
	_b(t_end + s * cl * 0.5, f0 + 0.3, 0.45, cl, 0.9, 0.55, WOOD * 0.7, true)
	var tm := t_end + s * cl * 0.7
	_b(tm, f0 + 0.3, 1.15, 0.75, 0.5, 0.45, Color(0.7, 0.1, 0.08))
	_b(tm, f0 + 0.3, 1.42, 0.7, 0.04, 0.4, STEEL)
	_cyl(tm - s * 0.55, f0 + 0.3, 0.9, 0.08, 0.1, 0.4, 8, BLACK)
	for k in 5:
		_cyl(t_end + s * (0.2 + k * 0.12), f0 + 0.3, 0.9 + (k % 2) * 0.09, 0.045, 0.04, 0.09, 6, CREAM)
	# The chalkboard menu.
	_b(t_end + s * cl * 0.5, f0 + 0.05, 2.1, minf(cl, 2.4), 0.9, 0.03, Color(0.08, 0.1, 0.09))
	for k in 7:
		_b(t_end + s * cl * 0.5 - minf(cl, 2.4) * 0.4 + _rng.randf_range(0.0, minf(cl, 2.4) * 0.5), f0 + 0.07, 2.4 - k * 0.1, 0.4, 0.02, 0.01, CREAM * 0.9)
	r["staff"] = _p(t_end + s * cl * 0.5, f0 + 0.85, 0.0)
	r["face"] = _f
	r["lane_lo"] = cf + 0.7
	for k in 2:
		_hide(r, t_end + s * (0.5 + k * cl * 0.45), f0 + 0.85, [Vector2(flap, cf + 0.8), Vector2(flap, f0 + 0.85)])
	# A sofa by the window on the far side, a low table, plants; tables.
	var sof := f1 - 1.1
	_b(far - s * 0.4, sof, 0.25, 0.8, 0.5, 1.6, Color(0.25, 0.32, 0.4), true)
	_b(far - s * 0.12, sof, 0.65, 0.24, 0.5, 1.6, Color(0.22, 0.28, 0.36))
	_b(far - s * 1.2, sof, 0.2, 0.6, 0.4, 0.9, WOOD * 1.2)
	_hide(r, far - s * 1.2, sof - 0.7)
	for pf: float in [cf + 0.9, f1 - 0.35]:
		_cyl(far - s * 0.3, pf, 0.0, 0.16, 0.2, 0.35, 8, Color(0.6, 0.3, 0.15))
		_cyl(far - s * 0.3, pf, 0.35, 0.3, 0.05, 0.7, 7, Color(0.2, 0.45, 0.18))
	var lo := a if far == b else a + 1.2
	var hi := b - 1.2 if far == b else b
	var spots := _free_spots(lo, hi, cf + 1.4, f1 - 1.0, door, 1.6)
	for p: Vector2 in spots:
		_table(p.x, p.y, Color(0.85, 0.83, 0.78), false)
		_cyl(p.x + 0.1, p.y, 0.76, 0.05, 0.045, 0.08, 7, CREAM)
		_b(p.x, p.y, G - 0.5, 0.01, 0.8, 0.01, BLACK)
		_cyl(p.x, p.y, G - 1.0, 0.18, 0.06, 0.2, 8, _glow(Color(1.0, 0.85, 0.6)))
		_hide(r, p.x, p.y)
	var seats: Array = []
	for p2: Vector2 in spots:
		seats.append(Vector2(p2.x + 0.6, p2.y))
	seats.append(Vector2(far - s * 0.9, sof))
	r["customers"] = seats


func _shop(r: Dictionary, a: float, b: float, f0: float, f1: float, door: float) -> void:
	# The till by the window on the far side, the staff behind it with the
	# cigarette gantry at their back; aisles behind; fridges on the back
	# wall; papers (or the greengrocer's crates) by the door.
	var sd := _sides(a, b, door)
	var far: float = sd[0]
	var s: float = sd[1]
	var w := b - a
	var ty: String = r["type"]
	var tc := far - s * 1.05
	var c_lo := f1 - 2.5
	_b(tc, (c_lo + f1 - 0.45) * 0.5, 0.5, 0.6, 1.0, f1 - 0.45 - c_lo, WOOD, true)
	_b(tc, (c_lo + f1 - 0.45) * 0.5, 1.02, 0.7, 0.04, f1 - 0.4 - c_lo, Color(0.75, 0.72, 0.65))
	_b(tc, f1 - 1.6, 1.15, 0.3, 0.22, 0.35, BLACK)                        # the till
	_b(tc, f1 - 1.15, 1.06, 0.32, 0.04, 0.32, _glow(Color(0.3, 0.9, 0.4)) if ty != "chemist" else Color(0.8, 0.8, 0.8))  # scratchcards
	_b(far - s * 0.08, f1 - 1.5, 1.6, 0.1, 1.4, 1.8, BLACK)                # the gantry
	for row in 5:
		for k in 9:
			_b(far - s * 0.15, f1 - 2.3 + k * 0.2, 1.0 + row * 0.27, 0.05, 0.2, 0.16, GOODS[(k + row * 3) % GOODS.size()] * 0.85)
	r["staff"] = _p(far - s * 0.45, f1 - 1.5, 0.0)
	r["face"] = Vector3.ZERO + _t * -s
	r["staff_hide"] = Vector2(far - s * 0.45, f1 - 1.3)
	_hide(r, far - s * 0.45, f1 - 2.0, [Vector2(tc, c_lo - 0.6), Vector2(far - s * 0.45, c_lo - 0.4)])
	# Aisles running back from the front zone.
	var a_lo := f0 + 1.4
	var a_hi := f1 - 3.4
	var len := a_hi - a_lo
	if len >= 1.2:
		var t_lo := minf(door, far) + 1.2
		var t_hi := maxf(door, far) - 1.2
		var n := maxi(1, int((t_hi - t_lo) / 1.7) + 1)
		for k in n:
			var at := t_lo + (k * (t_hi - t_lo) / maxf(n - 1, 1) if n > 1 else (t_hi - t_lo) * 0.5)
			var fc := (a_lo + a_hi) * 0.5
			_b(at, fc, 0.8, 0.6, 1.6, len, Color(0.85, 0.85, 0.82), true)
			for lvl in 4:
				for sl in int(len / 0.32):
					var pc: Color = GOODS[(sl * 3 + lvl + k) % GOODS.size()]
					if ty == "chemist":
						pc = [Color(0.95, 0.95, 0.95), Color(0.3, 0.6, 0.85), Color(0.9, 0.4, 0.5)][(sl + lvl) % 3]
					for side: float in [-0.33, 0.33]:
						_b(at + side, a_lo + 0.17 + sl * 0.32, 0.25 + lvl * 0.4, 0.08, 0.26, 0.27, pc)
			_hide(r, at + 0.75, a_hi - 0.4)
			_hide(r, at - 0.75, a_lo + 0.6)
			# A crisps stand on its end.
			_b(at, a_hi + 0.3, 0.6, 0.55, 1.2, 0.4, Color(0.9, 0.75, 0.15))
	# Fridges on the back wall.
	_b((a + b) * 0.5, f0 + 0.4, 1.0, w - 0.4, 2.0, 0.7, Color(0.9, 0.9, 0.9), true)
	_b((a + b) * 0.5, f0 + 0.77, 1.1, w - 0.6, 1.6, 0.02, _glow(Color(0.7, 0.9, 1.0)))
	for k in int((w - 0.6) / 0.6):
		_b(a + 0.6 + k * 0.6, f0 + 0.775, 1.1, 0.03, 1.6, 0.02, STEEL)
		for lvl in 4:
			_b(a + 0.45 + k * 0.6, f0 + 0.6, 0.45 + lvl * 0.4, 0.2, 0.22, 0.2, GOODS[(k + lvl) % GOODS.size()])
	# By the door: papers, or fruit and veg in crates.
	var nt := (door + tc) * 0.5
	if absf(tc - door) > 2.4:
		if ty in ["grocer", "asiamart", "halal"]:
			for k in 3:
				_b(nt - 0.6 + k * 0.6, f1 - 0.7, 0.55, 0.55, 0.12, 0.45, WOOD * 1.3)
				for j in 6:
					_cyl(nt - 0.75 + k * 0.6 + (j % 3) * 0.15, f1 - 0.82 + (j / 3) * 0.22, 0.61, 0.06, 0.06, 0.08, 6,
						[Color(0.85, 0.15, 0.1), Color(0.95, 0.6, 0.1), Color(0.3, 0.65, 0.2)][k])
				_b(nt - 0.6 + k * 0.6, f1 - 0.7, 0.25, 0.04, 0.5, 0.04, WOOD)
		else:
			_b(nt, f1 - 0.4, 0.45, 1.0, 0.9, 0.35, WOOD)
			for k in 5:
				_b(nt - 0.4 + k * 0.2, f1 - 0.45, 0.92, 0.18, 0.04, 0.3, [CREAM, Color(0.85, 0.2, 0.15), CREAM, Color(0.2, 0.3, 0.6), CREAM][k])
	r["lane_lo"] = a_hi + 0.5 if len >= 1.2 else f0 + 1.2
	var spots: Array[Vector2] = []
	spots.append(Vector2(tc - s * 0.7, f1 - 1.6))
	if len >= 1.2:
		spots.append(Vector2(door + s * 1.2, (a_lo + a_hi) * 0.5))
	r["customers"] = spots


func _rails(r: Dictionary, a: float, b: float, f0: float, f1: float, door: float) -> void:
	# Clothes rails (records in bins, boards for the surf shop), shelves of
	# folded things, a mannequin in the window, a changing room, the till.
	var sd := _sides(a, b, door)
	var far: float = sd[0]
	var s: float = sd[1]
	var near: float = sd[2]
	var w := b - a
	var ty: String = r["type"]
	var pal: Array = SARIS if ty == "sari" else CLOTHES
	var tc := far - s * 1.1
	_b(tc, f0 + 1.5, 0.5, 1.8, 1.0, 0.6, WOOD * 0.8, true)  # the till counter
	_b(tc, f0 + 1.5, 1.02, 1.85, 0.04, 0.65, Color(0.8, 0.78, 0.72))
	_b(tc + s * 0.5, f0 + 1.5, 1.15, 0.3, 0.2, 0.3, BLACK)
	for row in 3:  # folded stacks behind
		_b(tc, f0 + 0.2, 0.9 + row * 0.5, 2.0, 0.03, 0.36, WOOD)
		for k in 6:
			_b(tc - 0.85 + k * 0.33, f0 + 0.2, 1.0 + row * 0.5, 0.28, 0.16, 0.3, pal[(k + row) % pal.size()])
	r["staff"] = _p(tc, f0 + 0.85, 0.0)
	r["face"] = _f
	_hide(r, tc + s * 0.3, f0 + 0.85, [Vector2(tc - s * 1.3, f0 + 1.5), Vector2(tc - s * 0.7, f0 + 0.85)])
	# The changing room in the back corner on the door side.
	var cr := near + s * 0.65
	_b(cr, f0 + 0.6, 1.05, 1.1, 2.1, 0.06, Color(0.4, 0.1, 0.15))
	_b(cr, f0 + 1.15, 2.12, 1.1, 0.04, 0.04, STEEL)
	_b(cr + s * 0.57, f0 + 0.6, 1.05, 0.05, 2.1, 1.1, wall_col(r))
	_hide(r, cr, f0 + 0.55)
	# The middle: rails, bins or boards.
	var t_lo: float
	var t_hi: float
	if far < near:
		t_lo = far + 0.6
		t_hi = door - 1.1
	else:
		t_lo = door + 1.1
		t_hi = far - 0.6
	var spots: Array[Vector2] = []
	var f_lo := f0 + 2.5
	var f_hi := f1 - 1.3
	var tt := t_lo + 0.3
	while tt <= t_hi - 0.3 and f_hi - f_lo > 1.0:
		var fc := (f_lo + f_hi) * 0.5
		var ln := f_hi - f_lo
		if ty == "records":
			_b(tt, fc, 0.45, 0.8, 0.9, ln, WOOD, true)
			for k in int(ln / 0.06):
				_b(tt, f_lo + 0.03 + k * 0.06, 0.98, 0.7, 0.2, 0.015, pal[k % pal.size()] if k % 4 else BLACK)
		elif ty == "surf" and tt > t_hi - 1.0:
			for k in int(ln / 0.4):
				_b(tt, f_lo + 0.2 + k * 0.4, 1.0, 0.55, 2.0, 0.07, PALETTE_SURF[k % PALETTE_SURF.size()])
		else:
			# Rails of 1.4 m with gaps to walk through.
			var rf := f_lo
			while rf + 1.4 <= f_hi + 0.01:
				for e: float in [0.0, 1.4]:
					_b(tt, rf + e, 0.72, 0.035, 1.44, 0.035, STEEL)
					_b(tt, rf + e, 0.02, 0.4, 0.03, 0.06, STEEL)
				_b(tt, rf + 0.7, 1.43, 0.025, 0.025, 1.4, STEEL)
				for k in int(1.3 / 0.085):
					var gh := 0.65 + 0.2 * float((k * 7 + int(rf * 5.0)) % 3) / 2.0
					_b(tt, rf + 0.08 + k * 0.085, 1.4 - gh * 0.5, 0.4, gh, 0.03, pal[(k / 2 + int(tt * 3.0) + int(rf)) % pal.size()])
				rf += 2.0
		_hide(r, tt + 0.55, fc)
		spots.append(Vector2(tt + 0.6, fc + 0.4))
		tt += 1.3
	# A mannequin in the window on the far side.
	var mq := far - s * 0.6
	_cyl(mq, f1 - 0.45, 0.0, 0.18, 0.18, 0.04, 8, BLACK)
	_cyl(mq, f1 - 0.45, 0.04, 0.015, 0.015, 0.9, 6, STEEL)
	_cyl(mq, f1 - 0.45, 0.9, 0.16, 0.2, 0.6, 8, pal[2])
	_cyl(mq, f1 - 0.45, 1.5, 0.06, 0.06, 0.1, 6, CREAM)
	_cyl(mq, f1 - 0.45, 1.6, 0.1, 0.08, 0.22, 8, CREAM)
	r["lane_lo"] = f0 + 2.2
	r["customers"] = spots


const PALETTE_SURF := [Color(0.95, 0.5, 0.15), Color(0.2, 0.6, 0.8), Color(0.95, 0.9, 0.8), Color(0.85, 0.2, 0.25)]


func wall_col(r: Dictionary) -> Color:
	return (WALLS.get(str(r["cat"]), WALLS["shop"]) as Array)[0]


func _counter_shop(r: Dictionary, a: float, b: float, f0: float, f1: float, door: float) -> void:
	# Glass display counters, a wall of goods by type (phones, liquids,
	# guitars and tellies, printers, drawers of herbs, clutter).
	var sd := _sides(a, b, door)
	var far: float = sd[0]
	var s: float = sd[1]
	var w := b - a
	var ty: String = r["type"]
	var cl := clampf(w - 1.9, 1.6, 4.5)
	var cf := f0 + 1.7
	var t_end := far - s * (0.15 + cl)
	var flap := _counter(t_end, s, cl, cf, 0.6, Color(0.2, 0.2, 0.24), Color(0.7, 0.8, 0.85, 0.9))
	_b(t_end + s * cl * 0.5, cf, 0.85, cl - 0.1, 0.02, 0.5, _glow(Color(0.8, 0.85, 0.9)))
	for k in int(cl / 0.3):
		var gc: Color = GOODS[k % GOODS.size()]
		_b(t_end + s * (0.15 + k * 0.3), cf, 0.9, 0.16, 0.06, 0.1, gc if ty != "pawn" else BRASS)
	var wl := w - 0.4
	var wt := (a + b) * 0.5
	match ty:
		"phone":
			_b(wt, f0 + 0.05, 1.6, wl, 1.6, 0.04, Color(0.85, 0.85, 0.85))
			for row in 4:
				for k in int(wl / 0.3):
					_b(a + 0.35 + k * 0.3, f0 + 0.09, 1.0 + row * 0.38, 0.1, 0.2, 0.02, BLACK)
					_b(a + 0.35 + k * 0.3, f0 + 0.1, 1.0 + row * 0.38, 0.085, 0.17, 0.01, _glow(GOODS[(k + row) % GOODS.size()] * 0.7))
		"vape", "herbal":
			for row in 5:
				_b(wt, f0 + 0.15, 0.7 + row * 0.38, wl, 0.03, 0.28, WOOD if ty == "herbal" else Color(0.15, 0.15, 0.18))
				for k in int(wl / 0.12):
					var gc2: Color = GOODS[(k * 7 + row) % GOODS.size()]
					if ty == "herbal":
						_b(a + 0.26 + k * 0.12, f0 + 0.12, 0.84 + row * 0.38, 0.1, 0.22, 0.2, WOOD * (0.9 + 0.2 * ((k + row) % 2)))
					else:
						_cyl(a + 0.26 + k * 0.12, f0 + 0.15, 0.715 + row * 0.38, 0.025, 0.02, 0.1, 6, _glow(gc2) if k % 4 == 0 else gc2)
		"print":
			for k in mini(2, int(wl / 1.4)):
				var pt := far - s * (0.9 + k * 1.4)
				_b(pt, f0 + 0.5, 0.6, 1.2, 1.2, 0.8, Color(0.85, 0.85, 0.82), true)
				_b(pt, f0 + 0.5, 1.22, 1.0, 0.04, 0.6, Color(0.95, 0.95, 0.95))
				_b(pt, f0 + 0.91, 0.95, 0.15, 0.08, 0.02, _glow(Color(0.3, 0.9, 0.4)))
		_:  # pawn and antiques: guitars, tellies, clocks, a lamp
			for k in int(wl / 0.5):
				var gt := a + 0.45 + k * 0.5
				if k % 3 == 0:
					_b(gt, f0 + 0.12, 1.4, 0.32, 0.4, 0.08, [Color(0.6, 0.2, 0.1), Color(0.1, 0.1, 0.1), Color(0.8, 0.6, 0.3)][k % 3])
					_b(gt, f0 + 0.12, 1.95, 0.05, 0.7, 0.04, WOOD)
				elif k % 3 == 1:
					_b(gt, f0 + 0.2, 0.9, 0.42, 0.32, 0.3, BLACK)
					_b(gt, f0 + 0.36, 0.9, 0.36, 0.26, 0.01, Color(0.15, 0.2, 0.22))
				else:
					_cyl(gt, f0 + 0.1, 2.1, 0.14, 0.14, 0.04, 10, CREAM if ty == "pawn" else WOOD)
			if ty == "antiques":
				_cyl(far - s * 0.5, f1 - 0.8, 0.0, 0.2, 0.05, 1.4, 6, BRASS)
				_cyl(far - s * 0.5, f1 - 0.8, 1.4, 0.15, 0.32, 0.3, 8, _glow(Color(0.95, 0.75, 0.45)))
				_b(far - s * 1.3, f1 - 1.0, 0.45, 0.6, 0.9, 0.6, WOOD * 1.2, true)  # a dresser
	r["staff"] = _p(t_end + s * cl * 0.5, f0 + 0.95, 0.0)
	r["face"] = _f
	r["lane_lo"] = cf + 0.7
	for k in 2:
		_hide(r, t_end + s * (0.5 + k * cl * 0.45), f0 + 1.0, [Vector2(flap, cf + 0.8), Vector2(flap, f0 + 1.0)])
	# A display case down the far wall.
	if f1 - 0.8 - (cf + 1.0) > 1.0:
		var ln := f1 - 0.8 - (cf + 1.0)
		_b(far - s * 0.35, cf + 1.0 + ln * 0.5, 0.5, 0.5, 1.0, ln, Color(0.2, 0.2, 0.24), true)
		_b(far - s * 0.35, cf + 1.0 + ln * 0.5, 1.02, 0.5, 0.04, ln, Color(0.7, 0.8, 0.85, 0.9))
		_b(far - s * 0.35, cf + 1.0 + ln * 0.5, 0.86, 0.42, 0.02, ln - 0.1, _glow(Color(0.8, 0.85, 0.9)))
	var spots: Array[Vector2] = []
	spots.append(Vector2(t_end + s * cl * 0.5, cf + 0.8))
	spots.append(Vector2(far - s * 1.0, (cf + f1) * 0.5 + 0.4))
	# A display table in the middle (stands of goods), out of the door's lane.
	var mt2 := (door + s * 1.4 + far - s * 1.1) * 0.5
	if (far - s * 1.1 - door - s * 1.4) * s > 1.0 and f1 - 1.2 - (cf + 1.2) > 1.0:
		var mf2 := (cf + 1.2 + f1 - 1.2) * 0.5
		_b(mt2, mf2, 0.45, 0.9, 0.9, 1.2, Color(0.9, 0.9, 0.9), true)
		for k in 6:
			var gt2 := mt2 - 0.25 + (k % 2) * 0.5
			var gf2 := mf2 - 0.4 + (k / 2) * 0.4
			_b(gt2, gf2, 0.95, 0.12, 0.1, 0.1, BLACK)
			_b(gt2, gf2, 1.08, 0.07, 0.16, 0.012, _glow(GOODS[k % GOODS.size()] * 0.7) if ty in ["phone", "vape"] else GOODS[k % GOODS.size()])
		_hide(r, mt2 + s * 0.75, mf2)
	r["customers"] = spots


func _office(r: Dictionary, a: float, b: float, f0: float, f1: float, door: float) -> void:
	# Desks with screens, chairs, boards of houses (rooms) on the walls,
	# cards hung in the window, a water cooler, a plant.
	var sd := _sides(a, b, door)
	var far: float = sd[0]
	var s: float = sd[1]
	var near: float = sd[2]
	var w := b - a
	var d := f1 - f0
	var spots: Array[Vector2] = []
	var nd := clampi(int((d - 2.0) / 1.9), 1, 3)
	for k in nd:
		var fd := f0 + 1.0 + k * 1.9
		var td := far - s * 1.0
		_b(td, fd, 0.74, 1.4, 0.04, 0.75, Color(0.85, 0.85, 0.82))
		_b(td, fd, 0.37, 1.35, 0.74, 0.04, Color(0.3, 0.3, 0.32), true)
		_b(td, fd - 0.2, 1.0, 0.5, 0.32, 0.03, BLACK)
		_b(td, fd - 0.18, 1.0, 0.45, 0.27, 0.01, _glow(Color(0.65, 0.8, 0.95)))
		_b(td, fd + 0.1, 0.77, 0.45, 0.02, 0.15, BLACK)
		_cyl(td, fd + 0.65, 0.0, 0.25, 0.04, 0.05, 5, BLACK)
		_b(td, fd + 0.65, 0.48, 0.48, 0.08, 0.45, Color(0.2, 0.22, 0.28))
		_b(td, fd + 0.88, 0.8, 0.45, 0.55, 0.06, Color(0.2, 0.22, 0.28))
		_hide(r, td, fd + 0.05)
		spots.append(Vector2(td - s * 0.9, fd + 0.6))
	r["staff"] = _p(far - s * 1.0, f0 + 0.45, 0.0)
	r["face"] = _f
	r["staff_hide"] = Vector2(far - s * 1.0, f0 + 1.0)
	# Boards of properties on the near wall (over the lane) and the back.
	for wall_t: float in [near]:
		var inward := signf((a + b) * 0.5 - wall_t)
		_b(wall_t + inward * 0.04, (f0 + f1) * 0.5, 1.6, 0.03, 1.0, d - 2.0, Color(0.9, 0.9, 0.88))
		for k in int((d - 2.2) / 0.45):
			for row in 2:
				_b(wall_t + inward * 0.06, f0 + 1.2 + k * 0.45, 1.35 + row * 0.5, 0.01, 0.38, 0.36, CREAM)
				_b(wall_t + inward * 0.065, f0 + 1.2 + k * 0.45, 1.42 + row * 0.5, 0.01, 0.18, 0.3, [Color(0.6, 0.3, 0.2), Color(0.5, 0.6, 0.7), Color(0.4, 0.5, 0.3)][(k + row) % 3])
	for k in int((w - 1.6) / 0.5):  # cards hung in the window
		var tw := minf(a, b) + 0.5 + k * 0.5
		if absf(tw - door) < 0.8:
			continue
		_b(tw, f1 - 0.12, 2.15, 0.01, 0.6, 0.01, STEEL)
		_b(tw, f1 - 0.12, 1.65, 0.4, 0.5, 0.02, _glow(Color(0.95, 0.95, 0.9)))
	_cyl(far - s * 0.3, f1 - 0.5, 0.0, 0.15, 0.15, 0.9, 8, Color(0.9, 0.9, 0.9))
	_cyl(far - s * 0.3, f1 - 0.5, 0.9, 0.14, 0.14, 0.4, 8, Color(0.55, 0.75, 0.95, 0.8))
	_cyl(near + s * 0.3, f0 + 0.35, 0.0, 0.16, 0.2, 0.35, 8, Color(0.6, 0.3, 0.15))
	_cyl(near + s * 0.3, f0 + 0.35, 0.35, 0.35, 0.05, 1.0, 7, Color(0.2, 0.45, 0.18))
	r["customers"] = spots


func _florist(r: Dictionary, a: float, b: float, f0: float, f1: float, door: float) -> void:
	var sd := _sides(a, b, door)
	var far: float = sd[0]
	var s: float = sd[1]
	var w := b - a
	var cl := clampf(w * 0.45, 1.4, w - 1.8)
	var cf := f0 + 1.3
	var t_end := far - s * (0.15 + cl)
	var flap := _counter(t_end, s, cl, cf, 0.6, WOOD * 1.2, Color(0.85, 0.85, 0.82))
	_cyl(t_end + s * 0.4, cf, 1.08, 0.08, 0.08, 0.6, 10, Color(0.85, 0.8, 0.7))  # the paper roll
	_b(t_end + s * cl * 0.5, f0 + 0.08, 1.2, cl, 2.0, 0.06, Color(0.75, 0.88, 0.95, 0.8))  # the cold room's glass
	_b(t_end + s * cl * 0.5, f0 + 0.1, 1.2, cl * 0.9, 1.8, 0.02, _glow(Color(0.75, 0.9, 1.0) * 0.6))
	r["staff"] = _p(t_end + s * cl * 0.5, f0 + 0.7, 0.0)
	r["face"] = _f
	r["lane_lo"] = cf + 0.7
	_hide(r, t_end + s * cl * 0.6, f0 + 0.7, [Vector2(flap, cf + 0.8), Vector2(flap, f0 + 0.7)])
	# Tiered stands of buckets down the far wall and under the window.
	var spots: Array[Vector2] = []
	var fs := cf + 0.9
	while fs < f1 - 0.6:
		for tier in 3:
			var tt := far - s * (0.25 + tier * 0.3)
			var ty := 0.2 + (2 - tier) * 0.3
			_b(tt, fs, ty - 0.03, 0.3, 0.04, 0.5, WOOD)
			_cyl(tt, fs, ty, 0.11, 0.13, 0.22, 8, Color(0.25, 0.3, 0.35))
			for k in 5:
				var fc2: Color = FLOWERS[(k + tier + int(fs * 2.0)) % FLOWERS.size()]
				_b(tt + _rng.randf_range(-0.08, 0.08), fs + _rng.randf_range(-0.08, 0.08), ty + 0.5 + _rng.randf_range(0.0, 0.15), 0.01, 0.5, 0.01, Color(0.2, 0.45, 0.15))
				_b(tt + _rng.randf_range(-0.1, 0.1), fs + _rng.randf_range(-0.1, 0.1), ty + 0.78 + _rng.randf_range(0.0, 0.15), 0.1, 0.08, 0.1, fc2)
		fs += 0.55
	_hide(r, far - s * 1.2, (cf + f1) * 0.5)
	spots.append(Vector2(far - s * 1.3, (cf + f1) * 0.5 + 0.3))
	# A table of bouquets and pots in the middle.
	var mt3 := (door + s * 1.3 + far - s * 1.2) * 0.5
	if (far - s * 1.2 - door - s * 1.3) * s > 1.0:
		var mf3 := (cf + 1.0 + f1 - 0.8) * 0.5
		_b(mt3, mf3, 0.4, 0.8, 0.8, 1.4, WOOD * 1.1, true)
		for k in 8:
			var pt3 := mt3 - 0.2 + (k % 2) * 0.4
			var pf3 := mf3 - 0.55 + (k / 2) * 0.37
			_cyl(pt3, pf3, 0.8, 0.09, 0.11, 0.15, 8, Color(0.55, 0.28, 0.15))
			_cyl(pt3, pf3, 0.95, 0.13, 0.04, 0.3, 7, Color(0.2, 0.45, 0.15))
			_b(pt3, pf3, 1.18, 0.12, 0.08, 0.12, FLOWERS[k % FLOWERS.size()])
		_hide(r, mt3 + s * 0.65, mf3)
	r["customers"] = spots


func _bookies(r: Dictionary, a: float, b: float, f0: float, f1: float, door: float) -> void:
	var sd := _sides(a, b, door)
	var far: float = sd[0]
	var s: float = sd[1]
	var w := b - a
	for k in int(w / 1.3):
		_b(a + 0.65 + k * 1.3, f0 + 0.06, 2.1, 1.1, 0.65, 0.05, BLACK)
		_b(a + 0.65 + k * 1.3, f0 + 0.09, 2.1, 1.0, 0.56, 0.01, _glow(Color(0.3, 0.8, 0.4) if k % 2 else Color(0.9, 0.85, 0.3)))
	_b(far - s * 0.6, f0 + 1.0, 0.55, 1.0, 1.1, 1.6, WOOD * 0.8, true)
	_b(far - s * 0.6, f0 + 1.0, 1.7, 1.0, 1.0, 0.02, Color(0.7, 0.8, 0.85, 0.6))  # the screen over it
	r["staff"] = _p(far - s * 0.6, f0 + 0.3, 0.0)
	r["face"] = _f
	r["staff_hide"] = Vector2(far - s * 0.6, f0 + 0.3)
	# The machines on the far wall, the shelf and stools along the near.
	for k in 2:
		var fm := f0 + 2.2 + k * 0.8
		if fm > f1 - 1.0:
			break
		_b(far - s * 0.35, fm, 0.85, 0.6, 1.7, 0.6, Color(0.1, 0.12, 0.18), true)
		_b(far - s * 0.66, fm, 1.2, 0.02, 0.55, 0.45, _glow(Color(0.95, 0.3, 0.2) if k else Color(0.3, 0.6, 1.0)))
		_hide(r, far - s * 0.35, fm + 0.65)
	var near: float = sd[2]
	_b(near + s * 0.35, (f0 + f1) * 0.5, 1.05, 0.5, 0.05, (f1 - f0) * 0.6, Color(0.2, 0.2, 0.22))
	var spots: Array[Vector2] = []
	spots.append(Vector2(near + s * 0.9, f0 + 1.6))
	spots.append(Vector2((a + b) * 0.5, f0 + 1.4))
	r["customers"] = spots
	for p: Vector2 in spots:
		_cyl(p.x, p.y + 0.4, 0.0, 0.03, 0.03, 0.7, 6, BLACK)
	_hide(r, near + s * 0.4, (f0 + f1) * 0.5)


func _launderette(r: Dictionary, a: float, b: float, f0: float, f1: float, door: float) -> void:
	var sd := _sides(a, b, door)
	var far: float = sd[0]
	var s: float = sd[1]
	var d := f1 - f0
	for k in int((d - 1.6) / 0.75):
		var fc := f0 + 0.5 + k * 0.75
		_b(far - s * 0.4, fc, 0.45, 0.7, 0.9, 0.7, Color(0.92, 0.92, 0.9), true)
		_b(far - s * 0.76, fc, 0.5, 0.02, 0.42, 0.42, Color(0.1, 0.12, 0.15))
		_b(far - s * 0.765, fc, 0.5, 0.01, 0.3, 0.3, Color(0.4, 0.55, 0.7) if k % 3 else Color(0.85, 0.4, 0.3))  # a wash going round
		_b(far - s * 0.4, fc, 1.35, 0.7, 0.85, 0.7, Color(0.85, 0.85, 0.83), true)
		_b(far - s * 0.76, fc, 1.4, 0.02, 0.38, 0.38, Color(0.15, 0.17, 0.2))
	var near: float = sd[2]
	_b((a + b) * 0.5, f0 + 0.35, 0.45, 1.2, 0.06, 0.45, WOOD)  # the bench along the back
	_b((a + b) * 0.5, f0 + 0.6, 0.85, 1.6, 0.9, 0.8, Color(0.85, 0.85, 0.83), true)  # the folding table
	r["staff"] = _p((a + b) * 0.5, f0 + 0.3, 0.0)
	r["face"] = _f
	r["staff_hide"] = Vector2((a + b) * 0.5, f0 + 0.3)
	_hide(r, (a + b) * 0.5 + 0.6, f0 + 0.3)
	_hide(r, far - s * 1.0, f1 - 1.4)
	var spots: Array[Vector2] = []
	spots.append(Vector2((near + far) * 0.5, (f0 + f1) * 0.5))
	r["customers"] = spots


func _barber(r: Dictionary, a: float, b: float, f0: float, f1: float, door: float) -> void:
	var w := b - a
	var ty: String = r["type"]
	_b((a + b) * 0.5, f0 + 0.05, 1.6, w - 0.6, 1.0, 0.03, _glow(Color(0.75, 0.8, 0.85)))  # mirrors
	_b((a + b) * 0.5, f0 + 0.15, 0.9, w - 0.6, 0.06, 0.25, Color(0.85, 0.85, 0.85))       # the shelf
	for k in int((w - 0.6) / 0.25):
		_cyl(a + 0.4 + k * 0.25, f0 + 0.15, 0.93, 0.03, 0.025, 0.14, 6, GOODS[k % GOODS.size()])
	var spots: Array[Vector2] = []
	for k in mini(3, int((w - 0.6) / 1.3)):
		var tx := a + 0.95 + k * 1.3
		if ty in ["nails"]:
			_b(tx, f0 + 1.0, 0.74, 1.0, 0.04, 0.5, CREAM)
			_b(tx, f0 + 1.0, 0.37, 0.95, 0.74, 0.04, Color(0.85, 0.8, 0.8), true)
			_b(tx, f0 + 1.0, 0.95, 0.3, 0.05, 0.2, _glow(Color(0.7, 0.5, 1.0)))
			spots.append(Vector2(tx, f0 + 1.6))
		else:
			_cyl(tx, f0 + 0.9, 0.0, 0.25, 0.2, 0.45, 8, BLACK)
			_b(tx, f0 + 0.9, 0.55, 0.6, 0.12, 0.55, Color(0.55, 0.08, 0.06) if ty != "tattoo" else BLACK)
			_b(tx, f0 + 1.15, 0.95, 0.6, 0.7, 0.1, Color(0.55, 0.08, 0.06) if ty != "tattoo" else BLACK)
			spots.append(Vector2(tx, f0 + 0.9))
		_hide(r, tx + 0.55, f0 + 0.45)
	# The waiting bench by the window, a pole by the door.
	var sd := _sides(a, b, door)
	var far: float = sd[0]
	var s: float = sd[1]
	_b(far - s * 0.35, f1 - 1.4, 0.45, 0.5, 0.08, 1.6, Color(0.55, 0.08, 0.06))
	_b(far - s * 0.12, f1 - 1.4, 0.75, 0.06, 0.6, 1.6, Color(0.55, 0.08, 0.06))
	_b(far - s * 0.55, f1 - 1.4, 0.5, 0.4, 0.03, 0.6, Color(0.9, 0.9, 0.85))  # magazines
	r["staff"] = _p(a + 0.95, f0 + 1.6, 0.0)
	r["face"] = -_f
	r["customers"] = spots.slice(0, 1) + [Vector2(far - s * 0.45, f1 - 1.4)]


func _arcade(r: Dictionary, a: float, b: float, f0: float, f1: float, door: float) -> void:
	var w := b - a
	var neon := [Color(1.0, 0.2, 0.6), Color(0.2, 0.9, 1.0), Color(1.0, 0.8, 0.2), Color(0.5, 1.0, 0.4)]
	for k in int((f1 - f0 - 1.4) / 0.9):
		for sx: float in [a + 0.35, b - 0.35]:
			var fc := f0 + 0.6 + k * 0.9
			if absf(sx - door) < 0.9 and fc > f1 - 1.6:
				continue
			var inward := 1.0 if sx < (a + b) * 0.5 else -1.0
			_b(sx, fc, 0.85, 0.65, 1.7, 0.75, Color(0.08, 0.06, 0.12), true)
			_b(sx + inward * 0.33, fc, 1.25, 0.02, 0.5, 0.55, _glow(neon[(k + int(sx)) % 4]))
			_b(sx + inward * 0.35, fc, 0.95, 0.1, 0.06, 0.6, BLACK)  # the controls
			if k % 2 == 0:
				_hide(r, sx + inward * 0.75, fc + 0.45)
	_b((a + b) * 0.5, f0 + 0.05, 2.9, w - 0.4, 0.08, 0.04, _glow(Color(1.0, 0.2, 0.6)))
	_b((a + b) * 0.5, f0 + 0.8, 0.5, 1.4, 1.0, 0.6, Color(0.95, 0.75, 0.2), true)  # the change counter
	r["staff"] = _p((a + b) * 0.5, f0 + 0.3, 0.0)
	r["face"] = _f
	r["staff_hide"] = Vector2((a + b) * 0.5, f0 + 0.3)
	var spots: Array[Vector2] = []
	spots.append(Vector2(a + 1.1, f0 + 1.5))
	spots.append(Vector2(b - 1.1, f0 + 2.4))
	r["customers"] = spots


## A table with two chairs (or stools), centred at (t, f).
func _table(t: float, f: float, col: Color, round_top: bool) -> void:
	_cyl(t, f, 0.0, 0.05, 0.05, 0.72, 6, BLACK)
	if round_top:
		_cyl(t, f, 0.72, 0.4, 0.4, 0.04, 10, col)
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


# --- Panic indoors ------------------------------------------------------------

## Where someone in room `ri` goes when it goes wrong: {"mode": "hide" or
## "out", "path": world points, "spot": index into hides (-1 none)}. Staff
## duck behind their counter; customers run out unless the danger is at the
## door or inside (or they lose their nerve), else they hide.
func plan(ri: int, me: Vector3, threat: Vector3, staff: bool, rng: RandomNumberGenerator) -> Dictionary:
	if ri < 0 or ri >= rooms.size():
		return {}
	var r: Dictionary = rooms[ri]
	var m := local_tf(me)
	var th := local_tf(threat)
	if staff and r.has("staff_hide"):
		var sh: Vector2 = r["staff_hide"]
		return {"mode": "hide", "path": [_p(sh.x, sh.y, 0.0)], "spot": -1}
	var ex_in: Vector2 = r["exit_in"]
	var ex_out: Vector2 = r["exit_out"]
	var in_room := th.x > float(r["a"]) - 0.3 and th.x < float(r["b"]) + 0.3 and th.y < float(r["f1"]) + 0.5
	var at_door := th.distance_to(ex_out) < 5.0 or th.distance_to(ex_in) < 3.0
	if not in_room and not at_door and rng.randf() < Tuning.number("interior.out_chance", 0.6):
		return {"mode": "out", "path": [_lane(r, m), _p(ex_in.x, ex_in.y, 0.0), _p(ex_out.x, ex_out.y, 0.0)], "spot": -1}
	return _hide_plan(r, m, th)


## The best free hiding place for someone at `m` with the danger at `th`
## (room coordinates); claims it.
func _hide_plan(r: Dictionary, m: Vector2, th: Vector2) -> Dictionary:
	var hides: Array = r["hides"]
	var claimed: Dictionary = r["claimed"]
	var best := -1
	var bs := -INF
	for i in hides.size():
		if claimed.has(i):
			continue
		var at: Vector2 = hides[i]["at"]
		var sc := at.distance_to(th) * 0.7 - at.distance_to(m)
		if sc > bs:
			bs = sc
			best = i
	if best < 0:
		# Nowhere left: down where they stand.
		return {"mode": "hide", "path": [_p(m.x, m.y, 0.0)], "spot": -1}
	claimed[best] = true
	var h: Dictionary = hides[best]
	var path: Array = []
	var via: Array = h["via"]
	var at2: Vector2 = h["at"]
	if not via.is_empty() or m.distance_to(at2) > 2.2:
		path.append(_lane(r, m))
	for v: Vector2 in via:
		path.append(_p(v.x, v.y, 0.0))
	path.append(_p(at2.x, at2.y, 0.0))
	return {"mode": "hide", "path": path, "spot": best}


## Someone coming in from the street (fled to this door): in through the
## door, then hide.
func plan_from_door(ri: int, threat: Vector3) -> Dictionary:
	var r: Dictionary = rooms[ri]
	var ex_in: Vector2 = r["exit_in"]
	var ex_out: Vector2 = r["exit_out"]
	var pl := _hide_plan(r, ex_in, local_tf(threat))
	var path: Array = [_p(ex_out.x, ex_out.y - 1.0, 0.0), _p(ex_in.x, ex_in.y, 0.0)]
	path.append_array(pl["path"])
	pl["path"] = path
	return pl


## The door's lane at the depth of `m` (the walk in from the door is kept
## clear of furniture).
func _lane(r: Dictionary, m: Vector2) -> Vector3:
	var ex_in: Vector2 = r["exit_in"]
	return _p(ex_in.x, clampf(m.y, float(r["lane_lo"]), ex_in.y), 0.0)


func release(ri: int, spot: int) -> void:
	if ri >= 0 and ri < rooms.size() and spot >= 0:
		(rooms[ri]["claimed"] as Dictionary).erase(spot)


## The room whose door is at street point `p` (a door from CityChunk.doors,
## given at the shop unit's middle): [Interior, room index] or [].
static func room_at_door(tree: SceneTree, p: Vector3) -> Array:
	for n in tree.get_nodes_in_group("interiors"):
		var it := n as Interior
		if it == null or not it.built or not is_instance_valid(it.building):
			continue
		if it._c.distance_to(p) > 40.0:
			continue
		var m := it.local_tf(p)
		for i in it.rooms.size():
			var r: Dictionary = it.rooms[i]
			if m.x > float(r["a"]) - 0.3 and m.x < float(r["b"]) + 0.3 and absf(m.y - (float(r["f1"]) + 0.9)) < 1.6:
				return [it, i]
	return []


# --- People -------------------------------------------------------------------

func _process(dt: float) -> void:
	_check -= dt
	if _check > 0.0:
		return
	_check = 0.5
	var cam := get_viewport().get_camera_3d()
	if cam == null:
		return
	var dist := cam.global_position.distance_to(_c)
	if not built:
		if dist > Tuning.number("interior.build_m", 90.0):
			return
		if _built_frame == Engine.get_process_frames():
			_check = 0.0  # one room a frame: try again next frame
			return
		_built_frame = Engine.get_process_frames()
		ensure_built()
		return
	var near := dist < Tuning.number("city.inside_people_m", 28.0)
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
	for ri in rooms.size():
		var r: Dictionary = rooms[ri]
		(r["claimed"] as Dictionary).clear()
		if r.has("staff"):
			var p: Vector3 = r["staff"]
			p.y = _c.y + 0.02
			var face: Vector3 = r.get("face", _f)
			if face.length() < 0.1:
				face = _f
			if Civilian.spot_is_clear(space, p):
				var who := Civilian.spawn(parent, Ragdoll.random_civilian(_rng), Transform3D(Basis(Vector3.UP, atan2(face.x, face.z)), p))
				who.set_activity("look", 99999.0, p + face * 2.0)
				_indoors(who, ri, true)
		var spots: Array = r.get("customers", [])
		var order: Array = range(spots.size())
		for i in order.size():  # a different few each visit
			var j := _rng.randi_range(i, order.size() - 1)
			var tmp: int = order[i]
			order[i] = order[j]
			order[j] = tmp
		var n := mini(spots.size(), _rng.randi_range(1, 3))
		for i in n:
			var sp: Vector2 = spots[order[i]]
			var cp := _p(sp.x, sp.y, 0.0)
			cp.y = _c.y + 0.02
			if Civilian.spot_is_clear(space, cp):
				var look := (r["staff"] as Vector3) if r.has("staff") else _c
				var who2 := Civilian.spawn(parent, Ragdoll.random_civilian(_rng), Transform3D(Basis(), cp))
				who2.set_activity("chat" if r["cat"] in ["bar", "cafe"] else "look", 99999.0, look)
				_indoors(who2, ri, false)


func _indoors(who: Civilian, ri: int, staff: bool) -> void:
	who.set_meta("indoors", true)
	who.indoor = self
	who.room_i = ri
	who.is_staff = staff
	_people.append(weakref(who.ragdoll))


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
