class_name Weather
extends Node3D
## Rain over the city (a dense, changing world). Clear spells and rain
## spells alternate (`weather.clear_min_s`..`clear_max_s`, `rain_min_s`..
## `rain_max_s`); rain eases in and out. While it rains: streaks fall round
## the camera (GPU particles that follow you), the `wet` shader global
## darkens and glosses the streets (puddles) and facades, reflections switch
## on, the fog closes in a little, a rain bed plays (Synth) and fewer people
## are out. Aboard the ship there is no weather.
## F1 > World > Weather: rain now / clear now. RAIN=1 starts wet (shots).

static var wet := 0.0

var raining := false
var _t := 0.0
var _rain: GPUParticles3D
var _sound: AudioStreamPlayer
var _rng := RandomNumberGenerator.new()
var _env: Environment
var _base_fog := -1.0


func _ready() -> void:
	add_to_group("weather")
	_rng.seed = 777
	_t = _rng.randf_range(Tuning.number("weather.clear_min_s", 240.0), Tuning.number("weather.clear_max_s", 600.0))
	if OS.get_environment("RAIN") != "":
		raining = true
		wet = 1.0
	_build()
	DebugHook.pick(self, "World", "Weather", ["Rain now", "Clear now"], func(i: int) -> String:
		set_raining(i == 0)
		return "Rain" if i == 0 else "Clear")


func _build() -> void:
	_rain = GPUParticles3D.new()
	_rain.amount = int(Tuning.number("weather.drops", 6000))
	_rain.lifetime = 1.1
	_rain.visibility_aabb = AABB(Vector3(-30, -30, -30), Vector3(60, 60, 60))
	_rain.local_coords = false
	var pm := ParticleProcessMaterial.new()
	pm.emission_shape = ParticleProcessMaterial.EMISSION_SHAPE_BOX
	pm.emission_box_extents = Vector3(28, 2, 28)
	pm.direction = Vector3(0.08, -1, 0.04)
	pm.spread = 2.0
	pm.initial_velocity_min = 24.0
	pm.initial_velocity_max = 30.0
	pm.gravity = Vector3(0, -9.8, 0)
	pm.particle_flag_align_y = true
	_rain.process_material = pm
	var q := QuadMesh.new()
	q.size = Vector2(0.018, 0.9)
	var m := ShaderMaterial.new()
	m.shader = preload("res://shaders/rain.gdshader")
	q.material = m
	_rain.draw_pass_1 = q
	_rain.emitting = false
	_rain.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
	add_child(_rain)
	_sound = AudioStreamPlayer.new()
	_sound.stream = Synth.rain()
	_sound.volume_db = -80.0
	_sound.bus = "Sfx" if AudioServer.get_bus_index("Sfx") != -1 else "Master"
	add_child(_sound)


func _exit_tree() -> void:
	if _sound:
		_sound.stop()


func set_raining(on: bool) -> void:
	raining = on
	_t = _rng.randf_range(Tuning.number("weather.rain_min_s", 120.0), Tuning.number("weather.rain_max_s", 300.0)) if on \
			else _rng.randf_range(Tuning.number("weather.clear_min_s", 240.0), Tuning.number("weather.clear_max_s", 600.0))


## Fewer people out in the rain.
static func people_k() -> float:
	return lerpf(1.0, Tuning.number("weather.rain_people_k", 0.6), wet)


func _process(dt: float) -> void:
	if Tuning.number("weather.enabled", 1.0) > 0.5:
		_t -= dt
		if _t <= 0.0:
			set_raining(not raining)
	var aboard := Voyage.is_aboard(get_tree())
	var target := 1.0 if raining and not aboard else 0.0
	wet = move_toward(wet, target, dt / maxf(Tuning.number("weather.ease_s", 20.0), 0.1))
	RenderingServer.global_shader_parameter_set("wet", wet)
	var cam := get_viewport().get_camera_3d()
	if cam:
		_rain.global_position = cam.global_position + Vector3(0, 12, 0) + (-cam.global_basis.z * Vector3(1, 0, 1)) * 8.0
	_rain.emitting = wet > 0.15
	_rain.amount_ratio = clampf(wet, 0.0, 1.0)
	if wet > 0.01:
		if not _sound.playing:
			_sound.play()
		_sound.volume_db = Tuning.number("weather.rain_db", -10.0) + linear_to_db(maxf(wet, 0.001))
	elif _sound.playing:
		_sound.stop()
	_apply_env()


## The world's environment: reflections on when wet, fog a little denser.
func _apply_env() -> void:
	if _env == null:
		var we := get_tree().get_first_node_in_group("world_env") as WorldEnvironment
		if we == null:
			return
		_env = we.get_meta("world_env") if we.has_meta("world_env") else we.environment
		_base_fog = _env.fog_density
	_env.ssr_enabled = wet > 0.2 and OS.get_environment("INF_FAST_RENDER") == ""
	_env.fog_density = _base_fog * (1.0 + wet * Tuning.number("weather.fog_k", 0.8))
