class_name Daylight
extends Node
## Day and night over the city (owner's worst list: a static world). The
## hour runs at `day.hours_per_min` (game hours per real minute) from
## `day.start_hour`. It moves the world's sun (or, at night, a dim blue
## moon), shifts the procedural sky, fog and ambient, and sets the `night`
## shader global (0 day .. 1 night): lit windows on the facades, lamp heads
## and their light pools. Near you a few real lights take the nearest lamps
## at night. Fewer people walk at night (City reads `people_k()`).
## F1 > World > Time of day jumps; HOUR=<h> sets it for shots.

static var night := 0.0

var hour := 15.0
var running := true
var _sun: DirectionalLight3D
var _env: Environment
var _sky: ProceduralSkyMaterial
var _lights: Array[OmniLight3D] = []
var _light_t := 0.0


func _ready() -> void:
	add_to_group("daylight")
	hour = Tuning.number("day.start_hour", 15.0)
	if OS.get_environment("HOUR") != "":
		hour = float(OS.get_environment("HOUR"))
	running = Tuning.number("day.enabled", 1.0) > 0.5
	for i in int(Tuning.number("day.lamp_lights", 8)):
		var l := OmniLight3D.new()
		l.light_color = Color(1.0, 0.72, 0.45)
		l.omni_range = 12.0
		l.omni_attenuation = 1.6
		l.light_energy = 0.0
		l.visible = false
		add_child(l)
		_lights.append(l)
	DebugHook.pick(self, "World", "Time of day", ["Dawn 6:00", "Noon 12:00", "Dusk 18:30", "Night 23:00", "Stop / run the clock"], func(i: int) -> String:
		if i == 4:
			running = not running
			return "Clock %s" % ("running" if running else "stopped")
		hour = [6.0, 12.0, 18.5, 23.0][i]
		apply()
		return "%02d:%02d" % [int(hour), int(fmod(hour, 1.0) * 60.0)])
	_bind.call_deferred()


func _bind() -> void:
	_sun = get_tree().get_first_node_in_group("sun") as DirectionalLight3D
	var we := get_tree().get_first_node_in_group("world_env") as WorldEnvironment
	if we:
		_env = we.get_meta("world_env") if we.has_meta("world_env") else we.environment
	if _env and _env.sky and _env.sky.sky_material is ProceduralSkyMaterial:
		_sky = _env.sky.sky_material
		if _sky and _sky.sky_cover == null:
			_sky.sky_cover = Daylight.clouds()
	apply()


## Sun height for an hour: -1 (midnight) .. 1 (noon at 13:00).
static func sun_height(h: float) -> float:
	return sin((h - 7.0) / 12.0 * PI)


## How dark it is (0 day, 1 night) at hour `h`.
static var _clouds: Texture2D


## A cloud cover for the procedural sky (equirectangular): seamless fbm
## noise through a ramp that keeps only the thick parts, as separate clouds.
## Built natively (NoiseTexture2D, threaded), not pixel by pixel.
static func clouds() -> Texture2D:
	if _clouds == null:
		var n := FastNoiseLite.new()
		n.noise_type = FastNoiseLite.TYPE_SIMPLEX_SMOOTH
		n.frequency = 0.011
		n.fractal_octaves = 5
		n.seed = 7
		var g := Gradient.new()
		g.offsets = PackedFloat32Array([0.0, 0.52, 0.7, 1.0])
		g.colors = PackedColorArray([Color(1, 1, 1, 0), Color(1, 1, 1, 0), Color(1, 1, 1, 0.9), Color(1, 1, 1, 1)])
		var t := NoiseTexture2D.new()
		t.width = 1024
		t.height = 512
		t.seamless = true
		t.noise = n
		t.color_ramp = g
		_clouds = t
	return _clouds


static func night_at(h: float) -> float:
	return 1.0 - smoothstep(-0.12, 0.12, sun_height(h))


## Fewer people out at night.
static func people_k() -> float:
	return lerpf(1.0, Tuning.number("day.night_people_k", 0.55), night)


func _process(dt: float) -> void:
	if running:
		hour = fmod(hour + dt * Tuning.number("day.hours_per_min", 1.0) / 60.0, 24.0)
		apply()
	_light_t -= dt
	if _light_t <= 0.0:
		_light_t = 0.4
		_place_lights()


func apply() -> void:
	var sh := sun_height(hour)
	night = night_at(hour)
	RenderingServer.global_shader_parameter_set("night", night)
	var low := 1.0 - smoothstep(0.05, 0.45, absf(sh))  # sunrise/sunset glow
	if _sun:
		var day := 1.0 - night
		if sh > -0.12:
			# The sun: east to west across the south.
			var elev := maxf(asin(clampf(sh, -1.0, 1.0)), deg_to_rad(4.0)) * 0.9
			var az := lerpf(deg_to_rad(-100.0), deg_to_rad(100.0), clampf((hour - 7.0) / 12.0, 0.0, 1.0))
			_sun.rotation = Vector3(-elev, az, 0.0)
		else:
			_sun.rotation = Vector3(deg_to_rad(-38.0), deg_to_rad(150.0), 0.0)  # the moon
		var sun_col := Color(1.0, 0.92, 0.8).lerp(Color(1.0, 0.55, 0.3), low * day)
		_sun.light_color = sun_col.lerp(Color(0.55, 0.65, 1.0), night)
		_sun.light_energy = lerpf(0.3, 1.45, day) * (1.0 - low * 0.35 * day) * (1.0 - 0.6 * Weather.wet)
		_sun.shadow_enabled = true
	if _sky:
		var top_day := Color(0.16, 0.36, 0.74)
		var hor_day := Color(0.6, 0.74, 0.88)
		var hor_low := Color(0.88, 0.62, 0.48)
		var top_night := Color(0.03, 0.045, 0.1)
		var hor_night := Color(0.13, 0.16, 0.27)  # a comic-book navy, not black (stylised look)
		var day2 := 1.0 - night
		# Rain: an overcast lid, grey and low.
		top_day = top_day.lerp(Color(0.36, 0.38, 0.41), Weather.wet)
		hor_day = hor_day.lerp(Color(0.5, 0.52, 0.54), Weather.wet)
		_sky.sky_top_color = top_night.lerp(top_day, day2)
		var hor := hor_day.lerp(hor_low, low * (1.0 - Weather.wet))
		_sky.sky_horizon_color = hor_night.lerp(hor, day2)
		_sky.ground_horizon_color = _sky.sky_horizon_color.darkened(0.2)
		_sky.ground_bottom_color = Color(0.06, 0.07, 0.11).lerp(Color(0.2, 0.18, 0.16), day2)
		# Clouds: white by day, warm at dusk, a faint grey-blue at night, a
		# heavy lid in rain.
		var cl := Color(1, 1, 1).lerp(Color(1.0, 0.7, 0.55), low * day2).lerp(Color(0.2, 0.24, 0.34), night)
		cl.a = lerpf(0.85, 1.0, Weather.wet)
		_sky.sky_cover_modulate = cl
	if _env:
		var low2 := 1.0 - smoothstep(0.05, 0.45, absf(sun_height(hour)))
		var fog := Color(0.66, 0.74, 0.84).lerp(Color(0.8, 0.62, 0.52), low2 * 0.45)
		_env.fog_light_color = fog.lerp(Color(0.06, 0.07, 0.11), night)
		_env.ambient_light_energy = lerpf(1.6, 1.0, 1.0 - night)  # night stays readable under ink
		_env.glow_enabled = night > 0.05
		_env.glow_intensity = 0.6
		_env.glow_hdr_threshold = 0.8


## At night the lamps nearest you get real (unshadowed) lights.
func _place_lights() -> void:
	var on := night > 0.3 and not Voyage.is_aboard(get_tree())
	var cam := get_viewport().get_camera_3d()
	var city := get_tree().get_first_node_in_group("city") as City
	if not on or cam == null or city == null:
		for l in _lights:
			l.visible = false
		return
	var eye := cam.global_position
	var best: Array = []
	for c: Vector2i in city.chunks:
		for p: Vector3 in (city.chunks[c] as CityChunk).spec.get("lamps", []):
			var d := p.distance_squared_to(eye)
			if d < 60.0 * 60.0:
				best.append([d, p])
	best.sort_custom(func(a: Array, b: Array) -> bool: return float(a[0]) < float(b[0]))
	for i in _lights.size():
		var l := _lights[i]
		if i < best.size():
			l.visible = true
			l.global_position = (best[i][1] as Vector3) + Vector3(1.3, 5.7, 0.0)
			l.light_energy = 4.0 * night
		else:
			l.visible = false
