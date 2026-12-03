class_name CityChunk
extends Node3D
## One streamed city block (M3), built from a CityGen spec: road and raised
## pavement (one static body), buildings (CityBuilding: cheap until hit),
## street lamps (one MultiMesh + one compound collider), parked cars (frozen
## until something hits them).

var _props: MeshInstance3D
var spec: Dictionary
var street_mat: Material
var facade_mat: Material
var buildings: Array[CityBuilding] = []
## Damage this block keeps when it streams out and back in (City.memory):
## {"broken": {item key: true}, "ruined": {building index: true}}.
var memory: Dictionary = {}

static var _lamp_mesh: Mesh
static var _trim_mat: StandardMaterial3D
var _trim: MeshInstance3D
## Shop doors on this block (from the rows' shop units): people flee into them.
var doors: Array[Vector3] = []
static var _car_mats: Array[StandardMaterial3D] = []


## City emits this each frame for the block it is building in stages.
signal step
## Done building (people spawn only on finished blocks).
var built := false
var _budget_ms := 0.0
var _since := 0


## Builds the block. `budget_ms` > 0 spreads it over frames: it pauses at
## the next checkpoint once that much time has gone in a frame and goes on
## when City emits `step` (a block built at once made a 30-60 ms frame here).
## 0 builds it all now (the block under you, tests, boot).
func build(budget_ms := 0.0) -> void:
	_budget_ms = budget_ms
	_since = Time.get_ticks_usec()
	var o: Vector3 = spec["origin"]
	position = Vector3.ZERO
	var ground := StaticBody3D.new()
	ground.name = "Ground"
	add_child(ground)
	var c := CityGen.CHUNK
	var raise := CityGen.ROAD * 0.5
	var kind: String = spec.get("kind", "")
	if kind == "water" or kind == "harbour":
		_river(ground, o)
	elif kind == "sea":
		_sea(ground, o, 0.0, c)
	elif kind == "beach" or kind == "pier":
		_beach(ground, o)
	else:
		_slab(ground, o + Vector3(c * 0.5, -0.25, c * 0.5), Vector3(c, 0.5, c))
		var lot_slab := _slab(ground, o + Vector3(c * 0.5, 0.075, c * 0.5), Vector3(c - raise * 2.0, 0.15, c - raise * 2.0))
		if spec.get("kind", "") == "park" or spec.get("kind_ground", "") == "park":
			lot_slab.material_override = _grass()
	if memory.has("broken"):
		spec["broken"] = (memory["broken"] as Dictionary).duplicate()
	var _pb := Prof.t0()
	var ruined: Dictionary = memory.get("ruined", {})
	var bl: Array = spec["buildings"]
	for bi in bl.size():
		var b: Dictionary = bl[bi]
		if ruined.has(bi):
			_ruin(b, bi)
			buildings.append(null)
			continue
		var cb := CityBuilding.new()
		cb.size = b["size"]
		cb.tint = b["tint"]
		cb.spec_style = int(b.get("style", -1))
		cb.spec = b
		cb.material = facade_mat
		add_child(cb)
		cb.global_position = (b["pos"] as Vector3) + Vector3(0, 0.15, 0)
		cb.make_trim()
		buildings.append(cb)
		await pause()
		if b.has("shops") and b.has("front"):
			var front: Vector3 = b["front"]
			var sz: Vector3 = b["size"]
			var half := (sz.z if absf(front.z) > 0.5 else sz.x) * 0.5
			var t := Vector3(-front.z, 0, front.x)
			for sh: Dictionary in b["shops"]:
				if str(sh.get("type", "")) == "tolet":
					continue
				doors.append((b["pos"] as Vector3) + front * (half + 0.5) + t * float(sh["off"]) + Vector3(0, 0.16, 0))
	Prof.add("city.buildings", _pb)
	_coast(ground, o)
	await pause()
	var _pt := Prof.t0()
	rebuild_trim()
	Prof.add("city.trim", _pt)
	await pause()
	_lamps(spec["lamps"])
	var _pp := Prof.t0()
	_props = await StreetProps.build(self, spec)
	Prof.add("city.props", _pp)
	_steam()
	var _pc := Prof.t0()
	for car: Dictionary in spec["cars"]:
		_car(car["pos"], car["yaw"])
	Prof.add("city.cars", _pc)
	built = true
	_budget_ms = 0.0  # later rebuilds (rebuild_props) run at once


## The rest of a staged build, now.
func finish() -> void:
	_budget_ms = 0.0
	if not built:
		step.emit()  # resumes the paused build, which now runs to the end


## A checkpoint in a staged build: waits for the next `step` once this
## frame's budget is spent (returns at once when building all now).
func pause() -> void:
	if _budget_ms <= 0.0 or (Time.get_ticks_usec() - _since) < _budget_ms * 1000.0:
		return
	await step
	_since = Time.get_ticks_usec()


static var _steam_pm: ParticleProcessMaterial
static var _steam_mesh: QuadMesh


## Steam from some of the manholes (CityGen marks them), drawn near you only.
func _steam() -> void:
	if _steam_pm == null:
		_steam_pm = ParticleProcessMaterial.new()
		_steam_pm.direction = Vector3.UP
		_steam_pm.spread = 12.0
		_steam_pm.initial_velocity_min = 0.6
		_steam_pm.initial_velocity_max = 1.2
		_steam_pm.gravity = Vector3(0.25, 0.35, 0.1)
		_steam_pm.emission_shape = ParticleProcessMaterial.EMISSION_SHAPE_SPHERE
		_steam_pm.emission_sphere_radius = 0.3
		_steam_pm.scale_min = 0.8
		_steam_pm.scale_max = 1.4
		var curve := Curve.new()
		curve.add_point(Vector2(0, 0.4))
		curve.add_point(Vector2(1, 2.2))
		var ct := CurveTexture.new()
		ct.curve = curve
		_steam_pm.scale_curve = ct
		var g := Gradient.new()
		g.colors = PackedColorArray([Color(1, 1, 1, 0.0), Color(0.95, 0.95, 0.95, 0.3), Color(0.9, 0.9, 0.92, 0.0)])
		g.offsets = PackedFloat32Array([0.0, 0.2, 1.0])
		var gt := GradientTexture1D.new()
		gt.gradient = g
		_steam_pm.color_ramp = gt
		_steam_mesh = QuadMesh.new()
		_steam_mesh.size = Vector2(1.0, 1.0)
		var m := StandardMaterial3D.new()
		m.shading_mode = BaseMaterial3D.SHADING_MODE_UNSHADED
		m.billboard_mode = BaseMaterial3D.BILLBOARD_PARTICLES
		m.vertex_color_use_as_albedo = true
		m.transparency = BaseMaterial3D.TRANSPARENCY_ALPHA
		var rg := Gradient.new()
		rg.colors = PackedColorArray([Color(1, 1, 1, 1), Color(1, 1, 1, 0)])
		var rt := GradientTexture2D.new()
		rt.gradient = rg
		rt.fill = GradientTexture2D.FILL_RADIAL
		rt.fill_from = Vector2(0.5, 0.5)
		rt.fill_to = Vector2(0.5, 0.0)
		m.albedo_texture = rt
		_steam_mesh.material = m
	for p: Dictionary in spec["props"]:
		if p["type"] == "manhole" and bool(p.get("steam", false)):
			var e := GPUParticles3D.new()
			e.amount = 18
			e.lifetime = 3.0
			e.process_material = _steam_pm
			e.draw_pass_1 = _steam_mesh
			e.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
			e.visibility_range_end = 90.0
			e.visibility_aabb = AABB(Vector3(-3, -1, -3), Vector3(6, 8, 6))
			e.position = (p["pos"] as Vector3) + Vector3(0, 0.05, 0) - global_position
			add_child(e)


## The street props again, without what has been broken (PropBody.smash).
func rebuild_props() -> void:
	if is_instance_valid(_props):
		_props.queue_free()
	var old := get_node_or_null("PropBody")
	if old:
		old.name = "PropBodyOld"
		old.queue_free()
	_props = await StreetProps.build(self, spec)


## What this block should remember if it streams out now.
func remember() -> Dictionary:
	var ruined := {}
	for i in buildings.size():
		var cb := buildings[i]
		if cb == null or not is_instance_valid(cb) or cb.chunked != null:
			ruined[i] = true
	return {"broken": (spec.get("broken", {}) as Dictionary).duplicate(), "ruined": ruined}


## A building brought down on an earlier visit: a heap of its own walls,
## broken slabs and dust, a stump of its ground storey at one corner.
func _ruin(b: Dictionary, index: int) -> void:
	var size: Vector3 = b["size"]
	var at: Vector3 = (b["pos"] as Vector3) + Vector3(0, 0.15, 0)
	var rng := RandomNumberGenerator.new()
	rng.seed = hash(at) + index
	var tint: Color = b["tint"]
	var st := SurfaceTool.new()
	st.begin(Mesh.PRIMITIVE_TRIANGLES)
	var body := StaticBody3D.new()
	body.name = "Ruin%d" % index
	add_child(body)
	var heap_h := clampf(size.y * 0.22, 2.5, 9.0)
	var n := int(clampf(size.x * size.z / 14.0, 14, 40))
	for i in n:
		var c := at + Vector3(rng.randf_range(-0.45, 0.45) * size.x, 0.0, rng.randf_range(-0.45, 0.45) * size.z)
		var edge := maxf(absf(c.x - at.x) / (size.x * 0.5), absf(c.z - at.z) / (size.z * 0.5))
		var h := heap_h * (1.0 - edge * 0.7) * rng.randf_range(0.5, 1.1)
		var s := Vector3(rng.randf_range(2.0, 6.0), h, rng.randf_range(2.0, 6.0))
		var yaw := rng.randf() * TAU
		var col := tint.darkened(rng.randf_range(0.1, 0.45)) if rng.randf() < 0.6 else Color(0.38, 0.37, 0.35) * rng.randf_range(0.8, 1.1)
		StreetProps._box(st, c + Vector3(0, h * 0.5, 0), s, yaw, col)
		var cs := CollisionShape3D.new()
		var bs := BoxShape3D.new()
		bs.size = s
		cs.shape = bs
		cs.transform = Transform3D(Basis(Vector3.UP, yaw), c + Vector3(0, h * 0.5, 0))
		body.add_child(cs)
	# Stumps of the lower storeys still standing at two corners.
	for k in 2:
		var sx := 1.0 if (rng.randf() < 0.5) != (k == 1) else -1.0
		var corner := at + Vector3(size.x * 0.4 * sx, 0, size.z * 0.4 * (1.0 if k == 0 else -1.0))
		var stump := Vector3(size.x * rng.randf_range(0.15, 0.3), rng.randf_range(4.0, 9.0), 0.6)
		StreetProps._box(st, corner + Vector3(0, stump.y * 0.5, 0), stump, 0.0, tint.darkened(0.15))
		var scs := CollisionShape3D.new()
		var sbs := BoxShape3D.new()
		sbs.size = stump
		scs.shape = sbs
		scs.position = corner + Vector3(0, stump.y * 0.5, 0)
		body.add_child(scs)
	st.generate_normals()
	var mi := MeshInstance3D.new()
	mi.mesh = st.commit()
	mi.material_override = StreetProps.materials()[0]
	add_child(mi)


## Every intact building's trim (BuildingTrim) as ONE mesh for the block.
## Rebuilt when a building breaks up (its trim goes with it).
func rebuild_trim() -> void:
	if _trim_mat == null:
		_trim_mat = StandardMaterial3D.new()
		_trim_mat.vertex_color_use_as_albedo = true
		_trim_mat.roughness = 0.88
	# Plain boxes (most of the trim) are instances of one unit cube: one call
	# a box instead of 36 SurfaceTool vertices (a block's trim cost ~8 ms
	# here). Roofs and signs stay in a mesh.
	var st := SurfaceTool.new()
	st.begin(Mesh.PRIMITIVE_TRIANGLES)
	var sst := SurfaceTool.new()
	sst.begin(Mesh.PRIMITIVE_TRIANGLES)
	var plain: Array = []
	var glow: Array = []
	var rest: Array = []
	var any_roof := false
	var any_sign := false
	for cb in buildings:
		if is_instance_valid(cb) and not cb.trim.is_empty():
			for b: Dictionary in cb.trim:
				if b.has("sign"):
					rest.append(b)
					any_sign = true
				elif b.has("roof"):
					rest.append(b)
					any_roof = true
				elif bool(b.get("glow", false)):
					glow.append(b)
				else:
					plain.append(b)
	if _trim == null:
		_trim = MeshInstance3D.new()
		_trim.name = "Trim"
		_trim.visibility_range_end = 320.0
		add_child(_trim)
		_trim_boxes = _box_layer("TrimBoxes", _trim_mat)
		_trim_glow = _box_layer("TrimGlow", glow_material())
	_fill_boxes(_trim_boxes, plain, true)
	_fill_boxes(_trim_glow, glow, false)
	if rest.is_empty():
		_trim.mesh = null
		return
	BuildingTrim.emit(st, rest, Vector3.ZERO, null, sst)
	var mesh := ArrayMesh.new()
	if any_roof:
		st.commit(mesh)
		mesh.surface_set_material(0, _trim_mat)
	if any_sign:
		sst.commit(mesh)
		mesh.surface_set_material(mesh.get_surface_count() - 1, sign_material())
	_trim.mesh = mesh


var _trim_boxes: MultiMeshInstance3D
var _trim_glow: MultiMeshInstance3D
static var _unit_cube: BoxMesh


func _box_layer(nm: String, mat: Material) -> MultiMeshInstance3D:
	if _unit_cube == null:
		_unit_cube = BoxMesh.new()
	var mmi := MultiMeshInstance3D.new()
	mmi.name = nm
	mmi.material_override = mat
	mmi.visibility_range_end = 320.0
	add_child(mmi)
	return mmi


## Trim boxes {c, s, col} as unit-cube instances (instance colour is the
## vertex COLOR the materials read; `opaque` forces alpha 1 as before).
func _fill_boxes(mmi: MultiMeshInstance3D, list: Array, opaque: bool) -> void:
	if list.is_empty():
		mmi.multimesh = null
		return
	var mm := MultiMesh.new()
	mm.transform_format = MultiMesh.TRANSFORM_3D
	mm.use_colors = true
	mm.mesh = _unit_cube
	mm.instance_count = list.size()
	for i in list.size():
		var b: Dictionary = list[i]
		var col: Color = b["col"]
		if opaque:
			col.a = 1.0
		mm.set_instance_transform(i, Transform3D(Basis.from_scale(b["s"]), b["c"] - position))
		mm.set_instance_color(i, col)
	mmi.multimesh = mm


static var _sign_mat: ShaderMaterial


## Shop signs: the atlas (pipeline/signs/make_signs.py), lit a little by
## day and glowing at night like a backlit fascia.
static func sign_material() -> ShaderMaterial:
	if _sign_mat == null:
		var sh := Shader.new()
		sh.code = """shader_type spatial;
global uniform float night;
uniform sampler2D atlas : source_color, filter_linear_mipmap_anisotropic;
global uniform float pixel_art;
global uniform sampler2D px_signs : source_color, filter_nearest_mipmap;
void fragment() {
	vec3 c = pixel_art > 0.5 ? texture(px_signs, UV).rgb : texture(atlas, UV).rgb;
	ALBEDO = c;
	EMISSION = c * mix(0.12, 1.3, night);
	ROUGHNESS = 0.45;
}"""
		_sign_mat = ShaderMaterial.new()
		_sign_mat.shader = sh
		_sign_mat.set_shader_parameter("atlas", load("res://assets/signs/signs.png"))
	return _sign_mat


static var _glow_mat: ShaderMaterial


## Lit signage: its own colour, glowing, much brighter at night.
static func glow_material() -> ShaderMaterial:
	if _glow_mat == null:
		var sh := Shader.new()
		sh.code = """shader_type spatial;
global uniform float night;
global uniform float pixel_art;
varying vec3 wp;
void vertex() { wp = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz; }
void fragment() {
	// COLOR.a < 1: shop glass (dark by day with the lit interior showing
	// through, the shop's own light at night); else neon/billboards.
	float glass = step(COLOR.a, 0.9);
	ALBEDO = mix(COLOR.rgb * 0.55, vec3(0.025, 0.032, 0.04) + COLOR.rgb * 0.03, glass);
	EMISSION = COLOR.rgb * mix(mix(0.35, 0.05, glass), mix(3.2, 0.5, glass), night);
	ROUGHNESS = mix(0.4, 0.06, glass);
	METALLIC = glass * 0.5;
	if (pixel_art > 0.5 && glass > 0.5) {
		// Pixel art: flat painted glass, two diagonal glints at 16 px/m
		// (no live reflections: smooth gradients fight the pixels).
		float d = floor((wp.x + wp.z) * 16.0 + wp.y * 16.0);
		float band = step(mod(d, 40.0), 3.0) + step(abs(mod(d, 40.0) - 6.0), 0.5);
		ALBEDO = mix(vec3(0.07, 0.11, 0.15), vec3(0.3, 0.42, 0.5), clamp(band, 0.0, 1.0)) + COLOR.rgb * 0.08;
		ROUGHNESS = 1.0;
		METALLIC = 0.0;
		SPECULAR = 0.1;
	}
}"""
		_glow_mat = ShaderMaterial.new()
		_glow_mat.shader = sh
	return _glow_mat


## A river block (the town plan's "~"): the roads and pavements round the
## edge stay (between river blocks they are the bridges), the middle drops
## to a riverbed under water inside stone embankments with railings.
func _river(ground: StaticBody3D, o: Vector3) -> void:
	var c := CityGen.CHUNK
	var raise := CityGen.ROAD * 0.5
	var inner := raise + CityGen.PAVEMENT
	# Road ring.
	_slab(ground, o + Vector3(c * 0.5, -0.25, raise * 0.5), Vector3(c, 0.5, raise))
	_slab(ground, o + Vector3(c * 0.5, -0.25, c - raise * 0.5), Vector3(c, 0.5, raise))
	_slab(ground, o + Vector3(raise * 0.5, -0.25, c * 0.5), Vector3(raise, 0.5, c - raise * 2.0))
	_slab(ground, o + Vector3(c - raise * 0.5, -0.25, c * 0.5), Vector3(raise, 0.5, c - raise * 2.0))
	# Pavement ring (raised like every block's).
	var pw := CityGen.PAVEMENT
	_slab(ground, o + Vector3(c * 0.5, 0.0, raise + pw * 0.5), Vector3(c - raise * 2.0, 0.3, pw))
	_slab(ground, o + Vector3(c * 0.5, 0.0, c - raise - pw * 0.5), Vector3(c - raise * 2.0, 0.3, pw))
	_slab(ground, o + Vector3(raise + pw * 0.5, 0.0, c * 0.5), Vector3(pw, 0.3, c - inner * 2.0))
	_slab(ground, o + Vector3(c - raise - pw * 0.5, 0.0, c * 0.5), Vector3(pw, 0.3, c - inner * 2.0))
	# Riverbed and water.
	var w := c - inner * 2.0
	_slab(ground, o + Vector3(c * 0.5, -3.25, c * 0.5), Vector3(w, 0.5, w))
	var water := MeshInstance3D.new()
	var pm := PlaneMesh.new()
	pm.size = Vector2(w, w)
	water.mesh = pm
	water.material_override = StreetProps.materials()[1]
	water.position = o + Vector3(c * 0.5, -1.3, c * 0.5)
	water.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
	add_child(water)
	# Embankment walls down to the bed, railings along the top.
	var stone := StandardMaterial3D.new()
	stone.albedo_color = Color(0.55, 0.52, 0.47)
	stone.roughness = 0.95
	var rail := StandardMaterial3D.new()
	rail.albedo_color = Color(0.08, 0.09, 0.1)
	rail.metallic = 0.6
	for side in 4:
		var along_x := side < 2
		var off := inner + 0.25 if side % 2 == 0 else c - inner - 0.25
		var centre := o + (Vector3(c * 0.5, -1.45, off) if along_x else Vector3(off, -1.45, c * 0.5))
		var size := Vector3(w + 0.5, 3.4, 0.5) if along_x else Vector3(0.5, 3.4, w + 0.5)
		var wall := _slab(ground, centre, size)
		wall.material_override = stone
		var rc := centre + Vector3(0, 2.6, 0) - (Vector3(0, 0, 0.0))
		var rm := MeshInstance3D.new()
		var bm := BoxMesh.new()
		bm.size = Vector3(size.x, 0.06, 0.06) if along_x else Vector3(0.06, 0.06, size.z)
		rm.mesh = bm
		rm.material_override = rail
		rm.position = rc
		add_child(rm)
		var rail_cs := CollisionShape3D.new()
		var rb := BoxShape3D.new()
		rb.size = Vector3(size.x, 1.0, 0.1) if along_x else Vector3(0.1, 1.0, size.z)
		rail_cs.shape = rb
		ground.add_child(rail_cs)
		rail_cs.global_position = centre + Vector3(0, 2.2, 0)


static var _grass_mat: ShaderMaterial
static var _sea_mat: ShaderMaterial
static var _sand_mat: ShaderMaterial
static var _wall_mat: StandardMaterial3D
## Water level of the sea, the river and the harbour.
const SEA_Y := -1.3


## Open sea from `z0` to `z1` (block-local) across the block: a swelling
## water surface (sea.gdshader) over a seabed you can sink to.
func _sea(ground: StaticBody3D, o: Vector3, z0: float, z1: float) -> void:
	var c := CityGen.CHUNK
	var bed := _slab(ground, o + Vector3(c * 0.5, -6.25, (z0 + z1) * 0.5), Vector3(c, 0.5, z1 - z0))
	bed.material_override = _sand()
	var water := MeshInstance3D.new()
	var pm := PlaneMesh.new()
	pm.size = Vector2(c, z1 - z0)
	pm.subdivide_width = 24
	pm.subdivide_depth = int((z1 - z0) / 4.0)
	water.mesh = pm
	if _sea_mat == null:
		_sea_mat = ShaderMaterial.new()
		_sea_mat.shader = load("res://shaders/sea.gdshader")
	water.material_override = _sea_mat
	water.position = o + Vector3(c * 0.5, SEA_Y, (z0 + z1) * 0.5)
	water.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
	add_child(water)


## A beach block: the prom road and promenade on its north side, a sea
## wall down to the sand, sand shelving into the sea (CityGen._beach).
func _beach(ground: StaticBody3D, o: Vector3) -> void:
	var c := CityGen.CHUNK
	var raise := CityGen.ROAD * 0.5
	var prom := raise + CityGen.PROM_D
	_slab(ground, o + Vector3(c * 0.5, -0.25, raise * 0.5), Vector3(c, 0.5, raise))
	_slab(ground, o + Vector3(c * 0.5, -0.1, raise + CityGen.PROM_D * 0.5), Vector3(c, 0.5, CityGen.PROM_D))
	# The sea wall: stone face from the prom down to the sand.
	if _wall_mat == null:
		_wall_mat = StandardMaterial3D.new()
		_wall_mat.albedo_color = Color(0.5, 0.48, 0.44)
		_wall_mat.roughness = 0.95
	var wall := _slab(ground, o + Vector3(c * 0.5, -1.2, prom + 0.3), Vector3(c, 2.6, 0.6))
	wall.material_override = _wall_mat
	# Dry sand, then the shelf down under the water.
	var sand_top := CityGen.SAND_Y + 0.15
	var dry_end := 62.0
	var dry := _slab(ground, o + Vector3(c * 0.5, sand_top - 0.5, (prom + 0.6 + dry_end) * 0.5), Vector3(c, 1.0, dry_end - prom - 0.6))
	dry.material_override = _sand()
	var shelf := CollisionShape3D.new()
	var sb := BoxShape3D.new()
	var run := c - dry_end
	var drop := 3.0
	var slope := atan2(drop, run)
	sb.size = Vector3(c, 1.0, sqrt(run * run + drop * drop))
	shelf.shape = sb
	ground.add_child(shelf)
	var mid := o + Vector3(c * 0.5, sand_top - drop * 0.5 - 0.5, dry_end + run * 0.5)
	shelf.global_transform = Transform3D(Basis(Vector3.RIGHT, -slope), mid)
	var sm := MeshInstance3D.new()
	var bm := BoxMesh.new()
	bm.size = sb.size
	sm.mesh = bm
	sm.material_override = _sand()
	ground.add_child(sm)
	sm.global_transform = shelf.global_transform
	_sea(ground, o, 50.0, c)


## Sea walls and railings along the block's edges that face the sea.
func _coast(ground: StaticBody3D, o: Vector3) -> void:
	var coast: Array = spec.get("coast", [])
	if coast.is_empty():
		return
	var c := CityGen.CHUNK
	if _wall_mat == null:
		_wall_mat = StandardMaterial3D.new()
		_wall_mat.albedo_color = Color(0.5, 0.48, 0.44)
		_wall_mat.roughness = 0.95
	var rail := StandardMaterial3D.new()
	rail.albedo_color = Color(0.85, 0.85, 0.82)
	for side: int in coast:
		var along_x := side < 2
		var off := 0.3 if side % 2 == 0 else c - 0.3
		var centre := o + (Vector3(c * 0.5, -3.0, off) if along_x else Vector3(off, -3.0, c * 0.5))
		var size := Vector3(c, 6.3, 0.6) if along_x else Vector3(0.6, 6.3, c)
		var w := _slab(ground, centre, size)
		w.material_override = _wall_mat
		var top := centre + Vector3(0, 3.15 + 0.55, 0)
		var rm := MeshInstance3D.new()
		var bm := BoxMesh.new()
		bm.size = Vector3(c, 0.08, 0.08) if along_x else Vector3(0.08, 0.08, c)
		rm.mesh = bm
		rm.material_override = rail
		add_child(rm)
		rm.global_position = top + Vector3(0, 0.5, 0)
		var cs := CollisionShape3D.new()
		var rb := BoxShape3D.new()
		rb.size = Vector3(c, 1.1, 0.1) if along_x else Vector3(0.1, 1.1, c)
		cs.shape = rb
		ground.add_child(cs)
		cs.global_position = top


static func _sand() -> ShaderMaterial:
	if _sand_mat == null:
		var sh := Shader.new()
		sh.code = """shader_type spatial;
varying vec3 wp;
float h(vec2 p) { return fract(sin(dot(p, vec2(12.9898, 78.233))) * 43758.5453); }
global uniform float pixel_art;
global uniform float wet;
global uniform sampler2D px_sand : source_color, filter_nearest_mipmap_anisotropic, repeat_enable;
void vertex() { wp = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz; }
void fragment() {
	vec3 c = pixel_art > 0.5 ? texture(px_sand, wp.xz * 0.5).rgb : mix(vec3(0.55, 0.45, 0.3), vec3(0.62, 0.52, 0.36), h(floor(wp.xz * 6.0)));
	float damp = clamp((-0.9 - wp.y) * 2.0, 0.0, 1.0);  // wet below the tide line
	c *= mix(1.0, 0.7, max(damp, wet * 0.5));
	ALBEDO = c;
	ROUGHNESS = mix(0.95, 0.4, damp);
}"""
		_sand_mat = ShaderMaterial.new()
		_sand_mat.shader = sh
	return _sand_mat


static func _grass() -> ShaderMaterial:
	if _grass_mat == null:
		var sh := Shader.new()
		sh.code = """shader_type spatial;
varying vec3 wp;
float h(vec2 p) { return fract(sin(dot(p, vec2(12.9898, 78.233))) * 43758.5453); }
float n(vec2 p) { vec2 i = floor(p); vec2 f = fract(p); f = f * f * (3.0 - 2.0 * f);
	return mix(mix(h(i), h(i + vec2(1, 0)), f.x), mix(h(i + vec2(0, 1)), h(i + vec2(1, 1)), f.x), f.y); }
global uniform float pixel_art;
global uniform sampler2D px_grass : source_color, filter_nearest_mipmap_anisotropic, repeat_enable;
void vertex() { wp = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz; }
void fragment() {
	float k = n(wp.xz * 0.35) * 0.6 + n(wp.xz * 2.1) * 0.3 + h(floor(wp.xz * 9.0)) * 0.1;
	ALBEDO = pixel_art > 0.5 ? texture(px_grass, wp.xz * 0.5).rgb : mix(vec3(0.16, 0.25, 0.09), vec3(0.3, 0.36, 0.14), k);
	ROUGHNESS = 0.95;
}"""
		_grass_mat = ShaderMaterial.new()
		_grass_mat.shader = sh
	return _grass_mat


func _slab(body: StaticBody3D, centre: Vector3, size: Vector3) -> MeshInstance3D:
	var cs := CollisionShape3D.new()
	var box := BoxShape3D.new()
	box.size = size
	cs.shape = box
	body.add_child(cs)
	cs.global_position = centre
	var mi := MeshInstance3D.new()
	var bm := BoxMesh.new()
	bm.size = size
	mi.mesh = bm
	mi.material_override = street_mat
	body.add_child(mi)
	mi.global_position = centre
	return mi


## A street lamp (origin at the pole's middle, 3.15 m up): pole, arm and
## head in metal, the head's lens and a pool of light on the pavement in the
## night glow (lamp_glow.gdshader). Three surfaces, one MultiMesh per block.
static func lamp_mesh() -> Mesh:
	var metal := StandardMaterial3D.new()
	metal.albedo_color = Color(0.18, 0.19, 0.2)
	metal.metallic = 0.6
	metal.roughness = 0.5
	var st := SurfaceTool.new()
	st.begin(Mesh.PRIMITIVE_TRIANGLES)
	var cyl := CylinderMesh.new()
	cyl.top_radius = 0.07
	cyl.bottom_radius = 0.1
	cyl.height = 6.0
	cyl.radial_segments = 8
	st.append_from(cyl, 0, Transform3D.IDENTITY)
	var arm := BoxMesh.new()
	arm.size = Vector3(1.4, 0.08, 0.08)
	st.append_from(arm, 0, Transform3D(Basis(), Vector3(0.65, 2.9, 0)))
	var head := BoxMesh.new()
	head.size = Vector3(0.55, 0.14, 0.28)
	st.append_from(head, 0, Transform3D(Basis(), Vector3(1.3, 2.88, 0)))
	st.generate_normals()
	var mesh := st.commit()
	mesh.surface_set_material(0, metal)
	var glow_shader := preload("res://shaders/lamp_glow.gdshader")
	var lens := ShaderMaterial.new()
	lens.shader = glow_shader
	var st2 := SurfaceTool.new()
	st2.begin(Mesh.PRIMITIVE_TRIANGLES)
	var lb := BoxMesh.new()
	lb.size = Vector3(0.45, 0.03, 0.22)
	st2.append_from(lb, 0, Transform3D(Basis(), Vector3(1.3, 2.8, 0)))
	st2.commit(mesh)
	mesh.surface_set_material(1, lens)
	var pool := ShaderMaterial.new()
	pool.shader = glow_shader
	pool.set_shader_parameter("pool", true)
	var st3 := SurfaceTool.new()
	st3.begin(Mesh.PRIMITIVE_TRIANGLES)
	var q := PlaneMesh.new()
	q.size = Vector2(9.0, 9.0)
	st3.append_from(q, 0, Transform3D(Basis(), Vector3(1.3, -3.08, 0)))
	st3.commit(mesh)
	mesh.surface_set_material(2, pool)
	return mesh


func _lamps(points: Array) -> void:
	if _lamp_mesh == null:
		_lamp_mesh = lamp_mesh()
	var mmi := MultiMeshInstance3D.new()
	var mm := MultiMesh.new()
	mm.transform_format = MultiMesh.TRANSFORM_3D
	mm.mesh = _lamp_mesh
	mm.instance_count = points.size()
	var body := StaticBody3D.new()
	for i in points.size():
		var p: Vector3 = points[i]
		mm.set_instance_transform(i, Transform3D(Basis(), p + Vector3(0, 3.15, 0)))
		var cs := CollisionShape3D.new()
		var sh := CylinderShape3D.new()
		sh.radius = 0.1
		sh.height = 6.0
		cs.shape = sh
		cs.position = p + Vector3(0, 3.15, 0) - position  # the block sits at the origin
		body.add_child(cs)
	add_child(body)  # filled first: shapes added in the world rebuild the body each time
	mmi.multimesh = mm
	mmi.visibility_range_end = 220.0
	add_child(mmi)


func _car(p: Vector3, yaw: float) -> void:
	var car := make_car(absi(hash(p)))
	# Placed before add_child (frozen kinematic: moved after, Jolt sweeps it
	# from the origin). The block sits at the origin.
	car.transform = Transform3D(Basis(Vector3.UP, yaw), p - position)
	add_child(car)


## A placeholder car (1,400 kg, body + cabin boxes), frozen static. Shared by
## parked cars and traffic. `tint` picks one of the shared paint materials.
## A parked or driving civilian car (Vehicles: real models, varied kinds
## and paints).
static func make_car(tint: int) -> RigidBody3D:
	return Vehicles.civilian(tint)
