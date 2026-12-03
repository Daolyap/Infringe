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


## The interface is part of the table (owner: "make the text look like it's
## part of the device in the spaceship"): the UI renders into a SubViewport
## shown on a pane of light over the holo-table (`terminal_screen.gdshader`),
## the view glides in to frame it and the mouse is cast onto the pane. In the
## pixel-art look (the 3D is drawn at ~360 lines) it falls back to a flat
## overlay, which stays readable.
const VIEW := Vector2i(1120, 660)
const PANE_W := 2.3  # metres
const PANE_Y := 2.0  # above the table's floor
const GLIDE_S := 0.55
const FILL := 0.94  # share of the view height the framed pane fills
const FRAME_FOV := 46.0  # a longer lens on the pane: flat, not keystoned
const PANE_OUT := 1.6  # from the table's centre toward you

var diegetic := false
var _sub: SubViewport
var _root: Control
var _dim: ColorRect
var _panel: PanelContainer
var _pane: MeshInstance3D
var _pane_mat: ShaderMaterial
var _fan: MeshInstance3D
var _cam: Camera3D
var _from: Transform3D
var _frame: Transform3D
var _k := 0.0  # 0 = the player's eyes, 1 = framed on the pane
var _target := 0.0


func _ready() -> void:
	layer = 18
	visible = false
	_sub = SubViewport.new()
	_sub.size = VIEW
	_sub.transparent_bg = true
	_sub.handle_input_locally = true
	_sub.gui_disable_input = false
	_sub.render_target_update_mode = SubViewport.UPDATE_DISABLED
	add_child(_sub)
	_build()
	_pane_mat = ShaderMaterial.new()
	_pane_mat.shader = preload("res://shaders/terminal_screen.gdshader")
	_pane_mat.set_shader_parameter("screen", _sub.get_texture())
	_pane_mat.render_priority = 10  # over the table's city hologram
	_pane = MeshInstance3D.new()
	var q := QuadMesh.new()
	q.size = Vector2(PANE_W, PANE_W * VIEW.y / VIEW.x)
	_pane.mesh = q
	_pane.material_override = _pane_mat
	_pane.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
	_pane.visible = false
	add_child(_pane)
	_fan = MeshInstance3D.new()
	var fm := ShaderMaterial.new()
	fm.shader = preload("res://shaders/terminal_beam.gdshader")
	_fan.material_override = fm
	_fan.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
	_fan.visible = false
	add_child(_fan)
	_cam = Camera3D.new()
	add_child(_cam)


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
	diegetic = not Stylise.pixel and v.ship != null and pl != null and pl.camera != null
	_place(v, pl)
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
	_target = 0.0
	var pl := get_tree().get_first_node_in_group("player") as Reaper
	if pl:
		pl.input_locked = false
	if not diegetic:
		_finish_close()
	if DisplayServer.get_name() != "headless" and not OS.has_environment("INF_FIXED_FPS"):
		Input.mouse_mode = Input.MOUSE_MODE_CAPTURED


## Hangs the pane over the table, turned to where you stand, and works out
## where the camera frames it. Flat overlay when not diegetic.
func _place(v: Voyage, pl: Reaper) -> void:
	if _root.get_parent():
		_root.get_parent().remove_child(_root)
	_dim.visible = not diegetic
	if not diegetic:
		_root.scale = Vector2.ONE
		_root.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
		_panel.set_anchors_and_offsets_preset(Control.PRESET_CENTER, Control.PRESET_MODE_MINSIZE)
		add_child(_root)
		return
	# On the pane the membrane fills the glass, edge to edge. The UI lays out
	# at VIEW and is drawn at the screen's own resolution (`ui_k`), so the
	# words stay sharp on a 1440p screen instead of a stretched 660 lines.
	_panel.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT, Control.PRESET_MODE_MINSIZE, 8)
	var k := ui_k()
	_sub.size = Vector2i(Vector2(VIEW) * k)
	_root.set_anchors_preset(Control.PRESET_TOP_LEFT)
	_root.position = Vector2.ZERO
	_root.size = Vector2(VIEW)
	_root.scale = Vector2(k, k)
	_sub.add_child(_root)
	_sub.render_target_update_mode = SubViewport.UPDATE_ALWAYS
	var table := v.ship.at(Mothership.TABLE)
	var to_you := pl.camera.global_position - table
	to_you.y = 0.0
	to_you = to_you.normalized() if to_you.length() > 0.1 else Vector3.BACK
	# At the table's rim on your side, clear of the city hologram.
	var centre := table + to_you * PANE_OUT + Vector3.UP * PANE_Y
	v.ship.show_readouts(false)
	var basis := Basis.looking_at(-to_you, Vector3.UP)  # +Z (the quad's face) toward you
	_pane.global_transform = Transform3D(basis, centre)
	# Far enough that the pane fills ~3/4 of the view height (the table and
	# the ship stay round it).
	var h := PANE_W * VIEW.y / VIEW.x
	var fov := deg_to_rad(FRAME_FOV)
	var aspect := 16.0 / 9.0
	var vp := get_viewport()
	if vp:
		var r := vp.get_visible_rect().size
		aspect = r.x / maxf(r.y, 1.0)
	var d := maxf((h / FILL) / (2.0 * tan(fov * 0.5)), (PANE_W / 0.97) / (2.0 * tan(fov * 0.5) * aspect))
	var eye := centre + to_you * d
	_frame = Transform3D(Basis.looking_at(centre - eye, Vector3.UP), eye)
	_cam.fov = pl.camera.fov
	_from = pl.camera.global_transform
	_cam.global_transform = _from
	_cam.current = true
	_fan.mesh = _fan_mesh(table + to_you * 0.9 + Vector3.UP * 1.1, centre, basis, h)
	_pane.visible = true
	_fan.visible = true
	_target = 1.0


## A trapezoid of light from the table's emitter to the pane's lower edge.
func _fan_mesh(from: Vector3, centre: Vector3, basis: Basis, h: float) -> ArrayMesh:
	var top := centre - basis.y * h * 0.5
	var x := basis.x
	var verts := PackedVector3Array([from - x * 0.12, from + x * 0.12, top + x * PANE_W * 0.5, top - x * PANE_W * 0.5])
	var uvs := PackedVector2Array([Vector2(0.4, 0), Vector2(0.6, 0), Vector2(1, 1), Vector2(0, 1)])
	var arr := []
	arr.resize(Mesh.ARRAY_MAX)
	arr[Mesh.ARRAY_VERTEX] = verts
	arr[Mesh.ARRAY_TEX_UV] = uvs
	arr[Mesh.ARRAY_INDEX] = PackedInt32Array([0, 1, 2, 0, 2, 3])
	var m := ArrayMesh.new()
	m.add_surface_from_arrays(Mesh.PRIMITIVE_TRIANGLES, arr)
	return m


func _process(dt: float) -> void:
	if not diegetic or not _pane.visible:
		return
	_k = move_toward(_k, _target, dt / GLIDE_S)
	var s := smoothstep(0.0, 1.0, _k)
	var pl := get_tree().get_first_node_in_group("player") as Reaper
	var back := pl.camera.global_transform if pl and pl.camera else _from
	_cam.global_transform = back.interpolate_with(_frame, s)
	_cam.fov = lerpf(pl.camera.fov if pl and pl.camera else 75.0, FRAME_FOV, s)
	_pane_mat.set_shader_parameter("open", smoothstep(0.35, 1.0, _k))
	(_fan.material_override as ShaderMaterial).set_shader_parameter("strength", s)
	if _k <= 0.0 and _target <= 0.0:
		_finish_close()


func _finish_close() -> void:
	var v := Voyage.of(get_tree())
	if v and v.ship:
		v.ship.show_readouts(true)
	_pane.visible = false
	_fan.visible = false
	_k = 0.0
	_sub.render_target_update_mode = SubViewport.UPDATE_DISABLED
	if _cam.current:
		_cam.current = false
		var pl := get_tree().get_first_node_in_group("player") as Reaper
		if pl and pl.camera:
			pl.camera.current = true


func _input(event: InputEvent) -> void:
	if not visible or not diegetic:
		return
	var typing := _seed.has_focus() and event is InputEventKey and not event.is_action("pause")
	if not typing and (event.is_action_pressed("pause") or event.is_action_pressed("interact")):
		close()
		get_viewport().set_input_as_handled()
		return
	if event is InputEventMouse:
		var e := event.duplicate() as InputEventMouse
		var at := pane_point((event as InputEventMouse).position)
		e.position = at
		e.global_position = at
		_sub.push_input(e)
	else:
		_sub.push_input(event)
	get_viewport().set_input_as_handled()


## How many screen pixels a UI pixel covers on the framed pane (1..3).
func ui_k() -> float:
	var vp := get_viewport()
	var hgt := vp.get_visible_rect().size.y if vp else 720.0
	return clampf(hgt * FILL / VIEW.y, 1.0, 3.0)


## Where a point on the window lands on the pane, in the UI's pixels
## (outside the UI when it misses).
func pane_point(screen_pos: Vector2) -> Vector2:
	var cam := get_viewport().get_camera_3d()
	if cam == null:
		return Vector2(-1, -1)
	var o := cam.project_ray_origin(screen_pos)
	var n := cam.project_ray_normal(screen_pos)
	var xf := _pane.global_transform
	var hit: Variant = Plane(xf.basis.z.normalized(), xf.origin).intersects_ray(o, n)
	if hit == null:
		return Vector2(-1, -1)
	var l: Vector3 = xf.affine_inverse() * (hit as Vector3)
	var h := PANE_W * VIEW.y / VIEW.x
	return Vector2((l.x / PANE_W + 0.5) * _sub.size.x, (0.5 - l.y / h) * _sub.size.y)


func _unhandled_input(event: InputEvent) -> void:
	if visible and not diegetic and (event.is_action_pressed("pause") or event.is_action_pressed("interact")):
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
	var t := "Reward  %d souls (rank B; S pays x1.6)" % int(d.get("essence", 100))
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
	_essence.text = "SOULS  %d" % v.essence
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
	b.add_theme_font_size_override("font_size", 16)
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
	_root = root
	add_child(root)
	var dim := ColorRect.new()
	dim.color = Color(0.0, 0.03, 0.04, 0.55)
	dim.set_anchors_preset(Control.PRESET_FULL_RECT)
	_dim = dim
	root.add_child(dim)
	root.theme = Organ.theme()
	var panel := PanelContainer.new()
	Organ.dress_panel(panel, 5.0, Color(0.12, 0.3, 0.28))
	_panel = panel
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
	_accept.add_theme_font_size_override("font_size", 28)
	detail.add_child(_accept)
	_tree_box = VBoxContainer.new()
	_tree_box.visible = false
	_tree_box.add_child(_label("Spend souls on the vessel. A node opens once the ones above it are bought; gold nodes open a power.", 13, DIM))
	_aug_row = HBoxContainer.new()
	_aug_row.add_theme_constant_override("separation", 12)
	_tree_box.add_child(_aug_row)
	col.add_child(_tree_box)
	_tab_a.button_pressed = true
	col.add_child(_label("E or Esc to close", 12, DIM))


func _label(t: String, size: int, c: Color) -> Label:
	var l := Label.new()
	l.text = t
	Organ.dress_label(l, size + 3, c, "bold" if size >= 20 else "semibold")
	l.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	return l


func _button(t: String, fn: Callable) -> Button:
	var b := Button.new()
	b.text = t
	Organ.dress_button(b, 20)
	b.pressed.connect(func() -> void: Sfx.at(self, "ui_click"))
	b.pressed.connect(fn)
	return b
