extends TestCase
## Settings apply where they act (tuning numbers, buses) and never touch a
## real file in tests.


func test_settings_apply() -> void:
	Tuning.reload()
	Settings.enabled = false
	Settings.load_all()
	var base := Tuning.number("player.mouse_sensitivity")
	Settings.set_value("sensitivity", 2.0)
	near(Tuning.number("player.mouse_sensitivity"), base * 2.0, 1e-6, "sensitivity doubles")
	Settings.set_value("fov", 100.0)
	near(Tuning.number("player.fov"), 100.0, 0.01, "field of view")
	Settings.set_value("master", 0.5)
	near(AudioServer.get_bus_volume_db(0), linear_to_db(0.5), 0.01, "master volume")
	Settings.load_all()
	Settings.apply()
	near(AudioServer.get_bus_volume_db(0), 0.0, 0.01, "defaults back")
	Tuning.reload()
