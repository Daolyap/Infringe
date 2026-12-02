class_name Heat
extends RefCounted
## How hard the authorities want you (PLAN D18): 0..5 stars. Mayhem adds
## heat; it cools only after a quiet spell (`heat.cool_after_s`) and then
## slowly, so a rampage keeps the response coming. Each whole star is a
## response level (1 = police; later SWAT, military, anti-supe forces).
## Numbers: data/tuning.json "heat".

signal stars_changed(stars: int)

const MAX := 5.0

var value := 0.0
var _quiet := 0.0
var _stars := 0


static func k(name: String, fallback: float) -> float:
	return Tuning.number("heat." + name, fallback)


static func points(act: String) -> float:
	match act:
		"innocent_kill": return k("innocent_kill", 0.35)
		"innocent_hurt": return k("innocent_hurt", 0.06)
		"police_kill": return k("police_kill", 0.7)
		"police_hurt": return k("police_hurt", 0.15)
		"guilty_kill": return k("guilty_kill", 0.1)
		"property": return k("property", 0.08)
		"collapse": return k("collapse", 1.0)
		"abduct": return k("abduct", 0.3)
		"vehicle_kill": return k("vehicle_kill", 0.5)
	return 0.0


func act(what: String, times := 1.0) -> void:
	add(points(what) * times)


func add(p: float) -> void:
	if p <= 0.0:
		return
	value = minf(MAX, value + p)
	_quiet = 0.0
	_update()


func tick(dt: float) -> void:
	_quiet += dt
	if _quiet > k("cool_after_s", 20.0) and value > 0.0:
		value = maxf(0.0, value - k("cool_per_s", 0.06) * dt)
		_update()


## Keep it from cooling (police can see you).
func hold() -> void:
	_quiet = 0.0


func stars() -> int:
	return _stars


## 0..1 toward the next star (for a HUD that shows it filling).
func partial() -> float:
	return value - floorf(value) if value < MAX else 1.0


## True while it is cooling down (the HUD flashes the stars).
func cooling() -> bool:
	return value > 0.0 and _quiet > k("cool_after_s", 20.0)


func clear() -> void:
	value = 0.0
	_quiet = 0.0
	_update()


func _update() -> void:
	var s := clampi(int(floorf(value + 1e-6)), 0, 5)
	if s != _stars:
		_stars = s
		stars_changed.emit(s)
