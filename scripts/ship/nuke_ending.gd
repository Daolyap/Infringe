class_name NukeEnding
extends Node3D
## The nuke Easter egg (owner, 2026-12-02: "the camera films the spaceship
## from an extreme long shot, with Earth in the background, and a nuclear
## blast in space should decimate the ship, and then you die"). Code 1337 on
## the arming panel (NukePad) starts it:
##   0.0 s  cut to a long lens far off the ship: the hull small against the
##          planet's limb, a slow push in, total silence;
##   3.2 s  a pinprick of light at the ship, then the flash (white screen),
##          a fireball, a flat shockwave ring, hull plates flung out spinning;
##   7.5 s  fade to black, a title card;
##   13 s   you die: the game reloads (scripted runs stop instead).
## The exterior hull is built here, round the bridge at Mothership.ORIGIN,
## out of separate plates so it can come apart.

signal finished

const T_FLASH := 3.2
const T_BLACK := 7.5
const T_CARD := 8.5
const T_END := 13.0

var t := 0.0
var _cam: Camera3D
var _plates: Array = []  # [MeshInstance3D, velocity, spin axis, spin rate]
var _fire: MeshInstance3D
var _fire_mat: StandardMaterial3D
var _ring: MeshInstance3D
var _ring_mat: StandardMaterial3D
var _flash_light: OmniLight3D
var _overlay: CanvasLayer
var _white: ColorRect
var _black: ColorRect
var _card: Label
var _sub: Label
var _blown := false
var _done := false
var _cam_from := Vector3.ZERO
var _cam_to := Vector3.ZERO


## Start the ending under `parent` (the mothership).
static func play(parent: Node) -> NukeEnding:
	var e := NukeEnding.new()
	e.name = "NukeEnding"
	parent.add_child(e)
	return e


func _ready() -> void:
	add_to_group("nuke_ending")
	global_position = Mothership.ORIGIN
	_build_hull()
	# The long lens: far out on the window's side, so the planet's limb sits
	# behind the ship (Mothership._planet: centre (0, -1000, -2150) in ship space).
	_cam = Camera3D.new()
	_cam.fov = 14.0
	_cam.far = 20000.0
	add_child(_cam)
	_cam_from = Vector3(260.0, 140.0, 820.0)
	_cam_to = Vector3(215.0, 115.0, 690.0)
	_cam.position = _cam_from
	_cam.look_at_from_position(_cam_from + global_position, global_position + Vector3(0, -60, 0))
	_cam.current = true
	# Keep the game's look on this camera too.
	var st := get_tree().get_first_node_in_group("stylise") as Stylise
	if st:
		var mine := Stylise.new()
		_cam.add_child(mine)
		mine.set_mode(st.mode)
	var hud := get_tree().get_first_node_in_group("hud") as CanvasLayer
	if hud:
		hud.visible = false
	var pl := get_tree().get_first_node_in_group("player") as Reaper
	if pl:
		pl.input_locked = true
	_build_overlay()


func _build_hull() -> void:
	var hull := StandardMaterial3D.new()
	hull.albedo_color = Color(0.2, 0.19, 0.24)
	hull.metallic = 0.6
	hull.roughness = 0.45
	var trim := StandardMaterial3D.new()
	trim.albedo_color = Color(0.3, 0.95, 0.8)
	trim.emission_enabled = true
	trim.emission = Color(0.3, 0.95, 0.8)
	trim.emission_energy_multiplier = 2.5
	var sectors := 24
	for i in sectors:
		var a0 := TAU * i / sectors
		var a1 := TAU * (i + 1) / sectors
		# Lower saucer and upper shoulder, each its own plate.
		for part in 2:
			var mi := MeshInstance3D.new()
			mi.mesh = _sector(a0, a1, part)
			mi.material_override = hull
			add_child(mi)
			_plates.append([mi, Vector3.ZERO, Vector3.ZERO, 0.0])
		# A rim light per sector.
		var lamp := MeshInstance3D.new()
		var bm := BoxMesh.new()
		bm.size = Vector3(2.2, 0.6, 0.6)
		lamp.mesh = bm
		lamp.material_override = trim
		var am := (a0 + a1) * 0.5
		lamp.position = Vector3(sin(am), 0, cos(am)) * 60.5 + Vector3(0, -3.0, 0)
		lamp.rotation.y = am
		add_child(lamp)
		_plates.append([lamp, Vector3.ZERO, Vector3.ZERO, 0.0])
	# The bridge dome and the long window's glow.
	var dome := MeshInstance3D.new()
	var sm := SphereMesh.new()
	sm.radius = 24.0
	sm.height = 30.0
	sm.is_hemisphere = true
	dome.mesh = sm
	dome.material_override = hull
	dome.position = Vector3(0, 4.0, 0)
	add_child(dome)
	_plates.append([dome, Vector3.ZERO, Vector3.ZERO, 0.0])
	var glow := MeshInstance3D.new()
	var tm := TorusMesh.new()
	tm.inner_radius = 23.5
	tm.outer_radius = 24.6
	glow.mesh = tm
	glow.material_override = trim
	glow.position = Vector3(0, 8.0, 0)
	add_child(glow)
	_plates.append([glow, Vector3.ZERO, Vector3.ZERO, 0.0])


## One wedge of the saucer between angles a0..a1: part 0 the underside
## (a shallow cone to the beam emitter), part 1 the upper shoulder.
func _sector(a0: float, a1: float, part: int) -> ArrayMesh:
	var st := SurfaceTool.new()
	st.begin(Mesh.PRIMITIVE_TRIANGLES)
	var rings := [[0.0, 22.0], [-6.0, 52.0], [-3.0, 62.0]] if part == 0 else [[-3.0, 62.0], [5.0, 46.0], [9.0, 24.0]]
	for k in rings.size() - 1:
		var r0: Array = rings[k]
		var r1: Array = rings[k + 1]
		var p00 := Vector3(sin(a0) * r0[1], r0[0], cos(a0) * r0[1])
		var p01 := Vector3(sin(a1) * r0[1], r0[0], cos(a1) * r0[1])
		var p10 := Vector3(sin(a0) * r1[1], r1[0], cos(a0) * r1[1])
		var p11 := Vector3(sin(a1) * r1[1], r1[0], cos(a1) * r1[1])
		for tri in [[p00, p10, p11], [p00, p11, p01]]:
			var n := ((tri[1] as Vector3) - (tri[0] as Vector3)).cross((tri[2] as Vector3) - (tri[0] as Vector3)).normalized()
			if n.dot(((tri[0] as Vector3) + (tri[2] as Vector3)) * 0.5) < 0.0 and part == 1:
				n = -n
			for p: Vector3 in tri:
				st.set_normal(n)
				st.add_vertex(p)
	st.generate_normals()
	return st.commit()


func _build_overlay() -> void:
	_overlay = CanvasLayer.new()
	_overlay.layer = 30
	add_child(_overlay)
	_white = ColorRect.new()
	_white.color = Color(1, 1, 1, 0)
	_white.set_anchors_preset(Control.PRESET_FULL_RECT)
	_white.mouse_filter = Control.MOUSE_FILTER_IGNORE
	_overlay.add_child(_white)
	_black = ColorRect.new()
	_black.color = Color(0, 0, 0, 0)
	_black.set_anchors_preset(Control.PRESET_FULL_RECT)
	_black.mouse_filter = Control.MOUSE_FILTER_IGNORE
	_overlay.add_child(_black)
	_card = Label.new()
	_card.text = "YOU DIED"
	_card.add_theme_font_size_override("font_size", 64)
	_card.add_theme_color_override("font_color", Color(0.85, 0.15, 0.15, 0))
	_card.set_anchors_preset(Control.PRESET_CENTER)
	_card.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	_card.grow_horizontal = Control.GROW_DIRECTION_BOTH
	_card.position.y -= 40
	_overlay.add_child(_card)
	_sub = Label.new()
	_sub.text = "Code 1337. The ship, the harvest and you: a new ring of debris in low orbit.\nDown there, nobody will ever explain the second sun."
	_sub.add_theme_font_size_override("font_size", 20)
	_sub.add_theme_color_override("font_color", Color(0.8, 0.8, 0.8, 0))
	_sub.set_anchors_preset(Control.PRESET_CENTER)
	_sub.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	_sub.grow_horizontal = Control.GROW_DIRECTION_BOTH
	_sub.position.y += 30
	_overlay.add_child(_sub)


func _process(dt: float) -> void:
	if _done:
		return
	t += dt
	# The slow push in (ease), the camera shaken by the blast.
	var k := smoothstep(0.0, T_BLACK, t)
	var shake := Vector3.ZERO
	if _blown and t < T_FLASH + 2.5:
		var s := (1.0 - (t - T_FLASH) / 2.5) * 3.0
		shake = Vector3(randf_range(-s, s), randf_range(-s, s), 0)
	var eye := _cam_from.lerp(_cam_to, k) + shake
	_cam.look_at_from_position(global_position + eye, global_position + Vector3(0, -60, 0))
	if t >= T_FLASH - 0.25 and _fire == null:
		_pinprick()
	if t >= T_FLASH and not _blown:
		_blow()
	if _blown:
		_blast_step(dt)
	# Flash, then the long fade to black, then the card.
	if _blown:
		_white.color.a = clampf(1.0 - (t - T_FLASH) / 1.2, 0.0, 1.0)
	_black.color.a = clampf((t - T_BLACK) / 1.0, 0.0, 1.0)
	var ca := clampf((t - T_CARD) / 0.8, 0.0, 1.0)
	_card.add_theme_color_override("font_color", Color(0.85, 0.15, 0.15, ca))
	_sub.add_theme_color_override("font_color", Color(0.8, 0.8, 0.8, clampf((t - T_CARD - 1.0) / 0.8, 0.0, 1.0)))
	if t >= T_END:
		_finish()


## A pinprick of light where the bomb went off: the last quiet moment.
func _pinprick() -> void:
	_fire = MeshInstance3D.new()
	var sm := SphereMesh.new()
	sm.radius = 1.0
	sm.height = 2.0
	_fire.mesh = sm
	_fire_mat = StandardMaterial3D.new()
	_fire_mat.shading_mode = BaseMaterial3D.SHADING_MODE_UNSHADED
	_fire_mat.albedo_color = Color(1.0, 0.97, 0.85)
	_fire_mat.transparency = BaseMaterial3D.TRANSPARENCY_ALPHA
	_fire.material_override = _fire_mat
	_fire.position = Vector3(0, -2.0, 0)
	_fire.scale = Vector3.ONE * 3.0
	add_child(_fire)


func _blow() -> void:
	_blown = true
	_flash_light = OmniLight3D.new()
	_flash_light.omni_range = 4000.0
	_flash_light.light_energy = 40.0
	_flash_light.light_color = Color(1.0, 0.9, 0.7)
	add_child(_flash_light)
	_ring = MeshInstance3D.new()
	var tm := TorusMesh.new()
	tm.inner_radius = 0.92
	tm.outer_radius = 1.0
	tm.rings = 96
	_ring.mesh = tm
	_ring_mat = StandardMaterial3D.new()
	_ring_mat.shading_mode = BaseMaterial3D.SHADING_MODE_UNSHADED
	_ring_mat.albedo_color = Color(1.0, 0.85, 0.6, 0.9)
	_ring_mat.transparency = BaseMaterial3D.TRANSPARENCY_ALPHA
	_ring.material_override = _ring_mat
	_ring.rotation = Vector3(0.25, 0, 0.1)
	add_child(_ring)
	# Every plate flies out from the blast, spinning.
	var rng := RandomNumberGenerator.new()
	rng.seed = 1337
	for p: Array in _plates:
		var mi := p[0] as Node3D
		var c := mi.position
		if mi is MeshInstance3D and (mi as MeshInstance3D).mesh is ArrayMesh:
			var aabb := (mi as MeshInstance3D).mesh.get_aabb()
			c = mi.position + aabb.get_center()
		var out := (c - Vector3(0, -2, 0)).normalized()
		if out.length() < 0.1:
			out = Vector3.UP
		p[1] = out * rng.randf_range(60.0, 160.0) + Vector3(rng.randf_range(-20, 20), rng.randf_range(-20, 20), rng.randf_range(-20, 20))
		p[2] = Vector3(rng.randf_range(-1, 1), rng.randf_range(-1, 1), rng.randf_range(-1, 1)).normalized()
		p[3] = rng.randf_range(0.5, 3.0)
	var sfx := AudioStreamPlayer.new()
	sfx.stream = Synth.boom()
	sfx.pitch_scale = 0.45
	sfx.volume_db = -4.0
	add_child(sfx)
	sfx.play()


func _blast_step(dt: float) -> void:
	var bt := t - T_FLASH
	# The fireball: fast to 160 m, white to orange to a dull red, fading.
	var r := 160.0 * (1.0 - exp(-bt * 2.2))
	_fire.scale = Vector3.ONE * maxf(r, 3.0)
	var heat := clampf(bt / 3.0, 0.0, 1.0)
	_fire_mat.albedo_color = Color(1.0, 0.97, 0.85).lerp(Color(1.0, 0.45, 0.12), heat).lerp(Color(0.5, 0.08, 0.05), clampf(bt / 5.0, 0.0, 1.0))
	_fire_mat.albedo_color.a = clampf(1.2 - bt / 4.0, 0.0, 1.0)
	_flash_light.light_energy = 40.0 * exp(-bt * 1.5)
	# The shockwave: a thin ring racing out.
	_ring.scale = Vector3.ONE * (bt * 420.0 + 5.0)
	_ring_mat.albedo_color.a = clampf(0.9 - bt / 3.5, 0.0, 1.0)
	for p: Array in _plates:
		var mi := p[0] as Node3D
		mi.position += (p[1] as Vector3) * dt
		if (p[2] as Vector3).length() > 0.1:
			mi.rotate((p[2] as Vector3), float(p[3]) * dt)


func _finish() -> void:
	_done = true
	finished.emit()
	# Then you die: start over (scripted runs and tests just stop here).
	if not OS.has_environment("INF_FIXED_FPS") and DisplayServer.get_name() != "headless":
		get_tree().reload_current_scene()
