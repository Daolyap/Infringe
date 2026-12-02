class_name PauseMenu
extends CanvasLayer
## Esc: the game stops and this opens. Resume, recall to the ship (where
## assignments are taken, PLAN D25; a running one is abandoned), abandon the
## running assignment, the controls, quit. Quick-start of any assignment is
## F1 > Scenario. Our own plain UI: a dark panel, no theme assets.

var _root: Control
var _recall: Button
var _abandon: Button
var _scenario: Scenario
var _standing: Label
var controls_ref: Label


func _ready() -> void:
	layer = 20
	process_mode = Node.PROCESS_MODE_ALWAYS
	_build()
	visible = false


func is_open() -> bool:
	return visible


func toggle() -> void:
	if visible:
		close()
	else:
		open()


func open() -> void:
	_scenario = get_tree().get_first_node_in_group("scenario") as Scenario
	_refresh()
	visible = true
	get_tree().paused = true
	Input.mouse_mode = Input.MOUSE_MODE_VISIBLE


func close() -> void:
	visible = false
	get_tree().paused = false
	if DisplayServer.get_name() != "headless":
		Input.mouse_mode = Input.MOUSE_MODE_CAPTURED


func _unhandled_input(event: InputEvent) -> void:
	if visible and event.is_action_pressed("pause"):
		close()
		get_viewport().set_input_as_handled()


func _build() -> void:
	_root = Control.new()
	_root.set_anchors_preset(Control.PRESET_FULL_RECT)
	add_child(_root)
	var dim := ColorRect.new()
	dim.color = Color(0, 0, 0, 0.55)
	dim.set_anchors_preset(Control.PRESET_FULL_RECT)
	_root.add_child(dim)
	var panel := PanelContainer.new()
	var sb := StyleBoxFlat.new()
	sb.bg_color = Color(0.06, 0.06, 0.07, 0.94)
	sb.border_color = Color(0.5, 0.12, 0.1)
	sb.border_width_left = 3
	sb.content_margin_left = 28
	sb.content_margin_right = 28
	sb.content_margin_top = 22
	sb.content_margin_bottom = 22
	panel.add_theme_stylebox_override("panel", sb)
	panel.set_anchors_preset(Control.PRESET_CENTER)
	panel.custom_minimum_size = Vector2(560, 0)
	panel.grow_horizontal = Control.GROW_DIRECTION_BOTH
	panel.grow_vertical = Control.GROW_DIRECTION_BOTH
	_root.add_child(panel)
	var col := VBoxContainer.new()
	col.add_theme_constant_override("separation", 10)
	panel.add_child(col)
	col.add_child(_label("PAUSED", 30, Color(0.95, 0.92, 0.88)))
	_standing = _label("", 15, Color(0.75, 0.4, 0.35))
	col.add_child(_standing)
	col.add_child(_button("Resume", close))
	_recall = _button("Recall to the ship", func() -> void:
		close()
		var v := Voyage.of(get_tree())
		if v:
			v.board())
	col.add_child(_recall)
	_abandon = _button("Abandon assignment", func() -> void:
		if _scenario and _scenario.running():
			_scenario.abandon()
		close())
	col.add_child(_abandon)
	var settings_box := _settings_box()
	settings_box.visible = false
	col.add_child(_button("Settings", func() -> void:
		settings_box.visible = not settings_box.visible
		if settings_box.visible and is_instance_valid(controls_ref):
			controls_ref.visible = false))
	col.add_child(settings_box)
	var controls := _label("WASD move   Shift sprint   Space jump   V / Alt dodge (a dash you can't be hit in)   Ctrl hold, then Space: leap   Ctrl in the air: slam\nFlight: double-tap Space (again to drop)   look to steer   Space up / Ctrl down   Shift boost (ram)   Ctrl while boosting: dive\n1 Strength: LMB punch (hold: haymaker), RMB grab / release to throw, E (holding someone living): harvest\n2 Telekinesis: RMB lift, LMB tap fling, LMB hold squeeze, LMB empty-handed push\n3 Beam: hold LMB to bring the ship's beam down where you aim; what rises to the top is taken, let go and it all drops\n4 Heat vision: hold LMB to cut with a beam from your eyes (it overheats)\n5 Frost: hold LMB to freeze people solid; hit a statue and it shatters\n6 Lightning: hold LMB to chain a bolt through the people and cars near your aim\n7 Fire: hold LMB to set people alight   8 Mind control: hold LMB on someone to make them yours\n9 Radiation: hold LMB, the dose does the rest   0 Poison: hold LMB, the gas lingers   T Time bend: the world slows, you do not\nAboard: E at the table (assignments, augments), E in the beam (descend)\nCaught by a rival: mash E to break free   H disguise (the police lose you; anything violent breaks it)   Z slow motion   F1 debug   F2 tuning   F3 performance", 14, Color(0.75, 0.75, 0.75))
	controls.visible = false
	controls_ref = controls
	# One long section at a time (the menu must fit a 720p screen).
	col.add_child(_button("Controls", func() -> void:
		controls.visible = not controls.visible
		if controls.visible:
			settings_box.visible = false))
	col.add_child(controls)
	col.add_child(_button("Quit", func() -> void:
		var m := get_tree().get_first_node_in_group("main")
		if m and m.has_method("quit_cleanly"):
			get_tree().paused = false
			m.call("quit_cleanly")
		else:
			get_tree().quit()))


func _refresh() -> void:
	var v := Voyage.of(get_tree())
	_recall.visible = v != null and not v.aboard and not v.busy
	_recall.text = "Recall to the ship (abandons the assignment)" if _scenario and _scenario.running() else "Recall to the ship"
	_abandon.visible = _scenario != null and _scenario.running()
	var h := get_tree().get_first_node_in_group("handler") as Handler
	var cs := get_tree().get_first_node_in_group("conscience") as Conscience
	if h and cs:
		_standing.text = "Harvested %d   Spared %d   Corruption %+.0f (%s)" % [h.harvested, h.spared, cs.morality.value, cs.morality.stage()]


## Sliders and switches for Settings, applied as they move.
func _settings_box() -> VBoxContainer:
	var box := VBoxContainer.new()
	box.add_theme_constant_override("separation", 6)
	for row: Array in [["Mouse sensitivity", "sensitivity", 0.2, 3.0, 0.05], ["Field of view", "fov", 70.0, 115.0, 1.0],
			["Master volume", "master", 0.0, 1.0, 0.05], ["Effects volume", "sfx", 0.0, 1.0, 0.05], ["Handler voice", "voice", 0.0, 1.0, 0.05]]:
		var h := HBoxContainer.new()
		h.add_theme_constant_override("separation", 12)
		var l := _label(str(row[0]), 15, Color(0.8, 0.8, 0.8))
		l.custom_minimum_size = Vector2(170, 0)
		l.autowrap_mode = TextServer.AUTOWRAP_OFF
		h.add_child(l)
		var s := HSlider.new()
		s.min_value = row[2]
		s.max_value = row[3]
		s.step = row[4]
		s.value = float(Settings.get_value(row[1]))
		s.custom_minimum_size = Vector2(260, 0)
		s.size_flags_vertical = Control.SIZE_SHRINK_CENTER
		var val := _label("", 14, Color(0.7, 0.7, 0.7))
		val.autowrap_mode = TextServer.AUTOWRAP_OFF
		var key: String = row[1]
		var show := func(v: float) -> void: val.text = ("%d" % int(v)) if key == "fov" else ("%.2f" % v)
		show.call(s.value)
		s.value_changed.connect(func(v: float) -> void:
			show.call(v)
			Settings.set_value(key, v))
		h.add_child(s)
		h.add_child(val)
		box.add_child(h)
	var lh := HBoxContainer.new()
	lh.add_theme_constant_override("separation", 12)
	var ll := _label("Look", 15, Color(0.8, 0.8, 0.8))
	ll.custom_minimum_size = Vector2(170, 0)
	ll.autowrap_mode = TextServer.AUTOWRAP_OFF
	lh.add_child(ll)
	var ob := OptionButton.new()
	for m: String in Stylise.MODES:
		ob.add_item(m)
	ob.selected = int(Settings.get_value("look"))
	ob.item_selected.connect(func(i: int) -> void: Settings.set_value("look", i))
	lh.add_child(ob)
	box.add_child(lh)
	for row2: Array in [["Fullscreen", "fullscreen"], ["V-sync", "vsync"], ["Sandbox: every power open (off: unlock them in the ship's skill tree)", "sandbox"]]:
		var cb := CheckBox.new()
		cb.text = row2[0]
		cb.button_pressed = bool(Settings.get_value(row2[1]))
		var k2: String = row2[1]
		cb.toggled.connect(func(on: bool) -> void: Settings.set_value(k2, on))
		box.add_child(cb)
	return box


func _best() -> Dictionary:
	return Profile.read().get("best", {})


func _label(t: String, size: int, c: Color) -> Label:
	var l := Label.new()
	l.text = t
	l.add_theme_font_size_override("font_size", size)
	l.add_theme_color_override("font_color", c)
	l.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	return l


func _button(t: String, fn: Callable) -> Button:
	var b := Button.new()
	b.text = t
	b.alignment = HORIZONTAL_ALIGNMENT_LEFT
	b.add_theme_font_size_override("font_size", 17)
	b.focus_mode = Control.FOCUS_ALL
	b.pressed.connect(func() -> void: Sfx.at(self, "ui_click"))
	b.pressed.connect(fn)
	return b
