class_name Morality
extends RefCounted
## Corruption (PLAN D18): -100 Saviour .. +100 Destroyer, starting at 0.
## There is no morality menu: acts move it. Killing innocents corrupts;
## stopping the guilty and saving people redeems, but redemption costs more
## the further you have gone (brief 7.2), and corruption itself only fades
## slowly.
##
## Desensitisation is one value derived from corruption (`desensitised()`,
## 0..1). Presentation reads `innocent_feel()`: -1 = an innocent's death feels
## wrong (muffled, drained, shaky), +1 = it feels rewarding (crunch, warmth).
## Numbers: data/tuning.json "morality".

signal changed(value: float, delta: float, act: String)

const ACTS := ["innocent_kill", "innocent_hurt", "mutilate", "police_kill", "guilty_kill", "save"]

var value := 0.0
## Per act: how many times it happened (for the scenario summary).
var counts: Dictionary = {}


static func k(name: String, fallback: float) -> float:
	return Tuning.number("morality." + name, fallback)


## The base corruption change of an act, before redemption cost.
static func base_delta(act: String) -> float:
	match act:
		"innocent_kill": return k("innocent_kill", 4.0)
		"innocent_hurt": return k("innocent_hurt", 0.5)
		"mutilate": return k("mutilate", 0.4)
		"police_kill": return k("police_kill", 2.0)
		"guilty_kill": return k("guilty_kill", -1.5)
		"save": return k("save", -2.5)
		"abduct": return k("abduct", 3.0)
	return 0.0


## Something happened that the meter cares about. Returns the applied change.
func act(what: String, times := 1.0) -> float:
	counts[what] = int(counts.get(what, 0)) + int(maxf(times, 1.0))
	return shift(base_delta(what) * times, what)


## Move the meter by `d`, paying the redemption cost on the way back to 0.
func shift(d: float, why := "") -> float:
	if d == 0.0:
		return 0.0
	if signf(d) != signf(value) and value != 0.0:
		d *= redemption_factor()
	var before := value
	value = clampf(value + d, -100.0, 100.0)
	var applied := value - before
	if applied != 0.0:
		changed.emit(value, applied, why)
	return applied


## 1 at the centre, falling as |corruption| grows: a corrupt Reaper has to do
## far more good to move the needle back (and vice versa).
func redemption_factor() -> float:
	return 1.0 / (1.0 + absf(value) / maxf(k("redemption_k", 30.0), 1.0))


## Slow drift back toward 0, itself slowed by the redemption cost.
func tick(dt: float) -> void:
	if value == 0.0:
		return
	var step := k("decay_per_min", 1.0) / 60.0 * dt * redemption_factor()
	value = move_toward(value, 0.0, step)


## 0 = every death lands; 1 = fully desensitised.
func desensitised() -> float:
	return smoothstep(k("desens_start", 10.0), k("desens_full", 70.0), value)


## How an innocent's death feels: -1 wrong .. +1 rewarding.
func innocent_feel() -> float:
	return lerpf(-1.0, 1.0, desensitised())


func stage() -> String:
	if value <= -60.0:
		return "Saviour"
	if value <= -20.0:
		return "Guardian"
	if value < 20.0:
		return "Unaligned"
	if value < 60.0:
		return "Ruthless"
	return "Destroyer"


func to_dict() -> Dictionary:
	return {"value": value, "counts": counts.duplicate()}


func from_dict(d: Dictionary) -> void:
	value = clampf(float(d.get("value", 0.0)), -100.0, 100.0)
	counts = (d.get("counts", {}) as Dictionary).duplicate()
