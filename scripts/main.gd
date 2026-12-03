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
var city: City
var conscience: Conscience
var hud: Hud
var scenario: Scenario
var pause_menu: PauseMenu
var voyage: Voyage


func _ready() -> void:
	if "perf" in OS.get_cmdline_user_args():
		Profile.enabled = false  # the timed run's massacre must not touch the owner's save
	InputSetup.ensure()
	add_to_group("main")
	get_tree().auto_accept_quit = false  # closing the window goes through quit_cleanly
	Settings.enabled = Profile.enabled and not OS.has_environment("INF_FIXED_FPS")
	Settings.load_all()
	hitstop = HitStop.new()
	hitstop.name = "HitStop"
	add_child(hitstop)
	var sfx := Sfx.new()
	sfx.name = "Sfx"
	add_child(sfx)
	var dust := Dust.new()
	dust.name = "Dust"
	add_child(dust)
	var voxels := Voxels.new()
	voxels.name = "Voxels"
	add_child(voxels)
	var street := StreetDamage.new()
	street.name = "StreetDamage"
	add_child(street)
	var sonic := SonicBoom.new()
	sonic.name = "SonicBoom"
	add_child(sonic)
	var voices := Voices.new()
	voices.name = "Voices"
	add_child(voices)
	var blood := BloodSystem.new()
	blood.name = "BloodSystem"
	add_child(blood)
	var mist := BloodMist.new()
	mist.name = "BloodMist"
	add_child(mist)
	var screen_blood := ScreenBlood.new()
	screen_blood.name = "ScreenBlood"
	add_child(screen_blood)
	conscience = Conscience.new()
	conscience.name = "Conscience"
	add_child(conscience)
	var desens := Desensitisation.new()
	desens.name = "Desensitisation"
	add_child(desens)
	var tracers := Tracers.new()
	tracers.name = "Tracers"
	add_child(tracers)
	var dispatch := Dispatch.new()
	dispatch.name = "Dispatch"
	add_child(dispatch)
	var crowd := Crowd.new()
	crowd.name = "Crowd"
	add_child(crowd)
	var corpses := CorpseKeeper.new()
	corpses.name = "CorpseKeeper"
	add_child(corpses)
	var guts := Viscera.new()
	guts.name = "Viscera"
	add_child(guts)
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
	city = City.new()
	city.name = "City"
	add_child(city)
	# You start in the city (M3); the test range is a teleport away (F1 > World).
	# Where you wake: aboard the ship (the game, PLAN D25), in the city
	# (INF_START=city: city shots) or in the range (INF_RANGE, tests, bench).
	var start_in_range := OS.get_environment("INF_RANGE") != "" or "range" in OS.get_cmdline_user_args() or "bench" in OS.get_cmdline_user_args()
	var start := OS.get_environment("INF_START")
	if start == "":
		start = "range" if start_in_range else ("city" if "city" in OS.get_cmdline_user_args() or "perf" in OS.get_cmdline_user_args() else "ship")
	player.global_transform = (world as TestRange).viewpoints["spawn"] if start == "range" else Transform3D(Basis(), City.START)
	if start == "city":
		city.build_all_now()  # ground under your feet on the first frame
	elif start == "ship":
		city.streaming = false
	var look := Stylise.new()
	look.name = "Stylise"
	player.camera.add_child(look)
	perf = PerfOverlay.new()
	perf.name = "PerfOverlay"
	add_child(perf)
	perf.add_line("Player", func() -> String:
		return "speed %.1f m/s  y %.1f m  leap charge %.0f%%" % [
			Vector2(player.velocity.x, player.velocity.z).length(), player.global_position.y, player.leap_charge() * 100.0])
	bench = Bench.new()
	bench.name = "Bench"
	add_child(bench)
	if "perf" in OS.get_cmdline_user_args():
		var pr := PerfRun.new()  # `-- perf`: the owner's timed run (scripts/dev/perf_run.gd)
		pr.name = "PerfRun"
		pr.main = self
		add_child(pr)
	perf.add_line("Gore", func() -> String:
		var g := get_node_or_null("Gibs") as Gibs
		var ck := get_node_or_null("CorpseKeeper") as CorpseKeeper
		var bs := get_node_or_null("BloodSystem") as BloodSystem
		return "people %d  corpses frozen %d baked %d  gibs flying %d resting %d  drops %d" % [
			get_tree().get_nodes_in_group("ragdolls").size(), ck.frozen_count() if ck else 0, ck.baked_count() if ck else 0,
			g.live.size() if g else 0, g.get("_rested").size() if g else 0, bs.drops.size() if bs else 0])
	perf.add_line("Morality", func() -> String:
		return "corruption %+.1f (%s, desensitised %.0f%%)  heat %.2f (%d stars)" % [
			conscience.morality.value, conscience.morality.stage(), conscience.morality.desensitised() * 100.0,
			conscience.heat.value, conscience.heat.stars()])
	hud = Hud.new()
	hud.name = "Hud"
	add_child(hud)
	scenario = Scenario.new()
	scenario.name = "Scenario"
	add_child(scenario)
	var handler := Handler.new()
	handler.name = "Handler"
	add_child(handler)
	var events := EventDirector.new()
	events.name = "EventDirector"
	add_child(events)
	var daylight := Daylight.new()
	daylight.name = "Daylight"
	add_child(daylight)
	var rivals := RivalDirector.new()
	rivals.name = "RivalDirector"
	add_child(rivals)
	var clash := Clash.new()
	clash.name = "Clash"
	add_child(clash)
	var burning := Burning.new()
	burning.name = "Burning"
	add_child(burning)
	var afflictions := Afflictions.new()
	afflictions.name = "Afflictions"
	add_child(afflictions)
	var fires := Fires.new()
	fires.name = "Fires"
	add_child(fires)
	var weather := Weather.new()
	weather.name = "Weather"
	add_child(weather)
	var amb := Ambience.new()
	amb.name = "Ambience"
	add_child(amb)
	voyage = Voyage.new()
	voyage.name = "Voyage"
	add_child(voyage)
	if start == "ship":
		voyage.board(true)
	pause_menu = PauseMenu.new()
	pause_menu.name = "PauseMenu"
	add_child(pause_menu)
	player.downed.connect(_on_player_down)
	perf.add_line("Police", func() -> String:
		return "officers %d (want %d)  health %.0f/%.0f%s" % [dispatch.alive(), dispatch.wanted(), player.health, player.max_health, "  DOWN" if player.down else ""])
	var tuning := TuningPanel.new()
	tuning.name = "TuningPanel"
	add_child(tuning)
	add_child(_crosshair())
	Settings.apply.call_deferred()  # after the Sfx and Handler buses exist
	var _pw := Time.get_ticks_msec()
	VoxelFlesh.prewarm()
	print_verbose("voxel people prewarm %d ms" % (Time.get_ticks_msec() - _pw))
	# Compile every gore material now, not on the frame of the first kill.
	if DisplayServer.get_name() != "headless":
		ShaderWarmup.run(self, player.camera)
	if DisplayServer.get_name() != "headless" and not OS.has_environment("INF_FIXED_FPS"):
		Input.mouse_mode = Input.MOUSE_MODE_CAPTURED


## Down: the authorities lose interest, you get back up (sandbox rules; a
## running scenario fails first, see Scenario).
func _on_player_down() -> void:
	if not scenario.running():
		hud.toast("Put down", Tuning.number("player.respawn_s", 3.0))
	get_tree().create_timer(Tuning.number("player.respawn_s", 3.0), false).timeout.connect(func() -> void:
		conscience.heat.clear()
		player.revive())


## Safety net: whatever happened, falling out of the world puts you back on
## the nearest street (or the range spawn), with no fall damage.
func _rescue_fall() -> void:
	if player.global_position.y > -40.0:
		return
	var p := player.global_position
	var to := Vector3.INF
	if not City.RESERVED.has_point(Vector2(p.x, p.z)):
		city.build_all_now()
		to = city.nearest_street(p)
	player.global_transform = Transform3D(player.global_basis, to + Vector3.UP * 0.3) if to != Vector3.INF else (world as TestRange).viewpoints["spawn"]
	player.velocity = Vector3.ZERO
	push_warning("Fell out of the world at %s; put back at %s" % [p, player.global_position])


func _physics_process(_dt: float) -> void:
	_rescue_fall()


func _process(_dt: float) -> void:
	var ch := get_node_or_null("Crosshair")
	if ch and ch.has_meta("canvas"):
		(ch.get_meta("canvas") as Control).queue_redraw()


## Quit without leaving sound playing: every player stops, a couple of frames
## pass so the audio thread lets go of its playbacks, then the game exits
## (a hard quit mid-mix reported "resources still in use at exit").
func quit_cleanly() -> void:
	for n in get_tree().root.find_children("*", "AudioStreamPlayer", true, false):
		(n as AudioStreamPlayer).stop()
	for n in get_tree().root.find_children("*", "AudioStreamPlayer3D", true, false):
		(n as AudioStreamPlayer3D).stop()
	AudioServer.set_bus_mute(0, true)
	await get_tree().process_frame
	await get_tree().process_frame
	get_tree().quit()


func _notification(what: int) -> void:
	if what == NOTIFICATION_WM_CLOSE_REQUEST:
		quit_cleanly()


func _unhandled_input(event: InputEvent) -> void:
	if event is InputEventKey and event.pressed:
		var h := get_node_or_null("Handler") as Handler
		if h:
			h.skip_intro()
	if event.is_action_pressed("pause"):
		pause_menu.open()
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
		c.draw_arc(m, 5.0, 0.0, TAU, 24, Color(0, 0, 0, 0.5), 1.0)
		# Punch wind-up: a ring that fills as the haymaker charges.
		var st := player.get_node_or_null("Strength") as Strength if player else null
		if st and st.charge() > 0.02:
			var full := st.charge() >= 0.999
			c.draw_arc(m, 14.0, -PI * 0.5, -PI * 0.5 + TAU * st.charge(), 40,
					Color(0.85, 0.1, 0.08, 0.95) if full else Color(1, 1, 1, 0.8), 3.0 if full else 2.0)
		if st and st.held:
			c.draw_arc(m, 10.0, 0.0, TAU, 24, Color(0.9, 0.8, 0.3, 0.9), 2.0)
			# The harvest filling (hold E on someone living).
			if st.harvest > 0.0:
				c.draw_arc(m, 22.0, -PI * 0.5, -PI * 0.5 + TAU * st.harvest, 40, Color(0.5, 1.0, 0.8, 0.95), 3.0)
		# Telekinesis: a violet ring while holding; the squeeze fills it red.
		# The beam: a crimson ring for its charge, brighter while it's on.
		var bm := player.get_node_or_null("AbductBeam") as AbductBeam if player else null
		if bm and player.power == "beam":
			c.draw_arc(m, 16.0, -PI * 0.5, -PI * 0.5 + TAU * bm.charge, 40, Color(1.0, 0.3, 0.45, 0.95 if bm.on else 0.5), 2.5 if bm.on else 1.5)
		# Heat vision: an orange ring of heat; red and dim while it's locked.
		var hv := player.get_node_or_null("HeatVision") as HeatVision if player else null
		if hv and player.power == "laser" and hv.heat > 0.01:
			c.draw_arc(m, 16.0, -PI * 0.5, -PI * 0.5 + TAU * hv.heat, 40, Color(0.9, 0.15, 0.1, 0.6) if hv.locked else Color(1.0, 0.55, 0.2, 0.95), 2.5)
		var fr := player.get_node_or_null("Frost") as Frost if player else null
		if fr and player.power == "frost" and fr.heat > 0.01:
			c.draw_arc(m, 16.0, -PI * 0.5, -PI * 0.5 + TAU * fr.heat, 40, Color(0.5, 0.6, 0.8, 0.6) if fr.locked else Color(0.75, 0.92, 1.0, 0.95), 2.5)
		var lt := player.get_node_or_null("Lightning") as Lightning if player else null
		if lt and player.power == "lightning" and lt.heat > 0.01:
			c.draw_arc(m, 16.0, -PI * 0.5, -PI * 0.5 + TAU * lt.heat, 40, Color(0.4, 0.45, 0.7, 0.6) if lt.locked else Color(0.75, 0.85, 1.0, 0.95), 2.5)
		var tk := player.get_node_or_null("Telekinesis") as Telekinesis if player else null
		if tk and tk.active():
			c.draw_arc(m, 18.0, 0.0, TAU, 32, Color(0.62, 0.45, 1.0, 0.9 if tk.holding() else 0.35), 2.0 if tk.holding() else 1.0)
			if tk.squeeze() > 0.0:
				c.draw_arc(m, 18.0, -PI * 0.5, -PI * 0.5 + TAU * tk.squeeze(), 40, Color(0.9, 0.1, 0.1, 0.95), 3.5))
	c.resized.connect(c.queue_redraw)
	c.set_process(true)
	layer.set_meta("canvas", c)
	layer.add_child(c)
	return layer
