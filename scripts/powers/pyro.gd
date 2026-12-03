class_name Pyro
extends SprayPower
## Power 7, fire (owner, 2026-12-02). Hold LMB: a jet of flame from your
## hand. People in it for `pyro.ignite_s` catch fire (Burning: they scream,
## run, char and spread it); cars take fire damage (Fires) and blow; the
## ground where it lands is scorched. "pyro" tuning.


func _style() -> void:
	power_id = "fire"
	section = "pyro"
	colour_a = Color(1.0, 0.85, 0.4, 0.95)
	colour_b = Color(0.9, 0.2, 0.05, 0.0)
	speed = 18.0
	spread = 9.0
	size = 0.55
	additive = true
	gravity = Vector3(0, 2.0, 0)
	sound = Synth.rain()
	sound_pitch = 0.55


func _dose_person(r: Ragdoll, seconds: float, _step: float) -> void:
	if seconds >= k("ignite_s", 0.3):
		var b := get_tree().get_first_node_in_group("burning") as Burning
		if b:
			b.ignite(r)


func _dose_car(car: RigidBody3D, step: float) -> void:
	var f := get_tree().get_first_node_in_group("fires") as Fires
	if f:
		f.hurt(car, k("car_per_s", 160.0) * step)
