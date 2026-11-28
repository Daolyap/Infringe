class_name HitStop
extends Node
## Hit pause: a few frames of near-frozen time on a big impact, kill or
## dismemberment, and timed slow motion. Measured in
## real milliseconds so slow machines don't stretch it. Values in
## data/tuning.json ("feel"). The one owner of Engine.time_scale.

var _until_ms := 0
var _slow_until_ms := 0
var _slow_scale := 1.0
## Slow motion held on (sandbox Z, dev menu): the time scale while nothing else applies.
var held_scale := 1.0


func _ready() -> void:
	add_to_group("hitstop")
	process_mode = Node.PROCESS_MODE_ALWAYS


## Bodies call this when they appear: a short pause on a death, longer on a
## dismemberment (data/tuning.json "feel").
func register(r: Ragdoll) -> void:
	r.died.connect(func() -> void: kick(Tuning.number("feel.hitstop_kill_ms", 70.0)))
	r.severed.connect(func(_s: String, _p: Node3D) -> void: kick(Tuning.number("feel.hitstop_sever_ms", 110.0)))
	r.burst.connect(func(_s: String, _p: Vector3, _d: Vector3, _e: float) -> void: kick(Tuning.number("feel.hitstop_burst_ms", 160.0)))


func kick(ms: float) -> void:
	if ms <= 0.0:
		return
	_until_ms = maxi(_until_ms, RealClock.ms() + int(ms))
	_apply()


## Slow motion at `scale` for `ms` real milliseconds (the kill camera).
func slow(scale: float, ms: float) -> void:
	_slow_scale = scale
	_slow_until_ms = maxi(_slow_until_ms, RealClock.ms() + int(ms))
	_apply()


## Slow motion on (scale < 1) or off (1.0) until changed.
func hold(scale: float) -> void:
	held_scale = scale
	_apply()


func slowed() -> bool:
	return RealClock.ms() < _slow_until_ms


func _apply() -> void:
	var now := RealClock.ms()
	if now < _until_ms:
		Engine.time_scale = Tuning.number("feel.hitstop_scale", 0.05)
	elif now < _slow_until_ms:
		Engine.time_scale = minf(_slow_scale, held_scale)
	else:
		Engine.time_scale = held_scale


func _process(_dt: float) -> void:
	if Engine.time_scale != held_scale or slowed():
		_apply()


func _exit_tree() -> void:
	Engine.time_scale = 1.0
