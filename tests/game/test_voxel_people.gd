extends TestCase
## Voxel people (VoxelFlesh, owner 2026-12-03): every segment draws as a
## block mesh on its body; wounds carve cells and expose the layers under
## the skin; a burst throws the segment out as chunks of blocks; carving
## survives capture/restore; a corpse bakes to one mesh.


func before_each() -> void:
	Tuning.set_value("body.voxel", 1)


func after_each() -> void:
	Tuning.reload()


func _world() -> Node3D:
	var w := world()
	var f := StaticBody3D.new()
	var cs := CollisionShape3D.new()
	var box := BoxShape3D.new()
	box.size = Vector3(40, 0.2, 40)
	cs.shape = box
	f.add_child(cs)
	f.position = Vector3(0, -0.1, 0)
	w.add_child(f)
	return w


func _solid(fl: VoxelFlesh, seg: String) -> int:
	var cl: PackedByteArray = fl.cells[seg] if fl.cells.has(seg) else fl.d["segs"][seg]["cls"]
	var n := 0
	for b in cl:
		if b != VoxelFlesh.EMPTY:
			n += 1
	return n


func test_every_variant_has_layered_voxel_data() -> void:
	for v: String in Ragdoll.CIVILIANS + ["rival_paragon", "rival_carrion"]:
		var dd := VoxelFlesh.data_for(v)
		check(dd.has("segs") and (dd["segs"] as Dictionary).size() == 15, "%s: 15 segments" % v)
		var head: Dictionary = dd["segs"]["head"]
		var kinds := {}
		for b in (head["cls"] as PackedByteArray):
			kinds[b] = true
		check(kinds.has(VoxelFlesh.BONE) and kinds.has(VoxelFlesh.ORGAN), "%s: a skull and a brain inside the head" % v)
		check(kinds.has(VoxelFlesh.SKIN) or kinds.has(VoxelFlesh.HAIR), "%s: a face or hair outside" % v)
		var arm: Dictionary = dd["segs"]["forearm_l"]
		check((arm["cls"] as PackedByteArray).has(VoxelFlesh.BONE), "%s: bone in the forearm" % v)


func test_a_voxel_body_draws_as_blocks() -> void:
	var r := Ragdoll.spawn(_world(), Ragdoll.CIVILIANS[0], Transform3D.IDENTITY)
	await ticks(2)
	check(r.flesh != null, "voxel people on")
	check(r.flesh.mis.size() == 15, "a block mesh per segment (%d)" % r.flesh.mis.size())
	var shown := 0
	for v in r.visuals:
		if (v["node"] as Node3D).visible:
			shown += 1
	check(shown == 0, "the skinned body is hidden")
	var mi: MeshInstance3D = r.flesh.mis["torso_upper"]
	check(mi.get_parent() == r.bodies["torso_upper"], "the mesh rides its segment body")
	check(mi.mesh.get_surface_count() == 1 and mi.mesh.get_faces().size() > 300, "it has faces")
	var other := Ragdoll.spawn(_world(), Ragdoll.CIVILIANS[0], Transform3D(Basis(), Vector3(2, 0, 0)))
	await ticks(1)
	check((other.flesh.mis["torso_upper"] as MeshInstance3D).mesh == mi.mesh, "intact segments of a variant share one mesh")


func test_a_wound_carves_and_shows_the_inside() -> void:
	var r := Ragdoll.spawn(_world(), Ragdoll.CIVILIANS[1], Transform3D.IDENTITY)
	await ticks(2)
	var before := _solid(r.flesh, "torso_upper")
	var shared: Mesh = (r.flesh.mis["torso_upper"] as MeshInstance3D).mesh
	var at := r.segment_position("torso_upper") + Vector3(0, 0, 0.14)
	r.add_wound("torso_upper", at, Vector3.FORWARD, 0.08, Ragdoll.BLUNT)
	await ticks(3)
	var after := _solid(r.flesh, "torso_upper")
	check(after < before, "cells carved (%d -> %d)" % [before, after])
	var mesh: Mesh = (r.flesh.mis["torso_upper"] as MeshInstance3D).mesh
	check(mesh != shared, "its own mesh now (the shared one untouched)")
	var uvs: PackedVector2Array = mesh.surface_get_arrays(0)[Mesh.ARRAY_TEX_UV]
	var inner := 0
	for u in uvs:
		if int(u.x) >= VoxelFlesh.FLESH:
			inner += 1
	check(inner > 0, "flesh, fat, bone or organ showing in the hole (%d verts)" % inner)


func test_a_burst_throws_blocks_and_carving_survives_a_restore() -> void:
	var w := _world()
	var r := Ragdoll.spawn(w, Ragdoll.CIVILIANS[2], Transform3D.IDENTITY)
	await ticks(2)
	var blocks0 := tree.get_nodes_in_group("blocks").size()
	r.take_hit("head", 9000.0, true, r.segment_position("head"), Vector3.FORWARD, Vector3.FORWARD * 30.0)
	await ticks(2)
	check(r.damage.destroyed.has("head"), "the head burst")
	check(not (r.flesh.mis["head"] as Node3D).visible, "its blocks are gone from the body")
	check(tree.get_nodes_in_group("blocks").size() > blocks0, "chunks of blocks flew")
	r.add_wound("thigh_l", r.segment_position("thigh_l") + Vector3(0.08, 0, 0), Vector3.LEFT, 0.07, Ragdoll.BLUNT)
	await ticks(2)
	var carved := _solid(r.flesh, "thigh_l")
	for i in 240:
		await ticks(1)
		if r.frozen:
			break
	var state := r.capture()
	var r2 := Ragdoll.restore(w, state)
	await ticks(2)
	check(r2.flesh != null and _solid(r2.flesh, "thigh_l") == carved, "the carved thigh came back carved")
	check(not (r2.flesh.mis["head"] as Node3D).visible, "and still headless")
	var mi := CorpseKeeper.posed_mesh(r2, Transform3D.IDENTITY)
	check(mi != null and mi.mesh.get_faces().size() > 1000, "bakes to one mesh")
	if mi:
		mi.free()
