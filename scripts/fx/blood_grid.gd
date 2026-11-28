class_name BloodGrid
extends RefCounted
## A coarse CPU copy of how much blood lies on the floor (0.25 m cells), so
## rules can read it (Slick Floor slows enemies in pools; drains pull blood
## away). The painted canvas is the look; this is the gameplay.

const CELL := 0.25
var size: Vector2
var w: int
var h: int
var amount: PackedFloat32Array


func _init(p_size: Vector2) -> void:
	size = p_size
	w = int(ceil(size.x / CELL))
	h = int(ceil(size.y / CELL))
	amount.resize(w * h)


func _cell(p: Vector3) -> Vector2i:
	return Vector2i(int((p.x + size.x * 0.5) / CELL), int((p.z + size.y * 0.5) / CELL))


func add(p: Vector3, radius: float, alpha: float) -> void:
	var c := _cell(p)
	var r := int(ceil(radius / CELL))
	for y in range(c.y - r, c.y + r + 1):
		for x in range(c.x - r, c.x + r + 1):
			if x < 0 or y < 0 or x >= w or y >= h:
				continue
			var d := Vector2(x - c.x, y - c.y).length() * CELL
			if d <= radius:
				var i := y * w + x
				amount[i] = minf(1.0, amount[i] + alpha * (1.0 - d / maxf(radius, 1e-3) * 0.5))


func at(p: Vector3) -> float:
	var c := _cell(p)
	if c.x < 0 or c.y < 0 or c.x >= w or c.y >= h:
		return 0.0
	return amount[c.y * w + c.x]


func drain(p: Vector3, radius: float, k: float) -> void:
	var c := _cell(p)
	var r := int(ceil(radius / CELL))
	for y in range(c.y - r, c.y + r + 1):
		for x in range(c.x - r, c.x + r + 1):
			if x >= 0 and y >= 0 and x < w and y < h:
				var i := y * w + x
				amount[i] = maxf(0.0, amount[i] - k)


func total() -> float:
	var t := 0.0
	for a in amount:
		t += a
	return t
