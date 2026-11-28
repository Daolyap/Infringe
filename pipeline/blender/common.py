"""Shared helpers for the Blender pipeline. Run scripts with tools/blender."""
import sys, os, json, math
import bpy

ROOT = os.path.abspath(os.path.join(os.path.dirname(__file__), "..", ".."))
WORK = os.path.join(ROOT, "build", "pipeline")


def args():
    """Arguments after '--' as a dict of --key=value."""
    out = {}
    if "--" in sys.argv:
        for a in sys.argv[sys.argv.index("--") + 1:]:
            k, _, v = a.lstrip("-").partition("=")
            out[k] = v if v else "1"
    return out


def mpfb():
    """The MPFB services package (installed as a Blender extension)."""
    import importlib
    return importlib.import_module("bl_ext.user_default.mpfb.services")


def clear_scene():
    bpy.ops.wm.read_factory_settings(use_empty=True)


def look_at(obj, target):
    from mathutils import Vector
    d = Vector(target) - obj.location
    obj.rotation_euler = d.to_track_quat("-Z", "Y").to_euler()


def render_preview(path, objects_center=(0, 0, 0.95), views=((30, 0), (0, 90)), res=(720, 1080), samples=24, dist=4.2, lens=55):
    """Cycles CPU renders of the current scene from (elevation_deg, azimuth_deg) views,
    tiled side by side into one PNG at `path`."""
    from mathutils import Vector
    scene = bpy.context.scene
    scene.render.engine = "CYCLES"
    scene.cycles.device = "CPU"
    scene.cycles.samples = samples
    scene.cycles.use_denoising = True
    scene.render.resolution_x, scene.render.resolution_y = res
    scene.render.film_transparent = False
    world = bpy.data.worlds.new("PreviewWorld") if not scene.world else scene.world
    scene.world = world
    world.use_nodes = True
    world.node_tree.nodes["Background"].inputs[0].default_value = (0.03, 0.03, 0.035, 1)
    world.node_tree.nodes["Background"].inputs[1].default_value = 1.0
    for name, loc, energy, color in (("Key", (2.5, -3.0, 3.5), 900, (1.0, 0.8, 0.6)), ("Rim", (-2.5, 2.5, 3.0), 500, (0.7, 0.8, 1.0)), ("Fill", (-3, -2, 1.2), 150, (1, 1, 1))):
        if name not in bpy.data.objects:
            ld = bpy.data.lights.new(name, "AREA")
            ld.energy, ld.color, ld.size = energy, color, 2.0
            lo = bpy.data.objects.new(name, ld)
            scene.collection.objects.link(lo)
            lo.location = loc
            look_at(lo, objects_center)
    cam_data = bpy.data.cameras.new("PreviewCam")
    cam_data.lens = lens
    cam = bpy.data.objects.new("PreviewCam", cam_data)
    scene.collection.objects.link(cam)
    scene.camera = cam
    tiles = []
    for i, (elev, azim) in enumerate(views):
        e, a = math.radians(elev), math.radians(azim)
        c = Vector(objects_center)
        cam.location = c + Vector((math.sin(a) * math.cos(e), -math.cos(a) * math.cos(e), math.sin(e))) * dist
        look_at(cam, c)
        tile = f"{path}.view{i}.png"
        scene.render.filepath = tile
        bpy.ops.render.render(write_still=True)
        tiles.append(tile)
    _tile_images(tiles, path)
    for t in tiles:
        os.remove(t)
    bpy.data.objects.remove(cam)


def _tile_images(paths, out):
    imgs = [bpy.data.images.load(p) for p in paths]
    w = sum(i.size[0] for i in imgs)
    h = max(i.size[1] for i in imgs)
    sheet = bpy.data.images.new("sheet", w, h, alpha=True)
    import array
    px = array.array("f", [0.0]) * (w * h * 4)
    x0 = 0
    for im in imgs:
        iw, ih = im.size
        src = array.array("f", [0.0]) * (iw * ih * 4)
        im.pixels.foreach_get(src)
        for row in range(ih):
            px[((row * w) + x0) * 4:((row * w) + x0 + iw) * 4] = src[row * iw * 4:(row + 1) * iw * 4]
        x0 += iw
    sheet.pixels.foreach_set(px)
    sheet.filepath_raw = out
    sheet.file_format = "PNG"
    sheet.save()
