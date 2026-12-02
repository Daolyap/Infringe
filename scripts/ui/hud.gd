class_name Hud
extends CanvasLayer
## The in-play HUD (PLAN D21), kept sparse: health (bottom left), heat
## stars (top right), a subtle corruption mark under the stars, and the
## scenario line (top centre) while one runs. Drawn with draw calls: no
## textures, nothing to load.

var conscience: Conscience
var player: Node
var objective := ""      ## top-centre line (Scenario sets it)
var objective_sub := ""  ## second line: timer, score
var marker := Vector3.INF  ## a world point to point at (scenario target), INF = none
## Aboard the ship: no health, alert or powers, just the words and a prompt.
var aboard := false
## A key prompt above the crosshair ("E  Assignments"), empty for none.
var prompt := ""
var _seen_tag := ""
var _seen_t := 0.0
var _c: Control
var _flash := 0.0        ## damage flash 0..1
var _last_health := -1.0
var _toast := ""
var _toast_t := 0.0
## The district card (City._district): its name, the town under it.
var _place := ""
var _place_sub := ""
var _place_t := 0.0
## The handler's words (Handler): typed on, then fading.
var _sub := ""
var _sub_t := 0.0
var _sub_age := 0.0


func _ready() -> void:
	add_to_group("hud")
	layer = 8
	_c = Control.new()
	_c.set_anchors_preset(Control.PRESET_FULL_RECT)
	_c.mouse_filter = Control.MOUSE_FILTER_IGNORE
	_c.draw.connect(_draw_hud)
	add_child(_c)
	_bind.call_deferred()


func _bind() -> void:
	conscience = get_tree().get_first_node_in_group("conscience") as Conscience
	var rp := get_tree().get_first_node_in_group("player") as Reaper
	if rp:
		rp.disguise_changed.connect(func(on: bool, why: String) -> void:
			if not on and why == "spotted":
				toast("SEEN THROUGH", 1.6)
			elif not on and why in ["acted", "hurt"]:
				toast("DISGUISE BROKEN", 1.2))
	if conscience:
		conscience.witnessed.connect(func(k: float) -> void:
			_seen_tag = "UNSEEN" if k <= Tuning.number("heat.unseen_k", 0.2) + 0.001 else "WITNESSED"
			_seen_t = 1.8)
	player = get_tree().get_first_node_in_group("player")


## The handler speaks (bottom centre, typed on). Empty text clears it.
func subtitle(text: String, seconds: float) -> void:
	_sub = text
	_sub_t = seconds
	_sub_age = 0.0


## A short message in the middle of the screen (scenario start, rank).
func toast(text: String, seconds := 2.5) -> void:
	_toast = text
	_toast_t = seconds


func _process(dt: float) -> void:
	_toast_t = maxf(0.0, _toast_t - dt)
	_place_t = maxf(0.0, _place_t - dt)
	_seen_t = maxf(0.0, _seen_t - dt)
	# In the city the only prompt is the harvest: someone living in your grip.
	if not aboard and player:
		var st := player.get_node_or_null("Strength") as Strength
		prompt = "E  Harvest" if st and str(player.get("power")) == "strength" and st.held_alive() != null else ""
		var rd := get_tree().get_first_node_in_group("rival_director") as RivalDirector
		if rd and rd.can_absorb(player as Node3D):
			prompt = "E  Absorb its power"
		var cl := get_tree().get_first_node_in_group("clash") as Clash
		if cl and (cl.target(player as Reaper) != null or (prompt == "" and cl.target_human(player as Reaper) != null)):
			prompt = "E  Takedown"
	_sub_t = maxf(0.0, _sub_t - dt)
	_sub_age += dt
	var h := _health()
	if _last_health >= 0.0 and h < _last_health - 0.5:
		_flash = minf(1.0, _flash + (_last_health - h) / 40.0 + 0.2)
	_last_health = h
	_flash = maxf(0.0, _flash - dt * 1.6)
	_c.queue_redraw()


func _health() -> float:
	if player and "health" in player:
		return float(player.get("health"))
	return -1.0


func _draw_hud() -> void:
	var s := _c.size
	var font := ThemeDB.fallback_font
	# Damage: red at the edges.
	if _flash > 0.01:
		# Soft: full at the screen edge, gone a sixth of the way in.
		var col := Color(0.55, 0.0, 0.0, 0.45 * _flash)
		var clear := Color(col, 0.0)
		var w := s.x * 0.16
		var hh := s.y * 0.14
		_c.draw_polygon(PackedVector2Array([Vector2(0, 0), Vector2(w, 0), Vector2(w, s.y), Vector2(0, s.y)]), PackedColorArray([col, clear, clear, col]))
		_c.draw_polygon(PackedVector2Array([Vector2(s.x - w, 0), Vector2(s.x, 0), Vector2(s.x, s.y), Vector2(s.x - w, s.y)]), PackedColorArray([clear, col, col, clear]))
		_c.draw_polygon(PackedVector2Array([Vector2(0, 0), Vector2(s.x, 0), Vector2(s.x, hh), Vector2(0, hh)]), PackedColorArray([col, col, clear, clear]))
		_c.draw_polygon(PackedVector2Array([Vector2(0, s.y - hh), Vector2(s.x, s.y - hh), Vector2(s.x, s.y), Vector2(0, s.y)]), PackedColorArray([clear, clear, col, col]))
	if not aboard and player and bool(player.get("disguised")):
		# A faint teal edge while you wear their shape, and the suspicion of
		# whoever's studying you as a red arc at the crosshair.
		var tc := Color(TECH, 0.16)
		var clear := Color(TECH, 0.0)
		var ew := s.x * 0.08
		_c.draw_polygon(PackedVector2Array([Vector2(0, 0), Vector2(ew, 0), Vector2(ew, s.y), Vector2(0, s.y)]), PackedColorArray([tc, clear, clear, tc]))
		_c.draw_polygon(PackedVector2Array([Vector2(s.x - ew, 0), Vector2(s.x, 0), Vector2(s.x, s.y), Vector2(s.x - ew, s.y)]), PackedColorArray([clear, tc, tc, clear]))
		_text(font, "DISGUISED", Vector2(s.x * 0.5, s.y - 70.0), 14, Color(TECH, 0.8))
		var sus := float(player.get("suspicion"))
		if sus > 0.02:
			_c.draw_arc(s * 0.5, 30.0, -PI * 0.5, -PI * 0.5 + TAU * sus, 40, Color(1.0, 0.3, 0.25, 0.9), 3.0)
	if aboard:
		if prompt != "":
			_draw_prompt(s, font)
		_draw_words(s, font)
		return
	if prompt != "":
		_draw_prompt(s, font)
	_draw_rival(s, font)
	_draw_clash(s, font)
	# Health.
	var h := _health()
	if h >= 0.0:
		var maxh := float(player.get("max_health")) if "max_health" in player else 100.0
		var r := Rect2(28, s.y - 46, 260, 12)
		_c.draw_rect(r.grow(2), Color(0, 0, 0, 0.55))
		var f := clampf(h / maxf(maxh, 1.0), 0.0, 1.0)
		_c.draw_rect(Rect2(r.position, Vector2(r.size.x * f, r.size.y)), Color(0.85, 0.85, 0.82) if f > 0.35 else Color(0.9, 0.2, 0.15))
	_draw_powers(s, font)
	if conscience:
		_draw_heat(s)
		_draw_corruption(s)
	if marker != Vector3.INF:
		_draw_marker(s, font)
	if objective != "":
		_text(font, objective, Vector2(s.x * 0.5, 40), 22, Color(1, 1, 1, 0.95))
		if objective_sub != "":
			_text(font, objective_sub, Vector2(s.x * 0.5, 66), 17, Color(0.85, 0.85, 0.85, 0.9))
	_draw_words(s, font)


## A rival's health across the top while it lives; the absorb ring.
func _draw_rival(s: Vector2, font: Font) -> void:
	var rd := get_tree().get_first_node_in_group("rival_director") as RivalDirector
	if rd == null:
		return
	if rd.absorb_progress() > 0.0:
		_c.draw_arc(s * 0.5, 26.0, -PI * 0.5, -PI * 0.5 + TAU * rd.absorb_progress(), 48, Color(1.0, 0.85, 0.4, 0.95), 4.0)
	var r := rd.active
	if not is_instance_valid(r) or not is_instance_valid(r.ragdoll) or not r.ragdoll.is_alive():
		return
	var w := minf(s.x * 0.42, 560.0)
	var y := 104.0 if objective != "" else 46.0
	var box := Rect2(s.x * 0.5 - w * 0.5, y, w, 10)
	var col: Color = Rival.KINDS[r.rival_kind]["glow"]
	var tag := "   BROKEN" if r.broken else ("   OPEN" if r.is_open() else "")
	_text(font, r.title() + tag, Vector2(s.x * 0.5, y - 8.0), 15, Color(col, 0.95))
	_c.draw_rect(box.grow(2), Color(0, 0, 0, 0.6))
	var f := clampf(r.health / maxf(r.max_health, 1.0), 0.0, 1.0)
	_c.draw_rect(Rect2(box.position, Vector2(box.size.x * f, box.size.y)), Color(col, 0.9))
	if r.is_open() and not r.broken:
		# An opening: the bar's edge flickers white (blows count extra now).
		_c.draw_rect(box.grow(3), Color(1, 1, 1, 0.35 + 0.35 * absf(sin(Time.get_ticks_msec() * 0.02))), false, 2.0)
	if r.grabbing():
		# Its grip: a bar under the crosshair that your presses fill.
		var c := s * 0.5 + Vector2(0, 90)
		var jit := Vector2(FxRng.randf_range(-2, 2), FxRng.randf_range(-2, 2))
		var qb := Rect2(c - Vector2(150, 0) + jit, Vector2(300, 14))
		_c.draw_rect(qb.grow(3), Color(0, 0, 0, 0.7))
		_c.draw_rect(Rect2(qb.position, Vector2(qb.size.x * r.qte_progress(), qb.size.y)), Color(1.0, 0.85, 0.3, 0.95))
		_text(font, "MASH  E  TO BREAK FREE", c + jit + Vector2(0, -12), 20, Color(1, 0.92, 0.6, 1.0))


## A Clash's quick-time prompt: a big key cap at the centre with a ring
## closing round it (the time left), what it does underneath.
func _draw_clash(s: Vector2, font: Font) -> void:
	var cl := get_tree().get_first_node_in_group("clash") as Clash
	if cl == null or cl.prompt_key == "":
		return
	var c := s * 0.5 + Vector2(0, -40)
	var left := cl.prompt_left()
	var pulse := 1.0 + 0.06 * sin(Time.get_ticks_msec() * 0.03)
	var w := (64.0 if cl.prompt_key.length() <= 3 else 110.0) * pulse
	var r := Rect2(c - Vector2(w, 64.0 * pulse) * 0.5, Vector2(w, 64.0 * pulse))
	_c.draw_circle(c, 70.0, Color(0, 0, 0, 0.35))
	_c.draw_arc(c, 62.0, -PI * 0.5, -PI * 0.5 + TAU * left, 64, Color(1.0, 0.82, 0.3, 0.95), 6.0)
	_c.draw_rect(r, Color(0.08, 0.06, 0.04, 0.9))
	_c.draw_rect(r, Color(1.0, 0.82, 0.3, 1.0), false, 3.0)
	_text(font, cl.prompt_key, c + Vector2(0, 10), 26, Color(1.0, 0.92, 0.7, 1.0))
	_text(font, cl.prompt_text, c + Vector2(0, 100), 24, Color(1.0, 0.92, 0.7, 1.0))


## The key prompt: a teal key cap and what it does, under the crosshair.
func _draw_prompt(s: Vector2, font: Font) -> void:
	var parts := prompt.split("  ", false, 1)
	var key := parts[0] if parts.size() > 1 else ""
	var what := parts[1] if parts.size() > 1 else prompt
	var c := Vector2(s.x * 0.5, s.y * 0.5 + 64.0)
	var tw := font.get_string_size(what, HORIZONTAL_ALIGNMENT_LEFT, -1, 18).x
	var x0 := c.x - (tw + (34.0 if key != "" else 0.0)) * 0.5
	if key != "":
		var r := Rect2(x0, c.y - 15, 26, 26)
		_c.draw_rect(r, Color(0.05, 0.12, 0.12, 0.8))
		_c.draw_rect(r, Color(TECH, 0.9), false, 1.5)
		_text(font, key, r.get_center() + Vector2(0, 6), 16, Color(TECH, 1.0))
		x0 += 34.0
	_c.draw_string(font, Vector2(x0, c.y + 4), what, HORIZONTAL_ALIGNMENT_LEFT, -1, 18, Color(0.92, 0.95, 0.94, 0.95))


func place(name: String, town: String) -> void:
	_place = name
	_place_sub = town
	_place_t = 3.5


func _draw_place(s: Vector2, font: Font) -> void:
	if _place_t <= 0.0 or _place == "":
		return
	var a := clampf(minf(_place_t, 3.5 - _place_t) * 2.0, 0.0, 1.0)
	var y := s.y * 0.22
	_text(font, _place.to_upper(), Vector2(s.x * 0.5 + 1, y + 1), 30, Color(0, 0, 0, 0.6 * a))
	_text(font, _place.to_upper(), Vector2(s.x * 0.5, y), 30, Color(1.0, 0.93, 0.78, a))
	if _place_sub != "" and _place_sub != _place:
		_text(font, _place_sub, Vector2(s.x * 0.5, y + 28), 15, Color(0.85, 0.85, 0.85, 0.85 * a))


func _draw_words(s: Vector2, font: Font) -> void:
	_draw_place(s, font)
	if _toast_t > 0.0 and _toast != "" and aboard:
		var ta := clampf(_toast_t * 2.0, 0.0, 1.0)
		_text(font, _toast, Vector2(s.x * 0.5, s.y * 0.28), 24, Color(TECH, ta))
	if objective != "" and aboard:
		_text(font, objective, Vector2(s.x * 0.5, 40), 20, Color(1.0, 0.5, 0.5, 0.95))
		if objective_sub != "":
			_text(font, objective_sub, Vector2(s.x * 0.5, 64), 16, Color(0.85, 0.85, 0.85, 0.9))
	if _sub_t > 0.0 and _sub != "":
		var shown := _sub.substr(0, mini(_sub.length(), int(_sub_age * 38.0)))
		var a := clampf(_sub_t * 1.5, 0.0, 1.0)
		var y := s.y - 120.0
		_text(font, "HANDLER", Vector2(s.x * 0.5, y - 24.0), 12, Color(0.75, 0.25, 0.2, 0.8 * a))
		_text(font, shown, Vector2(s.x * 0.5, y), 21, Color(0.92, 0.9, 0.86, a))
	if _toast_t > 0.0 and _toast != "":
		var a := clampf(_toast_t * 2.0, 0.0, 1.0)
		var lines := _toast.split("\n")
		for i in lines.size():
			_text(font, lines[i], Vector2(s.x * 0.5, s.y * 0.32 + i * 38), 30 if i == 0 else 20, Color(1, 1, 1, a))


## Bottom right: the power on the mouse buttons (1 / 2 to switch).
func _draw_powers(s: Vector2, font: Font) -> void:
	if player == null or not ("power" in player):
		return
	var names := {"strength": "1  STRENGTH", "telekinesis": "2  TELEKINESIS", "beam": "3  BEAM", "laser": "4  HEAT VISION", "frost": "5  FROST", "lightning": "6  LIGHTNING",
		"fire": "7  FIRE", "mind": "8  MIND CONTROL", "radiation": "9  RADIATION", "poison": "0  POISON"}
	var cols := {"strength": Color(0.95, 0.85, 0.7), "telekinesis": Color(0.7, 0.55, 1.0), "beam": Color(1.0, 0.4, 0.55), "laser": Color(1.0, 0.55, 0.25), "frost": Color(0.7, 0.9, 1.0), "lightning": Color(0.75, 0.8, 1.0),
		"fire": Color(1.0, 0.5, 0.2), "mind": Color(0.75, 0.45, 1.0), "radiation": Color(0.55, 1.0, 0.35), "poison": Color(0.75, 0.85, 0.3)}
	var y := s.y - 40.0
	var i := 0
	if bool(player.get("flying")):
		var v: Vector3 = player.get("velocity")
		var t := "FLYING  %d m/s" % int(v.length())
		var w := font.get_string_size(t, HORIZONTAL_ALIGNMENT_LEFT, -1, 15).x
		_c.draw_string(font, Vector2(s.x - 30 - w, y - 12 * 26), t, HORIZONTAL_ALIGNMENT_LEFT, -1, 15, Color(0.75, 0.85, 1.0, 0.9))
	# Time bend's charge, above the list (T).
	var tb := player.get_node_or_null("TimeBend") as TimeBend
	if tb:
		var tt := "T  TIME %d%%%s" % [int(tb.charge * 100.0), "  ON" if tb.on else ""]
		var tw := font.get_string_size(tt, HORIZONTAL_ALIGNMENT_LEFT, -1, 14).x
		_c.draw_string(font, Vector2(s.x - 30 - tw, y - 11 * 26), tt, HORIZONTAL_ALIGNMENT_LEFT, -1, 14, Color(0.55, 0.75, 1.0, 0.95 if tb.on else 0.5))
	for k: String in ["poison", "radiation", "mind", "fire", "lightning", "frost", "laser", "beam", "telekinesis", "strength"]:
		var on := str(player.get("power")) == k
		var t: String = names[k]
		if not Voyage.power_open(get_tree(), k):
			t = t.split("  ")[0] + "  LOCKED"
		var size := 18 if on else 14
		var w := font.get_string_size(t, HORIZONTAL_ALIGNMENT_LEFT, -1, size).x
		var col: Color = cols[k] if on else Color(1, 1, 1, 0.35)
		_c.draw_string(font, Vector2(s.x - 30 - w + 1, y - i * 26 + 1), t, HORIZONTAL_ALIGNMENT_LEFT, -1, size, Color(0, 0, 0, 0.6))
		_c.draw_string(font, Vector2(s.x - 30 - w, y - i * 26), t, HORIZONTAL_ALIGNMENT_LEFT, -1, size, col)
		i += 1


## The Reaper device's Alert readout (owner: play into the alien tech, not a
## GTA wanted level): an arc of five segments that light as humanity
## mobilises against you, teal to violet to red; the next one fills as a
## sliver; all flicker while the alert decays. Its level is named below.
const ALERT_NAMES := ["DORMANT", "STIRRING", "HUNTED", "MOBILISED", "MARTIAL", "TOTAL"]
const TECH := Color(0.35, 0.95, 0.8)


func _draw_heat(s: Vector2) -> void:
	var heat := conscience.heat
	var lvl := heat.stars()
	var t := Time.get_ticks_msec() / 1000.0
	var flicker := heat.cooling() and int(t * 6.0) % 3 == 0
	var c := Vector2(s.x - 92.0, 62.0)
	var r := 44.0
	for i in 5:
		var a0 := PI * (1.08 + i * 0.17)
		var a1 := a0 + PI * 0.14
		var lit := i < lvl
		var col := TECH.lerp(Color(0.75, 0.3, 1.0), clampf(i / 2.5, 0.0, 1.0)).lerp(Color(1.0, 0.18, 0.12), clampf((i - 2.5) / 2.0, 0.0, 1.0))
		var pts := PackedVector2Array()
		for k in 7:
			var a := lerpf(a0, a1, k / 6.0)
			pts.append(c + Vector2(cos(a), sin(a)) * r)
		for k in 7:
			var a := lerpf(a1, a0, k / 6.0)
			pts.append(c + Vector2(cos(a), sin(a)) * (r - 9.0))
		var fill := Color(col, 0.9 if lit and not flicker else 0.12)
		if lit:
			fill.a *= 0.75 + 0.25 * sin(t * 4.0 + i)
		_c.draw_colored_polygon(pts, fill)
		pts.append(pts[0])
		_c.draw_polyline(pts, Color(TECH, 0.35), 1.0)
		if i == lvl and heat.value > 0.0 and lvl < 5:
			var a := lerpf(a0, a1, heat.partial())
			_c.draw_line(c + Vector2(cos(a), sin(a)) * (r - 10.0), c + Vector2(cos(a), sin(a)) * (r + 1.0), Color(col, 0.9), 2.0)
	var font := ThemeDB.fallback_font
	_text(font, "ALERT  " + ALERT_NAMES[lvl], c + Vector2(0, 6), 12, Color(TECH if lvl < 3 else Color(1.0, 0.35, 0.3), 0.85))


## The device's resonance with its makers (corruption): a thin line under the
## Alert arc; its mark drifts from cold blue (defiant) to blood red (theirs).
func _draw_corruption(s: Vector2) -> void:
	var v := conscience.morality.value
	var x0 := s.x - 152.0
	var w := 120.0
	var y := 92.0
	_c.draw_line(Vector2(x0, y), Vector2(x0 + w, y), Color(TECH, 0.2), 2.0)
	var t := (v + 100.0) / 200.0
	var col := Color(0.55, 0.75, 1.0).lerp(Color(0.6, 0.6, 0.6), clampf(t * 2.0, 0.0, 1.0))
	if t > 0.5:
		col = Color(0.6, 0.6, 0.6).lerp(Color(0.85, 0.1, 0.08), (t - 0.5) * 2.0)
	_c.draw_rect(Rect2(x0 + w * t - 2.0, y - 5.0, 4.0, 10.0), Color(col, 0.9))
	_text(ThemeDB.fallback_font, "RESONANCE", Vector2(x0 + w * 0.5, y + 16.0), 10, Color(TECH, 0.45))
	if _seen_t > 0.0:
		var a := clampf(_seen_t * 2.0, 0.0, 1.0)
		var tag_col := Color(TECH, a) if _seen_tag == "UNSEEN" else Color(1.0, 0.4, 0.35, a)
		_text(ThemeDB.fallback_font, _seen_tag, Vector2(x0 + w * 0.5, y + 34.0), 13, tag_col)


## A diamond over the target, or at the screen edge pointing to it, with the distance.
func _draw_marker(s: Vector2, font: Font) -> void:
	var cam := _c.get_viewport().get_camera_3d()
	if cam == null:
		return
	var behind := cam.is_position_behind(marker)
	var p := cam.unproject_position(marker)
	var m := 40.0
	var inside := not behind and p.x > m and p.x < s.x - m and p.y > m and p.y < s.y - m
	if not inside:
		var c := s * 0.5
		var d := p - c
		if behind:
			d = -d
		if d.length() < 1.0:
			d = Vector2(0, 1)
		var k := minf((s.x * 0.5 - m) / maxf(absf(d.x), 1e-3), (s.y * 0.5 - m) / maxf(absf(d.y), 1e-3))
		p = c + d * k
	var col := Color(0.95, 0.35, 0.25, 0.9)
	var r := 9.0
	_c.draw_colored_polygon(PackedVector2Array([p + Vector2(0, -r), p + Vector2(r, 0), p + Vector2(0, r), p + Vector2(-r, 0)]), col)
	var dist := cam.global_position.distance_to(marker)
	_text(font, "%d m" % int(dist), p + Vector2(0, 26), 14, Color(1, 1, 1, 0.85))


func _star(c: Vector2, r: float, col: Color) -> void:
	var pts := PackedVector2Array()
	for i in 10:
		var a := -PI * 0.5 + i * PI / 5.0
		pts.append(c + Vector2(cos(a), sin(a)) * (r if i % 2 == 0 else r * 0.45))
	_c.draw_colored_polygon(pts, col)


func _text(font: Font, t: String, centre: Vector2, size: int, col: Color) -> void:
	var w := font.get_string_size(t, HORIZONTAL_ALIGNMENT_LEFT, -1, size).x
	var p := centre - Vector2(w * 0.5, 0)
	_c.draw_string(font, p + Vector2(2, 2), t, HORIZONTAL_ALIGNMENT_LEFT, -1, size, Color(0, 0, 0, col.a * 0.7))
	_c.draw_string(font, p, t, HORIZONTAL_ALIGNMENT_LEFT, -1, size, col)
