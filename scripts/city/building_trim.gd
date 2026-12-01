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
static func boxes(centre: Vector3, size: Vector3, tint: Color, seed_value: int, style := 0) -> Array:
	var rng := RandomNumberGenerator.new()
	rng.seed = seed_value
	var out: Array = []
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
static func _life(out: Array, centre: Vector3, size: Vector3, tint: Color, rng: RandomNumberGenerator, style: int, sign_col: Color) -> void:
	var faces := [Vector3(0, 0, -1), Vector3(0, 0, 1), Vector3(-1, 0, 0), Vector3(1, 0, 0)]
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
		# Neon over the shopfront: a lit strip on the sign band.
		if rng.randf() < 0.45:
			var nc: Color = NEON[rng.randi_range(0, NEON.size() - 1)]
			_on_face(out, centre, size, f, rng.randf_range(-0.2, 0.2) * len, 3.05, 0.16, len * rng.randf_range(0.25, 0.5), 0.22, 0.06, nc, true)
	if floors < 3:
		return
	# Fire escape (brick), on one face: landings, rails, stepped stairs.
	if style == 3 or rng.randf() < 0.25:
		var f: Vector3 = faces[rng.randi_range(0, 3)]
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
		var f2: Vector3 = faces[rng.randi_range(0, 3)]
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


## Append boxes to a SurfaceTool (vertex colours, normals; begun as triangles).
static func emit(st: SurfaceTool, list: Array, origin: Vector3, glow_st: SurfaceTool = null) -> void:
	for b: Dictionary in list:
		var into := st
		if bool(b.get("glow", false)):
			if glow_st == null:
				continue
			into = glow_st
		var c: Vector3 = (b["c"] as Vector3) - origin
		var h: Vector3 = (b["s"] as Vector3) * 0.5
		var col: Color = b["col"]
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
