class_name Desensitisation
extends CanvasLayer
## How killing feels (brief 7.3, PLAN D19), driven by one sim value:
## corruption (Conscience.morality).
##
##   persistent: a grade from corruption (sick and dirty as you corrupt,
##               cleaner on the saviour path)
##   an innocent dies, you're still clean (feel < 0): colour drains, the edges
##               close in, sound muffles (a low-pass on the master bus),
##               tinnitus, the view trembles (shaky hands)
##   the same death once you're corrupt (feel > 0): a warm saturated pulse,
##               a longer crunch of hit pause, a stinger
## In between the two blend: the player should notice it changing.

var _rect: ColorRect
var _mat: ShaderMaterial
var _conscience: Conscience
var _drain := 0.0
var _warmth := 0.0
## Peaks the cues are heading for, and how long they hold there: a cue eases
## in, holds, then fades (owner: "very binary, on or off, no transition").
var _drain_peak := 0.0
var _warm_peak := 0.0
var _drain_hold := 0.0
var _warm_hold := 0.0
var _tremor := 0.0
var _lowpass: AudioEffectLowPassFilter
var _lowpass_i := -1
var _time := 0.0
var _warm := 0  ## frames left showing the (neutral) grade so its shader compiles at boot


func _ready() -> void:
	add_to_group("desensitisation")
	layer = 4  # under the screen blood (5) and the HUD
	_rect = ColorRect.new()
	_rect.set_anchors_preset(Control.PRESET_FULL_RECT)
	_rect.mouse_filter = Control.MOUSE_FILTER_IGNORE
	_mat = ShaderMaterial.new()
	_mat.shader = preload("res://shaders/grade.gdshader")
	_rect.material = _mat
	_rect.visible = false
	add_child(_rect)
	_lowpass = AudioEffectLowPassFilter.new()
	_lowpass.cutoff_hz = 20000.0
	AudioServer.add_bus_effect(0, _lowpass)
	_lowpass_i = AudioServer.get_bus_effect_count(0) - 1
	AudioServer.set_bus_effect_enabled(0, _lowpass_i, false)
	_bind.call_deferred()


func _bind() -> void:
	_conscience = get_tree().get_first_node_in_group("conscience") as Conscience
	if _conscience:
		_conscience.innocent_died.connect(cue)


## An innocent died: `feel` -1 (wrong) .. +1 (rewarding).
func cue(feel: float, at: Vector3) -> void:
	var cam := get_viewport().get_camera_3d()
	# Seen (or close): far-off deaths you didn't watch land softer.
	var k := 1.0
	if cam:
		var to := at - cam.global_position
		var facing := (-cam.global_basis.z).dot(to.normalized())
		k = clampf(1.2 - to.length() / 60.0, 0.25, 1.0) * (1.0 if facing > 0.3 else 0.6)
	var wrong := clampf(-feel, 0.0, 1.0) * k
	var right := clampf(feel, 0.0, 1.0) * k
	if wrong > 0.05:
		_drain_peak = maxf(_drain_peak, wrong)
		_drain_hold = Tuning.number("morality.cue_hold_s", 0.6)
		_tremor = maxf(_tremor, wrong)
		Sfx.at(self, "tinnitus", at)
	if right > 0.05:
		_warm_peak = maxf(_warm_peak, right)
		_warm_hold = Tuning.number("morality.cue_hold_s", 0.6) * 0.5
		var hs := get_tree().get_first_node_in_group("hitstop") as HitStop
		if hs:
			hs.kick(Tuning.number("morality.reward_hitstop_ms", 90.0) * right)
		# A flat stinger read as non-diegetic noise in your ear (owner): off unless tuned on.
		if Tuning.number("morality.stinger", 0.0) > 0.5:
			Sfx.at(self, "stinger_corrupt", at)


## Draw the grade, neutral, for `frames` frames (ShaderWarmup).
func warm(frames: int) -> void:
	_warm = frames


func drain() -> float:
	return _drain


func warmth() -> float:
	return _warmth


func clear() -> void:
	_drain = 0.0
	_warmth = 0.0
	_drain_peak = 0.0
	_warm_peak = 0.0
	_tremor = 0.0


func _process(dt: float) -> void:
	_time += dt
	# Cues fade in real seconds over their length (tuning: cue_wrong_s / cue_reward_s).
	# Ease in toward the peak, hold, then let the peak fall away.
	var attack := Tuning.number("morality.cue_attack_s", 0.35)
	_drain_hold -= dt
	_warm_hold -= dt
	if _drain_hold <= 0.0:
		_drain_peak = maxf(0.0, _drain_peak - dt / maxf(Tuning.number("morality.cue_wrong_s", 2.6), 0.1))
	if _warm_hold <= 0.0:
		_warm_peak = maxf(0.0, _warm_peak - dt / maxf(Tuning.number("morality.cue_reward_s", 1.4), 0.1))
	_drain = move_toward(_drain, _drain_peak, dt / maxf(attack, 0.02) if _drain < _drain_peak else 9.0 * dt)
	_warmth = move_toward(_warmth, _warm_peak, dt / maxf(attack * 0.5, 0.02) if _warmth < _warm_peak else 9.0 * dt)
	_tremor = maxf(0.0, _tremor - dt / maxf(Tuning.number("morality.cue_wrong_s", 2.6), 0.1))
	var v := _conscience.morality.value if _conscience else 0.0
	var sick := clampf((v - 15.0) / 85.0, 0.0, 1.0) * 0.55
	var clean := clampf((-v - 15.0) / 85.0, 0.0, 1.0) * 0.6
	var on := sick > 0.005 or clean > 0.005 or _drain > 0.005 or _warmth > 0.005 or _warm > 0
	_warm = maxi(0, _warm - 1)
	_rect.visible = on
	if on:
		_mat.set_shader_parameter("sick", sick)
		_mat.set_shader_parameter("clean", clean)
		# The ramp in and the fade out already ease it; full strength at the peak.
		_mat.set_shader_parameter("drain", _drain)
		_mat.set_shader_parameter("warmth", _warmth * _warmth * (3.0 - 2.0 * _warmth))
		_mat.set_shader_parameter("time_s", _time)
	# Shaky hands: a low trembling of the view.
	if _tremor > 0.01:
		var p := get_tree().get_first_node_in_group("player") as Reaper
		if p:
			p.add_shake(0.004 * _tremor)
	# Muffled hearing while the drain lasts.
	var muffle := _drain * _drain * (3.0 - 2.0 * _drain)
	AudioServer.set_bus_effect_enabled(0, _lowpass_i, muffle > 0.01)
	_lowpass.cutoff_hz = lerpf(20000.0, 500.0, muffle)


func _exit_tree() -> void:
	if _lowpass_i >= 0 and _lowpass_i < AudioServer.get_bus_effect_count(0):
		AudioServer.remove_bus_effect(0, _lowpass_i)
