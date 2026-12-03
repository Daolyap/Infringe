class_name Stylise
extends MeshInstance3D
## The game's look (owner chose stylised 3D, 2026-12-01; ink is the base):
## a full-screen pass on the camera over the opaque frame. Modes: plain, ink
## (banded light + outlines, the default), pixel art (2026-12-02 prototype:
## the 3D frame rendered at ~`render.pixel_lines` lines and scaled up with
## nearest, so the pass works per art pixel; the HUD stays sharp). Settings >
## Look picks it (saved); F1 > Look switches it live; `LOOK=0..2` for shots.

const MODES := ["Plain", "Ink", "Pixel art"]

var mode := 1
var _mat: ShaderMaterial
## Pixel art on (systems that pick their own textures read this: blood decals).
static var pixel := false


func _ready() -> void:
	add_to_group("stylise")
	var q := QuadMesh.new()
	q.size = Vector2(2, 2)
	mesh = q
	_mat = ShaderMaterial.new()
	_mat.shader = load("res://shaders/stylise.gdshader")
	_mat.render_priority = Material.RENDER_PRIORITY_MIN  # before every transparent effect
	material_override = _mat
	extra_cull_margin = 16384.0
	cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
	var m := int(Settings.get_value("look"))
	if OS.get_environment("LOOK") != "":
		m = int(OS.get_environment("LOOK"))
	set_mode(m)
	DebugHook.pick(self, "Look", "Style", MODES, func(i: int) -> String:
		set_mode(i)
		return MODES[i])


func set_mode(m: int) -> void:
	mode = clampi(m, 0, MODES.size() - 1)
	_mat.set_shader_parameter("mode", mode)
	visible = mode != 0
	pixel = mode == 2
	RenderingServer.global_shader_parameter_set("pixel_art", 1.0 if pixel else 0.0)
	RenderingServer.decals_set_filter(RenderingServer.DECAL_FILTER_NEAREST_MIPMAPS if pixel else RenderingServer.DECAL_FILTER_LINEAR_MIPMAPS)
	_apply_scale()


## Pixel art renders the 3D small (a whole-number fraction of the window, so
## every art pixel is the same size on screen) and scales it up crisply;
## screen-space AA would smear the pixels.
func _apply_scale() -> void:
	var vp := get_viewport()
	if vp == null:
		return
	# Pixel art: no live sky reflections or SSR (smooth gradients on glass and
	# paint fight the pixels); the realistic looks keep them.
	for we in get_tree().get_nodes_in_group("world_env"):
		var env: Environment = (we as WorldEnvironment).environment
		if env == null:
			continue
		if not env.has_meta("refl_src"):
			env.set_meta("refl_src", env.reflected_light_source)
		env.reflected_light_source = Environment.REFLECTION_SOURCE_DISABLED if mode == 2 else int(env.get_meta("refl_src"))
	if mode == 2:
		var h := float(vp.get_visible_rect().size.y)
		var k := maxf(1.0, roundf(h / Tuning.number("render.pixel_lines", 360.0)))
		vp.scaling_3d_mode = Viewport.SCALING_3D_MODE_NEAREST
		vp.scaling_3d_scale = 1.0 / k
		vp.screen_space_aa = Viewport.SCREEN_SPACE_AA_DISABLED
	else:
		vp.scaling_3d_mode = Viewport.SCALING_3D_MODE_BILINEAR
		vp.scaling_3d_scale = 1.0
		vp.screen_space_aa = Viewport.SCREEN_SPACE_AA_FXAA


func _notification(what: int) -> void:
	if what == NOTIFICATION_ENTER_TREE:
		get_viewport().size_changed.connect(_apply_scale)
	elif what == NOTIFICATION_EXIT_TREE and get_viewport().size_changed.is_connected(_apply_scale):
		get_viewport().size_changed.disconnect(_apply_scale)
