class_name TestRange
extends Node3D
## M0 grey-box range: flat ground with a metre grid, towers of known heights
## (5, 10, 20, 40, 80 m) for leap tests, ramps, steps and a wall line. Built
## in code so it needs no assets. Tall solid shapes get occluders, so the
## culling path is exercised from the first build. Every spot worth visiting
## is a viewpoint, listed in the debug menu's World > Teleport to.

const GROUND_SIZE := 600.0
const GORE_PAD := Vector3(-120, 0, 0)

var viewpoints: Dictionary = {}  # name -> Transform3D (eye position, facing)
var _grid_mat: ShaderMaterial


func _ready() -> void:
	_environment()
	_grid_mat = ShaderMaterial.new()
	_grid_mat.shader = preload("res://shaders/grid.gdshader")
	_box("Ground", Vector3(0, -0.5, 0), Vector3(GROUND_SIZE, 1.0, GROUND_SIZE), Color(0.42, 0.42, 0.4), false)
	var heights := [5.0, 10.0, 20.0, 40.0, 80.0]
	for i in heights.size():
		var h: float = heights[i]
		var x := -60.0 + i * 30.0
		_box("Tower%dm" % int(h), Vector3(x, h * 0.5, -60.0), Vector3(8.0, h, 8.0), Color(0.55, 0.52, 0.48), true)
		_label("%d m" % int(h), Vector3(x, h + 1.2, -55.9))
	for i in 6:
		_box("Step%d" % i, Vector3(20.0 + i * 1.0, 0.15 + i * 0.15, 10.0), Vector3(1.0, 0.3 + i * 0.3, 4.0), Color(0.5, 0.5, 0.52), false)
	_ramp("Ramp15", Vector3(-20, 0, 15), 15.0)
	_ramp("Ramp35", Vector3(-35, 0, 15), 35.0)
	for i in 10:
		_box("Wall%d" % i, Vector3(-45.0 + i * 10.0, 2.0, 40.0), Vector3(8.0, 4.0, 0.4), Color(0.6, 0.58, 0.55), true)
	var pad := GorePad.new()
	pad.name = "GorePad"
	pad.position = GORE_PAD
	add_child(pad)
	viewpoints = {
		"spawn": _vp(Vector3(2.5, 0, 20), 0.0),
		"towers": _vp(Vector3(0, 0, -20), 0.0),
		"tower_80m_top": _vp(Vector3(60, 80, -60), 180.0),
		"walls": _vp(Vector3(0, 0, 28), 0.0),
		"bench": _vp(Bench.ORIGIN + Vector3(0, 0, 30), 0.0),
		"gore_pad": _vp(GORE_PAD + Vector3(0, 0.1, 8), 0.0),
		"city": Transform3D(Basis(), City.START),
	}
	DebugHook.pick(self, "World", "Teleport to", viewpoints.keys(), func(i: int) -> String:
		var p := get_tree().get_first_node_in_group("player") as Node3D
		var key: String = viewpoints.keys()[i]
		if p:
			p.global_transform = viewpoints[key]
			p.set("velocity", Vector3.ZERO)
		return "Teleported to %s" % key)


func _vp(pos: Vector3, yaw_deg: float) -> Transform3D:
	return Transform3D(Basis(Vector3.UP, deg_to_rad(yaw_deg)), pos)


func _environment() -> void:
	var sun := DirectionalLight3D.new()
	sun.name = "Sun"
	sun.rotation_degrees = Vector3(-48.0, -35.0, 0.0)
	sun.light_energy = 1.2
	sun.shadow_enabled = true
	sun.add_to_group("sun")
	# Shadows are drawn per split for everything in range: 4 splits over 220 m
	# redrew most of the city several times a frame (main-thread cost). The
	# stylised look doesn't need crisp far shadows. "render" tuning.
	sun.directional_shadow_max_distance = Tuning.number("render.sun_shadow_m", 120.0)
	sun.directional_shadow_mode = DirectionalLight3D.SHADOW_PARALLEL_2_SPLITS if Tuning.number("render.sun_shadow_splits", 2) <= 2 else DirectionalLight3D.SHADOW_PARALLEL_4_SPLITS
	sun.directional_shadow_blend_splits = true
	add_child(sun)
	var env := Environment.new()
	var sky := Sky.new()
	var psky := ProceduralSkyMaterial.new()
	psky.sky_top_color = Color(0.32, 0.45, 0.66)
	psky.sky_horizon_color = Color(0.68, 0.72, 0.76)
	psky.ground_horizon_color = Color(0.5, 0.5, 0.5)
	sky.sky_material = psky
	env.background_mode = Environment.BG_SKY
	env.sky = sky
	env.ambient_light_source = Environment.AMBIENT_SOURCE_SKY
	env.tonemap_mode = Environment.TONE_MAPPER_AGX
	env.ssao_enabled = OS.get_environment("INF_FAST_RENDER") == ""
	env.fog_enabled = true
	# Light haze; distance takes on the sky's colour (aerial perspective), so
	# the city reads deep and blue rather than grey. The Skyline hides the
	# streaming edge.
	env.fog_density = 0.0026
	env.fog_aerial_perspective = 0.75
	env.fog_sky_affect = 0.4
	env.fog_light_color = Color(0.66, 0.74, 0.84)
	var we := WorldEnvironment.new()
	we.environment = env
	we.add_to_group("world_env")
	add_child(we)


func _box(n: String, pos: Vector3, size: Vector3, tint: Color, occluder: bool) -> StaticBody3D:
	var body := StaticBody3D.new()
	body.name = n
	body.position = pos
	var mi := MeshInstance3D.new()
	var bm := BoxMesh.new()
	bm.size = size
	mi.mesh = bm
	var mat := _grid_mat.duplicate() as ShaderMaterial
	mat.set_shader_parameter("tint", tint)
	mi.material_override = mat
	body.add_child(mi)
	var cs := CollisionShape3D.new()
	var shape := BoxShape3D.new()
	shape.size = size
	cs.shape = shape
	body.add_child(cs)
	if occluder:
		var oc := OccluderInstance3D.new()
		var bo := BoxOccluder3D.new()
		bo.size = size * 0.98
		oc.occluder = bo
		body.add_child(oc)
	add_child(body)
	return body


func _ramp(n: String, base: Vector3, angle_deg: float) -> void:
	var length := 16.0
	var b := _box(n, Vector3.ZERO, Vector3(6.0, 0.4, length), Color(0.48, 0.5, 0.52), false)
	b.rotation_degrees.x = angle_deg
	var rise := sin(deg_to_rad(angle_deg)) * length * 0.5
	var run := cos(deg_to_rad(angle_deg)) * length * 0.5
	b.position = base + Vector3(0, rise, -run)


func _label(text: String, pos: Vector3) -> void:
	var l := Label3D.new()
	l.text = text
	l.font_size = 96
	l.pixel_size = 0.02
	l.position = pos
	l.billboard = BaseMaterial3D.BILLBOARD_ENABLED
	l.modulate = Color(0.95, 0.9, 0.3)
	l.outline_size = 12
	add_child(l)
