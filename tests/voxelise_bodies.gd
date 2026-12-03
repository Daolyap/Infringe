extends SceneTree
## tools/voxel_bodies: writes assets/bodies/<v>/<v>.vox for every body
## variant (VoxelFlesh.generate at `body.voxel_m`). Re-run after changing a
## body, the voxel size or VoxelFlesh.VERSION.

func _init() -> void:
	var only := OS.get_environment("ONLY")
	var m := Tuning.number("body.voxel_m", 0.025)
	var dir := DirAccess.open("res://assets/bodies")
	var names := dir.get_directories()
	for v in names:
		if only != "" and not (v in only.split(",")):
			continue
		if not FileAccess.file_exists("res://assets/bodies/%s/%s.body.json" % [v, v]):
			continue
		var t0 := Time.get_ticks_msec()
		var path := VoxelFlesh.save(v, m)
		var dd: Dictionary = VoxelFlesh.data_for(v)
		var total := 0
		for seg: String in dd["segs"]:
			var cl: PackedByteArray = dd["segs"][seg]["cls"]
			for b in cl:
				if b != VoxelFlesh.EMPTY:
					total += 1
		print("voxel_bodies: %s -> %s (%d cells, %d ms)" % [v, path, total, Time.get_ticks_msec() - t0])
	quit()
