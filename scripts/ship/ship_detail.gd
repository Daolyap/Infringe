class_name ShipDetail
extends Node3D
## The bridge, dressed (owner: "the spaceship isn't detailed enough and looks
## kinda dry"; Destroy All Humans): ribs arching up the dome, conduits and
## pipes, cables hanging across the dome, glowing channels in the floor,
## workstations with living glyph screens, drifting motes, light falling in
## shafts through the haze (volumetric fog), and the crew: robed attendants
## who glide between the stations and tend them. Child of the Mothership,
## in ship space. Repeated parts are MultiMeshes.

const CREW_N := 3

var ship: Mothership
var _crew: Array = []  # [node, from, to, t, dur, wait, eyes]
var _rng := RandomNumberGenerator.new()
var _metal: StandardMaterial3D


func _ready() -> void:
	ship = get_parent() as Mothership
	_rng.seed = 909
	_metal = StandardMaterial3D.new()
	_metal.albedo_color = Color(0.1, 0.1, 0.13)
	_metal.metallic = 0.7
	_metal.roughness = 0.35
	_ribs()
	_pipes()
	_cables()
	_floor_channels()
	_workstations()
	_motes()
	_crew_build()


static var _screen_mat: ShaderMaterial


## Alien screens: columns of glyphs scrolling at different speeds, a
## waveform line, a pulsing frame. Screen space is the mesh's UV.
static func screen_material(col: Color) -> ShaderMaterial:
	if _screen_mat == null:
		var sh := Shader.new()
		sh.code = """shader_type spatial;
render_mode unshaded, cull_disabled, shadows_disabled;
uniform vec3 colour : source_color = vec3(0.3, 1.0, 0.85);
float h(vec2 p) { return fract(sin(dot(p, vec2(12.9898, 78.233))) * 43758.5453); }
void fragment() {
	vec2 uv = UV;
	vec3 c = colour * 0.05;
	// Glyph columns, each scrolling at its own speed.
	vec2 g = vec2(uv.x * 22.0, uv.y * 12.0);
	float col = floor(g.x);
	g.y += TIME * (0.6 + h(vec2(col, 1.0)) * 2.4);
	vec2 cell = floor(g);
	vec2 f = fract(g);
	float on = step(0.55, h(cell + floor(TIME * 0.5) * 0.0));
	float glyph = on * step(0.2, f.x) * step(f.x, 0.8) * step(0.15, f.y) * step(f.y, 0.85) * step(0.35, h(cell * 3.1 + floor(f * 3.0)));
	c += colour * glyph * (0.35 + 0.65 * h(cell + 7.0)) * step(uv.y, 0.62);
	// A waveform along the bottom.
	float w = 0.8 + 0.08 * sin(uv.x * 40.0 + TIME * 5.0) * sin(uv.x * 7.0 - TIME * 1.3);
	c += colour * smoothstep(0.012, 0.0, abs(uv.y - w)) * 1.4;
	// The frame.
	float fr = step(uv.x, 0.02) + step(0.98, uv.x) + step(uv.y, 0.03) + step(0.97, uv.y);
	c += colour * clamp(fr, 0.0, 1.0) * (0.6 + 0.4 * sin(TIME * 2.0));
	ALBEDO = c;
	EMISSION = c * 2.2;
}"""
		_screen_mat = ShaderMaterial.new()
		_screen_mat.shader = sh
	var m := _screen_mat.duplicate() as ShaderMaterial
	m.set_shader_parameter("colour", col)
	return m


func _multi(m: Mesh, xfs: Array[Transform3D], mat: Material, shadow := true) -> MultiMeshInstance3D:
	var mm := MultiMesh.new()
	mm.transform_format = MultiMesh.TRANSFORM_3D
	mm.mesh = m
	mm.instance_count = xfs.size()
	for i in xfs.size():
		mm.set_instance_transform(i, xfs[i])
	var mmi := MultiMeshInstance3D.new()
	mmi.multimesh = mm
	mmi.material_override = mat
	if not shadow:
		mmi.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
	add_child(mmi)
	return mmi


## A transform that runs a unit-length Z-aligned mesh from a to b.
static func _span(a: Vector3, b: Vector3, thick := 1.0) -> Transform3D:
	var d := b - a
	var z := d.normalized()
	var up := Vector3.UP if absf(z.y) < 0.95 else Vector3.RIGHT
	var x := up.cross(z).normalized()
	var y := z.cross(x)
	return Transform3D(Basis(x * thick, y * thick, z * d.length()), (a + b) * 0.5)


## The dome's surface height at radius r (an ellipse, as Mothership._dome).
func _dome_y(r: float) -> float:
	var rr := Mothership.R + 0.6
	return Mothership.WALL_H + rr * 0.7 * 0.55 * sqrt(maxf(0.0, 1.0 - (r / rr) * (r / rr)))


func _ribs() -> void:
	var seg := BoxMesh.new()
	seg.size = Vector3(0.45, 0.6, 1.0)
	var xfs: Array[Transform3D] = []
	var lights: Array[Transform3D] = []
	for i in 12:
		var a := TAU * i / 12.0
		var dir := Vector3(sin(a), 0, cos(a))
		var prev := Vector3.INF
		for k in 13:
			var r := lerpf(Mothership.R - 0.3, 1.2, float(k) / 12.0)
			var p := dir * r + Vector3.UP * (_dome_y(r) - 0.45)
			if prev != Vector3.INF:
				var t := _span(prev, p)
				t.basis.x = t.basis.x.normalized() * 0.45
				t.basis.y = t.basis.y.normalized() * 0.6
				xfs.append(t)
				if k % 3 == 0:
					lights.append(Transform3D(Basis().scaled(Vector3(0.14, 0.14, 0.14)), p + Vector3.DOWN * 0.38))
			prev = p
	_multi(seg, xfs, ship._hull)
	var dot := SphereMesh.new()
	dot.radius = 1.0
	dot.height = 2.0
	_multi(dot, lights, ship._emissive(Mothership.TEAL, 3.0), false)


func _pipes() -> void:
	# Conduits round the room above the window band.
	for spec: Array in [[9.15, 0.16], [9.5, 0.1], [9.75, 0.13]]:
		var tor := TorusMesh.new()
		tor.inner_radius = Mothership.R - 0.55 - spec[1]
		tor.outer_radius = Mothership.R - 0.55 + spec[1]
		tor.rings = 96
		tor.ring_segments = 8
		var mi := MeshInstance3D.new()
		mi.mesh = tor
		mi.material_override = _metal
		mi.position = Vector3(0, spec[0], 0)
		add_child(mi)
	# Vertical pipes between the wall panels (not across the window).
	var cyl := CylinderMesh.new()
	cyl.top_radius = 0.09
	cyl.bottom_radius = 0.09
	cyl.height = 1.0
	cyl.radial_segments = 8
	var xfs: Array[Transform3D] = []
	for i in 36:
		var a := TAU * (i + 0.25) / 36.0
		if absf(wrapf(a - PI, -PI, PI)) < Mothership.WINDOW_HALF + 0.05:
			continue
		var out := Vector3(sin(a), 0, cos(a))
		for k in 2:
			var p := out * (Mothership.R - 0.45 - k * 0.22)
			xfs.append(Transform3D(Basis().scaled(Vector3(1, 9.0, 1)), p + Vector3.UP * 4.6))
	_multi(cyl, xfs, _metal)


## Cables slung across the dome between ribs, sagging.
func _cables() -> void:
	var cyl := CylinderMesh.new()
	cyl.top_radius = 0.5
	cyl.bottom_radius = 0.5
	cyl.height = 1.0
	cyl.radial_segments = 6
	cyl.rings = 1
	var xfs: Array[Transform3D] = []
	for c in 10:
		var a0 := _rng.randf() * TAU
		var a1 := a0 + _rng.randf_range(0.8, 2.2)
		var r0 := _rng.randf_range(6.0, 11.0)
		var r1 := _rng.randf_range(4.0, 11.0)
		var p0 := Vector3(sin(a0), 0, cos(a0)) * r0 + Vector3.UP * (_dome_y(r0) - 0.7)
		var p1 := Vector3(sin(a1), 0, cos(a1)) * r1 + Vector3.UP * (_dome_y(r1) - 0.7)
		var sag := _rng.randf_range(1.2, 2.6)
		var thick := _rng.randf_range(0.05, 0.11)
		var prev := p0
		for k in range(1, 11):
			var t := float(k) / 10.0
			var p := p0.lerp(p1, t) + Vector3.DOWN * sag * 4.0 * t * (1.0 - t)
			var xf := _span(prev, p)
			xf.basis = xf.basis * Basis(Vector3.RIGHT, PI * 0.5)  # cylinder is Y-aligned
			var len := prev.distance_to(p)
			xf.basis = Basis(xf.basis.x.normalized() * thick, xf.basis.y.normalized() * len, xf.basis.z.normalized() * thick)
			xfs.append(xf)
			prev = p
	_multi(cyl, xfs, _metal, false)


## Glowing channels in the floor, from the table out to the walls.
func _floor_channels() -> void:
	var bar := BoxMesh.new()
	bar.size = Vector3(0.12, 0.03, 1.0)
	var xfs: Array[Transform3D] = []
	for i in 16:
		var a := TAU * (i + 0.5) / 16.0
		var dir := Vector3(sin(a), 0, cos(a))
		var r0 := 4.0
		var r1 := Mothership.R - 0.8
		if absf(wrapf(a, -PI, PI)) < 0.35:
			r1 = 7.6  # stops short of the beam pad
		var t := _span(dir * r0 + Vector3.UP * 0.005, dir * r1 + Vector3.UP * 0.005)
		t.basis.x = t.basis.x.normalized() * 0.12
		t.basis.y = t.basis.y.normalized() * 0.03
		xfs.append(t)
	var m := ship._emissive(Mothership.TEAL, 1.2)
	_multi(bar, xfs, m, false)


## Two workstations by the beam pad: a desk, a curved screen, a stool.
func _workstations() -> void:
	for side: float in [-1.0, 1.0]:
		var a := 0.55 * side
		var out := Vector3(sin(a), 0, cos(a))
		var p := out * (Mothership.R - 1.7)
		var face := Basis(Vector3.UP, a + PI)
		var desk := BoxMesh.new()
		desk.size = Vector3(2.2, 0.9, 0.8)
		var dm := MeshInstance3D.new()
		dm.mesh = desk
		dm.material_override = ship._hull
		dm.transform = Transform3D(face, p + Vector3.UP * 0.45)
		add_child(dm)
		var scr := QuadMesh.new()
		scr.size = Vector2(2.0, 1.1)
		var sm := MeshInstance3D.new()
		sm.mesh = scr
		sm.material_override = screen_material(Mothership.TEAL if side > 0.0 else Mothership.VIOLET)
		sm.transform = Transform3D(face * Basis(Vector3.RIGHT, deg_to_rad(-12.0)), p + out * 0.3 + Vector3.UP * 1.6)
		sm.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
		add_child(sm)
		ship._box_shape(desk.size, Transform3D(face, p + Vector3.UP * 0.45))


func _motes() -> void:
	var e := GPUParticles3D.new()
	e.amount = 260
	e.lifetime = 9.0
	e.preprocess = 9.0
	e.visibility_aabb = AABB(Vector3(-16, -1, -16), Vector3(32, 18, 32))
	var pm := ParticleProcessMaterial.new()
	pm.emission_shape = ParticleProcessMaterial.EMISSION_SHAPE_BOX
	pm.emission_box_extents = Vector3(11, 4.5, 11)
	pm.direction = Vector3.UP
	pm.spread = 180.0
	pm.initial_velocity_min = 0.02
	pm.initial_velocity_max = 0.15
	pm.gravity = Vector3(0, 0.03, 0)
	pm.turbulence_enabled = true
	pm.turbulence_noise_strength = 0.4
	pm.scale_min = 0.5
	pm.scale_max = 1.2
	var g := Gradient.new()
	g.colors = PackedColorArray([Color(Mothership.TEAL, 0.0), Color(Mothership.TEAL, 0.9), Color(Mothership.VIOLET, 0.0)])
	g.offsets = PackedFloat32Array([0.0, 0.4, 1.0])
	var gt := GradientTexture1D.new()
	gt.gradient = g
	pm.color_ramp = gt
	e.process_material = pm
	var q := QuadMesh.new()
	q.size = Vector2(0.05, 0.05)
	var m := StandardMaterial3D.new()
	m.shading_mode = BaseMaterial3D.SHADING_MODE_UNSHADED
	m.billboard_mode = BaseMaterial3D.BILLBOARD_PARTICLES
	m.vertex_color_use_as_albedo = true
	m.blend_mode = BaseMaterial3D.BLEND_MODE_ADD
	q.material = m
	e.draw_pass_1 = q
	e.position = Vector3(0, 5.0, 0)
	e.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
	add_child(e)


# --- The crew -----------------------------------------------------------

## A robed attendant: a lathed robe and hood, glowing eye slits, a lit seam
## down the front. They glide (no feet show) and hum about their work.
static func _robe_mesh() -> ArrayMesh:
	var prof := [Vector2(0.48, 0.0), Vector2(0.44, 0.35), Vector2(0.38, 0.8), Vector2(0.33, 1.2), Vector2(0.3, 1.45),
		Vector2(0.24, 1.62), Vector2(0.2, 1.7), Vector2(0.23, 1.78), Vector2(0.24, 1.95), Vector2(0.2, 2.1),
		Vector2(0.11, 2.22), Vector2(0.0, 2.27)]
	var st := SurfaceTool.new()
	st.begin(Mesh.PRIMITIVE_TRIANGLES)
	var n := 18
	for i in prof.size() - 1:
		var a0: Vector2 = prof[i]
		var a1: Vector2 = prof[i + 1]
		for j in n:
			var t0 := TAU * j / n
			var t1 := TAU * (j + 1) / n
			# A slight hunch: the hood leans forward (+Z).
			var lean0 := maxf(0.0, a0.y - 1.6) * 0.25
			var lean1 := maxf(0.0, a1.y - 1.6) * 0.25
			var p00 := Vector3(cos(t0) * a0.x, a0.y, sin(t0) * a0.x + lean0)
			var p01 := Vector3(cos(t1) * a0.x, a0.y, sin(t1) * a0.x + lean0)
			var p10 := Vector3(cos(t0) * a1.x, a1.y, sin(t0) * a1.x + lean1)
			var p11 := Vector3(cos(t1) * a1.x, a1.y, sin(t1) * a1.x + lean1)
			for q: Vector3 in [p00, p11, p10, p00, p01, p11]:
				st.add_vertex(q)
	st.generate_normals()
	return st.commit()


func _crew_build() -> void:
	for i in CREW_N:
		var root := attendant(ship, Mothership.CRIMSON if i == 0 else Mothership.TEAL)
		root.name = "Attendant%d" % i
		add_child(root)
		var stops := _crew_stops()
		var p: Vector3 = stops[(i * 3) % stops.size()]
		root.position = p
		_crew.append([root, p, p, 1.0, 1.0, _rng.randf_range(1.0, 4.0)])


static var _robe: ArrayMesh
static var _cloth: StandardMaterial3D


## A robed attendant (hood, two glowing eyes, a seam of light down the
## front), standing at its own origin facing +Z.
static func attendant(p_ship: Mothership, eyes: Color) -> Node3D:
	if _robe == null:
		_robe = _robe_mesh()
		_cloth = StandardMaterial3D.new()
		_cloth.albedo_color = Color(0.13, 0.08, 0.2)
		_cloth.roughness = 0.85
		_cloth.rim_enabled = true
		_cloth.rim = 0.35
	var eye := BoxMesh.new()
	eye.size = Vector3(0.09, 0.03, 0.02)
	var seam := BoxMesh.new()
	seam.size = Vector3(0.03, 1.3, 0.02)
	var root := Node3D.new()
	var body := MeshInstance3D.new()
	body.mesh = _robe
	body.material_override = _cloth
	root.add_child(body)
	var em := p_ship._emissive(eyes, 6.0)
	for sx: float in [-0.07, 0.07]:
		var e := MeshInstance3D.new()
		e.mesh = eye
		e.material_override = em
		e.position = Vector3(sx, 1.93, 0.47)
		e.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
		root.add_child(e)
	var s := MeshInstance3D.new()
	s.mesh = seam
	s.material_override = p_ship._emissive(Mothership.VIOLET, 2.0)
	s.position = Vector3(0, 0.75, 0.42)
	s.rotation.x = -0.08
	s.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
	root.add_child(s)
	return root


## Where the crew go: the window consoles, the tanks, the table's edge, the
## workstations (on the floor; they face the thing they tend).
func _crew_stops() -> Array[Vector3]:
	var out: Array[Vector3] = []
	for k in 5:
		var a := PI + (k - 2) * 0.32
		out.append(Vector3(sin(a), 0, cos(a)) * (Mothership.R - 1.6))
	for a: float in Mothership.TANKS:
		out.append(Vector3(sin(a), 0, cos(a)) * (Mothership.TANK_R - 1.5))
	for a2: float in [0.8, 2.4, 3.9, 5.5]:
		out.append(Vector3(sin(a2), 0, cos(a2)) * 2.9)
	for side: float in [-1.0, 1.0]:
		var a3 := 0.55 * side
		out.append(Vector3(sin(a3), 0, cos(a3)) * (Mothership.R - 3.0))
	return out


func _process(dt: float) -> void:
	if not ship.visible:
		return
	var stops := _crew_stops()
	var t := Time.get_ticks_msec() / 1000.0
	for c: Array in _crew:
		var n: Node3D = c[0]
		if float(c[5]) > 0.0:
			c[5] = float(c[5]) - dt
			# Tending: face what they tend (outward from the centre).
			var face := Vector3(n.position.x, 0, n.position.z)
			if face.length() > 0.5:
				n.rotation.y = lerp_angle(n.rotation.y, atan2(face.x, face.z) if face.length() > 3.5 else atan2(-face.x, -face.z), 1.0 - exp(-4.0 * dt))
			if float(c[5]) <= 0.0:
				c[1] = n.position
				c[2] = stops[_rng.randi() % stops.size()]
				c[3] = 0.0
				c[4] = maxf(1.5, (c[1] as Vector3).distance_to(c[2]) / 1.4)
			n.position.y = 0.12 + sin(t * 1.3 + n.get_index()) * 0.04
			continue
		c[3] = float(c[3]) + dt
		var k := clampf(float(c[3]) / float(c[4]), 0.0, 1.0)
		var e := k * k * (3.0 - 2.0 * k)
		# Round the table, not through it: bow out from the centre mid-way.
		var p := (c[1] as Vector3).lerp(c[2], e)
		var flat := Vector3(p.x, 0, p.z)
		if flat.length() < 3.2:
			p = flat.normalized() * 3.2 if flat.length() > 0.01 else Vector3(3.2, 0, 0)
		var prev := n.position
		n.position = Vector3(p.x, 0.15 + sin(t * 1.3) * 0.05, p.z)
		var mv := n.position - prev
		if Vector2(mv.x, mv.z).length() > 0.001:
			n.rotation.y = lerp_angle(n.rotation.y, atan2(mv.x, mv.z), 1.0 - exp(-6.0 * dt))
		if k >= 1.0:
			c[5] = _rng.randf_range(3.0, 9.0)
