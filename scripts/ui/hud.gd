class_name Hud
extends CanvasLayer
## The in-play HUD (PLAN D21), kept sparse: health (bottom left), the alert
## (top right), a corruption mark under it, the powers (bottom right) and the
## scenario line (top centre) while one runs. Living, not flat (owner: "the
## UI looked quite AI generated"; STORY.md: biomechanical, glyphs that grow,
## pulse and tear): drawn every frame with the Organ kit (sinew, pods,
## decoding words, Jeimubian runes). No textures.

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
var _toast_age := 0.0
var _power := ""
var _power_age := 9.0
var _hp_lost := 0.0  # recent damage, for the torn sinew
## The visor (owner: "a biological visor"): the HUD draws flat into `_sv`,
## shown through `shaders/visor.gdshader` on `_view` ("hud" tuning).
var _sv: SubViewport
var _view: TextureRect
var _visor: ShaderMaterial
var _sway := Vector2.ZERO
var _sway_v := Vector2.ZERO
var _last_basis := Basis()
var _beat := 0.0


func _ready() -> void:
	add_to_group("hud")
	layer = 8
	_c = Control.new()
	_c.set_anchors_preset(Control.PRESET_FULL_RECT)
	_c.mouse_filter = Control.MOUSE_FILTER_IGNORE
	_c.draw.connect(_draw_hud)
	_sv = SubViewport.new()
	_sv.name = "Visor"
	_sv.transparent_bg = true
	_sv.disable_3d = true
	_sv.gui_disable_input = true
	_sv.render_target_update_mode = SubViewport.UPDATE_ALWAYS
	add_child(_sv)
	_sv.add_child(_c)
	_visor = ShaderMaterial.new()
	_visor.shader = preload("res://shaders/visor.gdshader")
	_visor.set_shader_parameter("hud_tex", _sv.get_texture())
	_view = TextureRect.new()
	_view.set_anchors_preset(Control.PRESET_FULL_RECT)
	_view.mouse_filter = Control.MOUSE_FILTER_IGNORE
	_view.texture = _sv.get_texture()
	_view.material = _visor
	add_child(_view)
	_fit()
	get_viewport().size_changed.connect(_fit)
	_bind.call_deferred()


## The HUD lays out at the screen size over `ui_k` and is drawn scaled up,
## so it keeps its size on 1440p and 4K (owner: "a little too faint and
## small" at 1440p); "hud.scale" on top.
func _fit() -> void:
	var full := get_viewport().get_visible_rect().size
	_sv.size = Vector2i(full)
	var k := ui_k()
	_c.set_anchors_preset(Control.PRESET_TOP_LEFT)
	_c.position = Vector2.ZERO
	_c.size = full / k
	_c.scale = Vector2(k, k)


func ui_k() -> float:
	var hgt := get_viewport().get_visible_rect().size.y
	return maxf(hgt / 1080.0, 0.75) * Tuning.number("hud.scale", 1.25)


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
	_toast_age = 0.0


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
	_toast_age += dt
	_power_age += dt
	if player and "power" in player and str(player.get("power")) != _power:
		_power = str(player.get("power"))
		_power_age = 0.0
	_hp_lost = maxf(0.0, _hp_lost - dt * 0.5)
	var h := _health()
	if _last_health >= 0.0 and h < _last_health - 0.5:
		_flash = minf(1.0, _flash + (_last_health - h) / 40.0 + 0.2)
		_hp_lost = minf(1.0, _hp_lost + (_last_health - h) / 30.0 + 0.3)
	_last_health = h
	_flash = maxf(0.0, _flash - dt * 1.6)
	_visor_step(dt, h)
	_c.queue_redraw()


## The lens lags a head turn on a spring and pulses with the heart.
func _visor_step(dt: float, h: float) -> void:
	var on := Tuning.number("hud.visor", 1.0) > 0.5
	_view.material = _visor if on else null
	if not on or dt <= 0.0:
		return
	var cam := get_viewport().get_camera_3d()
	if cam:
		var b := cam.global_basis
		var turn := Vector2(
			_last_basis.z.cross(b.z).dot(Vector3.UP),
			b.z.y - _last_basis.z.y)
		_last_basis = b
		if turn.length() < 0.5:  # not a cut or a teleport
			_sway_v += turn * Tuning.number("hud.sway", 0.9)
	var k := Tuning.number("hud.spring", 60.0)
	_sway_v += (-_sway * k - _sway_v * 2.0 * sqrt(k) * 0.7) * dt
	_sway += _sway_v * dt
	_sway = _sway.limit_length(0.03)
	var hp := clampf(h / maxf(float(player.get("max_health")) if player and "max_health" in player else 100.0, 1.0), 0.0, 1.0) if h >= 0.0 else 1.0
	_beat += dt * lerpf(2.2, 1.0, hp)  # ~130 bpm near death, 60 healthy
	var ph := fposmod(_beat, 1.0)
	var pulse := exp(-ph * 9.0) + 0.6 * exp(-absf(ph - 0.22) * 14.0)
	_visor.set_shader_parameter("sway", _sway)
	_visor.set_shader_parameter("pulse", clampf(pulse, 0.0, 1.0))
	_visor.set_shader_parameter("hurt", clampf(maxf(_flash, (1.0 - hp) * 0.6), 0.0, 1.0) if not aboard else 0.0)
	_visor.set_shader_parameter("time", RealClock.ms() * 0.001)
	_visor.set_shader_parameter("bulge", Tuning.number("hud.bulge", 0.07))
	_visor.set_shader_parameter("low", clampf((0.6 - hp) / 0.6, 0.0, 1.0) if not aboard else 0.0)
	var wet_k := Tuning.number("hud.wet", 0.08)
	if not aboard:
		wet_k = lerpf(wet_k, 1.0, clampf(Weather.wet, 0.0, 1.0))
	_visor.set_shader_parameter("wet", wet_k)
	_visor.set_shader_parameter("gain", Tuning.number("hud.gain", 1.3))
	if absf(_c.scale.x - ui_k()) > 0.01:
		_fit()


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
		# Veins creep in from the edges with the hurt.
		var t := Organ.now()
		for i in 10:
			var side := i % 4
			var u := fposmod(i * 0.371 + 0.13, 1.0)
			var from := [Vector2(0, s.y * u), Vector2(s.x, s.y * u), Vector2(s.x * u, 0), Vector2(s.x * u, s.y)][side] as Vector2
			var inward := [Vector2.RIGHT, Vector2.LEFT, Vector2.DOWN, Vector2.UP][side] as Vector2
			var line := PackedVector2Array()
			var reach := s.y * 0.22 * _flash
			for k in 8:
				var f := k / 7.0
				line.append(from + inward * reach * f + inward.orthogonal() * sin(f * 6.0 + i * 1.7 + t * 2.0) * 10.0 * f)
			_c.draw_polyline(line, Color(0.45, 0.0, 0.02, 0.7 * _flash), 2.5 * (1.0 - 0.5 * float(i % 3) / 2.0), true)
	if not aboard and player and bool(player.get("disguised")):
		# A faint teal edge while you wear their shape, and the suspicion of
		# whoever's studying you as a red arc at the crosshair.
		var tc := Color(TECH, 0.16)
		var clear := Color(TECH, 0.0)
		var ew := s.x * 0.08
		_c.draw_polygon(PackedVector2Array([Vector2(0, 0), Vector2(ew, 0), Vector2(ew, s.y), Vector2(0, s.y)]), PackedColorArray([tc, clear, clear, tc]))
		_c.draw_polygon(PackedVector2Array([Vector2(s.x - ew, 0), Vector2(s.x, 0), Vector2(s.x, s.y), Vector2(s.x - ew, s.y)]), PackedColorArray([clear, tc, tc, clear]))
		_text(font, "DISGUISED", Vector2(s.x * 0.5, s.y - 70.0), 17, Color(TECH, 0.95))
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
		var f := clampf(h / maxf(maxh, 1.0), 0.0, 1.0)
		var t := Organ.now()
		var jit := Vector2(FxRng.randf_range(-3, 3), FxRng.randf_range(-2, 2)) * _hp_lost
		var r := Rect2(Vector2(58, s.y - 50) + jit, Vector2(250, 14))
		var col := Color(0.86, 0.78, 0.68).lerp(Color(0.85, 0.12, 0.1), clampf((0.5 - f) * 2.5, 0.0, 1.0))
		Organ.sinew(_c, r, f, col, t, 1.0)
		# The heart that drives it: beats faster as you weaken.
		var hb := Organ.beat(t, 60.0 + (1.0 - f) * 90.0)
		var hc := Vector2(36, s.y - 43) + jit
		_c.draw_circle(hc, 13.0 + hb * 3.0, Color(Organ.DARK, 0.8))
		_c.draw_circle(hc, 7.0 + hb * 3.5, Color(col.darkened(0.2), 0.95))
		_c.draw_arc(hc, 11.0 + hb * 3.0, 0.0, TAU, 24, Color(col, 0.5), 1.5, true)
		Organ.glyphs(_c, "vitae", Vector2(58, s.y - 76) + jit, 12.0, Color(Organ.BILE, 0.7), t)
		Organ.tear(_c, r.grow(4.0), _hp_lost, floorf(t * 8.0))
	_draw_powers(s, font)
	if conscience:
		_draw_heat(s)
		_draw_corruption(s)
	if marker != Vector3.INF:
		_draw_marker(s, font)
	if objective != "":
		_text(font, objective, Vector2(s.x * 0.5, 40), 26, Color(Organ.BONE, 0.97))
		if objective_sub != "":
			_text(font, objective_sub, Vector2(s.x * 0.5, 66), 19, Color(Organ.BONE, 0.75))
	_draw_words(s, font)


## A rival's health across the top while it lives; the absorb ring.
func _draw_rival(s: Vector2, _font: Font) -> void:
	var rd := get_tree().get_first_node_in_group("rival_director") as RivalDirector
	if rd == null:
		return
	var t := Organ.now()
	if rd.absorb_progress() > 0.0:
		# Its essence drawn in: a ring of runes closing round the crosshair.
		var n := 18
		for i in int(n * rd.absorb_progress()):
			var a := -PI * 0.5 + TAU * i / n
			Organ.rune(_c, 900 + i, s * 0.5 + Vector2(cos(a), sin(a)) * 34.0 - Vector2(4, 6), 12.0, Color(1.0, 0.85, 0.4, 0.95), t)
	var r := rd.active
	if not is_instance_valid(r) or not is_instance_valid(r.ragdoll) or not r.ragdoll.is_alive():
		return
	var w := minf(s.x * 0.42, 560.0)
	var y := 108.0 if objective != "" else 50.0
	var box := Rect2(s.x * 0.5 - w * 0.5, y, w, 12)
	var col: Color = Rival.KINDS[r.rival_kind]["glow"]
	var tag := "   BROKEN" if r.broken else ("   OPEN" if r.is_open() else "")
	Organ.text_c(_c, r.title().to_upper() + tag, Vector2(s.x * 0.5, y - 12.0), 20, Color(col.lerp(Organ.BONE, 0.3), 0.97), "bold")
	var f := clampf(r.health / maxf(r.max_health, 1.0), 0.0, 1.0)
	Organ.sinew(_c, box, f, col, t, 7.0, 6)
	if r.is_open() and not r.broken:
		# An opening: the sheath splits and glows (blows count extra now).
		var o := Organ.outline(box.grow(9.0), t, 3.0, 2.5)
		o.append(o[0])
		_c.draw_polyline(o, Color(1, 1, 1, 0.35 + 0.35 * absf(sin(t * 20.0))), 2.0, true)
	if r.grabbing():
		# Its grip: a sinew under the crosshair that your presses knit.
		var c := s * 0.5 + Vector2(0, 92)
		var jit := Vector2(FxRng.randf_range(-3, 3), FxRng.randf_range(-3, 3))
		Organ.sinew(_c, Rect2(c - Vector2(160, 0) + jit, Vector2(320, 16)), r.qte_progress(), Color(1.0, 0.8, 0.3), t, 4.0, 6)
		Organ.pod(_c, c + Vector2(-196, 8) + jit, "E", t * 3.0, Color(1.0, 0.8, 0.3), 20.0, -1.0, absf(sin(t * 14.0)))
		Organ.text_c(_c, "BREAK FREE", c + jit + Vector2(0, -14), 24, Color(1, 0.92, 0.65, 1.0), "bold")


## A Clash's quick-time prompt: a big pod at the centre with a ring of thorns
## that wither as the window closes, what it does underneath.
func _draw_clash(s: Vector2, _font: Font) -> void:
	var cl := get_tree().get_first_node_in_group("clash") as Clash
	if cl == null or cl.prompt_key == "":
		return
	var c := s * 0.5 + Vector2(0, -40)
	var t := Organ.now()
	var gold := Color(1.0, 0.78, 0.3)
	_c.draw_circle(c, 96.0, Color(0, 0, 0, 0.3))
	Organ.pod(_c, c, cl.prompt_key, t * 2.0, gold, 40.0 if cl.prompt_key.length() <= 3 else 34.0, cl.prompt_left(), 1.0 - cl.prompt_left())
	Organ.decode(_c, cl.prompt_text, c + Vector2(0, 118), 30, Color(1.0, 0.92, 0.72, 1.0), 9.0, 45.0, true, "bold")


## The key prompt: a pod with the key and what it does, under the crosshair.
func _draw_prompt(s: Vector2, _font: Font) -> void:
	var parts := prompt.split("  ", false, 1)
	var key := parts[0] if parts.size() > 1 else ""
	var what := parts[1] if parts.size() > 1 else prompt
	var c := Vector2(s.x * 0.5, s.y * 0.5 + 70.0)
	var t := Organ.now()
	var tw := Organ.width(what, 22)
	var x0 := c.x - (tw + (40.0 if key != "" else 0.0)) * 0.5
	if key != "":
		Organ.pod(_c, Vector2(x0 + 14.0, c.y - 6.0), key, t, Organ.BILE, 15.0)
		x0 += 40.0
	Organ.text(_c, what, Vector2(x0, c.y + 1.0), 22, Color(Organ.BONE, 0.97))


func place(name: String, town: String) -> void:
	_place = name
	_place_sub = town
	_place_t = 3.5


## The district card: the name decodes out of runes, the runes stay under it.
func _draw_place(s: Vector2, _font: Font) -> void:
	if _place_t <= 0.0 or _place == "":
		return
	var age := 3.5 - _place_t
	var a := clampf(minf(_place_t, age + 0.4) * 2.0, 0.0, 1.0)
	var y := s.y * 0.22
	Organ.decode(_c, _place.to_upper(), Vector2(s.x * 0.5, y), 44, Color(1.0, 0.93, 0.8, a), age, 30.0, true, "bold")
	var gw := 13.0 * 0.78 * _place.length()
	Organ.glyphs(_c, _place, Vector2(s.x * 0.5 - gw * 0.5, y + 10.0), 13.0, Color(Organ.BILE, 0.5 * a), age, clampf(age * 1.5, 0.0, 1.0))
	if _place_sub != "" and _place_sub != _place:
		Organ.text_c(_c, _place_sub, Vector2(s.x * 0.5, y + 46), 20, Color(Organ.BONE, 0.75 * a), "medium")


func _draw_words(s: Vector2, font: Font) -> void:
	_draw_place(s, font)
	if _toast_t > 0.0 and _toast != "" and aboard:
		var ta := clampf(_toast_t * 2.0, 0.0, 1.0)
		Organ.decode(_c, _toast, Vector2(s.x * 0.5, s.y * 0.28), 28, Color(Organ.BILE, ta), _toast_age)
	if objective != "" and aboard:
		_text(font, objective, Vector2(s.x * 0.5, 40), 24, Color(1.0, 0.55, 0.5, 0.95))
		if objective_sub != "":
			_text(font, objective_sub, Vector2(s.x * 0.5, 64), 18, Color(Organ.BONE, 0.8))
	if _sub_t > 0.0 and _sub != "":
		# The handler: her words decode out of runes; her eye opens over them.
		var a := clampf(_sub_t * 1.5, 0.0, 1.0)
		var y := s.y - 120.0
		var t := Organ.now()
		var ec := Vector2(s.x * 0.5, y - 40.0)
		var open := clampf(_sub_age * 3.0, 0.0, 1.0) * (0.75 + 0.25 * Organ.beat(t, 48.0))
		var lid := PackedVector2Array()
		for k in 17:
			var f := k / 16.0
			lid.append(ec + Vector2((f - 0.5) * 34.0, -sin(f * PI) * 8.0 * open))
		for k in range(16, -1, -1):
			var f := k / 16.0
			lid.append(ec + Vector2((f - 0.5) * 34.0, sin(f * PI) * 8.0 * open))
		_c.draw_colored_polygon(lid, Color(0.25, 0.02, 0.03, 0.85 * a))
		_c.draw_circle(ec, 4.0 * open, Color(0.95, 0.25, 0.18, a))
		Organ.text_c(_c, "J-RV7XBH", ec + Vector2(0, -14), 15, Color(0.95, 0.35, 0.3, 0.95 * a), "semibold")
		Organ.decode(_c, _sub, Vector2(s.x * 0.5, y), 25, Color(Organ.BONE, a), _sub_age, 38.0, true, "medium")
	if _toast_t > 0.0 and _toast != "" and not aboard:
		var a := clampf(_toast_t * 2.0, 0.0, 1.0)
		var lines := _toast.split("\n")
		for i in lines.size():
			Organ.decode(_c, lines[i], Vector2(s.x * 0.5, s.y * 0.32 + i * 42), 38 if i == 0 else 24, Color(Organ.BONE, a), _toast_age - i * 0.2, 50.0, true, "bold" if i == 0 else "semibold")


## Bottom right: the powers as a spine of nodes (keys 1-0). The one on the
## mouse buttons swells into a pod in its colour and its name decodes beside
## it; locked ones are closed husks.
func _draw_powers(s: Vector2, _font: Font) -> void:
	if player == null or not ("power" in player):
		return
	var names := {"strength": "STRENGTH", "telekinesis": "TELEKINESIS", "beam": "BEAM", "laser": "HEAT VISION", "frost": "FROST", "lightning": "LIGHTNING",
		"fire": "FIRE", "mind": "MIND CONTROL", "radiation": "RADIATION", "poison": "POISON"}
	var keys := {"strength": "1", "telekinesis": "2", "beam": "3", "laser": "4", "frost": "5", "lightning": "6", "fire": "7", "mind": "8", "radiation": "9", "poison": "0"}
	var cols := {"strength": Color(0.95, 0.85, 0.7), "telekinesis": Color(0.7, 0.55, 1.0), "beam": Color(1.0, 0.4, 0.55), "laser": Color(1.0, 0.55, 0.25), "frost": Color(0.7, 0.9, 1.0), "lightning": Color(0.75, 0.8, 1.0),
		"fire": Color(1.0, 0.5, 0.2), "mind": Color(0.75, 0.45, 1.0), "radiation": Color(0.55, 1.0, 0.35), "poison": Color(0.75, 0.85, 0.3)}
	var t := Organ.now()
	var x := s.x - 40.0
	var y0 := s.y - 44.0
	var step := 30.0
	var order := ["strength", "telekinesis", "beam", "laser", "frost", "lightning", "fire", "mind", "radiation", "poison"]
	# The spine.
	var spine := PackedVector2Array()
	for i in order.size() + 1:
		spine.append(Vector2(x + sin(i * 0.9 + t * 0.8) * 2.0, y0 - i * step))
	_c.draw_polyline(spine, Color(Organ.FLESH.lightened(0.2), 0.55), 3.0, true)
	for i in order.size():
		var k: String = order[i]
		var p := spine[i]
		var on := str(player.get("power")) == k
		var open := Voyage.power_open(get_tree(), k)
		var col: Color = cols[k]
		if on:
			var grow := clampf(_power_age * 5.0, 0.0, 1.0)
			Organ.pod(_c, p, keys[k], t, col, 9.0 + 6.0 * grow, -1.0, 0.3)
			Organ.decode(_c, names[k], Vector2(p.x - 26.0 - Organ.width(names[k], 26, "bold"), p.y + 9.0), 26, Color(col.lerp(Organ.BONE, 0.35), 1.0), _power_age, 40.0, false, "bold")
		elif open:
			_c.draw_circle(p, 8.0, Color(Organ.DARK, 0.9))
			_c.draw_arc(p, 8.0, 0.0, TAU, 16, Color(col, 0.85), 2.0, true)
			Organ.text(_c, keys[k], p + Vector2(-24.0, 7.0), 18, Color(Organ.BONE, 0.85), "semibold")
		else:
			# A husk: closed, a crack across it.
			_c.draw_circle(p, 5.0, Color(0.12, 0.1, 0.1, 0.8))
			_c.draw_line(p + Vector2(-4, -3), p + Vector2(4, 3), Color(0.4, 0.35, 0.33, 0.7), 1.2)
	var top := y0 - (order.size() + 1) * step
	var tb := player.get_node_or_null("TimeBend") as TimeBend
	if tb:
		var tt := "T  TIME %d%%%s" % [int(tb.charge * 100.0), "  ON" if tb.on else ""]
		Organ.text(_c, tt, Vector2(s.x - 30 - Organ.width(tt, 17), top), 17, Color(0.6, 0.78, 1.0, 0.95 if tb.on else 0.8))
	if bool(player.get("flying")):
		var v: Vector3 = player.get("velocity")
		var ft := "FLYING  %d m/s" % int(v.length())
		Organ.text(_c, ft, Vector2(s.x - 30 - Organ.width(ft, 18), top - 26.0), 18, Color(0.75, 0.85, 1.0, 0.9))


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
		# Chitin plates that breathe: each swells on its own beat when lit.
		var sw := 1.0 + (0.06 * Organ.beat(t + i * 0.13, 70.0 + lvl * 18.0) if lit else 0.0)
		for k in pts.size():
			pts[k] = c + (pts[k] - c) * sw
		var fill := Color(col, 0.9 if lit and not flicker else 0.14)
		if lit:
			fill.a *= 0.75 + 0.25 * sin(t * 4.0 + i)
		_c.draw_colored_polygon(pts, fill)
		pts.append(pts[0])
		_c.draw_polyline(pts, Color(Organ.FLESH.lightened(0.3), 0.6), 1.5, true)
		if i == lvl and heat.value > 0.0 and lvl < 5:
			var a := lerpf(a0, a1, heat.partial())
			_c.draw_line(c + Vector2(cos(a), sin(a)) * (r - 10.0), c + Vector2(cos(a), sin(a)) * (r + 1.0), Color(col, 0.9), 2.0)
	_c.draw_arc(c, r + 5.0, PI * 1.05, PI * 1.95, 32, Color(Organ.FLESH.lightened(0.2), 0.45), 2.0, true)
	Organ.text_c(_c, ALERT_NAMES[lvl], c + Vector2(0, 8), 19, Color(TECH if lvl < 3 else Color(1.0, 0.35, 0.3), 0.95), "bold")
	Organ.glyphs(_c, "alert", c + Vector2(-20, 14), 10.0, Color(TECH, 0.65), t)


## The device's resonance with its makers (corruption): a thin line under the
## Alert arc; its mark drifts from cold blue (defiant) to blood red (theirs).
func _draw_corruption(s: Vector2) -> void:
	var v := conscience.morality.value
	var x0 := s.x - 152.0
	var w := 120.0
	var y := 98.0
	_c.draw_line(Vector2(x0, y), Vector2(x0 + w, y), Color(TECH, 0.2), 2.0)
	var t := (v + 100.0) / 200.0
	var col := Color(0.55, 0.75, 1.0).lerp(Color(0.6, 0.6, 0.6), clampf(t * 2.0, 0.0, 1.0))
	if t > 0.5:
		col = Color(0.6, 0.6, 0.6).lerp(Color(0.85, 0.1, 0.08), (t - 0.5) * 2.0)
	_c.draw_rect(Rect2(x0 + w * t - 2.0, y - 5.0, 4.0, 10.0), Color(col, 0.9))
	Organ.text_c(_c, "RESONANCE", Vector2(x0 + w * 0.5, y + 22.0), 15, Color(TECH, 0.8), "semibold")
	if _seen_t > 0.0:
		var a := clampf(_seen_t * 2.0, 0.0, 1.0)
		var tag_col := Color(TECH, a) if _seen_tag == "UNSEEN" else Color(1.0, 0.4, 0.35, a)
		Organ.text_c(_c, _seen_tag, Vector2(x0 + w * 0.5, y + 42.0), 17, tag_col, "bold")


## A diamond over the target, or at the screen edge pointing to it, with the distance.
func _draw_marker(s: Vector2, font: Font) -> void:
	var cam := get_viewport().get_camera_3d()
	if cam == null:
		return
	var behind := cam.is_position_behind(marker)
	var p := cam.unproject_position(marker) / ui_k()  # screen px -> HUD px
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
	_text(font, "%d m" % int(dist), p + Vector2(0, 26), 16, Color(1, 1, 1, 0.95))


func _star(c: Vector2, r: float, col: Color) -> void:
	var pts := PackedVector2Array()
	for i in 10:
		var a := -PI * 0.5 + i * PI / 5.0
		pts.append(c + Vector2(cos(a), sin(a)) * (r if i % 2 == 0 else r * 0.45))
	_c.draw_colored_polygon(pts, col)


func _text(_font: Font, t: String, centre: Vector2, size: int, col: Color) -> void:
	Organ.text_c(_c, t, centre, size, col)
