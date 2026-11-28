class_name Main
extends Node3D
## Root of the game. Builds the grey-box test range, the Reaper, the
## time owner (HitStop), physics LOD and the M1 bench, the perf overlay (F3), the tuning panel (F2) and a
## crosshair. The debug menu (F1) is the `Debug` autoload. Later milestones swap the
## range for the city and add the menus.

var world: Node3D
var player: Reaper
var hitstop: HitStop
var perf: PerfOverlay
var lod: PhysicsLod
var bench: Bench


func _ready() -> void:
	InputSetup.ensure()
	hitstop = HitStop.new()
	hitstop.name = "HitStop"
	add_child(hitstop)
	var blood := BloodSystem.new()
	blood.name = "BloodSystem"
	add_child(blood)
	var mist := BloodMist.new()
	mist.name = "BloodMist"
	add_child(mist)
	var gibs := Gibs.new()
	gibs.name = "Gibs"
	add_child(gibs)
	lod = PhysicsLod.new()
	lod.name = "PhysicsLod"
	add_child(lod)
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
	bench = Bench.new()
	bench.name = "Bench"
	add_child(bench)
	var tuning := TuningPanel.new()
	tuning.name = "TuningPanel"
	add_child(tuning)
	add_child(_crosshair())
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
