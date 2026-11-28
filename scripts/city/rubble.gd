class_name Rubble
extends Node3D
## Concrete rubble from smashed building pieces (M3): a burst of chunks sized
## by the piece's volume, handed to PhysicsLod ("debris": rests, bakes into
## MultiMesh, budgeted). Fewer pieces far from the camera.

var _meshes: Array[BoxMesh] = []
var _mat: Material
var _rng := RandomNumberGenerator.new()


func _ready() -> void:
	add_to_group("rubble")
	_rng.seed = 4242
	for i in 6:
		var bm := BoxMesh.new()
		bm.size = Vector3(0.18 + i * 0.09, 0.12 + i * 0.06, 0.22 + i * 0.08)
		_meshes.append(bm)
	var m := StandardMaterial3D.new()
	m.albedo_color = Color(0.5, 0.48, 0.45)
	m.roughness = 0.95
	_mat = m


func burst(at: Vector3, size: Vector3, push: Vector3) -> void:
	var lod := get_tree().get_first_node_in_group("physics_lod") as PhysicsLod
	var n := clampi(int(size.x * size.y * size.z * 2.0), 2, 10)
	var cam := get_viewport().get_camera_3d()
	if cam and cam.global_position.distance_to(at) > 60.0:
		n = maxi(1, n / 3)
	for i in n:
		var d := RigidBody3D.new()
		var bm := _meshes[_rng.randi() % _meshes.size()]
		d.mass = bm.size.x * bm.size.y * bm.size.z * 2400.0
		var cs := CollisionShape3D.new()
		var box := BoxShape3D.new()
		box.size = bm.size
		cs.shape = box
		d.add_child(cs)
		var mi := MeshInstance3D.new()
		mi.mesh = bm
		mi.material_override = _mat
		d.add_child(mi)
		add_child(d)
		d.global_position = at + Vector3(_rng.randf_range(-0.5, 0.5) * size.x, _rng.randf_range(-0.5, 0.5) * size.y, _rng.randf_range(-0.5, 0.5) * size.z)
		d.linear_velocity = push + Vector3(_rng.randf_range(-2, 2), _rng.randf_range(0, 3), _rng.randf_range(-2, 2))
		if lod:
			var one: Array[RigidBody3D] = [d]
			lod.track("debris", d, one, false)
