class_name RealClock
extends RefCounted
## Unscaled time for presentation (hitstop, slow motion, camera): wall-clock
## milliseconds in play; under --fixed-fps (tests, shots, recordings) one
## frame is exactly 1/fps, so recorded clips show the slow motion as played.
## Godot swallows its own flags, so the tools pass INF_FIXED_FPS alongside.

static var _fps := -2


static func ms() -> int:
	if _fps == -2:
		_fps = -1
		var env := OS.get_environment("INF_FIXED_FPS")
		if env != "":
			_fps = int(env)
	if _fps > 0:
		return int(Engine.get_process_frames() * 1000.0 / _fps)
	return Time.get_ticks_msec()
