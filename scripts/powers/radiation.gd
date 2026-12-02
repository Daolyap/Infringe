class_name Radiation
extends SprayPower
## Power 9, radiation (owner, 2026-12-02). Hold LMB: a shimmering green
## wash. It doesn't look like much: the dose (Afflictions "rad") does the
## work afterwards: sickly skin, radiation burns, retching, staggering, and
## past `rad.lethal` it keeps eating them after you stop. Cars' engines die
## (they stop). A Geiger crackle while you pour it on. "rad" tuning.


func _style() -> void:
	power_id = "radiation"
	section = "rad"
	colour_a = Color(0.6, 1.0, 0.35, 0.28)
	colour_b = Color(0.3, 0.9, 0.2, 0.0)
	speed = 22.0
	spread = 16.0
	size = 0.7
	additive = true
	gravity = Vector3.ZERO
	sound = Synth.rain()
	sound_pitch = 3.2


func _dose_person(r: Ragdoll, _seconds: float, step: float) -> void:
	var a := get_tree().get_first_node_in_group("afflictions") as Afflictions
	if a:
		a.add(r, "rad", k("per_s", 0.9) * step)


func _dose_car(car: RigidBody3D, _step: float) -> void:
	# Electronics fried: a traffic car stops dead (Traffic reads this meta).
	car.set_meta("dead_engine", true)
