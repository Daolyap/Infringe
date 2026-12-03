class_name MeshBatcher
extends Node3D
## Draws many copies of the same mesh + material as one MultiMesh (PLAN D6).
## Baked corpses, debris and rubble end up here: thousands of resting pieces
## for a handful of draw calls and no nodes. Instances are added and removed
## by id; removal swaps with the last instance, so it is O(1).

class Batch:
	var mmi: MultiMeshInstance3D
	var ids: Array[int] = []  # instance index -> id

var _batches: Dictionary = {}   # key -> Batch
var _where: Dictionary = {}     # id -> [key, index]
var _next_id := 1


## Adds one instance; returns its id (for remove()).
func add(mesh: Mesh, material: Material, xform: Transform3D, cast_shadows := true) -> int:
	var key := "%d/%d/%d" % [mesh.get_rid().get_id(), material.get_rid().get_id() if material else 0, int(cast_shadows)]
	var b: Batch = _batches.get(key)
	if b == null:
		b = Batch.new()
		b.mmi = MultiMeshInstance3D.new()
		b.mmi.name = "Batch%d" % _batches.size()
		var mm := MultiMesh.new()
		mm.transform_format = MultiMesh.TRANSFORM_3D
		mm.mesh = mesh
		mm.instance_count = 64
		mm.visible_instance_count = 0
		b.mmi.multimesh = mm
		b.mmi.material_override = material
		b.mmi.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_ON if cast_shadows else GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
		add_child(b.mmi)
		_batches[key] = b
	var mm := b.mmi.multimesh
	var i := b.ids.size()
	if i >= mm.instance_count:
		_grow(mm, mm.instance_count * 2)
	mm.set_instance_transform(i, xform)
	mm.visible_instance_count = i + 1
	var id := _next_id
	_next_id += 1
	b.ids.append(id)
	_where[id] = [key, i]
	return id


func remove(id: int) -> void:
	if not _where.has(id):
		return
	var key: String = _where[id][0]
	var i: int = _where[id][1]
	var b: Batch = _batches[key]
	var mm := b.mmi.multimesh
	var last := b.ids.size() - 1
	if i != last:
		mm.set_instance_transform(i, mm.get_instance_transform(last))
		var moved := b.ids[last]
		b.ids[i] = moved
		_where[moved] = [key, i]
	b.ids.pop_back()
	mm.visible_instance_count = b.ids.size()
	_where.erase(id)


func count() -> int:
	return _where.size()


func batch_count() -> int:
	return _batches.size()


func clear() -> void:
	for k: String in _batches:
		(_batches[k] as Batch).mmi.queue_free()
	_batches.clear()
	_where.clear()


## MultiMesh loses its transforms when instance_count changes: copy them over.
func _grow(mm: MultiMesh, n: int) -> void:
	var keep := mm.visible_instance_count
	var xs: Array[Transform3D] = []
	for i in keep:
		xs.append(mm.get_instance_transform(i))
	mm.instance_count = n
	for i in keep:
		mm.set_instance_transform(i, xs[i])
	mm.visible_instance_count = keep
