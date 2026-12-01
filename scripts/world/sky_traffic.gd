class_name SkyTraffic
extends Node3D
## Airliners crossing high over the city every `birds.plane_every_s` or so
## (owner: the world should feel alive): a box-built jet on a straight line
## 500-800 m up, blinking red, green and white at night. One at a time.

var _plane: MeshInstance3D
var _from := Vector3.ZERO
var _dir := Vector3.ZERO
var _t := 0.0
var _wait := 20.0
var _rng := RandomNumberGenerator.new()


func _ready() -> void:
	_rng.seed = 77
	_plane = MeshInstance3D.new()
	_plane.mesh = _jet()
	_plane.material_override = _material()
	_plane.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
	_plane.extra_cull_margin = 500.0
	_plane.visible = false
	add_child(_plane)


func _process(dt: float) -> void:
	var cam := get_viewport().get_camera_3d()
	if cam == null or Voyage.is_aboard(get_tree()):
		_plane.visible = false
		return
	if not _plane.visible:
		_wait -= dt
		if _wait > 0.0:
			return
		var a := _rng.randf() * TAU
		_dir = Vector3(cos(a), 0, sin(a))
		var side := Vector3(-_dir.z, 0, _dir.x) * _rng.randf_range(-400.0, 400.0)
		_from = Vector3(cam.global_position.x, _rng.randf_range(500.0, 800.0), cam.global_position.z) - _dir * 2200.0 + side
		_t = 0.0
		_plane.visible = true
	_t += dt
	var p := _from + _dir * _t * 140.0
	_plane.global_transform = Transform3D(Basis(Vector3.UP, atan2(_dir.x, _dir.z)), p)
	if _t * 140.0 > 4400.0:
		_plane.visible = false
		_wait = _rng.randf_range(Tuning.number("birds.plane_every_s", 60.0) * 0.6, Tuning.number("birds.plane_every_s", 60.0) * 1.4)


static func _jet() -> ArrayMesh:
	var st := SurfaceTool.new()
	st.begin(Mesh.PRIMITIVE_TRIANGLES)
	var hull := Color(0.86, 0.87, 0.9)
	var boxes := [
		{"c": Vector3(0, 0, 0), "s": Vector3(4.0, 4.2, 38.0), "col": hull},              # fuselage
		{"c": Vector3(0, -0.6, 2.0), "s": Vector3(36.0, 0.6, 6.0), "col": hull * 0.95},  # wings
		{"c": Vector3(0, 4.0, -16.0), "s": Vector3(0.6, 7.0, 4.5), "col": Color(0.2, 0.3, 0.6)},  # fin
		{"c": Vector3(0, 0.6, -16.5), "s": Vector3(13.0, 0.4, 3.5), "col": hull * 0.95},  # tailplane
		{"c": Vector3(-8.0, -2.0, 4.0), "s": Vector3(2.2, 2.2, 5.0), "col": hull * 0.7},  # engines
		{"c": Vector3(8.0, -2.0, 4.0), "s": Vector3(2.2, 2.2, 5.0), "col": hull * 0.7},
		# Nav lights (red left, green right, white tail): COLOR alpha marks them lit.
		{"c": Vector3(-18.2, -0.6, 2.0), "s": Vector3(0.6, 0.6, 0.6), "col": Color(1, 0.1, 0.1, 0.5)},
		{"c": Vector3(18.2, -0.6, 2.0), "s": Vector3(0.6, 0.6, 0.6), "col": Color(0.1, 1, 0.2, 0.5)},
		{"c": Vector3(0, 7.6, -17.5), "s": Vector3(0.6, 0.6, 0.6), "col": Color(1, 1, 1, 0.5)},
	]
	for b: Dictionary in boxes:
		var c: Vector3 = b["c"]
		var hs: Vector3 = (b["s"] as Vector3) * 0.5
		var col: Color = b["col"]
		for axis in 3:
			for sgn: float in [-1.0, 1.0]:
				var n := Vector3.ZERO
				n[axis] = sgn
				var u := Vector3.ZERO
				var v := Vector3.ZERO
				u[(axis + 1) % 3] = 1.0
				v[(axis + 2) % 3] = 1.0
				var fc := c + n * hs[axis]
				var hu := u * hs[(axis + 1) % 3]
				var hv := v * hs[(axis + 2) % 3]
				var q := [fc - hu - hv, fc + hu - hv, fc + hu + hv, fc - hu + hv]
				for k: int in ([0, 2, 1, 0, 3, 2] if sgn > 0.0 else [0, 1, 2, 0, 2, 3]):
					st.set_color(col)
					st.set_normal(n)
					st.add_vertex(q[k])
	return st.commit()


static func _material() -> ShaderMaterial:
	var sh := Shader.new()
	sh.code = """shader_type spatial;
global uniform float night;
void fragment() {
	bool lamp = COLOR.a < 0.9;
	ALBEDO = COLOR.rgb;
	ROUGHNESS = 0.5;
	if (lamp) {
		float blink = step(0.85, fract(TIME * 0.9));
		EMISSION = COLOR.rgb * (2.0 + 10.0 * blink) * mix(0.3, 1.0, night);
	}
}"""
	var m := ShaderMaterial.new()
	m.shader = sh
	return m
