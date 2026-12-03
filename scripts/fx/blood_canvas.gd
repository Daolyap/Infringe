class_name BloodCanvas
extends Node
## Persistent blood for one flat room surface (DESIGN §6.3): an accumulation
## texture that is drawn into and never cleared. Rewinds only age it (fresh
## wet red turns to dark dried brown), so the floor reads as a history of
## every attempt. Surfaces sample it in shaders/blood_surface.gdshader.
##
## The texture stores A = blood amount, G = wetness (1 fresh .. 0 dry).

const PX_PER_M := 128.0

## Surface frame: origin is one corner, u and v unit axes in the plane, size in metres.
var origin := Vector3.ZERO
var u := Vector3.RIGHT
var v := Vector3.BACK
var size := Vector2(16, 12)
var normal := Vector3.UP
## Everything ever painted, for tests and saves: [x_px, y_px, sx, sy, rot, alpha, kind].
var splat_log: Array = []
var ages := 0
## Gameplay copy of floor blood (set by the room for the floor canvas).
var grid: BloodGrid

var _vp: SubViewport
var _painter: _Painter
var _ager: ColorRect

static var _splat_textures: Array[Texture2D] = []
static var _streak_texture: Texture2D


## Texels per metre for this surface (walls of big interiors use fewer).
var px_per_m := PX_PER_M


func setup(p_origin: Vector3, p_u: Vector3, p_v: Vector3, p_size: Vector2, p_px_per_m := PX_PER_M) -> void:
	px_per_m = p_px_per_m
	origin = p_origin
	u = p_u.normalized()
	v = p_v.normalized()
	size = p_size
	normal = u.cross(v).normalized()
	add_to_group("blood_canvas")
	_vp = SubViewport.new()
	_vp.size = Vector2i(int(size.x * px_per_m), int(size.y * px_per_m))
	_vp.transparent_bg = true
	_vp.disable_3d = true
	_vp.render_target_clear_mode = SubViewport.CLEAR_MODE_ONCE
	_vp.render_target_update_mode = SubViewport.UPDATE_ONCE
	add_child(_vp)
	_painter = _Painter.new()
	_vp.add_child(_painter)
	_ager = ColorRect.new()
	_ager.size = Vector2(_vp.size)
	var mm := CanvasItemMaterial.new()
	mm.blend_mode = CanvasItemMaterial.BLEND_MODE_MUL
	_ager.material = mm
	_ager.color = Color(1, 1, 1, 1)
	_ager.visible = false
	_vp.add_child(_ager)
	_ensure_textures()


func texture() -> Texture2D:
	return _vp.get_texture()


## Material parameters for a surface showing this canvas.
func bind(mat: ShaderMaterial) -> void:
	mat.set_shader_parameter("blood_tex", texture())
	mat.set_shader_parameter("plane_origin", origin)
	mat.set_shader_parameter("plane_u", u)
	mat.set_shader_parameter("plane_v", v)
	mat.set_shader_parameter("plane_size", size)


## Is a world point on (or within `tol` of) this surface?
func contains(p: Vector3, tol := 0.06) -> bool:
	var d := p - origin
	if absf(d.dot(normal)) > tol:
		return false
	var x := d.dot(u)
	var y := d.dot(v)
	return x >= 0.0 and y >= 0.0 and x <= size.x and y <= size.y


## Paint a splat at world point `p`. `radius` m; `stretch` elongates along world
## direction `along` (for grazing drops, smears and drips); `alpha` 0..1.
func splat(p: Vector3, radius: float, alpha := 0.8, along := Vector3.ZERO, stretch := 1.0, kind := 0) -> void:
	var d := p - origin
	var px := Vector2(d.dot(u), d.dot(v)) * px_per_m
	var rot := 0.0
	if along.length() > 1e-4:
		var a2 := Vector2(along.dot(u), along.dot(v))
		if a2.length() > 1e-4:
			rot = a2.angle()
	var sx := radius * px_per_m * 2.0 * stretch
	var sy := radius * px_per_m * 2.0
	var tex_i := (splat_log.size() * 7 + int(px.x)) % _splat_textures.size()
	splat_log.append([snappedf(px.x, 0.1), snappedf(px.y, 0.1), snappedf(sx, 0.1), snappedf(sy, 0.1), snappedf(rot, 0.01), snappedf(alpha, 0.01), kind])
	_painter.queue([px, Vector2(sx, sy), rot, alpha, _streak_texture if kind == 1 else _splat_textures[tex_i]])
	if grid:
		grid.add(p, radius * stretch, alpha * 0.6)
	_vp.render_target_update_mode = SubViewport.UPDATE_ONCE


## A rewind: everything already on the surface dries a step. Nothing is removed.
func age(amount := 0.35) -> void:
	ages += 1
	_ager.color = Color(1, 1.0 - amount, 1, 1)
	_ager.visible = true
	_painter.queue_redraw()  # drop the last batch's draw commands so they aren't painted twice
	_vp.render_target_clear_mode = SubViewport.CLEAR_MODE_NEVER
	_vp.render_target_update_mode = SubViewport.UPDATE_ONCE
	await RenderingServer.frame_post_draw
	_ager.visible = false


func checksum() -> int:
	return hash(str(splat_log))


func _process(_dt: float) -> void:
	# After the first (clearing) frame, never clear again.
	if _vp and _vp.render_target_clear_mode == SubViewport.CLEAR_MODE_ONCE and Engine.get_frames_drawn() > 2:
		_vp.render_target_clear_mode = SubViewport.CLEAR_MODE_NEVER


# --- Splat shapes (generated once, cosmetic randomness) ------------------

static func _ensure_textures() -> void:
	if not _splat_textures.is_empty():
		return
	for i in 5:
		_splat_textures.append(ImageTexture.create_from_image(_make_splat(96, 1000 + i)))
	_streak_texture = ImageTexture.create_from_image(_make_streak(128, 32, 77))


static func _make_splat(n: int, seed_value: int) -> Image:
	var rng := RandomNumberGenerator.new()
	rng.seed = seed_value
	var noise := FastNoiseLite.new()
	noise.seed = seed_value
	noise.frequency = 0.09
	var img := Image.create(n, n, false, Image.FORMAT_RGBA8)
	var c := Vector2(n, n) * 0.5
	# Satellite droplets around the main blob.
	var sats: Array[Vector3] = []
	for k in rng.randi_range(4, 9):
		var a := rng.randf() * TAU
		var r := rng.randf_range(0.32, 0.48) * n
		sats.append(Vector3(c.x + cos(a) * r, c.y + sin(a) * r, rng.randf_range(1.0, 3.5)))
	for y in n:
		for x in n:
			var p := Vector2(x, y)
			var d := p.distance_to(c) / (n * 0.30)
			d += noise.get_noise_2d(x, y) * 0.35
			var a := clampf((1.0 - d) * 4.0, 0.0, 1.0)
			for s in sats:
				var ds := p.distance_to(Vector2(s.x, s.y))
				a = maxf(a, clampf((s.z - ds) * 0.8, 0.0, 1.0))
			# Thicker in the middle: alpha carries thickness.
			a *= 0.75 + 0.25 * clampf(1.0 - d, 0.0, 1.0)
			img.set_pixel(x, y, Color(1, 1, 1, a))
	return img


static func _make_streak(w: int, h: int, seed_value: int) -> Image:
	# A drag mark: a wobbling, fibrous band that thins and breaks up along its
	# length, with soft edges (not a hard wedge).
	var noise := FastNoiseLite.new()
	noise.seed = seed_value
	noise.frequency = 0.08
	var fibre := FastNoiseLite.new()
	fibre.seed = seed_value + 1
	fibre.frequency = 0.05
	var img := Image.create(w, h, false, Image.FORMAT_RGBA8)
	for y in h:
		for x in w:
			var t := float(x) / w
			var centre := 0.5 + noise.get_noise_1d(x * 0.6) * 0.12
			var dist := absf(float(y) / h - centre) * 2.0
			var width := lerpf(0.75, 0.3, t) * (0.8 + 0.35 * noise.get_noise_2d(x, y * 0.5))
			var edge := clampf((width - dist) / maxf(width * 0.45, 0.02), 0.0, 1.0)
			# Fibres along the drag, gaps toward the tail.
			var f := 0.55 + 0.45 * fibre.get_noise_2d(x * 0.15, y * 2.5)
			var tail := clampf(1.0 - t * 1.1 + noise.get_noise_2d(x * 0.3, 7.0) * 0.3, 0.0, 1.0)
			var a := edge * f * lerpf(0.9, 0.25, t) * smoothstep(0.0, 0.25, tail)
			img.set_pixel(x, y, Color(1, 1, 1, clampf(a, 0.0, 1.0)))
	return img


class _Painter extends Node2D:
	var _pending: Array = []

	func queue(item: Array) -> void:
		_pending.append(item)
		queue_redraw()

	func _draw() -> void:
		for it in _pending:
			var pos: Vector2 = it[0]
			var sz: Vector2 = it[1]
			var rot: float = it[2]
			var alpha: float = it[3]
			var tex: Texture2D = it[4]
			draw_set_transform(pos, rot, Vector2.ONE)
			draw_texture_rect(tex, Rect2(-sz * 0.5, sz), false, Color(1, 1, 1, alpha))
		draw_set_transform(Vector2.ZERO, 0.0, Vector2.ONE)
		_pending.clear()
