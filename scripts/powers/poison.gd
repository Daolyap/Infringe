class_name Poison
extends SprayPower
## Power 10, poison gas (owner, 2026-12-02). Hold LMB: a jet of yellow-green
## gas. It doses what it touches (Afflictions "poison": choking, coughing,
## collapse, blue lips) and leaves clouds where it lands that keep dosing
## anyone who walks through for `poison.cloud_s`. "poison" tuning.

var _cloud_t := 0.0


func _style() -> void:
	power_id = "poison"
	section = "poison"
	colour_a = Color(0.7, 0.85, 0.25, 0.45)
	colour_b = Color(0.45, 0.6, 0.15, 0.0)
	speed = 11.0
	spread = 18.0
	size = 1.0
	additive = false
	gravity = Vector3(0, -0.4, 0)
	sound = Synth.rain()
	sound_pitch = 0.8


func _dose_person(r: Ragdoll, _seconds: float, step: float) -> void:
	var a := get_tree().get_first_node_in_group("afflictions") as Afflictions
	if a:
		a.add(r, "poison", k("per_s", 0.8) * step)


func _spray(dt: float) -> void:
	super._spray(dt)
	# Leave a cloud where the jet lands (every half second).
	_cloud_t -= dt
	if _cloud_t > 0.0:
		return
	_cloud_t = 0.5
	var cam := reaper.camera
	var dir := -cam.global_basis.z
	var reach := k("reach", 10.0)
	var q := PhysicsRayQueryParameters3D.create(cam.global_position, cam.global_position + dir * reach, 1)
	q.exclude = [reaper.get_rid()]
	var hit := get_world_3d().direct_space_state.intersect_ray(q)
	var at: Vector3 = hit["position"] if not hit.is_empty() else cam.global_position + dir * reach
	var a := get_tree().get_first_node_in_group("afflictions") as Afflictions
	if a:
		a.gas(at + Vector3.UP * 0.8, k("cloud_r", 2.6))
