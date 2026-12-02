extends TestCase
## The looks (Stylise): pixel art renders the 3D small with nearest scaling
## and no screen-space AA, and the realistic looks get both back; the
## authored pixel textures (tools/pixel) are all there.


func test_pixel_art_mode_switches_the_renderer() -> void:
	var w := world()
	var cam := Camera3D.new()
	w.add_child(cam)
	var st := Stylise.new()
	cam.add_child(st)
	await ticks(1)
	var vp := st.get_viewport()
	st.set_mode(2)
	check(Stylise.pixel, "pixel art is on")
	check(vp.scaling_3d_mode == Viewport.SCALING_3D_MODE_NEAREST, "rendered small, scaled up crisp")
	check(vp.scaling_3d_scale <= 1.0, "at most full size (%.2f)" % vp.scaling_3d_scale)
	check(vp.screen_space_aa == Viewport.SCREEN_SPACE_AA_DISABLED, "no FXAA smearing the pixels")
	st.set_mode(1)
	check(not Stylise.pixel, "ink: pixel art off")
	check(vp.scaling_3d_scale == 1.0 and vp.screen_space_aa == Viewport.SCREEN_SPACE_AA_FXAA, "ink: full size with FXAA again")


func test_the_authored_pixel_textures_exist() -> void:
	for n in ["facades", "roof_tar", "asphalt", "pavement", "grass", "leaves", "blood", "signs"]:
		var t := load("res://assets/pixel/%s.png" % n) as Texture2D
		check(t != null, "%s.png loads" % n)
	var fac := load("res://assets/pixel/facades.png") as Texture2D
	check(fac.get_width() == 640 and fac.get_height() == 64, "ten 64 px facade slots")
	var signs := load("res://assets/pixel/signs.png") as Texture2D
	var idx: Dictionary = JSON.parse_string(FileAccess.get_file_as_string("res://assets/signs/signs.json"))
	check(signs.get_height() == int(idx["rows"]) * 16, "the pixel signs share the signs' grid (%d rows)" % int(idx["rows"]))
