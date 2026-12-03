class_name NukePad
extends CanvasLayer
## The nuke's arming keypad (owner, 2026-12-02: "the nuke should have a
## password on it, 1337; if entered, an Easter egg plays"). Four digits by
## click or keyboard; Enter (or the fourth digit) tries the code. Wrong:
## ACCESS DENIED. Right: NukeEnding. Esc / E closes.

signal armed

const CODE := "1337"
const AMBER := Color(1.0, 0.8, 0.25)
const RED := Color(1.0, 0.35, 0.3)

var entry := ""
var tries := 0
var _display: Label
var _status: Label


func _ready() -> void:
	layer = 18
	visible = false
	var dim := ColorRect.new()
	dim.color = Color(0, 0, 0, 0.55)
	dim.set_anchors_preset(Control.PRESET_FULL_RECT)
	add_child(dim)
	var panel := PanelContainer.new()
	var sb := StyleBoxFlat.new()
	sb.bg_color = Color(0.09, 0.1, 0.07)
	sb.border_color = AMBER.darkened(0.3)
	sb.set_border_width_all(3)
	sb.set_content_margin_all(22)
	panel.add_theme_stylebox_override("panel", sb)
	panel.set_anchors_preset(Control.PRESET_CENTER)
	panel.custom_minimum_size = Vector2(340, 0)
	add_child(panel)
	var col := VBoxContainer.new()
	col.add_theme_constant_override("separation", 10)
	panel.add_child(col)
	var title := Label.new()
	title.text = "SPECIMEN 006: ARMING PANEL"
	title.add_theme_color_override("font_color", AMBER)
	title.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	col.add_child(title)
	_display = Label.new()
	_display.add_theme_font_size_override("font_size", 44)
	_display.add_theme_color_override("font_color", AMBER)
	_display.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	col.add_child(_display)
	var grid := GridContainer.new()
	grid.columns = 3
	grid.add_theme_constant_override("h_separation", 8)
	grid.add_theme_constant_override("v_separation", 8)
	col.add_child(grid)
	for k in ["1", "2", "3", "4", "5", "6", "7", "8", "9", "CLR", "0", "ENT"]:
		var b := Button.new()
		b.text = k
		b.custom_minimum_size = Vector2(96, 56)
		b.focus_mode = Control.FOCUS_NONE
		b.pressed.connect(func() -> void: press(k))
		grid.add_child(b)
	_status = Label.new()
	_status.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	_status.text = "ENTER ARMING CODE"
	_status.add_theme_color_override("font_color", AMBER.darkened(0.2))
	col.add_child(_status)
	_show()


func open() -> void:
	visible = true
	entry = ""
	_status.text = "ENTER ARMING CODE"
	_show()
	Input.mouse_mode = Input.MOUSE_MODE_VISIBLE
	var pl := get_tree().get_first_node_in_group("player") as Reaper
	if pl:
		pl.input_locked = true


func close() -> void:
	if not visible:
		return
	visible = false
	var pl := get_tree().get_first_node_in_group("player") as Reaper
	if pl:
		pl.input_locked = false
	if DisplayServer.get_name() != "headless" and not OS.has_environment("INF_FIXED_FPS"):
		Input.mouse_mode = Input.MOUSE_MODE_CAPTURED


## A key: a digit, CLR or ENT. Returns true if the code was right.
func press(k: String) -> bool:
	if k == "CLR":
		entry = ""
	elif k == "ENT":
		return _try()
	elif entry.length() < 4:
		entry += k
		Sfx.at(self, "punch_whiff", Vector3.ZERO, {"pitch": 2.4, "volume_db": -14.0})
		if entry.length() == 4:
			return _try()
	_show()
	return false


func _try() -> bool:
	if entry == CODE:
		_status.text = "ARMED"
		_status.add_theme_color_override("font_color", RED)
		_show()
		close()
		armed.emit()
		return true
	tries += 1
	_status.text = "ACCESS DENIED" if tries < 3 else "ACCESS DENIED. THE OCTOPUS IS WATCHING."
	_status.add_theme_color_override("font_color", RED)
	entry = ""
	_show()
	var h := get_tree().get_first_node_in_group("handler") as Handler
	if h and tries == 2:
		h.speak("nuke_warn", "Leave that alone. It is the only thing of theirs we admire.")
	return false


func _show() -> void:
	var s := ""
	for i in 4:
		s += (entry[i] if i < entry.length() else "_") + (" " if i < 3 else "")
	_display.text = s


func _unhandled_input(event: InputEvent) -> void:
	if not visible:
		return
	if event.is_action_pressed("pause") or event.is_action_pressed("interact"):
		close()
		get_viewport().set_input_as_handled()
		return
	if event is InputEventKey and event.pressed and not event.echo:
		var kc := (event as InputEventKey).keycode
		if kc >= KEY_0 and kc <= KEY_9:
			press(str(kc - KEY_0))
			get_viewport().set_input_as_handled()
		elif kc >= KEY_KP_0 and kc <= KEY_KP_9:
			press(str(kc - KEY_KP_0))
			get_viewport().set_input_as_handled()
		elif kc == KEY_ENTER or kc == KEY_KP_ENTER:
			press("ENT")
			get_viewport().set_input_as_handled()
		elif kc == KEY_BACKSPACE:
			press("CLR")
			get_viewport().set_input_as_handled()
