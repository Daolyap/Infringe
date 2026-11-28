class_name ScreenBlood
extends CanvasLayer
## Blood on your view (gore priority 4): splats when blood flies at the
## camera or a body is blown apart close by. Each one drips and fades over
## `gore.screen_blood_s`. Off with gore Off; fewer with gore Reduced.

const MAX := 24

var _rect: ColorRect
var _mat: ShaderMaterial
var _splats: Array[Dictionary] = []  # {uv, r, t, seed}


func _ready() -> void:
	add_to_group("screen_blood")
	layer = 5
	_rect = ColorRect.new()
	_rect.set_anchors_preset(Control.PRESET_FULL_RECT)
	_rect.mouse_filter = Control.MOUSE_FILTER_IGNORE
	_mat = ShaderMaterial.new()
	_mat.shader = preload("res://shaders/screen_blood.gdshader")
	_rect.material = _mat
	add_child(_rect)


func clear() -> void:
	_splats.clear()


func count() -> int:
	return _splats.size()


## A splat at screen `uv` (0..1) of `radius` (fraction of screen height).
func splat(uv: Vector2, radius: float) -> void:
	GameSettings.ensure()
	if GameSettings.gore == GameSettings.GORE_OFF:
		return
	if GameSettings.gore == GameSettings.GORE_REDUCED and FxRng.randf() < 0.5:
		return
	if _splats.size() >= MAX:
		_splats.pop_front()
	_splats.append({"uv": uv, "r": radius, "t": 0.0, "seed": FxRng.randf()})


## Something gory happened at world `p`: splatter the view if it was close
## and in front, more the closer and bigger it was (`amount` ~ 1 per kg).
func near_event(p: Vector3, amount: float) -> void:
	var cam := get_viewport().get_camera_3d()
	if cam == null:
		return
	var d := cam.global_position.distance_to(p)
	var reach := Tuning.number("gore.screen_blood_reach", 3.5)
	if d > reach or cam.is_position_behind(p):
		return
	var n := int(clampf(amount * (1.0 - d / reach) * 1.2, 1.0, 8.0))
	var centre := cam.unproject_position(p) / get_viewport().get_visible_rect().size
	for i in n:
		var uv := centre + Vector2(FxRng.randf_range(-0.35, 0.35), FxRng.randf_range(-0.3, 0.3))
		# Mostly small droplets, the odd big hit.
		var size := (0.008 + 0.075 * pow(FxRng.randf(), 2.6)) * (1.3 - d / reach)
		splat(uv.clamp(Vector2(0.02, 0.02), Vector2(0.98, 0.95)), size)


func _process(dt: float) -> void:
	if _splats.is_empty():
		if _rect.visible:
			_rect.visible = false
		return
	_rect.visible = true
	var life := Tuning.number("gore.screen_blood_s", 7.0)
	var keep: Array[Dictionary] = []
	for s in _splats:
		s["t"] = float(s["t"]) + dt / life
		if float(s["t"]) < 1.0:
			keep.append(s)
	_splats = keep
	var data := PackedVector4Array()
	var seeds := PackedFloat32Array()
	for s in _splats:
		var uv: Vector2 = s["uv"]
		data.append(Vector4(uv.x, uv.y, float(s["r"]), float(s["t"])))
		seeds.append(float(s["seed"]))
	data.resize(MAX)
	seeds.resize(MAX)
	_mat.set_shader_parameter("splats", data)
	_mat.set_shader_parameter("seeds", seeds)
	_mat.set_shader_parameter("count", _splats.size())
	var size := get_viewport().get_visible_rect().size
	_mat.set_shader_parameter("aspect", size.x / maxf(size.y, 1.0))
