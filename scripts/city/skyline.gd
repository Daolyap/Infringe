class_name Skyline
extends Node3D
## The rest of the city on the horizon (owner: the world should feel big and
## alive): a ring of towers 600-1000 m out that travels with you like a
## backdrop, tinted by the haze by day, a scatter of lit windows at night.
## ONE mesh, one draw. A dark ground disc under everything stands in for
## blocks not built yet at the streaming edge.

const RING_IN := 600.0
const RING_OUT := 1000.0

var _mesh: MeshInstance3D
var _ground: MeshInstance3D


func _ready() -> void:
	add_to_group("skyline")
	_mesh = MeshInstance3D.new()
	_mesh.name = "Towers"
	_mesh.mesh = _build(int(Tuning.number("city.seed", 1337)))
	_mesh.material_override = _material()
	_mesh.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
	_mesh.extra_cull_margin = 2000.0
	add_child(_mesh)
	var disc := PlaneMesh.new()
	disc.size = Vector2(RING_OUT * 2.4, RING_OUT * 2.4)
	var gm := StandardMaterial3D.new()
	gm.albedo_color = Color(0.2, 0.2, 0.21)
	gm.roughness = 0.95
	disc.material = gm
	_ground = MeshInstance3D.new()
	_ground.name = "FarGround"
	_ground.mesh = disc
	_ground.position.y = -0.35
	_ground.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
	add_child(_ground)


func _process(_dt: float) -> void:
	var cam := get_viewport().get_camera_3d()
	if cam:
		global_position = Vector3(cam.global_position.x, 0.0, cam.global_position.z)


func _build(seed_value: int) -> ArrayMesh:
	var rng := RandomNumberGenerator.new()
	rng.seed = seed_value + 991
	var st := SurfaceTool.new()
	st.begin(Mesh.PRIMITIVE_TRIANGLES)
	var tints := CityGen.TINTS
	for i in 150:
		var a := TAU * (float(i) + rng.randf() * 0.8) / 150.0
		var r := rng.randf_range(RING_IN, RING_OUT)
		var c := Vector3(cos(a) * r, 0.0, sin(a) * r)
		# Clusters of tall towers (downtowns) among lower blocks.
		var cluster := 0.5 + 0.5 * sin(a * 3.0 + 1.3)
		var h := rng.randf_range(25.0, 70.0) + cluster * rng.randf_range(0.0, 140.0)
		var w := rng.randf_range(18.0, 40.0)
		var d := rng.randf_range(18.0, 40.0)
		var col: Color = (tints[rng.randi_range(0, tints.size() - 1)] as Color) * rng.randf_range(0.75, 1.0)
		_box(st, c + Vector3(0, h * 0.5, 0), Vector3(w, h, d), col)
		if h > 110.0 and rng.randf() < 0.6:
			# A setback crown on the tallest.
			_box(st, c + Vector3(0, h + 9.0, 0), Vector3(w * 0.6, 18.0, d * 0.6), col * 0.9)
			if rng.randf() < 0.5:
				_box(st, c + Vector3(0, h + 30.0, 0), Vector3(1.2, 24.0, 1.2), Color(0.15, 0.15, 0.16))
	return st.commit()


func _box(st: SurfaceTool, c: Vector3, s: Vector3, col: Color) -> void:
	BuildingTrim.emit(st, [{"c": c, "s": s, "col": col}], Vector3.ZERO)


static var _mat: ShaderMaterial


static func _material() -> ShaderMaterial:
	if _mat == null:
		var sh := Shader.new()
		sh.code = """shader_type spatial;
global uniform float night;
varying vec3 wp;
varying vec3 wn;
float h(vec2 p) { return fract(sin(dot(p, vec2(12.9898, 78.233))) * 43758.5453); }
void vertex() {
	wp = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz;
	wn = normalize((MODEL_MATRIX * vec4(NORMAL, 0.0)).xyz);
}
void fragment() {
	float across = abs(wn.x) > 0.5 ? wp.z : wp.x;
	vec2 cell = vec2(across / 3.4, wp.y / 3.5);
	vec2 f = fract(cell);
	float win = step(0.25, f.x) * step(f.x, 0.75) * step(0.3, f.y) * step(f.y, 0.8) * step(0.5, 1.0 - abs(wn.y));
	float lit = step(0.62, h(floor(cell) + floor(wp.xz / 50.0)));
	ALBEDO = COLOR.rgb * (1.0 - win * 0.3);
	EMISSION = vec3(1.0, 0.78, 0.48) * win * lit * night * 1.4;
	ROUGHNESS = 0.9;
}"""
		_mat = ShaderMaterial.new()
		_mat.shader = sh
	return _mat
