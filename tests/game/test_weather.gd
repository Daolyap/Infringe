extends TestCase
## Rain: eases in, wets the streets (the shader global), thins the crowd,
## and dries off when it stops; none aboard the ship.


func test_rain_wets_and_dries() -> void:
	Tuning.reload()
	Profile.enabled = false
	OS.set_environment("INF_RANGE", "1")
	var main: Main = load("res://scenes/main.tscn").instantiate()
	world().add_child(main)
	await ticks(3)
	Tuning.set_value("weather.ease_s", 0.5)
	var w := main.get_node("Weather") as Weather
	w.set_raining(true)
	await ticks(60)
	check(Weather.wet > 0.9, "wet after it rains (%.2f)" % Weather.wet)
	check(Weather.people_k() < 0.8, "fewer people out (%.2f)" % Weather.people_k())
	main.voyage.board(true)
	await ticks(60)
	check(Weather.wet < 0.1, "no rain aboard the ship")
	main.voyage.descend("", 3, true)
	w.set_raining(false)
	await ticks(60)
	check(Weather.wet < 0.1, "dries when it stops")
	Tuning.reload()
