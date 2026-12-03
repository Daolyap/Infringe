extends TestCase
## The main scene boots with its parts (M0).


func test_main_scene_boots() -> void:
	var main: Node = load("res://scenes/main.tscn").instantiate()
	world().add_child(main)
	await ticks(5)
	check(main.get_node_or_null("World") is TestRange, "test range")
	check(main.get_node_or_null("Reaper") is Reaper, "player")
	check(main.get_node_or_null("HitStop") is HitStop, "hitstop")
	check(main.get_node_or_null("PerfOverlay") is PerfOverlay, "perf overlay")
	check(main.get_node_or_null("TuningPanel") is TuningPanel, "tuning panel")
	var r := main.get_node("Reaper") as Reaper
	check(r.global_position.y > -1.0, "player is above the ground")
	main.queue_free()
	await ticks(1)
