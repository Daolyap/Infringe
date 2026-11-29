class_name PauseMenu
extends CanvasLayer
## Esc: the game stops and this opens. Resume, start a scenario (a new seed,
## or one you type to replay or share), abandon the running one, the
## controls, quit. Our own plain UI: a dark panel, no theme assets.

var _root: Control
var _seed: LineEdit
var _list: VBoxContainer
var _abandon: Button
var _scenario: Scenario
var _standing: Label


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
	col.add_child(_label("Scenarios", 20, Color(0.8, 0.35, 0.3)))
	var seed_row := HBoxContainer.new()
	seed_row.add_theme_constant_override("separation", 12)
	var sl := _label("Seed", 16, Color(0.8, 0.8, 0.8))
	sl.autowrap_mode = TextServer.AUTOWRAP_OFF
	seed_row.add_child(sl)
	_seed = LineEdit.new()
	_seed.placeholder_text = "blank: a new one"
	_seed.custom_minimum_size = Vector2(220, 0)
	_seed.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	seed_row.add_child(_seed)
	col.add_child(seed_row)
	_list = VBoxContainer.new()
	col.add_child(_list)
	_abandon = _button("Abandon scenario", func() -> void:
		if _scenario and _scenario.running():
			_scenario.abandon()
		close())
	col.add_child(_abandon)
	col.add_child(_label("Controls", 20, Color(0.8, 0.35, 0.3)))
	col.add_child(_label("WASD move   Shift sprint   Space jump   Ctrl hold, then Space: leap   Ctrl in the air: slam\nFlight: double-tap Space (again to drop)   look to steer   Space up / Ctrl down   Shift boost (ram)   Ctrl while boosting: dive\n1 Strength: LMB punch (hold: haymaker), RMB grab / release to throw\n2 Telekinesis: RMB lift, LMB tap fling, LMB hold squeeze, LMB empty-handed push\nZ slow motion   F1 debug   F2 tuning   F3 performance", 14, Color(0.75, 0.75, 0.75)))
	col.add_child(_button("Quit", func() -> void: get_tree().quit()))


func _refresh() -> void:
	for c in _list.get_children():
		c.queue_free()
	var best := _best()
	for id in ScenarioState.ids():
		var def := ScenarioState.load_def(id)
		var b: Dictionary = best.get(id, {})
		var t := "%s:  %s" % [str(def.get("title", id)), str(def.get("brief", ""))]
		if not b.is_empty():
			t += "   (best %d, %s)" % [int(b.get("score", 0)), str(b.get("rank", "?"))]
		var sid: String = id
		_list.add_child(_button(t, func() -> void: start(sid)))
	_abandon.visible = _scenario != null and _scenario.running()
	var h := get_tree().get_first_node_in_group("handler") as Handler
	var cs := get_tree().get_first_node_in_group("conscience") as Conscience
	if h and cs:
		_standing.text = "Harvested %d   Spared %d   Corruption %+.0f (%s)" % [h.harvested, h.spared, cs.morality.value, cs.morality.stage()]


## Start `id` with the typed seed (or a new one) and close the menu.
func start(id: String) -> void:
	var text := _seed.text.strip_edges()
	var sd := int(text) if text.is_valid_int() else int(Time.get_unix_time_from_system() * 1000.0) % 1000000
	close()
	if _scenario:
		_scenario.start(id, sd)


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
