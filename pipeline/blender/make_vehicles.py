"""Build the town's vehicles (owner: "proper vehicle models"): UK cars, a
black cab, a white van, a police car and an ambulance in Battenberg
livery, a red double-decker bus and a lorry. Modelled from real
proportions with bevelled bodies, wheel arches, glass, lights, bumpers,
mirrors and UK plates (white front, yellow rear). Every name and plate is
made up; no real makes or models.

    tools/blender pipeline/blender/make_vehicles.py [-- --only=hatch,bus] [--preview=1]

Writes assets/vehicles/<name>.glb (nodes: body, wheel_fl/fr/rl/rr...; the
civilian paint is the material "paint" so the game can recolour it) and
assets/vehicles/vehicles.json (size, wheel radius and positions, mass).
Blender axes: +Y is the front (it exports to Godot -Z), X is across, Z up.
"""
import bpy, bmesh, math, os, sys, json
sys.path.insert(0, os.path.dirname(__file__))
import common
from mathutils import Vector

OUT = os.path.join(common.ROOT, "assets", "vehicles")

# name: kind, length, width, height, wheelbase, wheel radius, ride (sill
# height), livery, mass (kg)
SPECS = {
    "hatch":     dict(kind="car", L=4.05, W=1.74, H=1.47, wb=2.49, r=0.31, ride=0.17, shape="hatch", mass=1150),
    "saloon":    dict(kind="car", L=4.65, W=1.80, H=1.44, wb=2.75, r=0.32, ride=0.16, shape="saloon", mass=1400),
    "estate":    dict(kind="car", L=4.75, W=1.80, H=1.50, wb=2.78, r=0.32, ride=0.17, shape="estate", mass=1500),
    "suv":       dict(kind="car", L=4.55, W=1.86, H=1.68, wb=2.70, r=0.36, ride=0.24, shape="suv", mass=1750),
    "cab":       dict(kind="car", L=4.62, W=1.94, H=1.86, wb=2.89, r=0.33, ride=0.18, shape="cab", mass=2000, livery="cab"),
    "police":    dict(kind="car", L=4.75, W=1.80, H=1.50, wb=2.78, r=0.32, ride=0.17, shape="estate", mass=1550, livery="police"),
    "van":       dict(kind="van", L=5.50, W=2.00, H=2.35, wb=3.30, r=0.34, ride=0.20, mass=2300),
    "ambulance": dict(kind="van", L=6.20, W=2.10, H=2.70, wb=3.75, r=0.36, ride=0.22, mass=3500, livery="ambulance"),
    "bus":       dict(kind="bus", L=10.6, W=2.55, H=4.40, wb=5.9, r=0.50, ride=0.30, mass=12000),
    "lorry":     dict(kind="lorry", L=7.6, W=2.45, H=3.30, wb=4.5, r=0.50, ride=0.35, mass=9000),
}

_mats = {}


def mat(name, col, rough=0.5, metal=0.0, emit=None, emit_k=0.0):
    if name in _mats:
        return _mats[name]
    m = bpy.data.materials.new(name)
    m.use_nodes = True
    b = m.node_tree.nodes["Principled BSDF"]
    b.inputs["Base Color"].default_value = (*col, 1.0)
    b.inputs["Roughness"].default_value = rough
    b.inputs["Metallic"].default_value = metal
    if emit:
        b.inputs["Emission Color"].default_value = (*emit, 1.0)
        b.inputs["Emission Strength"].default_value = emit_k
    _mats[name] = m
    return m


def link(ob):
    bpy.context.scene.collection.objects.link(ob)
    return ob


def prism(name, pts, x0, x1, material):
    """A side profile (list of (y, z)) extruded across x0..x1."""
    bm = bmesh.new()
    a = [bm.verts.new((x0, y, z)) for (y, z) in pts]
    b = [bm.verts.new((x1, y, z)) for (y, z) in pts]
    bm.faces.new(list(reversed(a)))
    bm.faces.new(b)
    n = len(pts)
    for i in range(n):
        j = (i + 1) % n
        bm.faces.new([a[i], a[j], b[j], b[i]])
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    me = bpy.data.meshes.new(name)
    bm.to_mesh(me)
    bm.free()
    ob = link(bpy.data.objects.new(name, me))
    me.materials.append(material)
    return ob


def box(name, c, s, material):
    bm = bmesh.new()
    bmesh.ops.create_cube(bm, size=1.0)
    for v in bm.verts:
        v.co = Vector((v.co.x * s[0] + c[0], v.co.y * s[1] + c[1], v.co.z * s[2] + c[2]))
    me = bpy.data.meshes.new(name)
    bm.to_mesh(me)
    bm.free()
    ob = link(bpy.data.objects.new(name, me))
    me.materials.append(material)
    return ob


def cyl(name, c, r, depth, material, seg=24, axis="X"):
    bm = bmesh.new()
    bmesh.ops.create_cone(bm, cap_ends=True, cap_tris=False, segments=seg, radius1=r, radius2=r, depth=depth)
    rot = {"X": (0, math.pi / 2, 0), "Y": (math.pi / 2, 0, 0), "Z": (0, 0, 0)}[axis]
    from mathutils import Euler
    m = Euler(rot).to_matrix().to_4x4()
    bmesh.ops.transform(bm, matrix=m, verts=bm.verts)
    bmesh.ops.translate(bm, vec=Vector(c), verts=bm.verts)
    me = bpy.data.meshes.new(name)
    bm.to_mesh(me)
    bm.free()
    ob = link(bpy.data.objects.new(name, me))
    me.materials.append(material)
    return ob


def apply_mod(ob, mod):
    bpy.ops.object.select_all(action="DESELECT")
    ob.select_set(True)
    bpy.context.view_layer.objects.active = ob
    bpy.ops.object.modifier_apply(modifier=mod.name)


def bevel(ob, w, seg=3):
    m = ob.modifiers.new("Bevel", "BEVEL")
    m.width = w
    m.segments = seg
    m.limit_method = "ANGLE"
    m.angle_limit = math.radians(30)
    apply_mod(ob, m)


def cut(ob, cutter):
    m = ob.modifiers.new("Arch", "BOOLEAN")
    m.operation = "DIFFERENCE"
    m.object = cutter
    m.solver = "EXACT"
    apply_mod(ob, m)
    bpy.data.objects.remove(cutter)


def text(name, s, c, size, material, rot=(math.pi / 2, 0, 0), extrude=0.004):
    cu = bpy.data.curves.new(name, "FONT")
    cu.body = s
    cu.size = size
    cu.align_x = "CENTER"
    cu.align_y = "CENTER"
    cu.extrude = extrude
    ob = link(bpy.data.objects.new(name, cu))
    ob.location = c
    ob.rotation_euler = rot
    bpy.ops.object.select_all(action="DESELECT")
    ob.select_set(True)
    bpy.context.view_layer.objects.active = ob
    bpy.ops.object.convert(target="MESH")
    ob = bpy.context.view_layer.objects.active
    ob.data.materials.clear()
    ob.data.materials.append(material)
    return ob


def colour_by_normal(ob, top_mat, side_mat, nz=0.82):
    """Roofs and bonnets in `top_mat`, the rest (glass) in `side_mat`."""
    me = ob.data
    me.materials.clear()
    me.materials.append(top_mat)
    me.materials.append(side_mat)
    for p in me.polygons:
        p.material_index = 0 if p.normal.z > nz else 1


def plates(L, W, front_y, rear_y, z, M):
    """UK plates: white at the front, yellow at the back, proud of the bumper."""
    out = []
    for (y, mcol, n) in ((front_y + 0.09, M["plate_w"], 1), (rear_y - 0.09, M["plate_y"], -1)):
        out.append(box("plate", (0, y, z), (0.52, 0.02, 0.11), mcol))
        # Text lies in XY facing +Z; X by 90 deg faces it -Y, so the front
        # plate also turns 180 about Z to read from in front.
        rot = (math.pi / 2, 0, math.pi if n > 0 else 0)
        out.append(text("plate_txt", "IN66 RGE", (0, y + n * 0.012, z), 0.085, M["black"], rot=rot, extrude=0.002))
    return out


def lights(W, y, z, front, M, w=0.32, h=0.14):
    out = []
    for sx in (-1, 1):
        mm = M["head"] if front else M["tail"]
        out.append(box("lamp", (sx * (W * 0.5 - w * 0.5 - 0.05), y, z), (w, 0.06, h), mm))
        if front:
            out.append(box("ind", (sx * (W * 0.5 - 0.06), y - 0.03, z), (0.08, 0.06, h * 0.7), M["amber"]))
    return out


def battenberg(L, W, y0, y1, z0, rows, colours, M):
    out = []
    n = int((y1 - y0) / 0.42)
    for sx in (-1, 1):
        for i in range(n):
            for r in range(rows):
                col = colours[(i + r) % 2]
                out.append(box("check", (sx * (W * 0.5 + 0.004), y0 + (i + 0.5) * (y1 - y0) / n, z0 + r * 0.3),
                               (0.008, (y1 - y0) / n * 0.98, 0.29), M[col]))
    return out


def wheels(spec, M, axles):
    r = spec["r"]
    tw = 0.22 if spec["kind"] == "car" else 0.28
    out = {}
    for (yname, y) in axles:
        for (xname, sx) in (("l", -1), ("r", 1)):
            x = sx * (spec["W"] * 0.5 - tw * 0.5 - 0.04)
            t = cyl("tyre", (x, y, r), r, tw, M["tyre"], seg=28)
            rim = cyl("rim", (x + sx * 0.012, y, r), r * 0.62, tw * 0.96, M["rim"], seg=20)
            hub = cyl("hub", (x + sx * (tw * 0.5 + 0.005), y, r), r * 0.22, 0.03, M["chrome"], seg=12)
            ob = join([t, rim, hub], "wheel_%s%s" % (yname, xname))
            # Pivot at the hub so the game can spin it.
            bpy.context.scene.cursor.location = (x, y, r)
            bpy.ops.object.select_all(action="DESELECT")
            ob.select_set(True)
            bpy.context.view_layer.objects.active = ob
            bpy.ops.object.origin_set(type="ORIGIN_CURSOR")
            out[ob.name] = [x, y, r]
    return out


def join(obs, name):
    bpy.ops.object.select_all(action="DESELECT")
    for o in obs:
        o.select_set(True)
    bpy.context.view_layer.objects.active = obs[0]
    if len(obs) > 1:
        bpy.ops.object.join()
    ob = bpy.context.view_layer.objects.active
    ob.name = name
    ob.data.name = name
    return ob


def materials(paint_col):
    return {
        "paint": mat("paint", paint_col, 0.28, 0.45),
        "glass": mat("glass", (0.03, 0.045, 0.06), 0.05, 0.6),
        "trim": mat("trim", (0.05, 0.05, 0.055), 0.6),
        "grey": mat("grey", (0.18, 0.18, 0.19), 0.5),
        "chrome": mat("chrome", (0.8, 0.8, 0.82), 0.15, 1.0),
        "tyre": mat("tyre", (0.03, 0.03, 0.03), 0.9),
        "rim": mat("rim", (0.55, 0.56, 0.58), 0.3, 0.9),
        "head": mat("head", (0.9, 0.9, 0.85), 0.1, 0.0, (1.0, 0.97, 0.88), 2.0),
        "tail": mat("tail", (0.5, 0.02, 0.02), 0.2, 0.0, (1.0, 0.05, 0.03), 1.5),
        "amber": mat("amber", (0.9, 0.45, 0.02), 0.2, 0.0, (1.0, 0.5, 0.0), 1.0),
        "plate_w": mat("plate_w", (0.92, 0.92, 0.9), 0.4),
        "plate_y": mat("plate_y", (0.95, 0.75, 0.05), 0.4),
        "black": mat("black", (0.01, 0.01, 0.01), 0.5),
        "blue": mat("bl_blue", (0.02, 0.08, 0.45), 0.4),
        "yellow": mat("bl_yellow", (0.95, 0.85, 0.02), 0.4),
        "green": mat("bl_green", (0.0, 0.35, 0.12), 0.4),
        "white": mat("white", (0.92, 0.92, 0.9), 0.3, 0.2),
        "beacon_b": mat("beacon_b", (0.05, 0.15, 1.0), 0.2, 0.0, (0.1, 0.3, 1.0), 3.0),
        "beacon_a": mat("beacon_a", (1.0, 0.5, 0.0), 0.2, 0.0, (1.0, 0.55, 0.0), 3.0),
        "sign": mat("sign", (1.0, 0.65, 0.1), 0.2, 0.0, (1.0, 0.7, 0.2), 2.5),
    }


def car(spec, M, livery):
    L, W, H, r, ride = spec["L"], spec["W"], spec["H"], spec["r"], spec["ride"]
    shape = spec["shape"]
    rear, front = -L * 0.5, L * 0.5
    belt = ride + (H - ride) * (0.5 if shape != "suv" else 0.52)
    hood = belt + 0.04
    # Lower body side profile: bumpers, bonnet line, boot.
    boot_z = belt + (0.06 if shape == "saloon" else 0.0)
    lower = [(rear, ride + 0.12), (rear + 0.05, ride), (front - 0.05, ride), (front, ride + 0.14),
             (front, hood - 0.12), (front - 0.25, hood), (rear + 0.35, boot_z), (rear, boot_z - 0.1)]
    body = prism("lower", lower, -W * 0.5, W * 0.5, M["paint"])
    bevel(body, 0.07, 3)
    wb = spec["wb"]
    fy, ry = wb * 0.5 + (0.08 if shape != "cab" else 0.0), -wb * 0.5
    for y in (fy, ry):
        cut(body, cyl("arch", (0, y, r), r + 0.07, W + 0.4, M["paint"], seg=28))
    # The glasshouse: windscreen, roof, rear screen (estates square-backed).
    roof = H
    ws_base = front - L * (0.30 if shape != "cab" else 0.27)
    ws_top = ws_base - (H - belt) * (1.05 if shape not in ("suv", "cab") else 0.55)
    if shape == "hatch":
        rr_top, rr_base = rear + 0.45, rear + 0.12
    elif shape == "saloon":
        rr_top, rr_base = rear + L * 0.30, rear + L * 0.18
    elif shape == "estate":
        rr_top, rr_base = rear + 0.22, rear + 0.08
    else:
        rr_top, rr_base = rear + 0.30, rear + 0.12
    green = [(rr_base, belt - 0.02), (ws_base, belt - 0.02), (ws_top, roof), (rr_top, roof)]
    gh = prism("green", green, -W * 0.44, W * 0.44, M["glass"])
    # Tumblehome: the cabin narrows toward the roof.
    for v in gh.data.vertices:
        k = (v.co.z - belt) / max(roof - belt, 0.01)
        v.co.x *= 1.0 - 0.14 * max(0.0, min(1.0, k))
    bevel(gh, 0.06, 3)
    colour_by_normal(gh, M["paint"], M["glass"])
    parts = [body, gh]
    # Pillars, sills, mirrors, handles.
    gy = (ws_base + rr_base) * 0.5
    for sx in (-1, 1):
        parts.append(box("bpillar", (sx * W * 0.445, gy, (belt + roof) * 0.5), (0.03, 0.12, roof - belt), M["paint"]))
        parts.append(box("mirror", (sx * (W * 0.5 + 0.08), ws_base - 0.05, belt + 0.12), (0.16, 0.12, 0.1), M["paint"]))
        parts.append(box("handle", (sx * (W * 0.5 + 0.01), gy + 0.3, belt - 0.12), (0.02, 0.18, 0.03), M["trim"]))
        parts.append(box("handle", (sx * (W * 0.5 + 0.01), gy - 0.55, belt - 0.12), (0.02, 0.18, 0.03), M["trim"]))
        parts.append(box("sill", (sx * W * 0.5, 0.0, ride + 0.06), (0.04, wb - r * 2.2, 0.08), M["trim"]))
    # Bumpers, grille, lights, plates.
    parts.append(box("bumper_f", (0, front - 0.02, ride + 0.2), (W * 0.98, 0.12, 0.2), M["trim"] if livery != "police" else M["grey"]))
    parts.append(box("bumper_r", (0, rear + 0.02, ride + 0.2), (W * 0.98, 0.12, 0.2), M["trim"] if livery != "police" else M["grey"]))
    parts.append(box("grille", (0, front + 0.005, hood - 0.25), (W * 0.45, 0.04, 0.18), M["trim"]))
    parts += lights(W, front + 0.005, hood - 0.2, True, M)
    parts += lights(W, rear - 0.005, boot_z - 0.25, False, M, w=0.28, h=0.16)
    parts += plates(L, W, front, rear, ride + 0.2, M)
    if livery == "police":
        parts += battenberg(L, W, rear + 0.45, front - 0.6, ride + 0.32, 2, ("blue", "yellow"), M)
        parts.append(box("lightbar", (0, gy, roof + 0.07), (W * 0.7, 0.28, 0.1), M["trim"]))
        for sx in (-1, 1):
            parts.append(box("beacon", (sx * W * 0.2, gy, roof + 0.13), (W * 0.26, 0.24, 0.08), M["beacon_b"]))
        for sx in (-1, 1):
            parts.append(text("pol", "POLICE", (sx * (W * 0.5 + 0.01), gy, belt + 0.04), 0.16, M["blue"],
                              rot=(math.pi / 2, 0, math.pi / 2 * sx)))
    if livery == "cab":
        parts.append(box("taxi", (0, gy + 0.2, roof + 0.08), (0.5, 0.18, 0.14), M["sign"]))
        parts.append(text("taxi_txt", "TAXI", (0, gy + 0.2 + 0.1, roof + 0.08), 0.1, M["black"], rot=(math.pi / 2, 0, math.pi)))
    ob = join(parts, "body")
    axles = [("f", fy), ("r", ry)]
    return ob, axles


def van(spec, M, livery):
    L, W, H, r, ride = spec["L"], spec["W"], spec["H"], spec["r"], spec["ride"]
    rear, front = -L * 0.5, L * 0.5
    belt = ride + 0.85
    prof = [(rear, ride), (front - 0.1, ride), (front, ride + 0.25), (front, belt), (front - 0.55, H - 0.15),
            (front - 0.9, H), (rear, H)]
    body = prism("van", prof, -W * 0.5, W * 0.5, M["paint"])
    bevel(body, 0.08, 3)
    wb = spec["wb"]
    fy, ry = front - 0.9, front - 0.9 - wb
    for y in (fy, ry):
        cut(body, cyl("arch", (0, y, r), r + 0.08, W + 0.4, M["paint"], seg=28))
    parts = [body]
    # Windscreen and cab side windows (the load bay is blind).
    parts.append(box("ws", (0, front - 0.36, belt + 0.45), (W * 0.84, 0.05, 0.75), M["glass"]))
    parts[-1].rotation_euler = (math.radians(-38), 0, 0)
    for sx in (-1, 1):
        parts.append(box("cabwin", (sx * (W * 0.5 + 0.005), front - 1.15, belt + 0.38), (0.01, 0.9, 0.62), M["glass"]))
        parts.append(box("mirror", (sx * (W * 0.5 + 0.12), front - 0.75, belt + 0.25), (0.2, 0.1, 0.24), M["trim"]))
    parts.append(box("bumper_f", (0, front, ride + 0.22), (W * 0.98, 0.14, 0.24), M["trim"]))
    parts.append(box("bumper_r", (0, rear, ride + 0.22), (W * 0.98, 0.14, 0.24), M["trim"]))
    parts.append(box("grille", (0, front + 0.01, ride + 0.55), (W * 0.5, 0.04, 0.3), M["trim"]))
    parts += lights(W, front + 0.01, ride + 0.62, True, M)
    parts += lights(W, rear - 0.01, ride + 0.9, False, M, w=0.18, h=0.5)
    parts += plates(L, W, front, rear, ride + 0.22, M)
    if livery == "ambulance":
        parts += battenberg(L, W, rear + 0.3, front - 1.7, belt - 0.45, 2, ("green", "yellow"), M)
        for sx in (-1, 1):
            parts.append(box("beacon", (sx * W * 0.3, front - 1.0, H + 0.06), (0.4, 0.25, 0.12), M["beacon_b"]))
        parts.append(text("amb", "AMBULANCE", (0, front + 0.02, belt + 0.95), 0.14, M["green"], rot=(math.pi / 2, 0, 0)))  # mirrored, as on real ambulances (it reads in a mirror)
    ob = join(parts, "body")
    return ob, [("f", fy), ("r", ry)]


def bus(spec, M, livery):
    L, W, H, r, ride = spec["L"], spec["W"], spec["H"], spec["r"], spec["ride"]
    rear, front = -L * 0.5, L * 0.5
    prof = [(rear, ride), (front, ride), (front, H - 0.35), (front - 0.3, H), (rear + 0.3, H), (rear, H - 0.35)]
    body = prism("bus", prof, -W * 0.5, W * 0.5, M["paint"])
    bevel(body, 0.12, 3)
    fy, ry = front - 2.3, front - 2.3 - spec["wb"]
    for y in (fy, ry):
        cut(body, cyl("arch", (0, y, r), r + 0.08, W + 0.4, M["paint"], seg=28))
    parts = [body]
    deck1, deck2 = ride + 1.35, ride + 3.05
    for sx in (-1, 1):
        for z in (deck1, deck2):
            parts.append(box("win", (sx * (W * 0.5 + 0.005), 0.1, z), (0.01, L - 1.2, 0.95), M["glass"]))
        parts.append(box("skirt", (sx * (W * 0.5 + 0.004), 0, ride + 0.25), (0.01, L - 0.4, 0.18), M["trim"]))
    parts.append(box("ws1", (0, front + 0.005, deck1 + 0.1), (W * 0.9, 0.01, 1.3), M["glass"]))
    parts.append(box("ws2", (0, front + 0.005, deck2), (W * 0.9, 0.01, 0.95), M["glass"]))
    parts.append(box("dest", (0, front + 0.01, deck1 + 0.95), (W * 0.8, 0.02, 0.3), M["sign"]))
    parts.append(text("dest_txt", "15  TOWN CENTRE", (0, front + 0.025, deck1 + 0.95), 0.2, M["black"], rot=(math.pi / 2, 0, math.pi)))
    parts.append(box("door", (W * 0.5 + 0.006, front - 1.05, ride + 1.05), (0.01, 1.1, 2.0), M["glass"]))
    parts.append(box("bumper_f", (0, front, ride + 0.2), (W * 0.98, 0.16, 0.3), M["trim"]))
    parts += lights(W, front + 0.01, ride + 0.55, True, M)
    parts += lights(W, rear - 0.01, ride + 0.75, False, M, w=0.22, h=0.4)
    parts += plates(L, W, front, rear, ride + 0.3, M)
    ob = join(parts, "body")
    return ob, [("f", fy), ("r", ry)]


def lorry(spec, M, livery):
    L, W, H, r, ride = spec["L"], spec["W"], spec["H"], spec["r"], spec["ride"]
    rear, front = -L * 0.5, L * 0.5
    cab_len = 2.1
    cab = prism("cab", [(front - cab_len, ride + 0.4), (front, ride + 0.4), (front, H - 0.5), (front - 0.3, H - 0.25),
                        (front - cab_len, H - 0.25)], -W * 0.5, W * 0.5, M["paint"])
    bevel(cab, 0.09, 3)
    bed = box("bed", (0, (rear + front - cab_len) * 0.5 - 0.1, ride + 0.55), (W, L - cab_len - 0.3, 0.3), M["trim"])
    cover = prism("cover", [(rear + 0.05, ride + 0.7), (front - cab_len - 0.2, ride + 0.7), (front - cab_len - 0.2, H),
                            (rear + 0.05, H)], -W * 0.49, W * 0.49, M["paint"])
    bevel(cover, 0.12, 4)
    parts = [cab, bed, cover]
    parts.append(box("ws", (0, front + 0.01, H - 0.95), (W * 0.86, 0.01, 0.7), M["glass"]))
    for sx in (-1, 1):
        parts.append(box("cabwin", (sx * (W * 0.5 + 0.005), front - 0.9, H - 0.95), (0.01, 0.8, 0.6), M["glass"]))
    parts.append(box("bumper_f", (0, front + 0.02, ride + 0.45), (W, 0.16, 0.3), M["trim"]))
    parts.append(box("chassis", (0, 0, ride + 0.3), (W * 0.6, L - 0.4, 0.25), M["trim"]))
    parts += lights(W, front + 0.03, ride + 0.75, True, M)
    parts += lights(W, rear - 0.01, ride + 0.6, False, M, w=0.2, h=0.15)
    parts += plates(L, W, front, rear, ride + 0.45, M)
    ob = join(parts, "body")
    fy, ry = front - 1.0, front - 1.0 - spec["wb"]
    return ob, [("f", fy), ("r", ry)]


PAINT = {"hatch": (0.55, 0.04, 0.04), "saloon": (0.08, 0.1, 0.2), "estate": (0.4, 0.42, 0.44), "suv": (0.05, 0.05, 0.06),
         "cab": (0.02, 0.02, 0.02), "police": (0.92, 0.92, 0.9), "van": (0.9, 0.9, 0.88), "ambulance": (0.95, 0.85, 0.05),
         "bus": (0.7, 0.03, 0.03), "lorry": (0.25, 0.28, 0.16)}


def build(name, spec, preview):
    common.clear_scene()
    _mats.clear()
    M = materials(PAINT.get(name, (0.5, 0.5, 0.5)))
    livery = spec.get("livery", "")
    if spec["kind"] == "car":
        body, axles = car(spec, M, livery)
    elif spec["kind"] == "van":
        body, axles = van(spec, M, livery)
    elif spec["kind"] == "bus":
        body, axles = bus(spec, M, livery)
    else:
        body, axles = lorry(spec, M, livery)
    wpos = wheels(spec, M, axles)
    os.makedirs(OUT, exist_ok=True)
    bpy.ops.object.select_all(action="SELECT")
    for o in bpy.context.selected_objects:
        if o.type != "MESH":
            o.select_set(False)
    path = os.path.join(OUT, name + ".glb")
    bpy.ops.export_scene.gltf(filepath=path, export_format="GLB", use_selection=True, export_apply=True)
    if preview:
        common.render_preview(os.path.join(common.WORK, "vehicle_%s.png" % name), objects_center=(0, 0, spec["H"] * 0.45),
                              views=((20, 35), (12, 160)), res=(720, 480), samples=16, dist=spec["L"] * 1.6, lens=40)
    return {"size": [spec["W"], spec["H"], spec["L"]], "wheel_r": spec["r"], "mass": spec["mass"],
            "wheels": {k: v for k, v in wpos.items()}, "kind": spec["kind"]}


def main():
    a = common.args()
    only = [s for s in a.get("only", "").split(",") if s]
    preview = a.get("preview", "1") == "1"
    meta_path = os.path.join(OUT, "vehicles.json")
    meta = json.load(open(meta_path)) if os.path.exists(meta_path) else {}
    for name, spec in SPECS.items():
        if only and name not in only:
            continue
        meta[name] = build(name, spec, preview)
        print("make_vehicles:", name, "->", os.path.join(OUT, name + ".glb"))
    json.dump(meta, open(meta_path, "w"), indent=1)


main()
