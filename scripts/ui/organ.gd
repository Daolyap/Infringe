class_name Organ
extends RefCounted
## The living UI kit (owner: "the UI looked quite AI generated ... make it
## more dynamic"; STORY.md: a biomechanical HUD, glyphs that grow, pulse and
## tear, never flat panels). Everything is drawn with CanvasItem calls, so it
## moves every frame and costs no textures:
##   membrane()  an organic panel: edges that breathe, a wet rim, veins
##   sinew()     a bar made of twisted fibres; what's lost is torn and frayed
##   glyphs()    Jeimubian script, one procedural rune per character
##   decode()    words that arrive as glyphs and settle into letters
##   pod()       a key cap grown like a seed pod
## Type is Barlow Condensed (OFL, assets/fonts). Colours: BONE for text,
## FLESH for the membrane, BILE (the old teal) for their tech.

const BONE := Color(0.93, 0.9, 0.84)
const FLESH := Color(0.42, 0.08, 0.09)
const BILE := Color(0.45, 0.95, 0.78)
const DARK := Color(0.035, 0.02, 0.025)

static var _fonts := {}


## Barlow Condensed: "medium", "semibold", "bold".
static func font(weight := "semibold") -> Font:
	if _fonts.has(weight):
		return _fonts[weight]
	var path := {"medium": "res://assets/fonts/BarlowCondensed-Medium.ttf",
		"semibold": "res://assets/fonts/BarlowCondensed-SemiBold.ttf",
		"bold": "res://assets/fonts/BarlowCondensed-Bold.ttf"}.get(weight, "res://assets/fonts/BarlowCondensed-SemiBold.ttf") as String
	var f: Font = load(path) if ResourceLoader.exists(path) else ThemeDB.fallback_font
	_fonts[weight] = f
	return f


static func now() -> float:
	return RealClock.ms() / 1000.0


## A heartbeat: two quick swells (lub-dub) per beat, 0..1.
static func beat(t: float, bpm := 60.0) -> float:
	var p := fmod(t * bpm / 60.0, 1.0)
	return exp(-pow((p - 0.08) * 22.0, 2.0)) + 0.6 * exp(-pow((p - 0.26) * 22.0, 2.0))


static func _n(x: float, seed: float) -> float:
	# Smooth cheap noise: three detuned sines.
	return (sin(x * 1.7 + seed * 3.1) + sin(x * 2.9 + seed * 1.3) * 0.6 + sin(x * 5.3 + seed * 7.7) * 0.3) / 1.9


## The outline of `r` as a breathing organic loop (corners rounded, edges
## swelling with noise). `grow` 0..1 unfurls it from its centre line.
static func outline(r: Rect2, t: float, seed: float, wobble := 3.0, grow := 1.0, steps := 56) -> PackedVector2Array:
	# A rounded rectangle walked by arc length (the old polar superellipse cut
	# wide panels' corners by ~10 %, so corner text hung outside the shape),
	# each point pushed along its normal by a slow noise.
	var pts := PackedVector2Array()
	var c := r.get_center()
	var hw := r.size.x * 0.5
	var hh := r.size.y * 0.5 * clampf(grow, 0.0, 1.0)
	var rad := minf(minf(hw, hh), 14.0)
	var sx := maxf(hw - rad, 0.0)
	var sy := maxf(hh - rad, 0.0)
	var arc := PI * 0.5 * rad
	# Segments: right, corner, bottom, corner, left, corner, top, corner.
	var lens := [2.0 * sy, arc, 2.0 * sx, arc, 2.0 * sy, arc, 2.0 * sx, arc]
	var per := 0.0
	for l in lens:
		per += l
	var n := maxi(steps, int(per / 12.0))
	for i in n:
		var d := per * i / n
		var seg := 0
		while seg < 7 and d > lens[seg]:
			d -= lens[seg]
			seg += 1
		var p := Vector2.ZERO
		var nrm := Vector2.ZERO
		match seg:
			0: p = Vector2(hw, -sy + d); nrm = Vector2.RIGHT
			2: p = Vector2(sx - d, hh); nrm = Vector2.DOWN
			4: p = Vector2(-hw, sy - d); nrm = Vector2.LEFT
			6: p = Vector2(-sx + d, -hh); nrm = Vector2.UP
			_:
				var q := int((seg - 1) / 2.0)
				var cc: Vector2 = [Vector2(sx, sy), Vector2(-sx, sy), Vector2(-sx, -sy), Vector2(sx, -sy)][q]
				var ang := q * PI * 0.5 + (d / maxf(rad, 0.001))
				nrm = Vector2(cos(ang), sin(ang))
				p = cc + nrm * rad
		var a := TAU * float(i) / n
		var w := wobble * (_n(a * 3.0 + t * 0.9, seed) + 0.35 * _n(a * 11.0 - t * 1.7, seed + 2.0))
		pts.append(c + p + nrm * w)
	return pts


## An organic panel: dark wet body, a flesh rim that pulses, veins that
## creep in from the edges. `grow` 0..1 for opening/closing.
static func membrane(ci: CanvasItem, r: Rect2, t: float, seed := 0.0, tint := FLESH, alpha := 0.92, grow := 1.0) -> void:
	if grow <= 0.01:
		return
	var pts := outline(r, t, seed, 3.5, grow)
	var pulse := beat(t + seed * 0.37, 52.0)
	var body := PackedColorArray()
	var c := r.get_center()
	for p in pts:
		var edge := clampf((p - c).length() / maxf(r.size.length() * 0.5, 1.0), 0.0, 1.0)
		body.append(DARK.lerp(tint * 0.5, edge * edge * 0.6) * Color(1, 1, 1, alpha))
	ci.draw_polygon(pts, body)
	# Veins: a few branching curves from the rim inwards.
	var vc := Color(tint.lightened(0.25), (0.18 + 0.18 * pulse) * alpha)
	var n := int(clampf(r.size.length() / 120.0, 2.0, 7.0))
	for v in n:
		var start := pts[int(fposmod(seed * 13.0 + v * 7.3, 1.0) * pts.size()) % pts.size()]
		var dir := (c - start).normalized()
		var side := Vector2(-dir.y, dir.x)
		var line := PackedVector2Array()
		var lenv := minf(r.size.x, r.size.y) * (0.25 + 0.2 * fposmod(v * 0.618 + seed, 1.0))
		for k in 9:
			var f := k / 8.0
			line.append(start + dir * lenv * f + side * sin(f * 5.0 + v + t * 0.6) * 6.0 * f)
		ci.draw_polyline(line, vc, 1.4, true)
		var mid := line[5]
		ci.draw_line(mid, mid + (side * (1.0 if v % 2 == 0 else -1.0) + dir).normalized() * lenv * 0.3, Color(vc, vc.a * 0.7), 1.0, true)
	# The rim: thick, brighter on the beat.
	var rim := pts.duplicate()
	rim.append(pts[0])
	ci.draw_polyline(rim, Color(tint.lightened(0.15 + 0.25 * pulse), 0.85 * alpha), 2.2, true)
	ci.draw_polyline(rim, Color(BONE, (0.06 + 0.1 * pulse) * alpha), 0.8, true)


## A bar of twisted fibres filling `frac` of `r`; past it the strands are
## torn (frayed ends that twitch). Faster pulse as it runs low.
static func sinew(ci: CanvasItem, r: Rect2, frac: float, col: Color, t: float, seed := 0.0, strands := 5) -> void:
	frac = clampf(frac, 0.0, 1.0)
	var low := 1.0 - frac
	var bpm := 60.0 + low * 90.0
	var pulse := beat(t, bpm)
	# The sheath behind.
	var sheath := outline(r.grow(5.0), t, seed, 1.6, 1.0, 40)
	ci.draw_colored_polygon(sheath, Color(DARK, 0.72))
	var end := r.position.x + r.size.x * frac
	var cy := r.get_center().y
	var amp := r.size.y * 0.42
	for s in strands:
		var ph := s * TAU / strands + seed
		var line := PackedVector2Array()
		var steps := maxi(2, int(r.size.x * frac / 6.0))
		for k in steps + 1:
			var x := r.position.x + (end - r.position.x) * k / steps
			var y := cy + sin(x * 0.07 + ph + t * 2.0) * amp * (0.75 + 0.25 * sin(x * 0.013 + s))
			line.append(Vector2(x, y))
		if line.size() >= 2:
			var w := 2.0 + pulse * 1.2
			ci.draw_polyline(line, Color(col.darkened(0.35 - 0.12 * s / strands), 0.95), w, true)
			ci.draw_polyline(line, Color(col.lightened(0.35), 0.35 + 0.3 * pulse), 0.8, true)
		# The torn end of each strand: curls and twitches.
		if frac < 0.999:
			var y0 := cy + sin(end * 0.07 + ph + t * 2.0) * amp
			var tw := sin(t * 13.0 + s * 2.1) * 2.0
			var curl := Vector2(end + 4.0 + s % 3 * 3.0, y0 + (s - strands * 0.5) * 2.5 + tw)
			ci.draw_line(Vector2(end, y0), curl, Color(col.darkened(0.2), 0.8), 1.2, true)
	# Knots where the strands bind, every so often, pulsing.
	var kx := r.position.x + 10.0
	while kx < end - 4.0:
		ci.draw_circle(Vector2(kx, cy), 2.2 + pulse * 1.0, Color(col.lightened(0.2), 0.75))
		kx += 46.0
	# What was lost: a faint dark channel with loose threads.
	if frac < 0.999:
		ci.draw_line(Vector2(end + 10.0, cy), Vector2(r.end.x, cy), Color(col, 0.12), 1.0)


## One Jeimubian rune per character of `text` (procedural, stable per
## character), `h` tall from `pos` (top-left). `on` 0..1 writes them on.
static func glyphs(ci: CanvasItem, text: String, pos: Vector2, h: float, col: Color, t := 0.0, on := 1.0) -> float:
	var x := pos.x
	var w := h * 0.62
	var shown := int(ceil(text.length() * clampf(on, 0.0, 1.0)))
	for i in shown:
		var ch := text.unicode_at(i)
		if ch == 32:
			x += w * 0.6
			continue
		rune(ci, ch, Vector2(x, pos.y), h, col, t + i * 0.3)
		x += w + h * 0.16
	return x - pos.x


static func rune(ci: CanvasItem, code: int, at: Vector2, h: float, col: Color, t := 0.0) -> void:
	var w := h * 0.62
	var rng := RandomNumberGenerator.new()
	rng.seed = code * 7919 + 13
	var strokes := rng.randi_range(2, 4)
	var th := maxf(1.2, h * 0.11)
	for s in strokes:
		var a := Vector2(rng.randi_range(0, 2) * 0.5, rng.randi_range(0, 3) / 3.0)
		var b := Vector2(rng.randi_range(0, 2) * 0.5, rng.randi_range(0, 3) / 3.0)
		if a == b:
			b = Vector2(1.0 - a.x, 1.0 - a.y)
		var bend := rng.randf_range(-0.35, 0.35)
		var line := PackedVector2Array()
		for k in 6:
			var f := k / 5.0
			var p := a.lerp(b, f)
			var nrm := Vector2(-(b - a).y, (b - a).x)
			p += nrm * bend * sin(f * PI)
			line.append(at + Vector2(p.x * w, p.y * h))
		ci.draw_polyline(line, col, th, true)
	# A node (a nucleus) on one stroke end, breathing.
	var nd := Vector2(rng.randi_range(0, 2) * 0.5, rng.randi_range(0, 3) / 3.0)
	ci.draw_circle(at + Vector2(nd.x * w, nd.y * h), th * (0.9 + 0.3 * sin(t * 3.0)), col)


## Width of `text` at `size` (Barlow), for layout.
static func width(text: String, size: int, weight := "semibold") -> float:
	return font(weight).get_string_size(text, HORIZONTAL_ALIGNMENT_LEFT, -1, size).x


## Words that arrive as glyphs and settle into letters, left to right.
## `age` seconds since it started; `cps` letters a second; centred on
## `centre` when `centred`. Letters past the settled front flicker as runes.
static func decode(ci: CanvasItem, text: String, centre: Vector2, size: int, col: Color, age: float,
		cps := 45.0, centred := true, weight := "semibold", shadow := true) -> void:
	var f := font(weight)
	var total := f.get_string_size(text, HORIZONTAL_ALIGNMENT_LEFT, -1, size).x
	var x0 := centre.x - total * 0.5 if centred else centre.x
	var settled := maxi(0, int(age * cps))
	var front := settled + 4
	if settled >= text.length():
		if shadow:
			ci.draw_string(f, Vector2(x0 + 1.5, centre.y + 1.5), text, HORIZONTAL_ALIGNMENT_LEFT, -1, size, Color(0, 0, 0, col.a * 0.75))
		ci.draw_string(f, Vector2(x0, centre.y), text, HORIZONTAL_ALIGNMENT_LEFT, -1, size, col)
		return
	var head := text.substr(0, settled)
	if shadow:
		ci.draw_string(f, Vector2(x0 + 1.5, centre.y + 1.5), head, HORIZONTAL_ALIGNMENT_LEFT, -1, size, Color(0, 0, 0, col.a * 0.75))
	ci.draw_string(f, Vector2(x0, centre.y), head, HORIZONTAL_ALIGNMENT_LEFT, -1, size, col)
	var x := x0 + f.get_string_size(head, HORIZONTAL_ALIGNMENT_LEFT, -1, size).x
	var h := size * 0.62
	for i in range(settled, mini(front, text.length())):
		var ch := text.unicode_at(i)
		var cw := f.get_string_size(text.substr(i, 1), HORIZONTAL_ALIGNMENT_LEFT, -1, size).x
		if ch != 32:
			var flick := ch + int(age * 24.0) * 31 + i
			rune(ci, flick, Vector2(x + cw * 0.5 - h * 0.31, centre.y - h), h, Color(BILE.lerp(col, 0.4), col.a * (1.0 - (i - settled) * 0.2)), age)
		x += cw


## A key cap grown like a seed pod: the key in the middle, ribs round it,
## `ring` 0..1 a closing ring of thorns (time left), `hot` brightens it.
static func pod(ci: CanvasItem, c: Vector2, key: String, t: float, col := BILE, size := 26.0, ring := -1.0, hot := 0.0) -> void:
	var r := size * (1.0 + 0.05 * beat(t, 90.0))
	var pts := PackedVector2Array()
	for i in 24:
		var a := TAU * i / 24.0
		var rr := r * (1.0 + 0.07 * sin(a * 5.0 + t * 2.0) + 0.04 * sin(a * 3.0 - t * 3.1))
		pts.append(c + Vector2(cos(a) * rr * (1.0 + 0.35 * clampf(key.length() - 1, 0, 4) * 0.25 * 2.0), sin(a) * rr))
	ci.draw_colored_polygon(pts, Color(DARK, 0.9))
	var rim := pts.duplicate()
	rim.append(pts[0])
	ci.draw_polyline(rim, Color(col.lightened(hot * 0.4), 0.9), 2.0 + hot * 2.0, true)
	# Ribs.
	for i in 6:
		var a := TAU * i / 6.0 + t * 0.2
		ci.draw_line(c + Vector2(cos(a), sin(a)) * r * 0.78, c + Vector2(cos(a), sin(a)) * r * 0.95, Color(col, 0.45), 1.5, true)
	var f := font("bold")
	var fs := int(size * 0.85)
	var w := f.get_string_size(key, HORIZONTAL_ALIGNMENT_LEFT, -1, fs).x
	ci.draw_string(f, c + Vector2(-w * 0.5, fs * 0.36), key, HORIZONTAL_ALIGNMENT_LEFT, -1, fs, Color(BONE.lerp(col, 0.25), 1.0))
	if ring >= 0.0:
		# Thorns round it; the ones left glow, the spent ones wither.
		var n := 28
		for i in n:
			var f2 := float(i) / n
			var a := -PI * 0.5 + TAU * f2
			var live := f2 < ring
			var r0 := r * 1.55
			var r1 := r0 + (10.0 if live else 4.0)
			ci.draw_line(c + Vector2(cos(a), sin(a)) * r0, c + Vector2(cos(a + 0.05), sin(a + 0.05)) * r1,
					Color(col.lightened(0.3) if live else Color(col, 0.25), 0.95 if live else 0.3), 3.0 if live else 1.5, true)


## A label in Barlow with a soft shadow (left-aligned at `p`, baseline).
static func text(ci: CanvasItem, t: String, p: Vector2, size: int, col: Color, weight := "semibold") -> void:
	var f := font(weight)
	ci.draw_string(f, p + Vector2(1.5, 1.5), t, HORIZONTAL_ALIGNMENT_LEFT, -1, size, Color(0, 0, 0, col.a * 0.7))
	ci.draw_string(f, p, t, HORIZONTAL_ALIGNMENT_LEFT, -1, size, col)


static func text_c(ci: CanvasItem, t: String, centre: Vector2, size: int, col: Color, weight := "semibold") -> void:
	text(ci, t, centre - Vector2(width(t, size, weight) * 0.5, 0.0), size, col, weight)


## Cracks across `r` (damage): jagged lines from one edge, `k` 0..1.
static func tear(ci: CanvasItem, r: Rect2, k: float, seed: float, col := Color(0.9, 0.15, 0.1)) -> void:
	if k <= 0.02:
		return
	var rng := RandomNumberGenerator.new()
	rng.seed = int(seed * 1000.0)
	for i in int(2 + k * 4):
		var p := Vector2(r.position.x + rng.randf() * r.size.x, r.position.y)
		var line := PackedVector2Array([p])
		for j in 5:
			p += Vector2(rng.randf_range(-8, 8), r.size.y / 5.0)
			line.append(p)
		ci.draw_polyline(line, Color(col, k * 0.8), 1.5, true)


## Membrane-backed menu panels and buttons (pause menu, terminal, debrief).
## Call on a container: its own stylebox goes, a living membrane is drawn
## behind its children, redrawn every frame.
static func dress_panel(panel: Control, seed := 0.0, tint := FLESH) -> void:
	panel.add_theme_stylebox_override("panel", _margins(StyleBoxEmpty.new(), 30, 24))
	panel.draw.connect(func() -> void:
		membrane(panel, Rect2(Vector2.ZERO, panel.size).grow(4.0), now(), seed, tint, 0.95))
	var p := _Pulse.new()
	p.target = panel
	panel.add_child(p, false, Node.INTERNAL_MODE_FRONT)


## A button that is a word, not a box: Barlow, a glyph that grows before it
## and a tendril under it on hover/focus.
static func dress_button(b: Button, size := 22) -> void:
	for st in ["normal", "hover", "pressed", "focus", "disabled", "hover_pressed"]:
		b.add_theme_stylebox_override(st, _margins(StyleBoxEmpty.new(), 26, 4))
	b.add_theme_font_override("font", font("semibold"))
	b.add_theme_font_size_override("font_size", size)
	b.add_theme_color_override("font_color", Color(BONE, 0.78))
	b.add_theme_color_override("font_hover_color", BONE)
	b.add_theme_color_override("font_focus_color", BONE)
	b.add_theme_color_override("font_pressed_color", BILE)
	b.add_theme_color_override("font_disabled_color", Color(BONE, 0.28))
	b.alignment = HORIZONTAL_ALIGNMENT_LEFT
	b.draw.connect(func() -> void:
		var hot := b.is_hovered() or b.has_focus() or (b.toggle_mode and b.button_pressed)
		var t := now()
		var cy := b.size.y * 0.5
		if hot and not b.disabled:
			rune(b, b.text.hash() & 0xffff, Vector2(4.0, cy - 8.0), 16.0, Color(BILE, 0.9), t)
			var line := PackedVector2Array()
			var w := Organ.width(b.text, size) + 10.0
			for k in 12:
				var f := k / 11.0
				line.append(Vector2(26.0 + w * f, b.size.y - 3.0 + sin(f * 9.0 + t * 6.0) * 1.6))
			b.draw_polyline(line, Color(FLESH.lightened(0.45), 0.9), 1.6, true)
		else:
			b.draw_circle(Vector2(12.0, cy), 2.0, Color(BONE, 0.25 if b.disabled else 0.45)))
	var p := _Pulse.new()
	p.target = b
	b.add_child(p, false, Node.INTERNAL_MODE_FRONT)


## A Theme for whole menus: Barlow everywhere, sliders as a sinew line with
## a node, check boxes and option lists without boxes.
static func theme() -> Theme:
	var th := Theme.new()
	th.default_font = font("semibold")
	th.default_font_size = 18
	var line := StyleBoxLine.new()
	line.color = Color(FLESH.lightened(0.25), 0.8)
	line.thickness = 3
	th.set_stylebox("slider", "HSlider", line)
	var fill := StyleBoxLine.new()
	fill.color = Color(BILE, 0.7)
	fill.thickness = 3
	th.set_stylebox("grabber_area", "HSlider", fill)
	th.set_stylebox("grabber_area_highlight", "HSlider", fill)
	for cls in ["CheckBox", "OptionButton"]:
		for st in ["normal", "hover", "pressed", "focus", "hover_pressed"]:
			var sb := StyleBoxFlat.new()
			sb.bg_color = Color(DARK, 0.0 if st == "normal" else 0.35)
			sb.border_color = Color(FLESH.lightened(0.3), 0.0 if st == "normal" else 0.6)
			sb.border_width_bottom = 1
			_margins(sb, 8, 3)
			th.set_stylebox(st, cls, sb)
		th.set_color("font_color", cls, Color(BONE, 0.8))
		th.set_color("font_hover_color", cls, BONE)
	th.set_color("font_color", "Label", Color(BONE, 0.85))
	return th


static func dress_label(l: Label, size: int, col: Color, weight := "semibold") -> void:
	l.add_theme_font_override("font", font(weight))
	l.add_theme_font_size_override("font_size", size)
	l.add_theme_color_override("font_color", col)


static func _margins(sb: StyleBox, h: float, v: float) -> StyleBox:
	sb.content_margin_left = h
	sb.content_margin_right = h
	sb.content_margin_top = v
	sb.content_margin_bottom = v
	return sb


## Redraws its target every frame while visible (the membranes breathe).
class _Pulse:
	extends Node
	var target: CanvasItem

	func _init() -> void:
		process_mode = Node.PROCESS_MODE_ALWAYS

	func _process(_dt: float) -> void:
		if is_instance_valid(target) and target.is_visible_in_tree():
			target.queue_redraw()
