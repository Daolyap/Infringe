class_name Crowd
extends Node
## Spreads violence to the civilians who would notice it (A3). Listens to
## every body (deaths, cuts, bursts) and to the Reaper's punches; each
## civilian within the event's radius panics after a delay that grows with
## distance (sound and noticing). Radii and delays: data/tuning.json "crowd".

func _ready() -> void:
	add_to_group("crowd")


func register(r: Ragdoll) -> void:
	r.died.connect(func() -> void:
		if is_instance_valid(r):
			alarm(r.segment_position("torso_lower"), Tuning.number("crowd.death_m", 30.0)))
	r.severed.connect(func(_s: String, _p: Node3D) -> void:
		if is_instance_valid(r):
			alarm(r.segment_position("torso_lower"), Tuning.number("crowd.gore_m", 40.0)))
	r.burst.connect(func(_s: String, p: Vector3, _d: Vector3, _e: float) -> void:
		alarm(p, Tuning.number("crowd.gore_m", 40.0)))


func alarm(at: Vector3, radius: float) -> void:
	var per_m := Tuning.number("crowd.delay_per_m", 0.03)
	var birds := get_tree().get_first_node_in_group("birds") as Birds
	if birds:
		birds.scatter(at, maxf(radius * 1.5, 25.0))
	# Armed people (police, gangs) hear it too: it tells them where you are.
	for c: Civilian in get_tree().get_nodes_in_group("civilians") + get_tree().get_nodes_in_group("police"):
		if not is_instance_valid(c.ragdoll):
			continue
		var d := c.ragdoll.home.origin.distance_to(at)
		if d <= radius:
			c.alarm(at, d * per_m)
