class_name StreetProps
extends RefCounted
## The block's greenery and street furniture as geometry (owner: "lack of
## vegetation", "build out the world"): trees (faceted leafy canopies or
## stacked conifer tiers on a trunk), benches, bins, hydrants, bus shelters,
## traffic lights, planters, paths, ponds, a plaza monument, containers.
## Everything for a block goes into ONE mesh (vertex colours; water a second
## surface) and ONE static body of simple colliders: two draws a block.

const WOOD := Color(0.36, 0.24, 0.15)
const METAL := Color(0.16, 0.17, 0.18)
const STONE := Color(0.62, 0.6, 0.56)
const PAVING := Color(0.55, 0.52, 0.47)
const BARK := Color(0.26, 0.19, 0.13)
const LEAVES := [Color(0.2, 0.33, 0.14), Color(0.24, 0.37, 0.16), Color(0.17, 0.28, 0.12), Color(0.29, 0.36, 0.15)]
const NEEDLES := [Color(0.11, 0.22, 0.13), Color(0.13, 0.25, 0.15)]

static var _mat: ShaderMaterial
static var _water: StandardMaterial3D
## While building: subtracted from collider positions (debris builds around
## its own origin), and the item key colliders are tagged with.
static var _off := Vector3.ZERO
static var _item := ""
## Debris mass by type (kg); a type missing here doesn't break.
const MASS := {"tree": 350.0, "bench": 60.0, "bin": 25.0, "hydrant": 90.0, "shelter": 180.0, "light": 120.0,
	"planter": 700.0, "monument": 4000.0, "container": 2400.0, "cafe": 40.0, "newsbox": 45.0, "mailbox": 80.0,
	"sign": 30.0, "kiosk": 400.0, "cone": 4.0, "barrier": 60.0, "bollard": 150.0, "manhole": 0.0,
	"phonebox": 350.0, "beacon": 40.0, "zebra": 0.0, "yellow": 0.0, "wheelie": 20.0, "foodvan": 2400.0, "platforms": 0.0,
	"fence": 45.0, "wall": 700.0, "shed": 250.0, "washing": 15.0, "biffa": 120.0, "bags": 25.0, "pallets": 90.0,
	"skip": 1600.0, "garages": 9000.0, "greenhouse": 150.0, "paydisplay": 90.0, "lawn": 0.0, "tarmac": 0.0, "bay": 0.0, "plot": 0.0}
## Rough footprint radius by type, for what a blow reaches.
const REACH := {"tree": 0.5, "bench": 1.0, "bin": 0.4, "hydrant": 0.3, "shelter": 1.9, "light": 0.3,
	"planter": 0.9, "monument": 1.7, "container": 3.0, "cafe": 1.2, "newsbox": 0.4, "mailbox": 0.4,
	"sign": 0.2, "kiosk": 1.6, "cone": 0.25, "barrier": 1.0, "bollard": 0.2, "manhole": 0.0,
	"phonebox": 0.6, "beacon": 0.2, "zebra": 0.0, "yellow": 0.0, "wheelie": 0.4, "foodvan": 2.6, "platforms": 0.0,
	"fence": 1.5, "wall": 1.5, "shed": 1.3, "washing": 1.0, "biffa": 0.8, "bags": 0.5, "pallets": 0.7,
	"skip": 2.0, "garages": 6.0, "greenhouse": 1.2, "paydisplay": 0.3, "lawn": 0.0, "tarmac": 0.0, "bay": 0.0, "plot": 0.0}


static func materials() -> Array[Material]:
	if _mat == null:
		# Vertex colours; in pixel art, foliage (green-dominant vertices) wears
		# the authored leaf texture, projected in world space (trees, hedges).
		var sh := Shader.new()
		sh.code = """shader_type spatial;
global uniform float pixel_art;
global uniform sampler2D px_leaves : source_color, filter_nearest_mipmap_anisotropic, repeat_enable;
varying vec3 wp;
varying vec3 wn;
void vertex() {
	wp = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz;
	wn = normalize((MODEL_MATRIX * vec4(NORMAL, 0.0)).xyz);
}
void fragment() {
	vec3 c = COLOR.rgb;
	bool leaf = c.g > c.r * 1.15 && c.g > c.b * 1.25;
	if (pixel_art > 0.5 && leaf) {
		vec3 an = abs(wn);
		vec2 uv = an.y > 0.6 ? wp.xz : (an.x > an.z ? wp.zy : wp.xy);
		vec3 lt = texture(px_leaves, uv * 0.5).rgb;
		c = lt * (c / vec3(0.24, 0.36, 0.16));
	}
	ALBEDO = c;
	ROUGHNESS = 0.85;
}"""
		_mat = ShaderMaterial.new()
		_mat.shader = sh
		_water = StandardMaterial3D.new()
		_water.albedo_color = Color(0.09, 0.14, 0.13)
		_water.roughness = 0.05
		_water.metallic = 0.4
	return [_mat, _water]


## Build the block's mesh + colliders under `parent`. Returns the MeshInstance.
static func build(parent: Node3D, spec: Dictionary) -> MeshInstance3D:
	var mats := materials()
	var st := SurfaceTool.new()
	st.begin(Mesh.PRIMITIVE_TRIANGLES)
	var water := SurfaceTool.new()
	water.begin(Mesh.PRIMITIVE_TRIANGLES)
	var any_water := false
	var body := PropBody.new()
	body.name = "PropBody"
	body.chunk = parent
	parent.add_child(body)
	var broken: Dictionary = spec.get("broken", {})
	_off = Vector3.ZERO
	var trees: Array = spec["trees"]
	for i in trees.size():
		_item = "t%d" % i
		if not broken.has(_item):
			_tree(st, body, trees[i])
	var props: Array = spec["props"]
	for i in props.size():
		var p: Dictionary = props[i]
		_item = "p%d" % i
		if broken.has(_item):
			continue
		if p["type"] == "pond":
			# A rounded pond (a 14-sided disc) with a stone edge.
			var ps: Vector3 = p["size"]
			_prism(st, p["pos"] + Vector3(0, 0.14, 0), (ps.x + ps.z) * 0.25 + 0.5, (ps.x + ps.z) * 0.25 + 0.5, 0.1, 14, STONE * 0.85)
			_prism(water, p["pos"] + Vector3(0, 0.18, 0), (ps.x + ps.z) * 0.25, (ps.x + ps.z) * 0.25, 0.08, 14, Color.WHITE)
			any_water = true
		else:
			_prop(st, body, p)
	var mesh := ArrayMesh.new()
	st.generate_normals()
	st.commit(mesh)
	if any_water:
		water.generate_normals()
		water.commit(mesh)
	var mi := MeshInstance3D.new()
	mi.name = "StreetProps"
	mi.mesh = mesh
	mi.set_surface_override_material(0, mats[0])
	if any_water:
		mi.set_surface_override_material(1, mats[1])
	mi.visibility_range_end = 320.0
	parent.add_child(mi)
	return mi


static func _collider(body: PhysicsBody3D, c: Vector3, size: Vector3, yaw := 0.0) -> void:
	var cs := CollisionShape3D.new()
	var b := BoxShape3D.new()
	b.size = size
	cs.shape = b
	cs.set_meta("item", _item)
	body.add_child(cs)
	cs.transform = Transform3D(Basis(Vector3.UP, yaw), c)  # c is already relative to _off


## The item a spec key names ("t3": a tree, "p5": a prop), or {}.
static func item(spec: Dictionary, key: String) -> Dictionary:
	var list: Array = spec["trees"] if key.begins_with("t") else spec["props"]
	var i := int(key.substr(1))
	return list[i] if i >= 0 and i < list.size() else {}


static func type_of(key: String, it: Dictionary) -> String:
	return "tree" if key.begins_with("t") else str(it.get("type", ""))


## A broken-off item as a rigid body under `parent`, at the item's place,
## built from the same geometry. Trees topple away from `push`.
static func debris(parent: Node, key: String, it: Dictionary, push: Vector3) -> RigidBody3D:
	var typ := type_of(key, it)
	var at: Vector3 = it["pos"]
	var rb := RigidBody3D.new()
	rb.name = "Prop_" + typ
	rb.mass = float(MASS.get(typ, 100.0))
	parent.add_child(rb)
	rb.global_transform = Transform3D(Basis(), at)
	var st := SurfaceTool.new()
	st.begin(Mesh.PRIMITIVE_TRIANGLES)
	_off = at
	_item = key
	if typ == "tree":
		_tree(st, rb, it)
		var h: float = it["h"]
		var r: float = it["r"]
		var cs := CollisionShape3D.new()
		var sp := SphereShape3D.new()
		sp.radius = r * 0.85
		cs.shape = sp
		cs.position = Vector3(0, 0.15 + h * (0.45 if it["kind"] == "leafy" else 0.3) + r * 0.6, 0)
		rb.add_child(cs)
	else:
		_prop(st, rb, it)
	_off = Vector3.ZERO
	st.generate_normals()
	var mi := MeshInstance3D.new()
	mi.mesh = st.commit()
	mi.material_override = materials()[0]
	mi.position = -at
	rb.add_child(mi)
	var flat := Vector3(push.x, 0.0, push.z)
	rb.linear_velocity = push * (120.0 / maxf(rb.mass, 30.0)) + Vector3.UP * 1.5
	if typ == "tree" and flat.length() > 0.01:
		# Topple: spin about the horizontal axis across the blow.
		rb.angular_velocity = flat.normalized().cross(Vector3.DOWN) * -1.6
	return rb


static func _tree(st: SurfaceTool, body: PhysicsBody3D, t: Dictionary) -> void:
	var p: Vector3 = t["pos"]
	var h: float = t["h"]
	var r: float = t["r"]
	var rng := RandomNumberGenerator.new()
	rng.seed = int(t["seed"])
	var trunk_h := h * (0.45 if t["kind"] == "leafy" else 0.3)
	if _off != Vector3.ZERO:
		p -= _off
	_prism(st, p + Vector3(0, 0.15, 0), 0.16 + r * 0.03, 0.1, trunk_h, 6, BARK)
	_collider(body, p + Vector3(0, 0.15 + trunk_h * 0.5, 0), Vector3(0.35, trunk_h, 0.35))
	if t["kind"] == "conifer":
		var tiers := 4
		for i in tiers:
			var k := 1.0 - float(i) / tiers
			var y := 0.15 + trunk_h * 0.6 + i * (h - trunk_h) / tiers
			_prism(st, p + Vector3(0, y, 0), r * (0.45 + 0.55 * k), 0.05, (h - trunk_h) / tiers * 1.6, 7, NEEDLES[i % 2])
	else:
		var green: Color = LEAVES[rng.randi() % LEAVES.size()]
		for i in rng.randi_range(4, 6):
			var off := Vector3(rng.randf_range(-0.55, 0.55) * r, rng.randf_range(-0.25, 0.45) * r, rng.randf_range(-0.55, 0.55) * r)
			var c := p + Vector3(0, 0.15 + trunk_h + r * 0.55, 0) + off
			_lump(st, c, r * rng.randf_range(0.55, 0.8), green * rng.randf_range(0.85, 1.15), rng)


static func _prop(st: SurfaceTool, body: PhysicsBody3D, p: Dictionary) -> void:
	var at: Vector3 = (p["pos"] as Vector3) + Vector3(0, 0.15, 0) - _off
	var yaw: float = p.get("yaw", 0.0)
	var b := Basis(Vector3.UP, yaw)
	match str(p["type"]):
		"bench":
			_box(st, at + b * Vector3(0, 0.45, 0), Vector3(1.8, 0.07, 0.45), yaw, WOOD)
			_box(st, at + b * Vector3(0, 0.75, -0.2), Vector3(1.8, 0.4, 0.06), yaw, WOOD)
			for x: float in [-0.75, 0.75]:
				_box(st, at + b * Vector3(x, 0.22, 0), Vector3(0.07, 0.45, 0.45), yaw, METAL)
			_collider(body, at + b * Vector3(0, 0.45, -0.05), Vector3(1.8, 0.9, 0.5), yaw)
		"bin":
			_prism(st, at, 0.28, 0.3, 0.95, 8, Color(0.12, 0.2, 0.14))
			_collider(body, at + Vector3(0, 0.47, 0), Vector3(0.56, 0.95, 0.56))
		"hydrant":
			_prism(st, at, 0.14, 0.12, 0.6, 8, Color(0.55, 0.08, 0.06))
			_prism(st, at + Vector3(0, 0.6, 0), 0.16, 0.05, 0.14, 8, Color(0.5, 0.07, 0.05))
			_collider(body, at + Vector3(0, 0.37, 0), Vector3(0.3, 0.74, 0.3))
		"shelter":
			_box(st, at + b * Vector3(0, 2.5, 0), Vector3(3.6, 0.1, 1.6), yaw, METAL)
			_box(st, at + b * Vector3(0, 1.3, -0.75), Vector3(3.4, 2.2, 0.05), yaw, Color(0.45, 0.52, 0.55))
			for x: float in [-1.7, 1.7]:
				_box(st, at + b * Vector3(x, 1.25, -0.75), Vector3(0.08, 2.5, 0.08), yaw, METAL)
			_box(st, at + b * Vector3(0, 0.45, -0.55), Vector3(2.4, 0.06, 0.35), yaw, METAL)
			_collider(body, at + b * Vector3(0, 1.3, -0.75), Vector3(3.6, 2.5, 0.2), yaw)
			_collider(body, at + b * Vector3(0, 2.5, 0), Vector3(3.6, 0.15, 1.6), yaw)
		"light":
			_prism(st, at, 0.09, 0.07, 3.3, 6, METAL)
			_box(st, at + Vector3(0, 3.6, 0), Vector3(0.32, 0.95, 0.3), yaw, Color(0.12, 0.12, 0.11))
			for i in 3:
				var lc: Color = [Color(0.55, 0.05, 0.04), Color(0.5, 0.36, 0.05), Color(0.06, 0.4, 0.12)][i]
				_box(st, at + Vector3(0, 3.9 - i * 0.3, 0) + b * Vector3(0, 0, 0.16), Vector3(0.18, 0.18, 0.04), yaw, lc)
			_collider(body, at + Vector3(0, 1.65, 0), Vector3(0.18, 3.3, 0.18))
		"planter":
			_box(st, at + Vector3(0, 0.3, 0), Vector3(1.6, 0.6, 1.6), yaw, STONE)
			_box(st, at + Vector3(0, 0.59, 0), Vector3(1.4, 0.02, 1.4), yaw, Color(0.22, 0.16, 0.1))
			_collider(body, at + Vector3(0, 0.3, 0), Vector3(1.6, 0.6, 1.6), yaw)
		"path":
			_box(st, at + Vector3(0, 0.005, 0), p["size"], yaw, PAVING)
		"monument":
			_box(st, at + Vector3(0, 0.6, 0), Vector3(3.2, 1.2, 3.2), yaw, STONE * 0.9)
			_box(st, at + Vector3(0, 3.7, 0), Vector3(1.1, 5.0, 1.1), yaw, STONE)
			_box(st, at + Vector3(0, 6.4, 0), Vector3(1.6, 0.4, 1.6), yaw, STONE * 0.85)
			_collider(body, at + Vector3(0, 0.6, 0), Vector3(3.2, 1.2, 3.2), yaw)
			_collider(body, at + Vector3(0, 3.7, 0), Vector3(1.1, 5.0, 1.1), yaw)
		"cafe":
			# A café table out front: round top, two chairs, a striped umbrella.
			var uc: Color = [Color(0.75, 0.15, 0.12), Color(0.1, 0.4, 0.3), Color(0.9, 0.75, 0.3), Color(0.15, 0.25, 0.55)][absi(hash(at)) % 4]
			_prism(st, at, 0.04, 0.04, 0.72, 6, METAL)
			_prism(st, at + Vector3(0, 0.72, 0), 0.38, 0.38, 0.04, 10, Color(0.85, 0.84, 0.8))
			for sx: float in [-0.65, 0.65]:
				var cp := at + b * Vector3(sx, 0, 0)
				_box(st, cp + Vector3(0, 0.45, 0), Vector3(0.42, 0.05, 0.42), yaw, WOOD)
				_box(st, cp + b * Vector3(sx * 0.3, 0.7, 0), Vector3(0.05, 0.5, 0.42), yaw, WOOD)
				_box(st, cp + Vector3(0, 0.22, 0), Vector3(0.36, 0.45, 0.04), yaw, METAL)
			_prism(st, at, 0.025, 0.025, 2.2, 6, METAL)
			_prism(st, at + Vector3(0, 2.05, 0), 1.25, 0.05, 0.4, 8, uc)
			_collider(body, at + Vector3(0, 0.4, 0), Vector3(1.6, 0.8, 0.8), yaw)
		"newsbox":
			var nc: Color = [Color(0.15, 0.3, 0.6), Color(0.7, 0.12, 0.1), Color(0.85, 0.7, 0.15)][absi(hash(at)) % 3]
			_box(st, at + Vector3(0, 0.55, 0), Vector3(0.5, 1.1, 0.45), yaw, nc)
			_box(st, at + b * Vector3(0, 0.75, 0.23), Vector3(0.36, 0.3, 0.02), yaw, Color(0.75, 0.8, 0.82))
			_collider(body, at + Vector3(0, 0.55, 0), Vector3(0.5, 1.1, 0.45), yaw)
		"mailbox":
			# A red pillar box: a round body, a domed cap, a black slot band.
			var red := Color(0.72, 0.05, 0.05)
			_prism(st, at, 0.27, 0.27, 1.25, 12, red)
			_prism(st, at + Vector3(0, 1.25, 0), 0.31, 0.06, 0.22, 12, red * 0.9)
			_prism(st, at + Vector3(0, 0.0, 0), 0.31, 0.31, 0.08, 12, Color(0.05, 0.05, 0.05))
			_box(st, at + b * Vector3(0, 1.0, 0.27), Vector3(0.26, 0.04, 0.02), yaw, Color(0.03, 0.03, 0.03))
			_collider(body, at + Vector3(0, 0.7, 0), Vector3(0.55, 1.4, 0.55), yaw)
		"phonebox":
			# The red telephone box: glazed sides, a crown roof, the lit sign.
			var pr := Color(0.75, 0.04, 0.04)
			for sx: float in [-0.5, 0.5]:
				for sz: float in [-0.5, 0.5]:
					_box(st, at + b * Vector3(sx, 1.25, sz), Vector3(0.1, 2.5, 0.1), yaw, pr)
			for face in 4:
				var fb := Basis(Vector3.UP, yaw + face * PI * 0.5)
				_box(st, at + fb * Vector3(0, 1.3, 0.5), Vector3(0.9, 1.9, 0.03), yaw + face * PI * 0.5, Color(0.55, 0.62, 0.62))
				for row in 6:
					_box(st, at + fb * Vector3(0, 0.5 + row * 0.32, 0.51), Vector3(0.9, 0.04, 0.03), yaw + face * PI * 0.5, pr)
				_box(st, at + fb * Vector3(0, 2.38, 0.5), Vector3(0.8, 0.16, 0.04), yaw + face * PI * 0.5, Color(0.92, 0.92, 0.86))
			_box(st, at + Vector3(0, 0.1, 0), Vector3(1.05, 0.2, 1.05), yaw, pr)
			_box(st, at + Vector3(0, 2.55, 0), Vector3(1.1, 0.12, 1.1), yaw, pr)
			_prism(st, at + Vector3(0, 2.6, 0), 0.62, 0.3, 0.28, 4, pr)
			_collider(body, at + Vector3(0, 1.3, 0), Vector3(1.05, 2.6, 1.05), yaw)
		"beacon":
			# A Belisha beacon: black and white pole, an amber globe.
			for k in 6:
				_prism(st, at + Vector3(0, k * 0.42, 0), 0.06, 0.06, 0.42, 8, Color(0.05, 0.05, 0.05) if k % 2 == 0 else Color(0.92, 0.92, 0.9))
			_prism(st, at + Vector3(0, 2.52, 0), 0.2, 0.2, 0.3, 10, Color(1.0, 0.55, 0.05))
			_prism(st, at + Vector3(0, 2.82, 0), 0.2, 0.05, 0.12, 10, Color(1.0, 0.6, 0.1))
			_collider(body, at + Vector3(0, 1.4, 0), Vector3(0.15, 2.8, 0.15))
		"zebra":
			# Stripes across the road (`size`.z across, laid along yaw).
			var across: float = (p["size"] as Vector3).z
			var n := int(across / 1.0)
			for k in n:
				var zc := -across * 0.5 + 0.5 + k * 1.0
				_box(st, at + b * Vector3(0, -0.13, zc), Vector3(2.8, 0.02, 0.5), yaw, Color(0.95, 0.95, 0.93))
		"yellow":
			# Double yellow lines along the kerb.
			var ll: float = (p["size"] as Vector3).x
			for zc2: float in [-0.08, 0.08]:
				_box(st, at + b * Vector3(0, -0.135, zc2), Vector3(ll, 0.02, 0.09), yaw, Color(0.95, 0.75, 0.1))
		"wheelie":
			var wc: Color = [Color(0.08, 0.08, 0.08), Color(0.1, 0.35, 0.15), Color(0.15, 0.3, 0.55), Color(0.5, 0.32, 0.2)][absi(hash(at)) % 4]
			_box(st, at + Vector3(0, 0.5, 0), Vector3(0.58, 1.0, 0.72), yaw, wc)
			_box(st, at + Vector3(0, 1.03, 0), Vector3(0.62, 0.06, 0.78), yaw, wc * 0.85)
			_collider(body, at + Vector3(0, 0.52, 0), Vector3(0.6, 1.05, 0.75), yaw)
		"foodvan":
			# A burger van at the kerb: hatch open, awning out, a menu board.
			var vc: Color = [Color(0.92, 0.92, 0.88), Color(0.95, 0.8, 0.85), Color(0.75, 0.88, 0.95)][absi(hash(at)) % 3]
			_box(st, at + Vector3(0, 1.5, 0), Vector3(2.1, 2.4, 4.6), yaw, vc)
			_box(st, at + b * Vector3(0, 0.35, 0), Vector3(2.0, 0.5, 4.4), yaw, Color(0.12, 0.12, 0.13))
			_box(st, at + b * Vector3(1.06, 1.75, -0.3), Vector3(0.03, 1.0, 2.6), yaw, Color(0.98, 0.9, 0.6))
			_box(st, at + b * Vector3(1.5, 2.4, -0.3), Vector3(0.9, 0.06, 2.8), yaw, Color(0.75, 0.12, 0.1))
			_box(st, at + b * Vector3(1.12, 2.15, -0.3), Vector3(0.05, 0.35, 2.4), yaw, Color(0.15, 0.15, 0.16))
			for wz: float in [-1.4, 1.4]:
				for wx: float in [-1.0, 1.0]:
					_box(st, at + b * Vector3(wx, 0.35, wz), Vector3(0.25, 0.7, 0.7), yaw, Color(0.06, 0.06, 0.06))
			_collider(body, at + Vector3(0, 1.4, 0), Vector3(2.1, 2.6, 4.6), yaw)
		"sign":
			_prism(st, at, 0.04, 0.04, 3.0, 6, METAL)
			_box(st, at + Vector3(0, 2.85, 0), Vector3(1.1, 0.22, 0.03), yaw, Color(0.1, 0.38, 0.2))
			_box(st, at + Vector3(0, 2.6, 0), Vector3(0.03, 0.22, 1.1), yaw, Color(0.1, 0.38, 0.2))
			_collider(body, at + Vector3(0, 1.5, 0), Vector3(0.1, 3.0, 0.1))
		"kiosk":
			var kc: Color = [Color(0.2, 0.42, 0.3), Color(0.55, 0.15, 0.12)][absi(hash(at)) % 2]
			_box(st, at + Vector3(0, 1.2, 0), Vector3(2.4, 2.4, 1.8), yaw, kc)
			_box(st, at + b * Vector3(0, 1.3, 0.92), Vector3(1.8, 0.9, 0.05), yaw, Color(0.85, 0.82, 0.7))
			_box(st, at + b * Vector3(0, 2.25, 1.3), Vector3(2.6, 0.08, 1.0), yaw, kc * 0.8)
			_box(st, at + Vector3(0, 2.5, 0), Vector3(2.6, 0.2, 2.0), yaw, kc * 0.7)
			_collider(body, at + Vector3(0, 1.2, 0), Vector3(2.4, 2.4, 1.8), yaw)
		"cone":
			_prism(st, at, 0.2, 0.02, 0.7, 8, Color(0.95, 0.4, 0.08))
			_prism(st, at + Vector3(0, 0.35, 0), 0.115, 0.085, 0.12, 8, Color(0.95, 0.95, 0.92))
			_collider(body, at + Vector3(0, 0.35, 0), Vector3(0.35, 0.7, 0.35))
		"barrier":
			_box(st, at + Vector3(0, 0.85, 0), Vector3(2.0, 0.25, 0.08), yaw, Color(0.9, 0.3, 0.1))
			_box(st, at + Vector3(0, 0.55, 0), Vector3(2.0, 0.2, 0.08), yaw, Color(0.95, 0.95, 0.9))
			for sx2: float in [-0.9, 0.9]:
				_box(st, at + b * Vector3(sx2, 0.5, 0), Vector3(0.08, 1.0, 0.5), yaw, METAL)
			_collider(body, at + Vector3(0, 0.6, 0), Vector3(2.0, 1.2, 0.4), yaw)
		"bollard":
			_prism(st, at, 0.13, 0.12, 0.95, 8, Color(0.18, 0.18, 0.2))
			_collider(body, at + Vector3(0, 0.47, 0), Vector3(0.26, 0.95, 0.26))
		"manhole":
			_prism(st, at + Vector3(0, -0.13, 0), 0.4, 0.4, 0.02, 12, Color(0.12, 0.12, 0.12))
		"platforms":
			# Two platforms either side of two tracks, a canopy on posts.
			var ps: Vector3 = p["size"]
			var len := ps.x - 6.0
			for k in 2:
				var pz := -ps.z * 0.5 + 4.0 + k * (ps.z - 8.0)
				_box(st, at + Vector3(0, 0.45, pz), Vector3(len, 0.9, 5.0), yaw, Color(0.6, 0.58, 0.55))
				_box(st, at + Vector3(0, 0.91, pz + (2.3 if k == 0 else -2.3)), Vector3(len, 0.02, 0.3), yaw, Color(0.95, 0.85, 0.1))
				_collider(body, at + Vector3(0, 0.45, pz), Vector3(len, 0.9, 5.0), yaw)
				_box(st, at + Vector3(0, 4.2, pz), Vector3(len * 0.7, 0.2, 5.6), yaw, Color(0.75, 0.15, 0.12))
				for k2 in 6:
					_box(st, at + Vector3(-len * 0.33 + k2 * len * 0.132, 2.5, pz), Vector3(0.25, 3.4, 0.25), yaw, METAL)
			for tr in 2:
				var tz := -4.0 + tr * 8.0 + (ps.z - 30.0) * 0.0
				for rz: float in [-0.72, 0.72]:
					_box(st, at + Vector3(0, -0.05, tz + rz), Vector3(ps.x, 0.12, 0.08), yaw, Color(0.45, 0.42, 0.4))
				for k3 in int(ps.x / 1.2):
					_box(st, at + Vector3(-ps.x * 0.5 + k3 * 1.2, -0.12, tz), Vector3(0.25, 0.08, 2.4), yaw, Color(0.28, 0.2, 0.14))
		"lawn":
			_box(st, at + Vector3(0, 0.012, 0), p["size"], 0.0, Color(0.1, 0.19, 0.05) * (0.85 + float(absi(hash(at)) % 30) * 0.01))
		"tarmac":
			_box(st, at + Vector3(0, 0.01, 0), p["size"], 0.0, Color(0.06, 0.06, 0.065))
		"bay":
			_box(st, at + Vector3(0, 0.025, 0), p["size"], 0.0, Color(0.9, 0.9, 0.86))
		"plot":
			# An allotment: dark soil, rows of greens, a cane wigwam.
			var ps2: Vector3 = p["size"]
			_box(st, at + Vector3(0, 0.03, 0), ps2, 0.0, Color(0.075, 0.05, 0.03))
			var pr := RandomNumberGenerator.new()
			pr.seed = int(p.get("seed", 0))
			var greens := [Color(0.22, 0.4, 0.14), Color(0.3, 0.45, 0.16), Color(0.35, 0.3, 0.12)]
			for k in int(ps2.z / 1.1):
				if pr.randf() < 0.75:
					_box(st, at + Vector3(0, 0.12, -ps2.z * 0.5 + 0.6 + k * 1.1), Vector3(ps2.x - 0.8, 0.18 + pr.randf() * 0.2, 0.45), 0.0, greens[pr.randi() % 3])
			if pr.randf() < 0.4:
				_prism(st, at + Vector3(ps2.x * 0.3, 0.05, 0), 0.4, 0.02, 1.8, 4, Color(0.6, 0.5, 0.3))
		"fence":
			# Close-board panels between concrete posts.
			var fs: Vector3 = p["size"]
			_box(st, at + Vector3(0, fs.y * 0.5, 0), Vector3(fs.x, fs.y, 0.05), yaw, Color(0.3, 0.19, 0.11) * (0.85 + float(absi(hash(at)) % 30) * 0.01))
			for k in int(fs.x / 1.8) + 1:
				_box(st, at + b * Vector3(-fs.x * 0.5 + minf(k * 1.8, fs.x), fs.y * 0.5, 0), Vector3(0.1, fs.y + 0.05, 0.1), yaw, Color(0.6, 0.58, 0.55))
			_collider(body, at + Vector3(0, fs.y * 0.5, 0), Vector3(fs.x, fs.y, 0.12), yaw)
		"wall":
			var ws: Vector3 = p["size"]
			_box(st, at + Vector3(0, ws.y * 0.5, 0), Vector3(ws.x, ws.y, 0.24), yaw, Color(0.5, 0.26, 0.18) * (0.85 + float(absi(hash(at)) % 25) * 0.01))
			_box(st, at + Vector3(0, ws.y + 0.04, 0), Vector3(ws.x, 0.08, 0.3), yaw, Color(0.55, 0.53, 0.5))
			_collider(body, at + Vector3(0, ws.y * 0.5, 0), Vector3(ws.x, ws.y, 0.26), yaw)
		"shed":
			var sc: Color = [Color(0.38, 0.26, 0.16), Color(0.3, 0.4, 0.3), Color(0.5, 0.42, 0.3)][absi(hash(at)) % 3]
			_box(st, at + Vector3(0, 1.0, 0), Vector3(2.4, 2.0, 1.8), yaw, sc)
			_box(st, at + b * Vector3(0, 0.95, 0.91), Vector3(0.8, 1.8, 0.04), yaw, sc * 0.75)
			_box(st, at + b * Vector3(0.75, 1.45, 0.91), Vector3(0.5, 0.4, 0.03), yaw, Color(0.25, 0.3, 0.35))
			_box(st, at + Vector3(0, 2.1, 0), Vector3(2.6, 0.12, 2.0), yaw, Color(0.15, 0.15, 0.16))
			_collider(body, at + Vector3(0, 1.05, 0), Vector3(2.4, 2.1, 1.8), yaw)
		"washing":
			# A line between two posts with the week's washing on it.
			var ll2: float = (p["size"] as Vector3).x
			for e: float in [-0.5, 0.5]:
				_prism(st, at + b * Vector3(ll2 * e, 0, 0), 0.04, 0.04, 1.9, 5, METAL)
				_collider(body, at + b * Vector3(ll2 * e, 0.95, 0), Vector3(0.1, 1.9, 0.1), yaw)
			_box(st, at + Vector3(0, 1.85, 0), Vector3(ll2, 0.015, 0.015), yaw, Color(0.8, 0.8, 0.8))
			var cloth := [Color(0.85, 0.85, 0.82), Color(0.25, 0.35, 0.6), Color(0.7, 0.2, 0.2), Color(0.9, 0.8, 0.4), Color(0.3, 0.3, 0.32)]
			var hh := absi(hash(at))
			for k in int(ll2 / 0.8):
				if (hh >> k) % 3 != 0:
					var cw := 0.4 + float((hh >> (k + 2)) % 3) * 0.12
					_box(st, at + b * Vector3(-ll2 * 0.5 + 0.5 + k * 0.8, 1.6, 0), Vector3(cw, 0.5 + float((hh >> k) % 2) * 0.25, 0.02), yaw, cloth[(hh >> (k + 1)) % 5])
		"biffa":
			# A four-wheeled commercial bin.
			var bc: Color = [Color(0.2, 0.32, 0.2), Color(0.35, 0.36, 0.38), Color(0.15, 0.25, 0.45), Color(0.55, 0.4, 0.1)][absi(hash(at)) % 4]
			_box(st, at + Vector3(0, 0.75, 0), Vector3(1.3, 1.1, 1.0), yaw, bc)
			_box(st, at + b * Vector3(0, 1.36, -0.05), Vector3(1.34, 0.1, 1.08), yaw, bc * 0.7)
			for wx2: float in [-0.5, 0.5]:
				for wz2: float in [-0.35, 0.35]:
					_box(st, at + b * Vector3(wx2, 0.1, wz2), Vector3(0.12, 0.2, 0.12), yaw, METAL)
			_collider(body, at + Vector3(0, 0.7, 0), Vector3(1.3, 1.4, 1.0), yaw)
		"bags":
			var br := RandomNumberGenerator.new()
			br.seed = absi(hash(at))
			for k in 3 + br.randi() % 4:
				_lump(st, at + b * Vector3(br.randf_range(-0.6, 0.6), 0.25, br.randf_range(-0.4, 0.4)), br.randf_range(0.25, 0.38), Color(0.06, 0.06, 0.07), br)
			_collider(body, at + Vector3(0, 0.3, 0), Vector3(1.4, 0.6, 1.0), yaw)
		"pallets":
			var n_p := 2 + absi(hash(at)) % 5
			for k in n_p:
				_box(st, at + Vector3(0, 0.07 + k * 0.15, 0), Vector3(1.2, 0.13, 1.0), yaw + (0.08 if k % 2 == 1 else 0.0), WOOD * 1.3)
			_collider(body, at + Vector3(0, n_p * 0.075, 0), Vector3(1.2, n_p * 0.15, 1.0), yaw)
		"skip":
			# A builder's skip: yellow, tapered, half full of rubble.
			var kc2 := Color(0.85, 0.62, 0.08)
			_box(st, at + Vector3(0, 0.25, 0), Vector3(3.0, 0.5, 1.6), yaw, kc2)
			_box(st, at + Vector3(0, 0.8, 0), Vector3(3.8, 0.7, 1.8), yaw, kc2)
			var rr := RandomNumberGenerator.new()
			rr.seed = absi(hash(at))
			for k in 5:
				_lump(st, at + b * Vector3(rr.randf_range(-1.3, 1.3), 1.15, rr.randf_range(-0.5, 0.5)), rr.randf_range(0.25, 0.45), [STONE * 0.8, WOOD, Color(0.5, 0.26, 0.18)][k % 3], rr)
			_collider(body, at + Vector3(0, 0.6, 0), Vector3(3.8, 1.2, 1.8), yaw)
		"garages":
			# A row of lock-up garages: one block, up-and-over doors on the front.
			var gs: Vector3 = p["size"]
			_box(st, at + Vector3(0, gs.y * 0.5, 0), gs, yaw, Color(0.58, 0.55, 0.5))
			_box(st, at + Vector3(0, gs.y + 0.06, 0), Vector3(gs.x + 0.2, 0.12, gs.z + 0.2), yaw, Color(0.2, 0.2, 0.22))
			var dcol := [Color(0.25, 0.35, 0.5), Color(0.55, 0.15, 0.12), Color(0.3, 0.45, 0.3), Color(0.75, 0.75, 0.7), Color(0.4, 0.3, 0.2)]
			for k in int(gs.x / 3.0):
				_box(st, at + b * Vector3(-gs.x * 0.5 + 1.5 + k * 3.0, 1.05, gs.z * 0.5 + 0.02), Vector3(2.4, 2.0, 0.04), yaw, dcol[(absi(hash(at)) + k * 7) % 5])
			_collider(body, at + Vector3(0, gs.y * 0.5, 0), gs, yaw)
		"greenhouse":
			_box(st, at + Vector3(0, 0.9, 0), Vector3(2.0, 1.8, 1.4), yaw, Color(0.72, 0.82, 0.8))
			_box(st, at + Vector3(0, 1.85, 0), Vector3(2.1, 0.1, 1.5), yaw, Color(0.85, 0.88, 0.85))
			_collider(body, at + Vector3(0, 0.95, 0), Vector3(2.0, 1.9, 1.4), yaw)
		"paydisplay":
			_box(st, at + Vector3(0, 0.75, 0), Vector3(0.45, 1.5, 0.35), yaw, Color(0.15, 0.2, 0.4))
			_box(st, at + b * Vector3(0, 1.2, 0.18), Vector3(0.3, 0.25, 0.02), yaw, Color(0.8, 0.75, 0.2))
			_collider(body, at + Vector3(0, 0.75, 0), Vector3(0.45, 1.5, 0.35), yaw)
		"container":
			var cc: Color = [Color(0.45, 0.16, 0.1), Color(0.12, 0.25, 0.38), Color(0.35, 0.36, 0.3)][absi(hash(at)) % 3]
			_box(st, at + Vector3(0, 1.3, 0), Vector3(6.0, 2.6, 2.4), yaw, cc)
			_collider(body, at + Vector3(0, 1.3, 0), Vector3(6.0, 2.6, 2.4), yaw)


static func _box(st: SurfaceTool, c: Vector3, size: Vector3, yaw: float, col: Color) -> void:
	var b := Basis(Vector3.UP, yaw)
	var h := size * 0.5
	for axis in 3:
		for sgn: float in [-1.0, 1.0]:
			var n := Vector3.ZERO
			n[axis] = sgn
			var u := Vector3.ZERO
			var v := Vector3.ZERO
			u[(axis + 1) % 3] = 1.0
			v[(axis + 2) % 3] = 1.0
			var fc := n * h[axis]
			var hu := u * h[(axis + 1) % 3]
			var hv := v * h[(axis + 2) % 3]
			var q := [fc - hu - hv, fc + hu - hv, fc + hu + hv, fc - hu + hv]
			var tri := [0, 2, 1, 0, 3, 2] if sgn > 0.0 else [0, 1, 2, 0, 2, 3]
			for k: int in tri:
				st.set_color(col)
				st.add_vertex(c + b * (q[k] as Vector3))


## A tapered prism standing on `base` (a trunk, a pole, a conifer tier).
static func _prism(st: SurfaceTool, base: Vector3, r0: float, r1: float, h: float, sides: int, col: Color) -> void:
	for i in sides:
		var a0 := TAU * i / sides
		var a1 := TAU * (i + 1) / sides
		var p00 := base + Vector3(cos(a0) * r0, 0, sin(a0) * r0)
		var p01 := base + Vector3(cos(a1) * r0, 0, sin(a1) * r0)
		var p10 := base + Vector3(cos(a0) * r1, h, sin(a0) * r1)
		var p11 := base + Vector3(cos(a1) * r1, h, sin(a1) * r1)
		for q: Vector3 in [p00, p10, p11, p00, p11, p01]:
			st.set_color(col)
			st.add_vertex(q)
		var top := base + Vector3(0, h, 0)
		for q: Vector3 in [top, p11, p10]:
			st.set_color(col * 0.9)
			st.add_vertex(q)


## A faceted, irregular ball of leaves (a jittered low-poly sphere).
static func _lump(st: SurfaceTool, c: Vector3, r: float, col: Color, rng: RandomNumberGenerator) -> void:
	var rings := 4
	var segs := 7
	var pts: Array = []
	for i in rings + 1:
		var row: Array = []
		var phi := PI * i / rings
		for j in segs:
			var th := TAU * j / segs
			var rr := r * (rng.randf_range(0.82, 1.12) if i > 0 and i < rings else 1.0)
			row.append(c + Vector3(sin(phi) * cos(th), cos(phi) * 0.85, sin(phi) * sin(th)) * rr)
		pts.append(row)
	for i in rings:
		for j in segs:
			var a: Vector3 = pts[i][j]
			var b2: Vector3 = pts[i][(j + 1) % segs]
			var c2: Vector3 = pts[i + 1][j]
			var d: Vector3 = pts[i + 1][(j + 1) % segs]
			var shade := col * (0.88 + 0.24 * float(rings - i) / rings)
			for q: Vector3 in [a, c2, d, a, d, b2]:
				st.set_color(shade)
				st.add_vertex(q)
