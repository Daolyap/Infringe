class_name TestCase
extends RefCounted
## Base for tests. Methods named test_* run in order, each may `await`.
## Use check()/near() for assertions and note() for measured values; the
## runner prints notes on the result line so failures show by how much.

var tree: SceneTree
var _fails: PackedStringArray = []
var _notes: PackedStringArray = []


## Called before and after each test; override as needed.
func before_each() -> void:
	pass


func after_each() -> void:
	pass


func check(cond: bool, msg: String) -> void:
	if not cond:
		_fails.append(msg)


func near(actual: float, expected: float, tol: float, what: String) -> void:
	note("%s=%.4f" % [what, actual])
	if absf(actual - expected) > tol:
		_fails.append("%s: %.4f, expected %.4f ±%.4f" % [what, actual, expected, tol])


func note(s: String) -> void:
	_notes.append(s)


## A fresh Node3D under the tree root for physics tests; freed after the test.
func world() -> Node3D:
	var w := Node3D.new()
	w.name = "TestWorld"
	tree.root.add_child(w)
	_worlds.append(w)
	return w


func ticks(n: int) -> void:
	for i in n:
		await tree.physics_frame


var _worlds: Array[Node] = []


func _cleanup() -> void:
	for w in _worlds:
		if is_instance_valid(w):
			w.queue_free()
	_worlds.clear()
