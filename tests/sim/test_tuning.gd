extends TestCase
## Tuning reads data/tuning.json by dotted path and takes live overrides.


func test_reads_defaults() -> void:
	Tuning.reload()
	near(Tuning.number("player.walk_speed"), 6.0, 0.001, "walk_speed")
	check(Tuning.value("player.nope") == null, "missing path is null")
	near(Tuning.number("player.nope", 3.0), 3.0, 0.0, "fallback")


func test_override_then_reload() -> void:
	Tuning.set_value("player.walk_speed", 9.0)
	near(Tuning.number("player.walk_speed"), 9.0, 0.001, "overridden")
	Tuning.reload()
	near(Tuning.number("player.walk_speed"), 6.0, 0.001, "restored")
