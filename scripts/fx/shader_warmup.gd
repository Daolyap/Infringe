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
	# The same gore materials on a static (unskinned) mesh: baked corpses use
	# that vertex format, a different pipeline.
	for mi: MeshInstance3D in meshes:
		if mi.mesh and mi.mesh.get_surface_count() > 0:
			var st := MeshInstance3D.new()
			st.mesh = mi.mesh
			st.material_override = mi.material_override
			add_child(st)
			break
	var guts := room.get_tree().get_first_node_in_group("viscera") as Viscera
	if guts:
		var link := MeshInstance3D.new()
		link.mesh = guts.get("_mesh")
		link.material_override = guts.get("_mat")
		add_child(link)
	var tr := room.get_tree().get_first_node_in_group("tracers") as Tracers
	if tr:
		tr.shot(global_position, global_position + Vector3(0.0, 0.0, -0.05))
	# Particle effects: tiny private copies of their emitters (a real puff
	# showed as red clouds in the sky at boot).
	var mist := room.get_tree().get_first_node_in_group("blood_mist")
	if mist and not (mist.get("_emitters") as Array).is_empty():
		_copy_emitter((mist.get("_emitters") as Array)[0])
	var dust := room.get_tree().get_first_node_in_group("dust") as Dust
	if dust and not dust._emitters.is_empty():
		_copy_emitter(dust._emitters[0])
	var vx := room.get_tree().get_first_node_in_group("voxels") as Voxels
	if vx and not vx._emitters.is_empty():
		_copy_emitter(vx._emitters[0])
	var grade := room.get_tree().get_first_node_in_group("desensitisation") as Desensitisation
	if grade:
		grade.warm(FRAMES + 2)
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


func _copy_emitter(src: GPUParticles3D) -> void:
	var e := GPUParticles3D.new()
	e.process_material = src.process_material
	e.draw_pass_1 = src.draw_pass_1
	e.amount = 1
	e.lifetime = 0.2
	e.local_coords = true
	add_child(e)
	e.emitting = true


func _process(_dt: float) -> void:
	_left -= 1
	if _left <= 0:
		var blood := get_tree().get_first_node_in_group("blood_system") as BloodSystem
		if blood:
			blood.warm_done()
		queue_free()
