class_name TimeBend
extends CanvasLayer
## Time manipulation (owner, 2026-12-02), T to toggle: the world drops to
## `time.scale` while you keep most of your speed (Reaper.time_k scales your
## own velocity). Bullets crawl, people hang mid-scream, falling bodies
## drift; you walk between them. It drains a charge (`time.max_s` of real
## time) and refills off (`time.refill_s`). Sound slows with it.
## To keep the world smooth, the physics rate rises by the same factor (the
## same ticks per real second; physics cost per second is unchanged).
## Drawn as a cold blue tint and vignette. Group "time_bend".

var reaper: Reaper
var on := false
var charge := 1.0
var _last_ms := 0
var _base_ticks := 60
var _tint: ColorRect


func _ready() -> void:
	add_to_group("time_bend")
	layer = 5
	reaper = get_parent() as Reaper
	_base_ticks = Engine.physics_ticks_per_second
	_last_ms = RealClock.ms()
	_tint = ColorRect.new()
	_tint.set_anchors_preset(Control.PRESET_FULL_RECT)
	_tint.mouse_filter = Control.MOUSE_FILTER_IGNORE
	var sh := Shader.new()
	sh.code = """shader_type canvas_item;
uniform float amount = 0.0;
void fragment() {
	vec2 d = UV - 0.5;
	float v = smoothstep(0.25, 0.75, length(d) * 1.4);
	COLOR = vec4(0.25, 0.45, 0.9, (0.1 + v * 0.45) * amount);
}"""
	var m := ShaderMaterial.new()
	m.shader = sh
	_tint.material = m
	_tint.visible = false
	add_child(_tint)


func _exit_tree() -> void:
	if on:
		_switch(false)


func toggle() -> void:
	if on:
		_switch(false)
	elif charge > 0.15 and Voyage.power_open(get_tree(), "time"):
		_switch(true)


func _switch(v: bool) -> void:
	on = v
	var hs := get_tree().get_first_node_in_group("hitstop") as HitStop if is_inside_tree() else null
	var scale := Tuning.number("time.scale", 0.2)
	if hs:
		hs.hold(scale if v else 1.0)
	else:
		Engine.time_scale = scale if v else 1.0
	Engine.physics_ticks_per_second = int(round(_base_ticks / scale)) if v else _base_ticks
	reaper.time_k = (Tuning.number("time.self_k", 0.8) / scale) if v else 1.0
	AudioServer.playback_speed_scale = Tuning.number("time.audio", 0.55) if v else 1.0
	_tint.visible = v
	(_tint.material as ShaderMaterial).set_shader_parameter("amount", 1.0 if v else 0.0)
	if v:
		var h := get_tree().get_first_node_in_group("handler") as Handler
		if h and randf() < 0.25:
			h.speak("time", "Their seconds are yours to spend.")


func _process(_dt: float) -> void:
	var now := RealClock.ms()
	var real_dt := clampf((now - _last_ms) / 1000.0, 0.0, 0.1)
	_last_ms = now
	if reaper == null:
		return
	if on:
		charge = maxf(0.0, charge - real_dt / maxf(Tuning.number("time.max_s", 6.0), 0.1))
		if charge <= 0.0 or reaper.down or reaper.restrained:
			_switch(false)
	else:
		charge = minf(1.0, charge + real_dt / maxf(Tuning.number("time.refill_s", 12.0), 0.1))


func _physics_process(_dt: float) -> void:
	if reaper and bool(reaper.intent.get("time", false)):
		toggle()
