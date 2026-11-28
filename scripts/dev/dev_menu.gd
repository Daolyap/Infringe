extends CanvasLayer
## In-game dev menu (autoload `DevMenu`). Toggle with F1 or the backquote key
## (`). Debug builds only: in an export without the `dev_menu` feature tag it
## removes itself on startup, so release builds never ship it.
##
## The menu knows nothing about the game. Every system adds its own entries
## from its `_ready()`, next to the code they drive, so nothing goes stale:
##
##     DevMenu.action("Kodama", "Appear now", force_appear)
##     DevMenu.toggle("Kodama", "Enabled", func(): return enabled, func(v): enabled = v)
##     DevMenu.slider("Kodama", "Intensity", func(): return intensity, func(v): intensity = v, 0.0, 4.0, 0.1)
##     DevMenu.choice("World", "Teleport", names, func(i): ...)
##
## Use the static helpers on DevMenuHook (scripts/dev/dev_menu_hook.gd) from
## scripts that may also run without the autoload (tools, the editor):
##
##     DevMenuHook.action(self, "Kodama", "Appear now", force_appear)
##
## Entries whose owner has been freed are dropped automatically. The menu
## remembers which section was open. While it is open the mouse is released,
## the player stops reacting to movement keys, and the game keeps running
## (tick "Pause while open" in the Game section to freeze it instead).
##
## Toggles and sliders have a small reset button that puts them back to
## their default: the value they had when they were registered, unless the
## registration passes an explicit `default`.
##
## Rule for new content (see CLAUDE.md, "Every new piece of content is reachable from the dev menu"): every creature, NPC, event, set
## piece or tunable you add registers entries here so it can be triggered
## and tested on demand.

signal opened
signal closed

const TOGGLE_KEYS := [KEY_F1, KEY_QUOTELEFT]

var _entries: Array[Dictionary] = []    # {section, label, kind, owner_id, ...}
var _open := false
var _section := ""
var _dirty := true
var pause_while_open := false
var _prev_mouse := Input.MOUSE_MODE_CAPTURED
var _was_paused := false

var _root: Control
var _tabs: VBoxContainer
var _list: VBoxContainer
var _title: Label
var _reset_all: Button
var _log: Label
var _log_t := 0.0
var _refreshers: Array[Callable] = []


func _ready() -> void:
	if not (OS.is_debug_build() or OS.has_feature("dev_menu")):
		queue_free()
		return
	layer = 90
	process_mode = Node.PROCESS_MODE_ALWAYS
	_build_ui()
	_root.visible = false
	toggle("Game", "Pause while open", func() -> bool: return pause_while_open, func(v: bool) -> void:
		pause_while_open = v
		_apply_pause())
	# HitStop is the one owner of Engine.time_scale; go through it when it exists.
	slider("Game", "Time scale", func() -> float: return Engine.time_scale, func(v: float) -> void:
		var hs := get_tree().get_first_node_in_group("hitstop")
		if hs:
			hs.call("hold", v)
		else:
			Engine.time_scale = v, 0.1, 4.0, 0.1)
	action("Game", "Reload level", func() -> void:
		var hs := get_tree().get_first_node_in_group("hitstop")
		if hs:
			hs.call("hold", 1.0)
		Engine.time_scale = 1.0
		get_tree().paused = false
		close()
		get_tree().reload_current_scene())
	action("Game", "Quit", func() -> void: get_tree().quit())
	for a in OS.get_cmdline_user_args():
		if a.begins_with("dev_smoke="):
			_smoke.call_deferred(a.substr(10).split(","))


## Smoke test: `-- dev_smoke=Look,Lighting` exercises every entry in those
## sections in the running game (7 s after start): each action is called,
## each toggle flipped and flipped back, each slider set to its min, max and
## back, each choice run with its first option. Script errors show in the log;
## it prints DEV_SMOKE lines and quits. Skips "Game" (reload / quit) and
## entries whose label says "Reload" or "Quit".
func _smoke(sections: PackedStringArray) -> void:
	await get_tree().create_timer(7.0).timeout
	var n := 0
	for e in _entries.duplicate():
		if not _alive(e) or not (e["section"] in sections) or e["section"] == "Game":
			continue
		var label: String = e["label"]
		if label.contains("Reload") or label.contains("Quit") or label.contains("Replay"):
			continue
		print("DEV_SMOKE %s > %s" % [e["section"], label])
		match e["kind"]:
			"action":
				_run(e, e["fn"])
			"toggle":
				var v := bool(_value(e))
				(e["set"] as Callable).call(not v)
				await get_tree().process_frame
				(e["set"] as Callable).call(v)
			"slider":
				var v := float(_value(e))
				(e["set"] as Callable).call(float(e["min"]))
				(e["set"] as Callable).call(float(e["max"]))
				await get_tree().process_frame
				(e["set"] as Callable).call(v)
			"choice":
				var opts: Variant = e["options"]
				if opts is Callable:
					opts = (opts as Callable).call()
				if not (opts as Array).is_empty():
					_run(e, func() -> Variant: return (e["fn"] as Callable).call(0))
		n += 1
		await get_tree().process_frame
	await get_tree().create_timer(1.0).timeout
	print("DEV_SMOKE done: %d entries in %s" % [n, ",".join(sections)])
	get_tree().quit()


# -- registration API -----------------------------------------------------------------

## A button. `fn` takes no arguments; if it returns a String, that is shown
## as feedback at the bottom of the menu.
## `owner` (optional) is the node whose lifetime the entry follows; by
## default it is the object the callable belongs to. DevMenuHook passes the
## registering node, which matters for lambdas that never touch `self`.
func action(section: String, label: String, fn: Callable, help := "", owner: Object = null) -> void:
	_add({"section": section, "label": label, "kind": "action", "fn": fn, "help": help}, owner)


## A checkbox bound to a getter () -> bool and setter (bool).
## `default` (optional) is what its reset button restores; by default it is
## the getter's value at registration.
func toggle(section: String, label: String, getter: Callable, setter: Callable, help := "",
		default: Variant = null, owner: Object = null) -> void:
	_add({"section": section, "label": label, "kind": "toggle", "get": getter, "set": setter,
			"help": help, "default": default}, owner)


## A slider bound to a getter () -> float and setter (float).
## `default` (optional) is what its reset button restores; by default it is
## the getter's value at registration.
func slider(section: String, label: String, getter: Callable, setter: Callable,
		min_v: float, max_v: float, step := 0.01, help := "", default: Variant = null, owner: Object = null) -> void:
	_add({"section": section, "label": label, "kind": "slider", "get": getter, "set": setter,
			"min": min_v, "max": max_v, "step": step, "help": help, "default": default}, owner)


## Puts every toggle and slider in `section` (all sections if empty) back to
## its default. Returns how many entries changed.
func reset_to_defaults(section := "") -> int:
	var n := 0
	for e in _entries:
		if _alive(e) and e.has("default") and (section == "" or e["section"] == section):
			if not _is_default(e):
				_reset(e)
				n += 1
	return n


## A dropdown of `options`, plus a Go button that calls `fn(index)`.
## `options` may be a Callable returning the list, for lists that change.
func choice(section: String, label: String, options: Variant, fn: Callable, help := "", owner: Object = null) -> void:
	_add({"section": section, "label": label, "kind": "choice", "options": options, "fn": fn, "help": help}, owner)


## Removes every entry that `owner` registered (called for you when it is freed).
func remove_owner(owner: Object) -> void:
	var id := owner.get_instance_id() if is_instance_valid(owner) else 0
	_entries = _entries.filter(func(e: Dictionary) -> bool: return e["owner_id"] != id)
	_dirty = true


func is_open() -> bool:
	return _open


## Shows a line of feedback at the bottom of the menu (and prints it).
func say(text: String) -> void:
	print("[dev] ", text)
	if _log:
		_log.text = text
		_log_t = 4.0


func open() -> void:
	if _open:
		return
	_open = true
	_prev_mouse = Input.get_mouse_mode()
	Input.set_mouse_mode(Input.MOUSE_MODE_VISIBLE)
	_was_paused = get_tree().paused
	_apply_pause()
	_rebuild()
	_root.visible = true
	opened.emit()


func close() -> void:
	if not _open:
		return
	_open = false
	_root.visible = false
	get_tree().paused = _was_paused
	Input.set_mouse_mode(_prev_mouse if _prev_mouse != Input.MOUSE_MODE_VISIBLE else Input.MOUSE_MODE_CAPTURED)
	closed.emit()


# -- internals ----------------------------------------------------------------------

func _add(e: Dictionary, owner: Object = null) -> void:
	var fn: Callable = e.get("fn", e.get("set", Callable()))
	# Keep the owner's id, not the object: once it's freed, merely reading a
	# stored reference into a typed variable is a script error.
	var o: Object = owner if owner else (fn.get_object() if fn.is_valid() else null)
	e["owner_id"] = o.get_instance_id() if o else 0
	var explicit_default := e.has("default") and e["default"] != null
	if e.has("default") and not explicit_default:
		e["default"] = _value(e)
	# Same section + label again replaces the old entry (a system re-added).
	for i in _entries.size():
		var old: Dictionary = _entries[i]
		if old["section"] == e["section"] and old["label"] == e["label"]:
			# A live system registering again keeps its original default, so
			# a value tweaked before the re-registration doesn't become it.
			if not explicit_default and old.has("default") and _alive(old) and old["owner_id"] == e["owner_id"]:
				e["default"] = old["default"]
			_entries[i] = e
			_dirty = true
			return
	_entries.append(e)
	if _section == "":
		_section = e["section"]
	_dirty = true


func _alive(e: Dictionary) -> bool:
	var id: int = e["owner_id"]
	return id == 0 or is_instance_id_valid(id)


## Current value of a toggle (bool) or slider (float).
func _value(e: Dictionary) -> Variant:
	var v: Variant = (e["get"] as Callable).call()
	return bool(v) if e["kind"] == "toggle" else float(v)


func _is_default(e: Dictionary) -> bool:
	var cur: Variant = _value(e)
	if e["kind"] == "toggle":
		return cur == bool(e["default"])
	var tol := maxf(float(e["step"]) * 0.5, 0.0001) if float(e["step"]) > 0.0 else 0.0001
	return absf(float(cur) - float(e["default"])) <= tol


func _reset(e: Dictionary) -> void:
	var d: Variant = bool(e["default"]) if e["kind"] == "toggle" else float(e["default"])
	_run(e, func() -> Variant: return (e["set"] as Callable).call(d))


func _apply_pause() -> void:
	if _open:
		get_tree().paused = pause_while_open or _was_paused


func _input(event: InputEvent) -> void:
	if event is InputEventKey and event.pressed and not event.echo:
		var k := (event as InputEventKey).physical_keycode
		if k in TOGGLE_KEYS:
			if _open:
				close()
			else:
				open()
			get_viewport().set_input_as_handled()
		elif _open and k == KEY_ESCAPE:
			close()
			get_viewport().set_input_as_handled()


func _process(delta: float) -> void:
	if _log_t > 0.0:
		_log_t -= delta
		if _log_t <= 0.0:
			_log.text = ""
	if not _open:
		return
	if _dirty:
		_rebuild()
	for r in _refreshers:
		r.call()


func _sections() -> PackedStringArray:
	var out := PackedStringArray()
	for e in _entries:
		if _alive(e) and not out.has(e["section"]):
			out.append(e["section"])
	return out


func _rebuild() -> void:
	_dirty = false
	_entries = _entries.filter(_alive)
	for c in _tabs.get_children():
		c.queue_free()
	for c in _list.get_children():
		c.queue_free()
	_refreshers.clear()
	var secs := _sections()
	if not secs.has(_section) and not secs.is_empty():
		_section = secs[0]
	for s in secs:
		var b := Button.new()
		b.text = s
		b.toggle_mode = true
		b.button_pressed = s == _section
		b.alignment = HORIZONTAL_ALIGNMENT_LEFT
		b.focus_mode = Control.FOCUS_ALL
		b.pressed.connect(func() -> void:
			_section = s
			_rebuild())
		_tabs.add_child(b)
	_title.text = _section
	var resettable: Array[Dictionary] = []
	for e in _entries:
		if e["section"] == _section:
			_list.add_child(_row(e))
			if e.has("default"):
				resettable.append(e)
	_reset_all.visible = not resettable.is_empty()
	_refreshers.append(func() -> void:
		_reset_all.disabled = resettable.all(func(x: Dictionary) -> bool: return not _alive(x) or _is_default(x)))


func _row(e: Dictionary) -> Control:
	var row := HBoxContainer.new()
	row.add_theme_constant_override("separation", 10)
	if e["help"] != "":
		row.tooltip_text = e["help"]
	match e["kind"]:
		"action":
			var b := Button.new()
			b.text = e["label"]
			b.size_flags_horizontal = Control.SIZE_EXPAND_FILL
			b.alignment = HORIZONTAL_ALIGNMENT_LEFT
			b.tooltip_text = e["help"]
			b.pressed.connect(func() -> void: _run(e, func() -> Variant: return (e["fn"] as Callable).call()))
			row.add_child(b)
			row.add_child(_reset_spacer())
		"toggle":
			var c := CheckButton.new()
			c.text = e["label"]
			c.size_flags_horizontal = Control.SIZE_EXPAND_FILL
			c.button_pressed = bool((e["get"] as Callable).call())
			c.toggled.connect(func(v: bool) -> void: _run(e, func() -> Variant: return (e["set"] as Callable).call(v)))
			row.add_child(c)
			_refreshers.append(func() -> void:
				if is_instance_valid(c) and _alive(e):
					c.set_pressed_no_signal(bool((e["get"] as Callable).call())))
			row.add_child(_reset_button(e))
		"slider":
			var l := Label.new()
			l.text = e["label"]
			l.custom_minimum_size.x = 170
			row.add_child(l)
			var s := HSlider.new()
			s.min_value = e["min"]
			s.max_value = e["max"]
			s.step = e["step"]
			s.size_flags_horizontal = Control.SIZE_EXPAND_FILL
			s.size_flags_vertical = Control.SIZE_SHRINK_CENTER
			s.value = float((e["get"] as Callable).call())
			var v := Label.new()
			v.custom_minimum_size.x = 56
			v.horizontal_alignment = HORIZONTAL_ALIGNMENT_RIGHT
			s.value_changed.connect(func(x: float) -> void: _run(e, func() -> Variant: return (e["set"] as Callable).call(x)))
			row.add_child(s)
			row.add_child(v)
			_refreshers.append(func() -> void:
				if is_instance_valid(s) and _alive(e):
					var cur := float((e["get"] as Callable).call())
					if not s.has_focus() or not Input.is_mouse_button_pressed(MOUSE_BUTTON_LEFT):
						s.set_value_no_signal(cur)
					v.text = "%.2f" % cur)
			row.add_child(_reset_button(e))
		"choice":
			var l := Label.new()
			l.text = e["label"]
			l.custom_minimum_size.x = 170
			row.add_child(l)
			var o := OptionButton.new()
			o.size_flags_horizontal = Control.SIZE_EXPAND_FILL
			var opts: Variant = e["options"]
			if opts is Callable:
				opts = (opts as Callable).call()
			for item in opts:
				o.add_item(str(item))
			row.add_child(o)
			var go := Button.new()
			go.text = "Go"
			go.pressed.connect(func() -> void:
				if o.selected >= 0:
					_run(e, func() -> Variant: return (e["fn"] as Callable).call(o.selected)))
			row.add_child(go)
			row.add_child(_reset_spacer())
	return row


const RESET_SIZE := Vector2(26, 26)


## The small circular-arrow button at the end of a toggle or slider row. It
## is dimmed and inert while the value is already the default.
func _reset_button(e: Dictionary) -> Button:
	var b := Button.new()
	b.flat = true
	b.custom_minimum_size = RESET_SIZE
	b.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	b.focus_mode = Control.FOCUS_NONE
	b.mouse_default_cursor_shape = Control.CURSOR_POINTING_HAND
	var dv: Variant = e["default"]
	var shown: String = ("on" if bool(dv) else "off") if e["kind"] == "toggle" else "%.2f" % float(dv)
	b.tooltip_text = "Reset to default (%s)" % shown
	b.draw.connect(func() -> void: _draw_reset_icon(b))
	b.pressed.connect(func() -> void:
		_reset(e)
		say("%s: %s reset to %s" % [e["section"], e["label"], shown]))
	_refreshers.append(func() -> void:
		if is_instance_valid(b) and _alive(e):
			var at := _is_default(e)
			if b.disabled != at:
				b.disabled = at
				b.queue_redraw())
	b.disabled = _is_default(e)
	return b


## Keeps action and choice rows lined up with the reset column.
func _reset_spacer() -> Control:
	var c := Control.new()
	c.custom_minimum_size = RESET_SIZE
	c.mouse_filter = Control.MOUSE_FILTER_IGNORE
	return c


## A circular "refresh" arrow, drawn so it needs no icon asset or font glyph.
func _draw_reset_icon(b: Button) -> void:
	var col := Color(0.42, 0.42, 0.45, 0.6) if b.disabled else (
			Color(0.95, 0.5, 0.42) if b.is_hovered() else Color(0.85, 0.82, 0.75))
	var c := b.size * 0.5
	var r := minf(b.size.x, b.size.y) * 0.3
	# Arc from the top, clockwise most of the way round, leaving a gap.
	var a0 := -PI * 0.5 + 0.55
	var a1 := -PI * 0.5 + TAU - 0.35
	b.draw_arc(c, r, a0, a1, 24, col, 2.0, true)
	# Arrowhead at the start of the arc, pointing back against it, so the
	# arrow reads as turning anticlockwise ("undo").
	var tip := c + Vector2(cos(a0), sin(a0)) * r
	var tangent := Vector2(sin(a0), -cos(a0))   # anticlockwise direction
	var normal := Vector2(cos(a0), sin(a0))
	var h := r * 0.95
	b.draw_colored_polygon(PackedVector2Array([
		tip + tangent * h * 0.6,
		tip - tangent * h * 0.4 + normal * h * 0.6,
		tip - tangent * h * 0.4 - normal * h * 0.6,
	]), col)


func _run(e: Dictionary, fn: Callable) -> void:
	if not _alive(e):
		_dirty = true
		return
	var r: Variant = fn.call()
	if r is String and r != "":
		say(r)
	elif e["kind"] == "action":
		say("%s: %s" % [e["section"], e["label"]])


func _build_ui() -> void:
	_root = Control.new()
	_root.set_anchors_preset(Control.PRESET_FULL_RECT)
	_root.mouse_filter = Control.MOUSE_FILTER_IGNORE
	add_child(_root)
	var panel := PanelContainer.new()
	panel.set_anchors_preset(Control.PRESET_LEFT_WIDE)
	panel.offset_left = 16
	panel.offset_top = 16
	panel.offset_bottom = -16
	panel.custom_minimum_size.x = 620
	var sb := StyleBoxFlat.new()
	sb.bg_color = Color(0.04, 0.045, 0.055, 0.92)
	sb.border_color = Color(0.55, 0.12, 0.1, 0.9)
	sb.border_width_left = 3
	sb.content_margin_left = 14
	sb.content_margin_right = 14
	sb.content_margin_top = 12
	sb.content_margin_bottom = 12
	sb.corner_radius_top_right = 4
	sb.corner_radius_bottom_right = 4
	panel.add_theme_stylebox_override("panel", sb)
	_root.add_child(panel)
	var v := VBoxContainer.new()
	v.add_theme_constant_override("separation", 8)
	panel.add_child(v)
	var head := Label.new()
	head.text = "DEV MENU   (F1 / ` to close)"
	head.add_theme_color_override("font_color", Color(0.85, 0.35, 0.3))
	v.add_child(head)
	var h := HBoxContainer.new()
	h.size_flags_vertical = Control.SIZE_EXPAND_FILL
	h.add_theme_constant_override("separation", 12)
	v.add_child(h)
	var tab_scroll := ScrollContainer.new()
	tab_scroll.custom_minimum_size.x = 150
	tab_scroll.horizontal_scroll_mode = ScrollContainer.SCROLL_MODE_DISABLED
	h.add_child(tab_scroll)
	_tabs = VBoxContainer.new()
	_tabs.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	tab_scroll.add_child(_tabs)
	var right := VBoxContainer.new()
	right.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	h.add_child(right)
	var title_row := HBoxContainer.new()
	right.add_child(title_row)
	_title = Label.new()
	_title.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_title.add_theme_font_size_override("font_size", 20)
	_title.add_theme_color_override("font_color", Color(0.9, 0.86, 0.78))
	title_row.add_child(_title)
	_reset_all = Button.new()
	_reset_all.text = "Reset section"
	_reset_all.flat = true
	_reset_all.focus_mode = Control.FOCUS_NONE
	_reset_all.tooltip_text = "Put every toggle and slider in this section back to its default"
	_reset_all.pressed.connect(func() -> void:
		var n := reset_to_defaults(_section)
		say("%s: reset %d setting%s to default" % [_section, n, "" if n == 1 else "s"]))
	title_row.add_child(_reset_all)
	var scroll := ScrollContainer.new()
	scroll.size_flags_vertical = Control.SIZE_EXPAND_FILL
	scroll.horizontal_scroll_mode = ScrollContainer.SCROLL_MODE_DISABLED
	right.add_child(scroll)
	_list = VBoxContainer.new()
	_list.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_list.add_theme_constant_override("separation", 6)
	scroll.add_child(_list)
	_log = Label.new()
	_log.add_theme_color_override("font_color", Color(0.7, 0.8, 0.65))
	_log.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	v.add_child(_log)
	# The feedback line stays visible with the menu closed, too.
	_log.reparent(self)
	_log.set_anchors_preset(Control.PRESET_BOTTOM_LEFT)
	_log.position = Vector2(20, -40)
	_log.offset_top = -40
	_log.offset_bottom = -16
	_log.offset_left = 20
	_log.offset_right = 900
