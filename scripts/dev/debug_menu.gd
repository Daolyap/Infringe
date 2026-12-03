class_name DebugMenu
extends CanvasLayer
## Infringe's debug menu (autoload `Debug`, F1). Only what testing needs:
## each system adds a few rows from its own `_ready()` through DebugHook,
## which does nothing when the autoload is absent:
##
##     DebugHook.button(self, "Bench", "Ragdoll heap (200)", spawn_heap)
##     DebugHook.toggle(self, "Bench", "Physics LOD", get_fn, set_fn)
##     DebugHook.pick(self, "World", "Teleport", names, fn_index)
##
## Keep it lean: feel numbers belong in the tuning panel (F2), counts in the
## perf overlay (F3). Rows follow their owner's lifetime. Release exports
## drop the menu unless the preset carries the `dev_menu` feature.

const KEY := KEY_F1

var _rows: Array[Dictionary] = []  # {section, label, kind, owner, fn | get,set | options}
var _open := false
var _dirty := true
var _panel: PanelContainer
var _section_pick: OptionButton
var _list: VBoxContainer
var _note: Label
var _note_t := 0.0
var _mouse_before := Input.MOUSE_MODE_VISIBLE


func _ready() -> void:
	if not (OS.is_debug_build() or OS.has_feature("dev_menu")):
		queue_free()
		return
	layer = 90
	process_mode = Node.PROCESS_MODE_ALWAYS
	_build()
	_panel.visible = false


# -- registration ---------------------------------------------------------------

func button(owner: Object, section: String, label: String, fn: Callable) -> void:
	_add({"section": section, "label": label, "kind": "button", "fn": fn}, owner)


func toggle(owner: Object, section: String, label: String, getter: Callable, setter: Callable) -> void:
	_add({"section": section, "label": label, "kind": "toggle", "get": getter, "set": setter}, owner)


## A dropdown; choosing an item calls `fn(index)` at once. `options` may be
## an Array or a Callable returning one.
func pick(owner: Object, section: String, label: String, options: Variant, fn: Callable) -> void:
	_add({"section": section, "label": label, "kind": "pick", "options": options, "fn": fn}, owner)


## Live rows, for the smoke test.
func rows() -> Array[Dictionary]:
	_prune()
	return _rows.duplicate()


func is_open() -> bool:
	return _open


func say(text: String) -> void:
	print("[debug] ", text)
	_note.text = text
	_note_t = 4.0


func set_open(v: bool) -> void:
	if v == _open:
		return
	_open = v
	_panel.visible = v
	if v:
		_mouse_before = Input.mouse_mode
		Input.mouse_mode = Input.MOUSE_MODE_VISIBLE
		_refresh()
	else:
		Input.mouse_mode = _mouse_before


# -- internals ------------------------------------------------------------------

func _add(row: Dictionary, owner: Object) -> void:
	row["owner_id"] = owner.get_instance_id() if owner else 0
	for i in _rows.size():
		if _rows[i]["section"] == row["section"] and _rows[i]["label"] == row["label"]:
			_rows[i] = row
			_dirty = true
			return
	_rows.append(row)
	_dirty = true


func _prune() -> void:
	_rows = _rows.filter(func(r: Dictionary) -> bool:
		return r["owner_id"] == 0 or is_instance_id_valid(r["owner_id"]))


func _input(event: InputEvent) -> void:
	if event is InputEventKey and event.pressed and not event.echo:
		var k := (event as InputEventKey).physical_keycode
		if k == KEY:
			set_open(not _open)
			get_viewport().set_input_as_handled()
		elif _open and k == KEY_ESCAPE:
			set_open(false)
			get_viewport().set_input_as_handled()


func _process(dt: float) -> void:
	if _note_t > 0.0:
		_note_t -= dt
		if _note_t <= 0.0:
			_note.text = ""
	if _open and _dirty:
		_refresh()


func _sections() -> PackedStringArray:
	var out := PackedStringArray()
	for r in _rows:
		if not out.has(r["section"]):
			out.append(r["section"])
	return out


func _refresh() -> void:
	_dirty = false
	_prune()
	var current := _section_pick.get_item_text(_section_pick.selected) if _section_pick.selected >= 0 else ""
	_section_pick.clear()
	var secs := _sections()
	for s in secs:
		_section_pick.add_item(s)
	var idx := maxi(0, secs.find(current))
	if not secs.is_empty():
		_section_pick.select(idx)
	_fill(secs[idx] if not secs.is_empty() else "")


func _fill(section: String) -> void:
	for c in _list.get_children():
		c.queue_free()
	for r in _rows:
		if r["section"] == section:
			_list.add_child(_row(r))


func _row(r: Dictionary) -> Control:
	match r["kind"]:
		"button":
			var b := Button.new()
			b.text = r["label"]
			b.alignment = HORIZONTAL_ALIGNMENT_LEFT
			b.pressed.connect(func() -> void: _result(r, (r["fn"] as Callable).call()))
			return b
		"toggle":
			var c := CheckBox.new()
			c.text = r["label"]
			c.button_pressed = bool((r["get"] as Callable).call())
			c.toggled.connect(func(v: bool) -> void: _result(r, (r["set"] as Callable).call(v)))
			return c
		_:
			var h := HBoxContainer.new()
			var l := Label.new()
			l.text = r["label"]
			h.add_child(l)
			var o := OptionButton.new()
			o.size_flags_horizontal = Control.SIZE_EXPAND_FILL
			o.add_item("choose...")
			for item in _options(r):
				o.add_item(str(item))
			o.item_selected.connect(func(i: int) -> void:
				if i > 0:
					_result(r, (r["fn"] as Callable).call(i - 1))
				o.select(0))
			h.add_child(o)
			return h


func _options(r: Dictionary) -> Array:
	var o: Variant = r["options"]
	return (o as Callable).call() if o is Callable else o


func _result(r: Dictionary, v: Variant) -> void:
	say(v if v is String and v != "" else "%s: %s" % [r["section"], r["label"]])


func _build() -> void:
	_panel = PanelContainer.new()
	_panel.set_anchors_preset(Control.PRESET_TOP_RIGHT)
	_panel.position = Vector2(-380, 16)
	_panel.custom_minimum_size = Vector2(360, 0)
	_panel.grow_horizontal = Control.GROW_DIRECTION_BEGIN
	var sb := StyleBoxFlat.new()
	sb.bg_color = Color(0.06, 0.06, 0.07, 0.9)
	sb.border_color = Color(0.75, 0.1, 0.12)
	sb.border_width_top = 3
	sb.set_content_margin_all(10)
	_panel.add_theme_stylebox_override("panel", sb)
	add_child(_panel)
	var v := VBoxContainer.new()
	_panel.add_child(v)
	var head := Label.new()
	head.text = "DEBUG  (F1)"
	head.add_theme_color_override("font_color", Color(0.9, 0.25, 0.25))
	v.add_child(head)
	_section_pick = OptionButton.new()
	_section_pick.item_selected.connect(func(i: int) -> void: _fill(_section_pick.get_item_text(i)))
	v.add_child(_section_pick)
	_list = VBoxContainer.new()
	v.add_child(_list)
	_note = Label.new()
	_note.position = Vector2(16, 0)
	_note.set_anchors_preset(Control.PRESET_BOTTOM_LEFT)
	_note.offset_top = -36
	_note.offset_left = 16
	_note.add_theme_color_override("font_color", Color(0.8, 0.9, 0.7))
	add_child(_note)
