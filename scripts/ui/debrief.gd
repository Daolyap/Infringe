class_name Debrief
extends CanvasLayer
## After an assignment (PLAN D25): the rank, large; what you did; the
## essence it paid; how far your corruption moved; and the handler's verdict,
## spoken. Beam up (back to the ship) or stay down and roam. The game waits
## while it shows.

const TEAL := Color(0.35, 0.95, 0.8)
const RANK_COLOURS := {"S": Color(1.0, 0.85, 0.4), "A": Color(0.35, 0.95, 0.8), "B": Color(0.7, 0.85, 1.0),
	"C": Color(0.8, 0.8, 0.8), "D": Color(0.6, 0.6, 0.6), "F": Color(1.0, 0.3, 0.3)}

var last_text := ""
var _head: Label
var _title: Label
var _rank: Label
var _stats: Label
var _verdict: Label
var _up: Button


func _ready() -> void:
	layer = 19
	process_mode = Node.PROCESS_MODE_ALWAYS
	visible = false
	_build()


func show_result(st: ScenarioState, essence_got: int, essence_total: int) -> void:
	var won := st.state == "won" or st.state == "over"
	_head.text = "ASSIGNMENT COMPLETE" if st.state == "won" else ("ASSIGNMENT ENDED" if st.state == "over" else "ASSIGNMENT FAILED")
	_head.add_theme_color_override("font_color", TEAL if won else Color(1.0, 0.4, 0.4))
	_title.text = st.title().to_upper()
	var rk := st.rank()
	_rank.text = rk
	_rank.add_theme_color_override("font_color", RANK_COLOURS.get(rk, Color.WHITE))
	var parts: PackedStringArray = ["Score  %d" % st.score]
	if st.has_targets():
		parts.append("Target  %d / %d" % [st.targets - st.remaining(), st.targets])
	parts.append("Innocents  %d" % int(st.counts.get("innocent_kill", 0)))
	parts.append("Enforcers  %d" % int(st.counts.get("police_kill", 0)))
	if int(st.counts.get("collapse", 0)) > 0:
		parts.append("Structures  %d" % int(st.counts.get("collapse", 0)))
	var lines := "   ".join(parts)
	if st.state == "won":
		lines += "\nTime left  " + st.clock_text()
	var cs := get_tree().get_first_node_in_group("conscience") as Conscience
	if cs:
		lines += "\nResonance  %+.0f  ->  %+.0f  (%s)" % [st.corruption_start, cs.morality.value, cs.morality.stage()]
	lines += "\n\n+%d souls   (%d held)" % [essence_got, essence_total]
	lines += "\nSeed %d" % st.seed_value
	_stats.text = lines
	var deb: Array = (st.def.get("debrief", {}) as Dictionary).get(st.state, [])
	_verdict.text = ""
	if not deb.is_empty():
		var line: String = deb[int(FxRng.randf() * deb.size()) % deb.size()]
		_verdict.text = "\"%s\"" % line
		var h := get_tree().get_first_node_in_group("handler") as Handler
		if h:
			h.speak("debrief-%s-%s" % [st.id, st.state], line, false)  # the panel shows it
	last_text = "%s\n%s\n%s\n%s" % [_head.text, _title.text, rk, lines]
	visible = true
	if not OS.has_environment("INF_FIXED_FPS"):
		get_tree().paused = true  # scripted runs (tests, tools) keep going
	Input.mouse_mode = Input.MOUSE_MODE_VISIBLE
	_up.grab_focus.call_deferred()


func close() -> void:
	visible = false
	get_tree().paused = false
	if DisplayServer.get_name() != "headless" and not OS.has_environment("INF_FIXED_FPS"):
		Input.mouse_mode = Input.MOUSE_MODE_CAPTURED


func _unhandled_input(event: InputEvent) -> void:
	if not visible:
		return
	if event.is_action_pressed("pause"):
		close()
		get_viewport().set_input_as_handled()
	elif event.is_action_pressed("interact"):
		_beam_up()
		get_viewport().set_input_as_handled()


func _beam_up() -> void:
	close()
	var v := Voyage.of(get_tree())
	if v:
		v.board()


func _build() -> void:
	var root := Control.new()
	root.set_anchors_preset(Control.PRESET_FULL_RECT)
	add_child(root)
	var dim := ColorRect.new()
	dim.color = Color(0.0, 0.02, 0.03, 0.7)
	dim.set_anchors_preset(Control.PRESET_FULL_RECT)
	root.add_child(dim)
	root.theme = Organ.theme()
	# A membrane behind the verdict, breathing.
	var back := PanelContainer.new()
	Organ.dress_panel(back, 9.0)
	back.set_anchors_preset(Control.PRESET_CENTER)
	back.custom_minimum_size = Vector2(840, 0)
	back.grow_horizontal = Control.GROW_DIRECTION_BOTH
	back.grow_vertical = Control.GROW_DIRECTION_BOTH
	root.add_child(back)
	var col := VBoxContainer.new()
	col.set_anchors_preset(Control.PRESET_CENTER)
	col.custom_minimum_size = Vector2(760, 0)
	col.grow_horizontal = Control.GROW_DIRECTION_BOTH
	col.grow_vertical = Control.GROW_DIRECTION_BOTH
	col.add_theme_constant_override("separation", 8)
	back.add_child(col)
	_head = _label("", 18, TEAL)
	col.add_child(_head)
	_title = _label("", 30, Color(0.95, 0.97, 0.96))
	col.add_child(_title)
	_rank = _label("", 120, Color.WHITE)
	col.add_child(_rank)
	_stats = _label("", 17, Color(0.82, 0.86, 0.85))
	col.add_child(_stats)
	_verdict = _label("", 19, Color(0.85, 0.7, 1.0))
	col.add_child(_verdict)
	var row := HBoxContainer.new()
	row.alignment = BoxContainer.ALIGNMENT_CENTER
	row.add_theme_constant_override("separation", 20)
	_up = Button.new()
	_up.text = "  Beam up  [E]  "
	Organ.dress_button(_up, 26)
	_up.pressed.connect(_beam_up)
	row.add_child(_up)
	var stay := Button.new()
	stay.text = "  Stay down  [Esc]  "
	Organ.dress_button(stay, 26)
	stay.pressed.connect(close)
	row.add_child(stay)
	col.add_child(row)


func _label(t: String, size: int, c: Color) -> Label:
	var l := Label.new()
	l.text = t
	l.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	Organ.dress_label(l, size + 3, c, "bold" if size >= 24 else "semibold")
	l.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	return l
