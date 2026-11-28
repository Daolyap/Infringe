class_name ShotScenarios
extends RefCounted
## Named scenes for tools/shot and tools/record. build() sets the scene up
## under `root` and returns a timeline Callable(t_seconds) called every frame
## (t = -1 while warping), or an invalid Callable for a still.

const NAMES := ["range", "towers", "tower_top", "leap", "perf"]


static func names() -> PackedStringArray:
	return PackedStringArray(NAMES)


static func build(scenario: String, root: Node) -> Callable:
	var main: Main = load("res://scenes/main.tscn").instantiate()
	root.add_child(main)
	var r := main.player
	var it := {"move": Vector2.ZERO, "look": Vector2.ZERO, "jump": false, "sprint": false, "crouch": false}
	r.intent_source = func() -> Dictionary: return it
	var vps: Dictionary = (main.world as TestRange).viewpoints
	match scenario:
		"range":
			r.global_transform = vps["spawn"]
			r.head.rotation.x = deg_to_rad(-6.0)
		"towers":
			r.global_transform = vps["towers"]
			r.head.rotation.x = deg_to_rad(8.0)
		"tower_top":
			r.global_transform = vps["tower_80m_top"]
			r.head.rotation.x = deg_to_rad(-25.0)
		"perf":
			r.global_transform = vps["spawn"]
			main.perf.visible = true
		"leap":
			r.global_transform = vps["spawn"]
			r.head.rotation.x = deg_to_rad(20.0)
			return func(t: float) -> void:
				it["crouch"] = t >= 0.0 and t < 0.9
				it["jump"] = t >= 0.88 and t < 0.92
				it["look"] = Vector2.ZERO if t < 1.2 else Vector2(0, -0.012)
	return Callable()
