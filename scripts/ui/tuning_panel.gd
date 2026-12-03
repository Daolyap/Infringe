class_name TuningPanel
extends CanvasLayer
## Live tuning (game-forge workflow; brief 15.3): F2 opens sliders for every
## number in data/tuning.json. Changes apply immediately, are kept in
## user://tuning.json, and "Copy changes" puts the difference from the defaults
## on the clipboard to paste back to the developer.

var _panel: PanelContainer
var _list: VBoxContainer
var _defaults: Dictionary = {}
var _status: Label


func _ready() -> void:
	layer = 20
	process_mode = Node.PROCESS_MODE_ALWAYS
	_defaults = _flatten(JSON.parse_string(FileAccess.get_file_as_string(Tuning.DEFAULTS_PATH)), "")
	_panel = PanelContainer.new()
	_panel.position = Vector2(20, 120)
	_panel.custom_minimum_size = Vector2(460, 0)
	var sb := StyleBoxFlat.new()
	sb.bg_color = Color(0.05, 0.04, 0.035, 0.92)
	sb.border_color = Color(0.85, 0.35, 0.3)
	sb.set_border_width_all(1)
	sb.set_content_margin_all(12)
	_panel.add_theme_stylebox_override("panel", sb)
	add_child(_panel)
	var outer := VBoxContainer.new()
	_panel.add_child(outer)
	var title := Label.new()
	title.text = "Tuning (F2)"
	title.add_theme_color_override("font_color", Color(0.85, 0.35, 0.3))
	outer.add_child(title)
	var scroll := ScrollContainer.new()
	scroll.custom_minimum_size = Vector2(440, 620)
	outer.add_child(scroll)
	_list = VBoxContainer.new()
	_list.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	scroll.add_child(_list)
	var row := HBoxContainer.new()
	outer.add_child(row)
	var copy := Button.new()
	copy.text = "Copy changes"
	copy.pressed.connect(_copy_changes)
	row.add_child(copy)
	var reset := Button.new()
	reset.text = "Reset all"
	reset.pressed.connect(_reset)
	row.add_child(reset)
	_status = Label.new()
	row.add_child(_status)
	_build_rows()
	_panel.visible = false


func _unhandled_input(event: InputEvent) -> void:
	if event.is_action_pressed("tuning_panel"):
		_panel.visible = not _panel.visible
		Input.mouse_mode = Input.MOUSE_MODE_VISIBLE if _panel.visible else Input.MOUSE_MODE_CAPTURED


func _build_rows() -> void:
	for c in _list.get_children():
		c.queue_free()
	_build_sound_rows()
	for path: String in _defaults:
		var d := float(_defaults[path])
		var row := HBoxContainer.new()
		var name_l := Label.new()
		name_l.text = path
		name_l.custom_minimum_size = Vector2(220, 0)
		name_l.add_theme_font_size_override("font_size", 13)
		row.add_child(name_l)
		var s := HSlider.new()
		s.min_value = 0.0
		s.max_value = maxf(absf(d) * 3.0, 1.0)
		s.step = s.max_value / 300.0
		s.value = Tuning.number(path, d)
		s.custom_minimum_size = Vector2(150, 0)
		var val := Label.new()
		val.text = str(snappedf(s.value, 0.001))
		val.custom_minimum_size = Vector2(60, 0)
		s.value_changed.connect(func(v: float) -> void:
			Tuning.set_value(path, v)
			val.text = str(snappedf(v, 0.001))
			_save())
		row.add_child(s)
		row.add_child(val)
		_list.add_child(row)


## Sounds: one row per event; choosing a candidate plays it and keeps it.
func _build_sound_rows() -> void:
	Sfx.load_defs()
	var head := Label.new()
	head.text = "Sounds: pick a candidate (it plays)"
	head.add_theme_color_override("font_color", Color(0.85, 0.35, 0.3))
	_list.add_child(head)
	for e in Sfx.events():
		var row := HBoxContainer.new()
		var l := Label.new()
		l.text = e
		l.custom_minimum_size = Vector2(150, 0)
		l.add_theme_font_size_override("font_size", 13)
		row.add_child(l)
		var ob := OptionButton.new()
		ob.custom_minimum_size = Vector2(190, 0)
		ob.add_theme_font_size_override("font_size", 13)
		var cands := Sfx.candidates(e)
		for i in cands.size():
			ob.add_item(cands[i], i)
			if cands[i] == Sfx.pick(e):
				ob.select(i)
		var ev := e
		ob.item_selected.connect(func(i: int) -> void:
			Sfx.set_pick(ev, cands[i])
			_play(ev))
		row.add_child(ob)
		var play := Button.new()
		play.text = "Play"
		play.pressed.connect(func() -> void: _play(ev))
		row.add_child(play)
		_list.add_child(row)
	var numbers := Label.new()
	numbers.text = "Numbers"
	numbers.add_theme_color_override("font_color", Color(0.85, 0.35, 0.3))
	_list.add_child(numbers)


func _play(event: String) -> void:
	var sfx := get_tree().get_first_node_in_group("sfx") as Sfx
	if sfx:
		sfx._last_ms.erase(event)
		sfx.play(event)


## Sound candidates picked over the defaults (event -> candidate).
func sound_changes() -> Dictionary:
	var out := {}
	var defs: Dictionary = JSON.parse_string(FileAccess.get_file_as_string(Sfx.DATA))
	for e in Sfx.events():
		if Sfx.pick(e) != String((defs.get(e, {}) as Dictionary).get("pick", "")):
			out[e] = Sfx.pick(e)
	return out


func changes() -> Dictionary:
	var out := {}
	for path: String in _defaults:
		var now := Tuning.number(path, float(_defaults[path]))
		if not is_equal_approx(now, float(_defaults[path])):
			out[path] = snappedf(now, 0.001)
	return out


func _copy_changes() -> void:
	var c := changes()
	var out: Dictionary = c.duplicate()
	var sounds := sound_changes()
	if not sounds.is_empty():
		out["sounds"] = sounds
	DisplayServer.clipboard_set(JSON.stringify(out, "  "))
	_status.text = "%d copied" % (c.size() + sounds.size())


func _save() -> void:
	var nested := {}
	for path: String in changes():
		var keys := path.split(".")
		var node := nested
		for i in keys.size() - 1:
			if not node.has(keys[i]):
				node[keys[i]] = {}
			node = node[keys[i]]
		node[keys[keys.size() - 1]] = Tuning.number(path)
	var f := FileAccess.open(Tuning.OVERRIDES_PATH, FileAccess.WRITE)
	if f:
		f.store_string(JSON.stringify(nested, "  "))


func _reset() -> void:
	DirAccess.remove_absolute(ProjectSettings.globalize_path(Tuning.OVERRIDES_PATH))
	Tuning.reload()
	_build_rows()
	_status.text = "reset"


static func _flatten(d: Variant, prefix: String) -> Dictionary:
	var out := {}
	if typeof(d) != TYPE_DICTIONARY:
		return out
	for k: String in d:
		var path := k if prefix == "" else prefix + "." + k
		var v: Variant = d[k]
		if typeof(v) == TYPE_DICTIONARY:
			out.merge(_flatten(v, path))
		elif typeof(v) == TYPE_FLOAT or typeof(v) == TYPE_INT:
			out[path] = float(v)
	return out
