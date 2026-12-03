class_name Tracers
extends Node3D
## Gunfire you can read: a bright streak from muzzle to impact and a muzzle
## flash, each living a few frames. One MultiMesh for every streak and flash
## in flight (one draw), refilled each frame; nothing is spawned.

const MAX := 48
const LIFE := 0.07

var _mm: MultiMesh
var _shots: Array = []  # [from, to, age]


func _ready() -> void:
	add_to_group("tracers")
	_mm = MultiMesh.new()
	_mm.transform_format = MultiMesh.TRANSFORM_3D
	_mm.use_colors = true
	var box := BoxMesh.new()
	box.size = Vector3(1, 1, 1)
	var mat := StandardMaterial3D.new()
	mat.shading_mode = BaseMaterial3D.SHADING_MODE_UNSHADED
	mat.vertex_color_use_as_albedo = true
	mat.transparency = BaseMaterial3D.TRANSPARENCY_ALPHA
	mat.blend_mode = BaseMaterial3D.BLEND_MODE_ADD
	mat.albedo_color = Color(1, 1, 1)
	box.material = mat
	_mm.mesh = box
	_mm.instance_count = MAX * 2
	_mm.visible_instance_count = 0
	var mi := MultiMeshInstance3D.new()
	mi.multimesh = _mm
	mi.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
	mi.top_level = true
	mi.extra_cull_margin = 16384.0
	add_child(mi)


func shot(from: Vector3, to: Vector3) -> void:
	if _shots.size() >= MAX:
		_shots.pop_front()
	_shots.append([from, to, 0.0])


func count() -> int:
	return _shots.size()


func clear() -> void:
	_shots.clear()
	_mm.visible_instance_count = 0


func _process(dt: float) -> void:
	if _shots.is_empty():
		if _mm.visible_instance_count != 0:
			_mm.visible_instance_count = 0
		return
	var n := 0
	var keep: Array = []
	for s: Array in _shots:
		s[2] = float(s[2]) + dt
		if float(s[2]) > LIFE:
			continue
		keep.append(s)
		var a: Vector3 = s[0]
		var b: Vector3 = s[1]
		var k := 1.0 - float(s[2]) / LIFE
		var len := a.distance_to(b)
		if len > 0.05:
			# The streak: a thin bar along the shot (shown as a short slug moving down it).
			var dir := (b - a) / len
			var slug := minf(len, 6.0)
			var centre := a.lerp(b, clampf(float(s[2]) / LIFE, 0.0, 1.0) * (1.0 - slug / len) ) + dir * slug * 0.5
			var basis := Basis.looking_at(dir, Vector3.UP if absf(dir.y) < 0.98 else Vector3.RIGHT)
			basis = basis.scaled(Vector3(0.025, 0.025, slug))
			_mm.set_instance_transform(n, Transform3D(basis, centre))
			_mm.set_instance_color(n, Color(1.0, 0.85, 0.5, 0.8 * k))
			n += 1
		# Muzzle flash: a small hot block at the muzzle for the first frames.
		if float(s[2]) < LIFE * 0.6:
			_mm.set_instance_transform(n, Transform3D(Basis().scaled(Vector3.ONE * 0.14), a))
			_mm.set_instance_color(n, Color(1.0, 0.7, 0.3, k))
			n += 1
	_shots = keep
	_mm.visible_instance_count = n
