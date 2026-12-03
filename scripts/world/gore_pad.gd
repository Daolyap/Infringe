class_name GorePad
extends Node3D
## A 30 x 30 m slab on the test range whose floor keeps blood (a
## BloodCanvas): where bodies are spawned and torn apart for M2 checks.
## Placeholder: room-style canvases don't scale to the endless city; city
## blood becomes decals or a moving canvas window in M3.

const SIZE := 30.0

var canvas: BloodCanvas
var people: Array[Ragdoll] = []
const LIMBS := ["forearm_l", "forearm_r", "upperarm_l", "upperarm_r", "shin_l", "shin_r", "thigh_l", "thigh_r", "head"]


func _ready() -> void:
	var body := StaticBody3D.new()
	body.name = "Slab"
	body.position = Vector3(0, 0.05, 0)
	add_child(body)
	var cs := CollisionShape3D.new()
	var box := BoxShape3D.new()
	box.size = Vector3(SIZE, 0.1, SIZE)
	cs.shape = box
	body.add_child(cs)
	canvas = BloodCanvas.new()
	canvas.name = "BloodCanvas"
	add_child(canvas)
	var corner := global_position + Vector3(-SIZE * 0.5, 0.1, -SIZE * 0.5)
	canvas.setup(corner, Vector3.RIGHT, Vector3.BACK, Vector2(SIZE, SIZE), 64.0)
	var mi := MeshInstance3D.new()
	var bm := BoxMesh.new()
	bm.size = box.size
	mi.mesh = bm
	var m := ShaderMaterial.new()
	m.shader = preload("res://shaders/blood_surface.gdshader")
	m.set_shader_parameter("base_color", Color(0.36, 0.35, 0.33))
	m.set_shader_parameter("base_roughness", 0.8)
	canvas.bind(m)
	mi.material_override = m
	body.add_child(mi)
	_wall("WallNorth", Vector3(0, 2.0, -SIZE * 0.5 - 0.15), Vector3(SIZE, 4.0, 0.3),
			global_position + Vector3(-SIZE * 0.5, 4.0, -SIZE * 0.5), Vector3.RIGHT, Vector3.DOWN)
	_wall("WallWest", Vector3(-SIZE * 0.5 - 0.15, 2.0, 0), Vector3(0.3, 4.0, SIZE),
			global_position + Vector3(-SIZE * 0.5, 4.0, -SIZE * 0.5), Vector3.BACK, Vector3.DOWN)
	DebugHook.button(self, "Gore pad", "Spawn a person in front of me", func() -> String:
		var p := get_tree().get_first_node_in_group("player") as Node3D
		var at := global_position + Vector3(0, 0.1, 0)
		if p:
			at = p.global_position - p.global_basis.z * 3.0
		spawn_person(Transform3D(Basis(Vector3.UP, (p.rotation.y if p else 0.0)), at))
		return "Spawned (gore pad floor keeps blood)")
	DebugHook.button(self, "Gore pad", "Spawn a crowd around me (12)", func() -> String:
		var p := get_tree().get_first_node_in_group("player") as Node3D
		var c := p.global_position if p else global_position
		for i in 12:
			var a := TAU * i / 12.0 + FxRng.randf_range(-0.2, 0.2)
			var d := FxRng.randf_range(3.0, 7.0)
			var at := c + Vector3(cos(a), 0, sin(a)) * d
			at.y = global_position.y + 0.1
			spawn_person(Transform3D(Basis(Vector3.UP, atan2(c.x - at.x, c.z - at.z) + PI), at))
		return "12 people around you: LMB punch (hold to wind up), RMB grab/throw, slam from a leap")
	DebugHook.button(self, "Gore pad", "Clear everyone", func() -> String:
		people.clear()
		var bench := get_tree().get_first_node_in_group("bench") as Bench
		if bench:
			bench.clear()
		return "Cleared: people, corpses, gibs, guts, blood in flight (blood on surfaces stays)")
	DebugHook.button(self, "Gore pad", "Tear a limb off the nearest", func() -> String:
		return tear_random_limb())
	DebugHook.button(self, "Gore pad", "Burst the nearest (head, chest or limb)", func() -> String:
		return burst_nearest())


## A 4 m wall along one side of the pad whose face keeps blood: spatter,
## and runs down it.
func _wall(n: String, centre: Vector3, size: Vector3, corner: Vector3, u: Vector3, v: Vector3) -> void:
	var body := StaticBody3D.new()
	body.name = n
	body.position = centre
	add_child(body)
	var cs := CollisionShape3D.new()
	var box := BoxShape3D.new()
	box.size = size
	cs.shape = box
	body.add_child(cs)
	var c := BloodCanvas.new()
	c.name = n + "Blood"
	add_child(c)
	var along := size.x if size.x > size.z else size.z
	# The canvas sits on the wall's inner face (towards the pad).
	var face := corner + (Vector3(0, 0, 0.0))
	c.setup(face, u, v, Vector2(along, size.y), 48.0)
	var mi := MeshInstance3D.new()
	var bm := BoxMesh.new()
	bm.size = size
	mi.mesh = bm
	var m := ShaderMaterial.new()
	m.shader = preload("res://shaders/blood_surface.gdshader")
	m.set_shader_parameter("base_color", Color(0.5, 0.48, 0.45))
	m.set_shader_parameter("base_roughness", 0.85)
	c.bind(m)
	mi.material_override = m
	body.add_child(mi)


func spawn_person(xf: Transform3D) -> Ragdoll:
	var r := Civilian.spawn(self, Ragdoll.random_civilian(), xf).ragdoll
	people.append(r)
	return r


func _nearest() -> Ragdoll:
	var p := get_tree().get_first_node_in_group("player") as Node3D
	var best: Ragdoll
	var d := INF
	for r in people:
		if is_instance_valid(r) and p:
			var dd := r.segment_position("torso_lower").distance_to(p.global_position)
			if dd < d:
				d = dd
				best = r
	return best


## An overwhelming blow (well past the burst threshold) to one part.
func burst_nearest() -> String:
	var r := _nearest()
	if r == null:
		return "Nobody to hit"
	var parts := ["head", "torso_upper", "upperarm_l", "thigh_r", "forearm_r", "shin_l"]
	var seg: String = parts[int(FxRng.randf_range(0, parts.size() - 0.01))]
	if r.damage.destroyed.has(seg):
		return "Already gone: %s" % seg
	var p := get_tree().get_first_node_in_group("player") as Node3D
	var dir := (r.segment_position(seg) - p.global_position).normalized() if p else Vector3.FORWARD
	r.take_hit(seg, r.damage.burst_threshold(seg) * 2.5, true, r.segment_position(seg), dir, dir * 300.0)
	return "Burst %s" % seg


## A superhuman blow to one limb of the nearest living or dead person.
func tear_random_limb() -> String:
	var p := get_tree().get_first_node_in_group("player") as Node3D
	var best: Ragdoll
	var d := INF
	for r in people:
		if is_instance_valid(r) and p and r.segment_position("torso_upper").distance_to(p.global_position) < d:
			d = r.segment_position("torso_upper").distance_to(p.global_position)
			best = r
	if best == null:
		return "Nobody to hit"
	var seg: String = LIMBS[FxRng.randf_range(0, LIMBS.size() - 0.01)]
	if best.damage.severed.has(seg):
		return "Already gone: %s" % seg
	best.wake()
	var dir := (best.segment_position(seg) - p.global_position).normalized()
	best.take_hit(seg, 5000.0, true, best.segment_position(seg), dir, dir * 250.0)
	return "Hit %s" % seg
