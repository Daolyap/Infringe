class_name Dust
extends Node3D
## Concrete dust (owner: the collapse "looks like Turbo Dismount"): billowing
## grey-brown clouds where building pieces shatter and where a building comes
## down, rising a little and hanging before they thin out. A small pool of
## one-shot GPU emitters reused oldest-first; puffs are throttled so a
## collapse of hundreds of pieces makes a handful of big clouds, not hundreds
## of small ones. Numbers: "destruction" (dust_*).

const POOL := 10

var _emitters: Array[GPUParticles3D] = []
var _next := 0
var _recent: Array = []  # [pos, time_ms] of recent puffs, to merge close ones
var _started: Array[int] = []  # per emitter: when its cloud began (ms)


func _ready() -> void:
	add_to_group("dust")
	var pm := ParticleProcessMaterial.new()
	pm.emission_shape = ParticleProcessMaterial.EMISSION_SHAPE_SPHERE
	pm.emission_sphere_radius = 1.0
	pm.direction = Vector3.UP
	pm.spread = 75.0
	pm.initial_velocity_min = 0.8
	pm.initial_velocity_max = 3.5
	pm.gravity = Vector3(0, 0.15, 0)
	pm.damping_min = 0.6
	pm.damping_max = 1.2
	pm.scale_min = 1.6
	pm.scale_max = 3.2
	var grow := Curve.new()
	grow.add_point(Vector2(0.0, 0.35))
	grow.add_point(Vector2(0.4, 0.85))
	grow.add_point(Vector2(1.0, 1.25))
	var gt := CurveTexture.new()
	gt.curve = grow
	pm.scale_curve = gt
	var ramp := Gradient.new()
	ramp.set_color(0, Color(1, 1, 1, 0.0))
	ramp.set_color(1, Color(1, 1, 1, 0.0))
	ramp.add_point(0.06, Color(1, 1, 1, 0.75))
	ramp.add_point(0.6, Color(1, 1, 1, 0.45))
	var rt := GradientTexture1D.new()
	rt.gradient = ramp
	pm.color_ramp = rt
	pm.angle_min = -180.0
	pm.angle_max = 180.0
	var quad := QuadMesh.new()
	quad.size = Vector2(5.0, 5.0)
	var mat := StandardMaterial3D.new()
	mat.transparency = BaseMaterial3D.TRANSPARENCY_ALPHA
	mat.billboard_mode = BaseMaterial3D.BILLBOARD_PARTICLES
	mat.vertex_color_use_as_albedo = true
	mat.albedo_texture = _puff()
	mat.albedo_color = Color(0.6, 0.57, 0.52)
	mat.roughness = 1.0
	mat.disable_receive_shadows = true
	quad.material = mat
	for i in POOL:
		var e := GPUParticles3D.new()
		e.process_material = pm
		e.draw_pass_1 = quad
		e.amount = 64
		e.lifetime = 7.0
		e.one_shot = true
		e.explosiveness = 0.85
		e.emitting = false
		e.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
		e.visibility_aabb = AABB(Vector3(-14, -6, -14), Vector3(28, 24, 28))
		add_child(e)
		_emitters.append(e)
		_started.append(-100000)


## A broad, soft puff: most of the quad is cloud (the blood mist's dot fades
## from its centre, which made the dust read as specks).
static func _puff() -> Texture2D:
	var n := 64
	var img := Image.create(n, n, false, Image.FORMAT_RGBA8)
	for y in n:
		for x in n:
			var r := Vector2(x - n * 0.5 + 0.5, y - n * 0.5 + 0.5).length() / (n * 0.5)
			var a := 1.0 - smoothstep(0.35, 1.0, r)
			# A little lumpiness so overlapping puffs don't read as discs.
			a *= 0.8 + 0.2 * sin(x * 0.7) * sin(y * 0.55)
			img.set_pixel(x, y, Color(1, 1, 1, clampf(a, 0.0, 1.0)))
	img.generate_mipmaps()
	return ImageTexture.create_from_image(img)


## A cloud at `p`, `size` metres across (a smashed piece ~2, a building 20+).
func plume(p: Vector3, size: float) -> void:
	var now := RealClock.ms()  # counts frames under the fixed-fps tools, like the particles do
	var merge_m := Tuning.number("destruction.dust_merge_m", 6.0)
	var kept: Array = []
	for r: Array in _recent:
		if now - int(r[1]) < int(Tuning.number("destruction.dust_merge_ms", 900.0)):
			kept.append(r)
	_recent = kept
	for r: Array in _recent:
		if (r[0] as Vector3).distance_to(p) < merge_m:
			return  # one cloud already rising here
	_recent.append([p, now])
	# Reuse the emitter whose cloud is oldest, and only once that cloud has had
	# time to billow (restarting an emitter wipes its cloud: a collapse fires
	# dozens of plumes and they all vanished). A big plume may cut in.
	var oldest := 0
	for i in _emitters.size():
		if _started[i] < _started[oldest]:
			oldest = i
	var age := now - _started[oldest]
	if age < int(Tuning.number("destruction.dust_reuse_ms", 3500.0)) and size < 12.0:
		return
	var e := _emitters[oldest]
	_started[oldest] = now
	e.global_position = p
	# The cloud's size: scaling the emitter scales its particles and spread
	# (setting the process material's scale per plume had no visible effect).
	var k := clampf(size / 6.0, 0.8, 3.5)
	e.scale = Vector3.ONE * k
	e.amount_ratio = clampf(0.45 + size / 16.0, 0.45, 1.0)
	e.restart()


func clear() -> void:
	for e in _emitters:
		e.emitting = false
	_recent.clear()
