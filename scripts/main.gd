class_name Main
extends Node3D
## Root of the game. M0: builds the grey-box test range, the Reaper, the
## time owner (HitStop), the perf overlay (F3), the tuning panel (F2) and a
## crosshair. The dev menu (F1 / `) is an autoload. Later milestones swap the
## range for the city and add the menus.

var world: Node3D
var player: Reaper
var hitstop: HitStop
var perf: PerfOverlay


func _ready() -> void:
	InputSetup.ensure()
	hitstop = HitStop.new()
	hitstop.name = "HitStop"
	add_child(hitstop)
	world = TestRange.new()
	world.name = "World"
	add_child(world)
	player = Reaper.new()
	player.name = "Reaper"
	add_child(player)
	player.global_transform = (world as TestRange).viewpoints["spawn"]
	perf = PerfOverlay.new()
	perf.name = "PerfOverlay"
	add_child(perf)
	perf.add_line("Player", func() -> String:
		return "speed %.1f m/s  y %.1f m  leap charge %.0f%%" % [
			Vector2(player.velocity.x, player.velocity.z).length(), player.global_position.y, player.leap_charge() * 100.0])
	var tuning := TuningPanel.new()
	tuning.name = "TuningPanel"
	add_child(tuning)
	add_child(_crosshair())
	DevMenuHook.toggle(self, "Game", "Slow motion (Z)", func() -> bool: return hitstop.held_scale < 1.0,
			func(v: bool) -> void: hitstop.hold(0.25 if v else 1.0))
	if DisplayServer.get_name() != "headless" and not OS.has_environment("INF_FIXED_FPS"):
		Input.mouse_mode = Input.MOUSE_MODE_CAPTURED


func _unhandled_input(event: InputEvent) -> void:
	if event.is_action_pressed("pause"):
		Input.mouse_mode = Input.MOUSE_MODE_VISIBLE
	elif event.is_action_pressed("slow_motion"):
		hitstop.hold(1.0 if hitstop.held_scale < 1.0 else 0.25)


func _crosshair() -> CanvasLayer:
	var layer := CanvasLayer.new()
	layer.name = "Crosshair"
	var c := Control.new()
	c.set_anchors_preset(Control.PRESET_FULL_RECT)
	c.mouse_filter = Control.MOUSE_FILTER_IGNORE
	c.draw.connect(func() -> void:
		var m := c.size * 0.5
		c.draw_circle(m, 2.5, Color(1, 1, 1, 0.85))
		c.draw_arc(m, 5.0, 0.0, TAU, 24, Color(0, 0, 0, 0.5), 1.0))
	c.resized.connect(c.queue_redraw)
	layer.add_child(c)
	return layer
