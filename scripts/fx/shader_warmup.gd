class_name ShaderWarmup
extends Node3D
## Draws, for a few frames while a level opens, one of everything that
## otherwise appears for the first time mid-fight: stump caps, bone stubs,
## flesh shells, gibs, blood drops. Their shaders and pipelines compile here,
## not on the frame of the first dismemberment (a hitch otherwise).
## Tiny and at the centre of the view.

const FRAMES := 3

var camera: Camera3D
var _left := FRAMES


static func run(parent: Node, cam: Camera3D) -> ShaderWarmup:
	var w := ShaderWarmup.new()
	w.name = "ShaderWarmup"
	w.camera = cam
	cam.add_child(w)
	w.position = Vector3(0, 0, -0.5)
	w.scale = Vector3.ONE * 0.02
	w._build(parent)
	return w


func _build(room: Node) -> void:
	# A body with every gore mesh shown.
	var v: Node3D = Ragdoll.scene_for(Ragdoll.DEFAULT_VARIANT).instantiate()
	add_child(v)
	var meshes := v.find_children("*", "MeshInstance3D", true, false)
	BodyLook.apply(meshes, false, {})
	for mi: MeshInstance3D in meshes:
		mi.visible = true
	var gibs := room.get_tree().get_first_node_in_group("gibs") as Gibs
	if gibs:
		for kind: String in gibs._meshes:
			var mi := MeshInstance3D.new()
			mi.mesh = (gibs._meshes[kind] as Array)[0]
			mi.material_override = gibs._mats[kind]
			add_child(mi)
	var blood := room.get_tree().get_first_node_in_group("blood_system") as BloodSystem
	if blood:
		blood.warm(global_transform if is_inside_tree() else Transform3D.IDENTITY)


func _process(_dt: float) -> void:
	_left -= 1
	if _left <= 0:
		var blood := get_tree().get_first_node_in_group("blood_system") as BloodSystem
		if blood:
			blood.warm_done()
		queue_free()
