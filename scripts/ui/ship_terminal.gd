class_name ShipTerminal
extends CanvasLayer
## The holo-table's interface aboard the ship (PLAN D25): assignments on the
## left (title, sanction, best rank), the chosen one's briefing on the right
## with its reward and an optional seed; the SKILL TREE tab spends essence
## (Augments: branches, power unlocks). Accepting arms the beam pad and the handler briefs
## you. Our own UI in the ship's teal; no theme assets.

const TEAL := Color(0.35, 0.95, 0.8)
const DIM := Color(0.55, 0.75, 0.72)
const RED := Color(1.0, 0.4, 0.4)

var selected := ""
var _list: VBoxContainer
var _title: Label
var _brief: Label
var _briefing: Label
var _reward: Label
var _seed: LineEdit
var _accept: Button
var _essence: Label
var _aug_row: HBoxContainer
var _tab_body: HBoxContainer
var _tree_box: VBoxContainer
var _tab_a: Button
var _tab_t: Button


func _ready() -> void:
	layer = 18
	visible = false
	_build()


func open() -> void:
	var v := Voyage.of(get_tree())
	if v == null:
		return
	visible = true
	Input.mouse_mode = Input.MOUSE_MODE_VISIBLE
	var pl := get_tree().get_first_node_in_group("player") as Reaper
	if pl:
		pl.input_locked = true
	var h := get_tree().get_first_node_in_group("handler") as Handler
	if h:
		h.say("terminal")
	_refresh()
	if selected == "":
		var ids := ordered_ids()
		if not ids.is_empty():
			select(ids[0])
	else:
		select(selected)


func close() -> void:
	if not visible:
		return
	visible = false
	var pl := get_tree().get_first_node_in_group("player") as Reaper
	if pl:
		pl.input_locked = false
	if DisplayServer.get_name() != "headless" and not OS.has_environment("INF_FIXED_FPS"):
		Input.mouse_mode = Input.MOUSE_MODE_CAPTURED


func _unhandled_input(event: InputEvent) -> void:
	if visible and (event.is_action_pressed("pause") or event.is_action_pressed("interact")):
		close()
		get_viewport().set_input_as_handled()


## Assignments in their "order" (sanctioned first).
static func ordered_ids() -> PackedStringArray:
	var ids := Array(ScenarioState.ids())
	ids.sort_custom(func(a: String, b: String) -> bool:
		return int(ScenarioState.load_def(a).get("order", 50)) < int(ScenarioState.load_def(b).get("order", 50)))
	return PackedStringArray(ids)


func select(id: String) -> void:
	selected = id
	var d := ScenarioState.load_def(id)
	_title.text = str(d.get("title", id)).to_upper()
	_brief.text = str(d.get("brief", ""))
	var lines: Array = d.get("briefing", [])
	_briefing.text = "\n".join(PackedStringArray(lines))
	var best: Dictionary = (Profile.read().get("best", {}) as Dictionary).get(id, {})
	var t := "Reward  %d essence (rank B; S pays x1.6)" % int(d.get("essence", 100))
	t += "    Time  %d:%02d" % [int(d.get("time_s", 120)) / 60, int(d.get("time_s", 120)) % 60]
	if not best.is_empty():
		t += "    Best  %d, rank %s" % [int(best.get("score", 0)), str(best.get("rank", "?"))]
	if not bool(d.get("sanctioned", true)):
		t += "\nUNSANCTIONED: the harvesters did not ask for this."
	_reward.text = t
	_accept.text = "Accept: " + str(d.get("title", id))
	for b in _list.get_children():
		if b is Button:
			(b as Button).button_pressed = b.get_meta("id", "") == id


func _accept_pressed() -> void:
	var v := Voyage.of(get_tree())
	if v == null or selected == "":
		return
	var text := _seed.text.strip_edges()
	v.accept(selected, int(text) if text.is_valid_int() else -1)
	close()


func _refresh() -> void:
	for c in _list.get_children():
		c.queue_free()
	# The campaign: how far the story has come, and what moves it on.
	var hh := get_tree().get_first_node_in_group("handler") as Handler
	if hh:
		var pr := hh.progress()
		var nb: Dictionary = pr[2]
		var line := "CAMPAIGN  %d / %d" % [pr[0], pr[1]]
		if not nb.is_empty():
			line += "\nNext: " + hh.condition_text(nb.get("when", {}))
		var cl := _label(line, 13, Color(0.85, 0.7, 1.0))
		_list.add_child(cl)
	var best: Dictionary = Profile.read().get("best", {})
	for id in ordered_ids():
		var d := ScenarioState.load_def(id)
		var t := str(d.get("title", id))
		if not bool(d.get("sanctioned", true)):
			t += "  (unsanctioned)"
		if best.has(id):
			t += "   [%s]" % str((best[id] as Dictionary).get("rank", "?"))
		var sid: String = id
		var lock := str(d.get("locked_until", ""))
		var h := get_tree().get_first_node_in_group("handler") as Handler
		var locked := lock != "" and h != null and not h.beat_seen(lock)
		if locked:
			var why := h.condition_text(h.beat(lock).get("when", {})) if h else ""
			t = str(d.get("title", id)) + "   [sealed: " + why + "]"
		var b := _button(t, func() -> void: select(sid))
		b.disabled = locked
		b.toggle_mode = true
		b.set_meta("id", id)
		_list.add_child(b)
	_list.add_child(_button("Descend without an assignment", func() -> void:
		var v := Voyage.of(get_tree())
		if v:
			v.pending = {}
			v.ship.set_pad_armed(false)
		close()))
	_refresh_augments()


func _refresh_augments() -> void:
	var v := Voyage.of(get_tree())
	if v == null:
		return
	_essence.text = "ESSENCE  %d" % v.essence
	for c in _aug_row.get_children():
		c.queue_free()
	# The skill tree: a column per branch, its nodes top to bottom (a node
	# opens once the ones it needs are bought).
	for br: String in Augments.BRANCHES:
		var colv := VBoxContainer.new()
		colv.custom_minimum_size = Vector2(160, 0)
		colv.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		colv.add_theme_constant_override("separation", 6)
		colv.add_child(_label(br, 13, Color(0.85, 0.7, 1.0)))
		for id in Augments.branch(br):
			colv.add_child(_card(v, id))
		_aug_row.add_child(colv)


func _card(v: Voyage, id: String) -> Control:
	var def: Dictionary = Augments.DEFS[id]
	var lvl := int(v.augments.get(id, 0))
	var open := Augments.available(v.augments, id)
	var card := VBoxContainer.new()
	card.add_theme_constant_override("separation", 2)
	var unlock := str(def.get("unlock", ""))
	var col := TEAL if open else Color(0.4, 0.5, 0.5)
	if unlock != "" and lvl > 0:
		col = Color(1.0, 0.85, 0.4)
	card.add_child(_label(str(def["title"]).to_upper(), 13, col))
	if unlock == "":
		var pips := ""
		for i in Augments.max_level(id):
			pips += "■ " if i < lvl else "□ "
		card.add_child(_label(pips, 12, col))
	var tx := _label(str(def["text"]), 11, DIM if open else Color(0.35, 0.42, 0.42))
	card.add_child(tx)
	var c := Augments.cost(id, lvl)
	var aid: String = id
	var label := ("Unlocked" if unlock != "" else "Max") if c < 0 else ("Needs %s" % ", ".join(_titles(def.get("requires", []))) if not open else ("%s  %d" % ["Unlock" if unlock != "" else "Augment", c]))
	var b := _button(label, func() -> void:
		var st := {"essence": v.essence, "augments": v.augments}
		if Augments.buy(st, aid):
			v.essence = int(st["essence"])
			v.augments = st["augments"]
			v.save()
			Sfx.at(self, "tk_push", Vector3.ZERO, {"pitch": 1.6})
		_refresh_augments())
	b.add_theme_font_size_override("font_size", 12)
	b.disabled = c < 0 or v.essence < c or not open
	card.add_child(b)
	return card


func _titles(ids: Array) -> PackedStringArray:
	var out := PackedStringArray()
	for i: String in ids:
		out.append(str(Augments.DEFS[i]["title"]))
	return out


func _tab(tree: bool) -> void:
	_tab_body.visible = not tree
	_tree_box.visible = tree
	_tab_a.button_pressed = not tree
	_tab_t.button_pressed = tree


func _build() -> void:
	var root := Control.new()
	root.set_anchors_preset(Control.PRESET_FULL_RECT)
	add_child(root)
	var dim := ColorRect.new()
	dim.color = Color(0.0, 0.03, 0.04, 0.55)
	dim.set_anchors_preset(Control.PRESET_FULL_RECT)
	root.add_child(dim)
	var panel := PanelContainer.new()
	var sb := StyleBoxFlat.new()
	sb.bg_color = Color(0.02, 0.07, 0.08, 0.92)
	sb.border_color = Color(TEAL, 0.7)
	sb.set_border_width_all(1)
	sb.border_width_top = 3
	sb.set_content_margin_all(20)
	sb.corner_radius_top_left = 2
	panel.add_theme_stylebox_override("panel", sb)
	panel.set_anchors_preset(Control.PRESET_CENTER)
	panel.custom_minimum_size = Vector2(1060, 0)
	panel.grow_horizontal = Control.GROW_DIRECTION_BOTH
	panel.grow_vertical = Control.GROW_DIRECTION_BOTH
	root.add_child(panel)
	var col := VBoxContainer.new()
	col.add_theme_constant_override("separation", 10)
	panel.add_child(col)
	var head := HBoxContainer.new()
	var ht := _label("HARVEST DIRECTIVES", 24, TEAL)
	ht.autowrap_mode = TextServer.AUTOWRAP_OFF
	head.add_child(ht)
	var sp := Control.new()
	sp.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	head.add_child(sp)
	_essence = _label("", 20, Color(0.85, 0.7, 1.0))
	_essence.autowrap_mode = TextServer.AUTOWRAP_OFF
	head.add_child(_essence)
	col.add_child(head)
	var tabs := HBoxContainer.new()
	tabs.add_theme_constant_override("separation", 8)
	_tab_a = _button("DIRECTIVES", func() -> void: _tab(false))
	_tab_a.toggle_mode = true
	_tab_t = _button("SKILL TREE", func() -> void: _tab(true))
	_tab_t.toggle_mode = true
	tabs.add_child(_tab_a)
	tabs.add_child(_tab_t)
	col.add_child(tabs)
	var body := HBoxContainer.new()
	_tab_body = body
	body.add_theme_constant_override("separation", 24)
	body.size_flags_vertical = Control.SIZE_EXPAND_FILL
	col.add_child(body)
	_list = VBoxContainer.new()
	_list.custom_minimum_size = Vector2(320, 0)
	_list.add_theme_constant_override("separation", 4)
	body.add_child(_list)
	var detail := VBoxContainer.new()
	detail.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	detail.add_theme_constant_override("separation", 10)
	body.add_child(detail)
	_title = _label("", 24, Color(0.95, 0.97, 0.96))
	detail.add_child(_title)
	_brief = _label("", 16, TEAL)
	detail.add_child(_brief)
	_briefing = _label("", 15, Color(0.8, 0.82, 0.82))
	detail.add_child(_briefing)
	_reward = _label("", 14, DIM)
	detail.add_child(_reward)
	var seed_row := HBoxContainer.new()
	seed_row.add_theme_constant_override("separation", 10)
	var sl := _label("Seed", 14, DIM)
	sl.autowrap_mode = TextServer.AUTOWRAP_OFF
	seed_row.add_child(sl)
	_seed = LineEdit.new()
	_seed.placeholder_text = "blank: a new one (type one to replay or share)"
	_seed.custom_minimum_size = Vector2(340, 0)
	seed_row.add_child(_seed)
	detail.add_child(seed_row)
	_accept = _button("Accept", _accept_pressed)
	_accept.add_theme_font_size_override("font_size", 20)
	detail.add_child(_accept)
	_tree_box = VBoxContainer.new()
	_tree_box.visible = false
	_tree_box.add_child(_label("Spend essence on the vessel. A node opens once the ones above it are bought; gold nodes open a power.", 13, DIM))
	_aug_row = HBoxContainer.new()
	_aug_row.add_theme_constant_override("separation", 12)
	_tree_box.add_child(_aug_row)
	col.add_child(_tree_box)
	_tab_a.button_pressed = true
	col.add_child(_label("E or Esc to close", 12, DIM))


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
	b.add_theme_font_size_override("font_size", 16)
	var n := StyleBoxFlat.new()
	n.bg_color = Color(0.03, 0.12, 0.12, 0.9)
	n.border_color = Color(TEAL, 0.35)
	n.set_border_width_all(1)
	n.set_content_margin_all(6)
	var h := n.duplicate() as StyleBoxFlat
	h.bg_color = Color(0.06, 0.22, 0.2, 0.95)
	h.border_color = Color(TEAL, 0.9)
	var p := h.duplicate() as StyleBoxFlat
	p.border_width_left = 4
	b.add_theme_stylebox_override("normal", n)
	b.add_theme_stylebox_override("hover", h)
	b.add_theme_stylebox_override("pressed", p)
	b.add_theme_stylebox_override("focus", h)
	b.add_theme_stylebox_override("disabled", n)
	b.add_theme_color_override("font_color", Color(0.85, 0.95, 0.92))
	b.add_theme_color_override("font_disabled_color", Color(0.4, 0.5, 0.5))
	b.pressed.connect(func() -> void: Sfx.at(self, "ui_click"))
	b.pressed.connect(fn)
	return b
