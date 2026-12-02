class_name BuildingTrim
extends RefCounted
## Real silhouettes for the city's boxes (owner: "buildings are just kinda
## squares"): a cornice and a roof parapet, ledges between storeys, a
## shopfront sign band and awnings at street level, and rooftop plant (AC
## units, a stair hut, a water tank, vents). Pure data from the building's
## size and a seed: a list of boxes {c (world centre), s (size), col, solid}.
## CityChunk merges every building's boxes into ONE vertex-coloured mesh per
## block (one draw), and CityBuilding adds the solid ones to its collider.

const SIGN_COLS := [Color(0.42, 0.08, 0.07), Color(0.1, 0.22, 0.16), Color(0.1, 0.13, 0.26), Color(0.78, 0.72, 0.6),
	Color(0.2, 0.2, 0.21), Color(0.55, 0.38, 0.12)]
const AWNING_COLS := [Color(0.32, 0.06, 0.06), Color(0.08, 0.2, 0.14), Color(0.12, 0.12, 0.13), Color(0.36, 0.3, 0.22)]
const STOREY := 3.5
const IRON := Color(0.07, 0.07, 0.08)
const NEON := [Color(1.0, 0.18, 0.35), Color(0.2, 0.85, 1.0), Color(1.0, 0.62, 0.15), Color(0.45, 1.0, 0.4),
	Color(0.85, 0.3, 1.0), Color(1.0, 0.92, 0.6)]
const BILLBOARD := [Color(0.95, 0.75, 0.2), Color(0.2, 0.55, 0.95), Color(0.9, 0.25, 0.2), Color(0.95, 0.95, 0.9),
	Color(0.3, 0.8, 0.45)]


## `style`: the facade style (0 punched, 1 tall, 2 ribbon, 3 brick). Boxes with
## "glow" are drawn lit (neon, billboards: brighter at night).
static func boxes(centre: Vector3, size: Vector3, tint: Color, seed_value: int, style := 0, spec: Dictionary = {}) -> Array:
	var rng := RandomNumberGenerator.new()
	rng.seed = seed_value
	var out: Array = []
	if bool(spec.get("row", false)):
		_row(out, centre, size, tint, rng, style, spec)
		return out
	if spec.has("landmark"):
		_landmark(out, centre, size, tint, rng, spec)
		return out
	var w := size.x
	var d := size.z
	var h := size.y
	var stone := tint * 0.78
	stone.a = 1.0
	var faces := [Vector3(0, 0, -1), Vector3(0, 0, 1), Vector3(-1, 0, 0), Vector3(1, 0, 0)]
	# Cornice: a heavy band proud of the top of the walls.
	var cor_h := rng.randf_range(0.35, 0.6)
	var cor_out := rng.randf_range(0.25, 0.45)
	for f: Vector3 in faces:
		var along_x := absf(f.z) > 0.5
		var len := (w if along_x else d) + cor_out * 2.0
		var c := centre + Vector3(f.x * (w * 0.5 + cor_out * 0.5 - 0.05), h - cor_h * 0.5, f.z * (d * 0.5 + cor_out * 0.5 - 0.05))
		out.append({"c": c, "s": Vector3(len, cor_h, cor_out + 0.1) if along_x else Vector3(cor_out + 0.1, cor_h, len), "col": stone, "solid": false})
	# Parapet: a low wall round the roof (you can stand behind it).
	var par_h := rng.randf_range(0.7, 1.1)
	for f: Vector3 in faces:
		var along_x := absf(f.z) > 0.5
		var len := w if along_x else d
		var c := centre + Vector3(f.x * (w * 0.5 - 0.14), h + par_h * 0.5, f.z * (d * 0.5 - 0.14))
		out.append({"c": c, "s": Vector3(len, par_h, 0.28) if along_x else Vector3(0.28, par_h, len), "col": tint * 0.9, "solid": true})
	# Ledges (string courses) every few storeys on taller buildings.
	var floors := int(round(h / STOREY))
	var every: int = [0, 2, 3, 4][rng.randi_range(0, 3)]
	if every > 0 and floors > 3:
		for s in range(every, floors, every):
			for f: Vector3 in faces:
				var along_x := absf(f.z) > 0.5
				var len := (w if along_x else d) + 0.3
				var c := centre + Vector3(f.x * (w * 0.5 + 0.08), s * STOREY + 0.02, f.z * (d * 0.5 + 0.08))
				out.append({"c": c, "s": Vector3(len, 0.14, 0.2) if along_x else Vector3(0.2, 0.14, len), "col": stone, "solid": false})
	# Street level: a sign band over the shopfront and an awning on some faces.
	var sign_col: Color = SIGN_COLS[rng.randi_range(0, SIGN_COLS.size() - 1)]
	var awn_col: Color = AWNING_COLS[rng.randi_range(0, AWNING_COLS.size() - 1)]
	for f: Vector3 in faces:
		if rng.randf() < 0.35:
			continue
		var along_x := absf(f.z) > 0.5
		var len := (w if along_x else d)
		var c := centre + Vector3(f.x * (w * 0.5 + 0.07), 3.05, f.z * (d * 0.5 + 0.07))
		out.append({"c": c, "s": Vector3(len * 0.92, 0.6, 0.14) if along_x else Vector3(0.14, 0.6, len * 0.92), "col": sign_col, "solid": false})
		if rng.randf() < 0.6:
			var aw := len * rng.randf_range(0.3, 0.7)
			var off := rng.randf_range(-0.5, 0.5) * (len - aw)
			var depth := rng.randf_range(1.0, 1.6)
			var ac := centre + Vector3(f.x * (w * 0.5 + depth * 0.5), 2.55, f.z * (d * 0.5 + depth * 0.5))
			if along_x:
				ac.x += off
			else:
				ac.z += off
			out.append({"c": ac, "s": Vector3(aw, 0.1, depth) if along_x else Vector3(depth, 0.1, aw), "col": awn_col, "solid": false})
	_life(out, centre, size, tint, rng, style, sign_col)
	# Rooftop plant.
	var roof := centre + Vector3(0, h, 0)
	var metal := Color(0.42, 0.43, 0.44)
	if w > 8.0 and d > 8.0:
		var hut := Vector3(rng.randf_range(2.6, 3.6), rng.randf_range(2.4, 3.0), rng.randf_range(2.6, 3.6))
		var hp := roof + Vector3(rng.randf_range(-0.25, 0.25) * (w - hut.x - 2.0), hut.y * 0.5, rng.randf_range(-0.25, 0.25) * (d - hut.z - 2.0))
		out.append({"c": hp, "s": hut, "col": tint * 0.85, "solid": true})
	for i in rng.randi_range(1, 4):
		var u := Vector3(rng.randf_range(0.9, 1.6), rng.randf_range(0.7, 1.1), rng.randf_range(0.9, 1.8))
		var p := roof + Vector3(rng.randf_range(-0.38, 0.38) * w, u.y * 0.5, rng.randf_range(-0.38, 0.38) * d)
		out.append({"c": p, "s": u, "col": metal * rng.randf_range(0.8, 1.1), "solid": true})
	if rng.randf() < 0.4 and w > 10.0:
		# A water tank on a frame.
		var tp := roof + Vector3(rng.randf_range(-0.3, 0.3) * w, 0.0, rng.randf_range(-0.3, 0.3) * d)
		for lx: float in [-0.9, 0.9]:
			for lz: float in [-0.9, 0.9]:
				out.append({"c": tp + Vector3(lx, 1.0, lz), "s": Vector3(0.15, 2.0, 0.15), "col": Color(0.2, 0.18, 0.16), "solid": false})
		out.append({"c": tp + Vector3(0, 3.2, 0), "s": Vector3(2.3, 2.4, 2.3), "col": Color(0.36, 0.28, 0.2), "solid": true})
	_roof_life(out, roof, size, rng)
	return out


## A box on face `f`: `along` across the face, `y` up from the ground, `out`
## proud of the wall; sizes the same way (across, up, out).
static func _on_face(out: Array, centre: Vector3, size: Vector3, f: Vector3, along: float, y: float, o: float,
		s_along: float, s_up: float, s_out: float, col: Color, glow := false) -> void:
	var along_x := absf(f.z) > 0.5
	var half := (size.z if along_x else size.x) * 0.5
	var t := Vector3(-f.z, 0, f.x)
	var c := centre + f * (half + o) + t * along + Vector3.UP * y
	var sz := Vector3(s_along, s_up, s_out) if along_x else Vector3(s_out, s_up, s_along)
	out.append({"c": c, "s": sz, "col": col, "solid": false, "glow": glow})


## What people put on buildings: drainpipes, wall air-conditioners, iron fire
## escapes (brick), balconies (modern), neon over the shops.
static func _life(out: Array, centre: Vector3, size: Vector3, tint: Color, rng: RandomNumberGenerator, style: int, sign_col: Color, only: Array = []) -> void:
	var faces := [Vector3(0, 0, -1), Vector3(0, 0, 1), Vector3(-1, 0, 0), Vector3(1, 0, 0)] if only.is_empty() else only
	var floors := int(round(size.y / STOREY))
	for f: Vector3 in faces:
		var along_x := absf(f.z) > 0.5
		var len := size.x if along_x else size.z
		# Drainpipe down one corner of each face.
		var edge := (len * 0.5 - 0.35) * (1.0 if rng.randf() < 0.5 else -1.0)
		_on_face(out, centre, size, f, edge, size.y * 0.5, 0.12, 0.16, size.y, 0.16, tint * 0.55)
		# Air-conditioners hung under windows.
		if floors > 2:
			for i in rng.randi_range(0, 4):
				var fl := rng.randi_range(1, floors - 1)
				_on_face(out, centre, size, f, rng.randf_range(-0.4, 0.4) * len, fl * STOREY + 0.55, 0.3, 0.8, 0.55, 0.6, Color(0.62, 0.62, 0.6) * rng.randf_range(0.8, 1.05))
		# Neon over the shopfront: a lit strip on the sign band (not on the
		# backs of terraced rows: their shops are on the front).
		if only.is_empty() and rng.randf() < 0.45:
			var nc: Color = NEON[rng.randi_range(0, NEON.size() - 1)]
			_on_face(out, centre, size, f, rng.randf_range(-0.2, 0.2) * len, 3.05, 0.16, len * rng.randf_range(0.25, 0.5), 0.22, 0.06, nc, true)
	if floors < 3:
		return
	# Fire escape (brick), on one face: landings, rails, stepped stairs.
	if style == 3 or rng.randf() < 0.25:
		var f: Vector3 = faces[rng.randi() % faces.size()]
		var along_x := absf(f.z) > 0.5
		var len := size.x if along_x else size.z
		if len > 7.0:
			var x0 := rng.randf_range(-0.25, 0.25) * (len - 5.0)
			for s in range(1, floors):
				var y := s * STOREY + 0.05
				_on_face(out, centre, size, f, x0, y, 0.6, 4.0, 0.08, 1.2, IRON)
				_on_face(out, centre, size, f, x0, y + 1.0, 1.18, 4.0, 0.05, 0.05, IRON)
				for px: float in [-1.98, 1.98]:
					_on_face(out, centre, size, f, x0 + px, y + 0.5, 0.6, 0.05, 1.0, 1.2, IRON)
				if s < floors - 1:
					for k in 8:
						var u := float(k) / 8.0
						_on_face(out, centre, size, f, x0 - 1.6 + u * 3.0, y + 0.2 + u * STOREY, 0.95, 0.4, 0.06, 0.55, IRON)
	# Balconies (modern facades).
	elif style in [1, 2] and rng.randf() < 0.45:
		var f2: Vector3 = faces[rng.randi() % faces.size()]
		var along_x2 := absf(f2.z) > 0.5
		var len2 := size.x if along_x2 else size.z
		var cols := maxi(1, int(len2 / 7.0))
		for s in range(1, floors):
			for cidx in cols:
				var ax := (float(cidx) + 0.5) / cols * len2 - len2 * 0.5
				_on_face(out, centre, size, f2, ax, s * STOREY + 0.05, 0.7, 3.2, 0.14, 1.4, tint * 0.95)
				_on_face(out, centre, size, f2, ax, s * STOREY + 0.6, 1.38, 3.2, 0.9, 0.04, Color(0.55, 0.62, 0.66))


## Roof clutter: antennas, a dish, now and then a lit billboard.
static func _roof_life(out: Array, roof: Vector3, size: Vector3, rng: RandomNumberGenerator) -> void:
	for i in rng.randi_range(0, 3):
		var hgt := rng.randf_range(2.0, 6.0)
		out.append({"c": roof + Vector3(rng.randf_range(-0.4, 0.4) * size.x, hgt * 0.5, rng.randf_range(-0.4, 0.4) * size.z),
			"s": Vector3(0.07, hgt, 0.07), "col": IRON, "solid": false})
	if rng.randf() < 0.5:
		var dp := roof + Vector3(rng.randf_range(-0.35, 0.35) * size.x, 0.6, rng.randf_range(-0.35, 0.35) * size.z)
		out.append({"c": dp, "s": Vector3(0.12, 1.0, 0.12), "col": IRON, "solid": false})
		out.append({"c": dp + Vector3(0, 0.6, 0), "s": Vector3(0.9, 0.9, 0.12), "col": Color(0.8, 0.8, 0.78), "solid": false})
	if rng.randf() < 0.22 and size.y < 40.0 and size.x > 9.0:
		# A billboard along the longer side, on two legs.
		var wide := size.x >= size.z
		var bw := minf((size.x if wide else size.z) * 0.8, 12.0)
		var bh := bw * 0.4
		var bc := roof + Vector3(0, 2.5 + bh * 0.5, 0)
		var bs := Vector3(bw, bh, 0.25) if wide else Vector3(0.25, bh, bw)
		out.append({"c": bc, "s": bs + Vector3(0.3, 0.3, 0.0) if wide else bs + Vector3(0.0, 0.3, 0.3), "col": IRON, "solid": false})
		out.append({"c": bc + (Vector3(0, 0, 0.14) if wide else Vector3(0.14, 0, 0)), "s": bs * Vector3(0.96, 0.9, 0.96), "col": BILLBOARD[rng.randi_range(0, BILLBOARD.size() - 1)], "solid": false, "glow": true})
		out.append({"c": bc - (Vector3(0, 0, 0.14) if wide else Vector3(0.14, 0, 0)), "s": bs * Vector3(0.96, 0.9, 0.96), "col": BILLBOARD[rng.randi_range(0, BILLBOARD.size() - 1)], "solid": false, "glow": true})
		for lx: float in [-0.3, 0.3]:
			var lp := roof + (Vector3(lx * bw, 1.25, 0) if wide else Vector3(0, 1.25, lx * bw))
			out.append({"c": lp, "s": Vector3(0.25, 2.5, 0.25), "col": IRON, "solid": false})


const DOORS := [Color(0.55, 0.06, 0.06), Color(0.06, 0.16, 0.38), Color(0.05, 0.28, 0.16), Color(0.05, 0.05, 0.06),
	Color(0.85, 0.7, 0.15), Color(0.9, 0.9, 0.88), Color(0.3, 0.42, 0.5)]
const SLATE := Color(0.24, 0.25, 0.29)


static func _hex(s: String) -> Color:
	return Color.html(s) if s != "" else Color(0, 0, 0, 0)


## A terraced row (CityGen._terraces): the street front gets shopfronts or
## house fronts; flat roofs get a cornice and parapet, pitched ones slate
## and chimney stacks; the back gets the pipes and boxes. Side faces butt
## onto the neighbours and stay plain.
static func _row(out: Array, centre: Vector3, size: Vector3, tint: Color, rng: RandomNumberGenerator, style: int, spec: Dictionary) -> void:
	var front: Vector3 = spec.get("front", Vector3(0, 0, -1))
	var back := -front
	var along_x := absf(front.z) > 0.5
	var len := size.x if along_x else size.z
	var h := size.y
	var stone := tint * 0.78
	stone.a = 1.0
	var floors := int(round(h / STOREY))
	# A string course over the ground floor, ledges between upper storeys.
	_on_face(out, centre, size, front, 0.0, STOREY + 0.05, 0.1, len, 0.22, 0.2, stone)
	if floors > 2:
		for fl in range(2, floors):
			_on_face(out, centre, size, front, 0.0, fl * STOREY + 0.02, 0.06, len, 0.12, 0.12, stone)
	if spec.get("roof", "flat") == "pitched":
		# Slate, ridge along the row; chimney stacks with pots on the party walls.
		var rh := minf(size.z if along_x else size.x, 12.0) * 0.32
		out.append({"c": centre + Vector3(0, h + rh * 0.5, 0), "s": Vector3(size.x + 0.4, rh, size.z + 0.4),
			"col": SLATE * rng.randf_range(0.85, 1.1), "solid": true, "roof": "x" if along_x else "z"})
		var n := maxi(1, int(len / 6.0))
		for i in n + 1:
			var a := -len * 0.5 + len * float(i) / n
			var cp := centre + (Vector3(a, h + rh * 0.9, 0) if along_x else Vector3(0, h + rh * 0.9, a))
			out.append({"c": cp, "s": Vector3(0.9, 1.4, 0.6) if along_x else Vector3(0.6, 1.4, 0.9), "col": Color(0.5, 0.26, 0.2), "solid": false})
			for k in 2:
				var off := (k - 0.5) * 0.36
				out.append({"c": cp + (Vector3(off, 0.85, 0) if along_x else Vector3(0, 0.85, off)), "s": Vector3(0.16, 0.35, 0.16),
					"col": Color(0.62, 0.36, 0.22), "solid": false})
	else:
		var cor_h := rng.randf_range(0.35, 0.55)
		_on_face(out, centre, size, front, 0.0, h - cor_h * 0.5, 0.2, len + 0.4, cor_h, 0.4, stone)
		var faces := [Vector3(0, 0, -1), Vector3(0, 0, 1), Vector3(-1, 0, 0), Vector3(1, 0, 0)]
		for f: Vector3 in faces:
			var fx := absf(f.z) > 0.5
			var fl := size.x if fx else size.z
			var c := centre + Vector3(f.x * (size.x * 0.5 - 0.14), h + 0.45, f.z * (size.z * 0.5 - 0.14))
			out.append({"c": c, "s": Vector3(fl, 0.9, 0.28) if fx else Vector3(0.28, 0.9, fl), "col": tint * 0.9, "solid": true})
		_roof_life(out, centre + Vector3(0, h, 0), size, rng)
	# The street front: shops, then houses in what's left.
	var types := CityGen.shop_types()
	var taken: Array = []
	for sh: Dictionary in spec.get("shops", []):
		_shopfront(out, centre, size, front, sh, types.get(sh["type"], {}), rng)
		taken.append([float(sh["off"]) - float(sh["w"]) * 0.5, float(sh["off"]) + float(sh["w"]) * 0.5])
	var u := -len * 0.5
	while len * 0.5 - u > 3.5:
		var w := minf(5.2, len * 0.5 - u)
		var mid := u + w * 0.5
		var free := true
		for tk: Array in taken:
			if mid > float(tk[0]) and mid < float(tk[1]):
				free = false
		if free:
			_house(out, centre, size, front, mid, w, rng)
		u += w
	# The back: pipes and boxes (and a fire escape on some brick backs).
	_life(out, centre, size, tint, rng, style, Color(), [back])


## The shopping centre and the station: their names big and lit.
static func _landmark(out: Array, centre: Vector3, size: Vector3, tint: Color, rng: RandomNumberGenerator, spec: Dictionary) -> void:
	var faces := [Vector3(0, 0, -1), Vector3(0, 0, 1), Vector3(-1, 0, 0), Vector3(1, 0, 0)]
	var name := str(spec.get("name", ""))
	var h := size.y
	# Parapet all round.
	for f: Vector3 in faces:
		var fx := absf(f.z) > 0.5
		var fl := size.x if fx else size.z
		var c := centre + Vector3(f.x * (size.x * 0.5 - 0.2), h + 0.6, f.z * (size.z * 0.5 - 0.2))
		out.append({"c": c, "s": Vector3(fl, 1.2, 0.4) if fx else Vector3(0.4, 1.2, fl), "col": tint * 0.85, "solid": true})
	if spec["landmark"] == "mall":
		for f: Vector3 in faces:
			var fx := absf(f.z) > 0.5
			var fl := size.x if fx else size.z
			var t := Vector3(-f.z, 0, f.x)
			# A glazed ground floor all along, lit inside.
			var glass := Color(1.0, 0.95, 0.85, 0.5)
			_on_face(out, centre, size, f, 0.0, 2.2, 0.04, fl * 0.92, 4.0, 0.08, glass, true)
			# The entrance: a tall glass box under a canopy, the name above.
			_on_face(out, centre, size, f, 0.0, 3.6, 0.6, 12.0, 7.0, 1.2, glass, true)
			_on_face(out, centre, size, f, 0.0, 7.4, 2.6, 16.0, 0.35, 5.0, Color(0.85, 0.86, 0.88))
			var sc := centre + f * ((size.z if fx else size.x) * 0.5 + 0.25) + Vector3.UP * (h - 2.2)
			out.append({"sign": name, "c": sc, "w": minf(fl * 0.6, 24.0), "h": 2.4, "n": f, "t": t})
			for px: float in [-7.0, 7.0]:
				_on_face(out, centre, size, f, px, 3.6, 2.6, 0.4, 7.2, 0.4, Color(0.6, 0.62, 0.66))
		_roof_life(out, centre + Vector3(0, h, 0), size, rng)
	else:
		var f2: Vector3 = spec.get("front", Vector3(0, 0, -1))
		var fx2 := absf(f2.z) > 0.5
		var fl2 := size.x if fx2 else size.z
		var t2 := Vector3(-f2.z, 0, f2.x)
		var glass2 := Color(1.0, 0.92, 0.75, 0.5)
		_on_face(out, centre, size, f2, 0.0, 2.6, 0.05, 14.0, 5.0, 0.1, glass2, true)
		_on_face(out, centre, size, f2, 0.0, 5.4, 2.0, 18.0, 0.3, 4.0, Color(0.15, 0.16, 0.18))
		var sc2 := centre + f2 * ((size.z if fx2 else size.x) * 0.5 + 0.25) + Vector3.UP * (h - 1.6)
		out.append({"sign": name, "c": sc2, "w": minf(fl2 * 0.5, 18.0), "h": 2.0, "n": f2, "t": t2})
		# A clock face up on the front.
		_on_face(out, centre, size, f2, fl2 * 0.35, h - 1.8, 0.15, 1.8, 1.8, 0.2, Color(0.95, 0.94, 0.88), true)
		_on_face(out, centre, size, f2, fl2 * 0.35, h - 1.6, 0.27, 0.08, 0.7, 0.04, Color(0.05, 0.05, 0.05))
		_on_face(out, centre, size, f2, fl2 * 0.35 + 0.25, h - 1.8, 0.27, 0.5, 0.08, 0.04, Color(0.05, 0.05, 0.05))
		# Gable-ish stepped top.
		_on_face(out, centre, size, f2, 0.0, h + 1.5, 0.0, 10.0, 3.0, 0.4, tint * 0.9)


## One shop unit: fascia with its name (atlas sign), glass front lit from
## inside, a door, a stall riser, pilasters, maybe an awning. Pubs paint the
## whole ground floor and hang a sign; empty units are boarded.
static func _shopfront(out: Array, centre: Vector3, size: Vector3, front: Vector3, sh: Dictionary, t: Dictionary, rng: RandomNumberGenerator) -> void:
	var off: float = sh["off"]
	var w: float = sh["w"]
	var ty: String = sh["type"]
	var bg := _hex(str(t.get("bg", "#333333")))
	var light := _hex(str(t.get("light", "#ffffff")))
	var awn := _hex(str(t.get("awning", "")))
	if ty == "pub":
		_on_face(out, centre, size, front, off, STOREY * 0.5, 0.05, w, STOREY, 0.1, bg)
		# A hanging sign on a bracket at the end of the unit.
		var hx := off + w * 0.5 - 0.4
		var f := front
		var t2 := Vector3(-f.z, 0, f.x)
		var hc := centre + f * ((size.z if absf(f.z) > 0.5 else size.x) * 0.5 + 0.7) + t2 * hx + Vector3.UP * 4.1
		out.append({"c": hc + Vector3.UP * 0.55, "s": (Vector3(0.06, 0.06, 1.3) if absf(f.z) > 0.5 else Vector3(1.3, 0.06, 0.06)), "col": IRON, "solid": false})
		out.append({"c": hc, "s": (Vector3(0.08, 0.9, 0.8) if absf(f.z) > 0.5 else Vector3(0.8, 0.9, 0.08)), "col": bg * 1.3, "solid": false})
	# Fascia board and its name.
	_on_face(out, centre, size, front, off, 3.15, 0.12, w * 0.98, 0.78, 0.14, bg * 0.8)
	var t3 := Vector3(-front.z, 0, front.x)
	var fc := centre + front * ((size.z if absf(front.z) > 0.5 else size.x) * 0.5 + 0.2) + t3 * off + Vector3.UP * 3.15
	out.append({"sign": str(sh["name"]), "c": fc, "w": w * 0.92, "h": 0.64, "n": front, "t": t3})
	# Pilasters either side.
	for sx: float in [-0.5, 0.5]:
		_on_face(out, centre, size, front, off + sx * (w - 0.2), STOREY * 0.5, 0.08, 0.22, STOREY, 0.16, bg * 0.6 if ty == "pub" else Color(0.78, 0.76, 0.72))
	if ty == "tolet":
		_on_face(out, centre, size, front, off, 1.45, 0.07, w * 0.8, 2.3, 0.06, Color(0.55, 0.42, 0.26))
		return
	# Stall riser, glass (lit from inside, more at night), door.
	var door_x := off + (w * 0.5 - 0.75) * (1.0 if rng.randf() < 0.5 else -1.0)
	sh["door_x"] = door_x  # an Interior puts its door gap here
	var glass_w := w - 2.0
	var glass_x := off - signf(door_x - off) * 0.55
	_on_face(out, centre, size, front, glass_x, 0.25, 0.08, glass_w, 0.5, 0.1, bg * 0.5 if ty != "pub" else bg * 0.8)
	# Glass: alpha < 1 marks it for the glow shader (dark glass by day with
	# a hint of the lit interior, the shop's light at night).
	var lit := light
	lit.a = 0.5
	_on_face(out, centre, size, front, glass_x, 1.55, 0.04, glass_w, 2.1, 0.06, lit, true)
	_on_face(out, centre, size, front, door_x, 1.1, 0.04, 1.0, 2.2, 0.06, lit if ty != "pub" else Color(0.18, 0.1, 0.06), ty != "pub")
	if awn.a > 0.0:
		_on_face(out, centre, size, front, off, 2.7, 0.65, w * 0.9, 0.08, 1.3, awn)
		_on_face(out, centre, size, front, off, 2.55, 1.28, w * 0.9, 0.3, 0.04, awn * 0.85)


## A terraced house front: a coloured door, a bay window, a step.
static func _house(out: Array, centre: Vector3, size: Vector3, front: Vector3, mid: float, w: float, rng: RandomNumberGenerator) -> void:
	var side := 1.0 if rng.randf() < 0.5 else -1.0
	var door_x := mid + side * (w * 0.5 - 0.9)
	_on_face(out, centre, size, front, door_x, 1.1, 0.03, 1.0, 2.15, 0.06, DOORS[rng.randi_range(0, DOORS.size() - 1)])
	_on_face(out, centre, size, front, door_x, 2.35, 0.05, 1.2, 0.3, 0.1, Color(0.85, 0.83, 0.78))  # lintel / fanlight
	_on_face(out, centre, size, front, door_x, 0.08, 0.3, 1.3, 0.16, 0.6, Color(0.6, 0.58, 0.55))  # step
	var bay_x := mid - side * 0.9
	_on_face(out, centre, size, front, bay_x, 0.45, 0.35, 2.4, 0.9, 0.7, Color(0.7, 0.68, 0.64))
	_on_face(out, centre, size, front, bay_x, 1.55, 0.35, 2.4, 1.3, 0.7, Color(0.16, 0.2, 0.24))
	_on_face(out, centre, size, front, bay_x, 2.3, 0.38, 2.6, 0.2, 0.78, SLATE)

## Append boxes to a SurfaceTool (vertex colours, normals; begun as triangles).
static func emit(st: SurfaceTool, list: Array, origin: Vector3, glow_st: SurfaceTool = null, sign_st: SurfaceTool = null) -> void:
	for b: Dictionary in list:
		if b.has("sign"):
			if sign_st:
				_emit_sign(sign_st, b, origin)
			continue
		if b.has("roof"):
			_emit_roof(st, b, origin)
			continue
		var into := st
		if bool(b.get("glow", false)):
			if glow_st == null:
				continue
			into = glow_st
		var c: Vector3 = (b["c"] as Vector3) - origin
		var h: Vector3 = (b["s"] as Vector3) * 0.5
		var col: Color = b["col"]
		if into == st:
			col.a = 1.0
		for axis in 3:
			for sgn: float in [-1.0, 1.0]:
				var n := Vector3.ZERO
				n[axis] = sgn
				var u := Vector3.ZERO
				var v := Vector3.ZERO
				u[(axis + 1) % 3] = 1.0
				v[(axis + 2) % 3] = 1.0
				var fc := c + n * h[axis]
				var hu := u * h[(axis + 1) % 3]
				var hv := v * h[(axis + 2) % 3]
				var q := [fc - hu - hv, fc + hu - hv, fc + hu + hv, fc - hu + hv]
				# Wind so the face points along n (front faces clockwise in Godot).
				var tri := [0, 2, 1, 0, 3, 2] if sgn > 0.0 else [0, 1, 2, 0, 2, 3]
				for k: int in tri:
					into.set_color(col)
					into.set_normal(n)
					into.add_vertex(q[k])


## A gable roof: a prism over the box, ridge along x or z.
static func _emit_roof(st: SurfaceTool, b: Dictionary, origin: Vector3) -> void:
	var c: Vector3 = (b["c"] as Vector3) - origin
	var hs: Vector3 = (b["s"] as Vector3) * 0.5
	var col: Color = b["col"]
	col.a = 1.0
	var pts := roof_points(c, hs, str(b["roof"]))
	# eaves: 0..3 (x-, x+ / z-, z+ corners), ridge: 4, 5
	var faces := [[0, 1, 5, 4], [3, 2, 4, 5], [0, 4, 3], [1, 2, 5], [0, 3, 2, 1]]
	for f: Array in faces:
		var a: Vector3 = pts[f[0]]
		var bb: Vector3 = pts[f[1]]
		var cc: Vector3 = pts[f[2]]
		var n := (bb - a).cross(cc - a).normalized()
		var tris := [[0, 1, 2]] if f.size() == 3 else [[0, 1, 2], [0, 2, 3]]
		for tr: Array in tris:
			for k: int in tr:
				st.set_color(col)
				st.set_normal(n)
				st.add_vertex(pts[f[k]])


## Roof prism corners: four eaves then the two ridge ends.
static func roof_points(c: Vector3, hs: Vector3, axis: String) -> Array:
	var y0 := c.y - hs.y
	var y1 := c.y + hs.y
	if axis == "x":
		return [Vector3(c.x - hs.x, y0, c.z - hs.z), Vector3(c.x + hs.x, y0, c.z - hs.z), Vector3(c.x + hs.x, y0, c.z + hs.z),
			Vector3(c.x - hs.x, y0, c.z + hs.z), Vector3(c.x - hs.x, y1, c.z), Vector3(c.x + hs.x, y1, c.z)]
	return [Vector3(c.x - hs.x, y0, c.z - hs.z), Vector3(c.x - hs.x, y0, c.z + hs.z), Vector3(c.x + hs.x, y0, c.z + hs.z),
		Vector3(c.x + hs.x, y0, c.z - hs.z), Vector3(c.x, y1, c.z - hs.z), Vector3(c.x, y1, c.z + hs.z)]


static var _sign_index: Dictionary = {}
static var _sign_grid := Vector2i(4, 24)


## The atlas cell of a shop name (assets/signs/signs.json).
static func sign_cell(name: String) -> int:
	if _sign_index.is_empty():
		var d: Variant = JSON.parse_string(FileAccess.get_file_as_string("res://assets/signs/signs.json"))
		if d is Dictionary:
			_sign_index = (d as Dictionary).get("names", {})
			_sign_grid = Vector2i(int(d["cols"]), int(d["rows"]))
	return int(_sign_index.get(name, -1))


## A sign: one quad facing `n`, UVs on the name's atlas cell.
static func _emit_sign(st: SurfaceTool, b: Dictionary, origin: Vector3) -> void:
	var cell := sign_cell(str(b["sign"]))
	if cell < 0:
		return
	var c: Vector3 = (b["c"] as Vector3) - origin
	var n: Vector3 = b["n"]
	var t: Vector3 = b["t"]
	var hw := float(b["w"]) * 0.5
	var hh := float(b["h"]) * 0.5
	var cu := 1.0 / _sign_grid.x
	var cv := 1.0 / _sign_grid.y
	var u0 := (cell % _sign_grid.x) * cu
	var v0 := (cell / _sign_grid.x) * cv
	# Reading left to right for someone facing the sign (looking along -n).
	var right := Vector3.UP.cross(n).normalized()
	var q := [c - right * hw + Vector3.UP * hh, c + right * hw + Vector3.UP * hh, c + right * hw - Vector3.UP * hh, c - right * hw - Vector3.UP * hh]
	var uv := [Vector2(u0, v0), Vector2(u0 + cu, v0), Vector2(u0 + cu, v0 + cv), Vector2(u0, v0 + cv)]
	for k: int in [0, 1, 2, 0, 2, 3]:
		st.set_normal(n)
		st.set_uv(uv[k])
		st.add_vertex(q[k])
