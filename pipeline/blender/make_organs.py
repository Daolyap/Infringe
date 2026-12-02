"""Organs for the gore (owner: "dismemberment, gore ... guts, organs"; never
blobs): a heart with its vessels and fat, two lungs with lobes, a liver, a
kidney, two halves of a brain with folds, an eyeball with its optic nerve,
a stomach. Real proportions (an adult heart is ~12 cm), sculpted from
spheres with displacement and smoothing, coloured per vertex (fat, vessels,
the iris, the folds), each a few hundred triangles.

    tools/blender pipeline/blender/make_organs.py

Writes assets/gore/organs.glb (one object per organ, named) and a preview
in build/pipeline/organs.png. The game (Gibs) colours them with its own wet
materials and uses the vertex colours for detail.
"""
import bpy, bmesh, math, os, sys, random
sys.path.insert(0, os.path.dirname(__file__))
import common
from mathutils import Vector, noise

OUT = os.path.join(common.ROOT, "assets", "gore")
RNG = random.Random(7)


def _sphere(name, r, seg=24, rings=16):
    bpy.ops.mesh.primitive_uv_sphere_add(segments=seg, ring_count=rings, radius=r)
    o = bpy.context.active_object
    o.name = name
    o.data.name = name
    return o


def _shape(o, fn):
    """Move every vertex by fn(co) -> new co (object space)."""
    for v in o.data.vertices:
        v.co = fn(v.co.copy())


def _colour(o, fn):
    """Vertex colours from fn(co, normal) -> (r, g, b)."""
    me = o.data
    if not me.color_attributes:
        me.color_attributes.new(name="Col", type="FLOAT_COLOR", domain="CORNER")  # linear
    layer = me.color_attributes[0]
    for poly in me.polygons:
        for li in poly.loop_indices:
            vi = me.loops[li].vertex_index
            c = fn(me.vertices[vi].co, me.vertices[vi].normal)
            layer.data[li].color = (c[0], c[1], c[2], 1.0)


def _smooth(o, levels=0):
    if levels > 0:
        m = o.modifiers.new("sub", "SUBSURF")
        m.levels = levels
        m.render_levels = levels
    bpy.context.view_layer.objects.active = o
    bpy.ops.object.shade_smooth()


def _join(objs, name):
    bpy.ops.object.select_all(action="DESELECT")
    for x in objs:
        x.select_set(True)
    bpy.context.view_layer.objects.active = objs[0]
    for x in objs:
        bpy.context.view_layer.objects.active = x
        for m in list(x.modifiers):
            bpy.ops.object.modifier_apply(modifier=m.name)
    bpy.context.view_layer.objects.active = objs[0]
    bpy.ops.object.join()
    o = bpy.context.active_object
    o.name = name
    o.data.name = name
    return o


def _tube(a, b, r0, r1, seg=8):
    """A vessel from a to b, tapering r0 -> r1."""
    d = Vector(b) - Vector(a)
    bpy.ops.mesh.primitive_cone_add(vertices=seg, radius1=r0, radius2=r1, depth=d.length, location=(Vector(a) + Vector(b)) * 0.5)
    o = bpy.context.active_object
    o.rotation_mode = "QUATERNION"
    o.rotation_quaternion = Vector((0, 0, 1)).rotation_difference(d.normalized())
    bpy.ops.object.transform_apply(location=False, rotation=True, scale=False)
    return o


def heart():
    o = _sphere("heart", 0.055, 28, 18)
    def f(co):
        # A blunt cone pointing down-left (the apex), wider at the base.
        k = (co.z / 0.055 + 1.0) * 0.5           # 0 bottom .. 1 top
        s = 0.55 + 0.55 * k
        co.x *= s * 1.0
        co.y *= s * 0.82
        co.z *= 1.1
        co.x += (1.0 - k) * 0.018                # the apex leans
        co += co.normalized() * noise.noise(co * 60.0) * 0.003
        return co
    _shape(o, f)
    ves = [_tube((0.01, 0.0, 0.045), (0.02, 0.0, 0.09), 0.014, 0.012),      # aorta
           _tube((0.02, 0.0, 0.09), (-0.01, 0.0, 0.1), 0.012, 0.011),       # its arch
           _tube((-0.015, 0.01, 0.045), (-0.03, 0.02, 0.085), 0.012, 0.009), # pulmonary
           _tube((0.0, -0.02, 0.04), (0.005, -0.03, 0.075), 0.01, 0.008)]   # vena cava
    for v in ves:
        _smooth(v)
    _smooth(o)
    o = _join([o] + ves, "heart")
    def c(co, n):
        fat = max(0.0, (co.z - 0.02) / 0.04) * (0.5 + 0.5 * noise.noise(co * 80.0))
        if co.z > 0.05:
            return (0.55, 0.12, 0.14)                # the vessels, paler
        groove = abs(co.x * 0.7 + co.y - 0.004) < 0.004
        base = (0.38, 0.05, 0.06)
        if groove:
            return (0.75, 0.62, 0.25)                # fat along the coronary groove
        return tuple(base[i] * (1 - fat) + (0.78, 0.66, 0.3)[i] * fat for i in range(3))
    _colour(o, c)
    return o


def lung(side):
    o = _sphere("lung_" + side, 0.08, 20, 14)
    sx = 1.0 if side == "r" else -1.0
    def f(co):
        k = (co.z / 0.08 + 1.0) * 0.5
        co.z *= 1.45                               # tall
        co.y *= 0.75
        co.x *= 0.55 + 0.25 * (1.0 - k)            # narrow at the top, wide base
        if co.x * sx < 0:
            co.x *= 0.35                           # flat where it meets the heart
        # The lobe fissure: a crease across the side.
        crease = abs(co.z - (co.x * sx * 0.8 - 0.01))
        if crease < 0.012:
            co -= co.normalized() * (0.012 - crease) * 0.6
        co += co.normalized() * noise.noise(co * 40.0) * 0.004
        return co
    _shape(o, f)
    _smooth(o)
    def c(co, n):
        m = 0.5 + 0.5 * noise.noise(co * 120.0)
        return (0.62 + 0.15 * m, 0.32 + 0.1 * m, 0.34 + 0.08 * m)  # spongy pink, mottled
    _colour(o, c)
    return o


def liver():
    o = _sphere("liver", 0.09, 22, 12)
    def f(co):
        co.x *= 1.35
        co.y *= 0.6
        co.z *= 0.42
        if co.x < 0:
            co.z *= 0.55 + 0.45 * (1.0 + co.x / 0.12)   # tapers to a thin left lobe
        if co.z < 0:
            co.z *= 0.45                               # flat underside
        co += co.normalized() * noise.noise(co * 30.0) * 0.003
        return co
    _shape(o, f)
    _smooth(o)
    _colour(o, lambda co, n: (0.3, 0.06, 0.05) if co.z > -0.01 else (0.24, 0.05, 0.05))
    return o


def kidney():
    o = _sphere("kidney", 0.04, 16, 12)
    def f(co):
        co.z *= 1.5
        co.y *= 0.55
        # The bean's notch (the hilum) on the inner side.
        if co.x < 0:
            d = max(0.0, 1.0 - abs(co.z) / 0.03)
            co.x *= 1.0 - 0.6 * d
        return co
    _shape(o, f)
    _smooth(o)
    _colour(o, lambda co, n: (0.36, 0.08, 0.07) if co.x > -0.01 else (0.7, 0.55, 0.3))
    return o


def brain(half):
    o = _sphere("brain_" + half, 0.08, 44, 28)
    sx = 1.0 if half == "r" else -1.0
    def f(co):
        co.y *= 1.25
        co.z *= 0.8
        co.x *= 0.55
        if co.x * sx < 0:
            co.x *= 0.08                               # the flat inner face
        co.x += sx * 0.002
        if co.z < -0.02:
            co.z = -0.02 + (co.z + 0.02) * 0.5           # a flatter base
        # Gyri: worm-like folds from ridged noise.
        g = abs(noise.noise(co * 80.0)) + 0.5 * abs(noise.noise(co * 160.0))
        co += co.normalized() * (0.45 - g) * 0.014
        return co
    _shape(o, f)
    _smooth(o)
    def c(co, n):
        g = abs(noise.noise(co * 80.0)) + 0.5 * abs(noise.noise(co * 160.0))
        k = max(0.0, min(1.0, 1.0 - g * 1.4))
        return (0.72 - 0.25 * k, 0.55 - 0.25 * k, 0.55 - 0.22 * k)  # pinkish grey, dark in the sulci
    _colour(o, c)
    return o


def eye():
    o = _sphere("eye", 0.012, 16, 12)
    nerve = _tube((0, 0.0, 0), (0.004, -0.035, -0.006), 0.003, 0.002, 6)
    _smooth(nerve)
    _smooth(o)
    o = _join([o, nerve], "eye")
    def c(co, n):
        if co.y > 0.0095 and math.hypot(co.x, co.z) < 0.0025:
            return (0.02, 0.02, 0.02)                  # pupil
        if co.y > 0.0085 and math.hypot(co.x, co.z) < 0.0055:
            return (0.15, 0.3, 0.38)                   # iris
        if co.y < -0.013:
            return (0.7, 0.55, 0.45)                   # the nerve
        v = 0.85 + 0.1 * noise.noise(co * 600.0)
        return (v, v * 0.88, v * 0.86)                 # bloodshot white
    _colour(o, c)
    return o


def stomach():
    o = _sphere("stomach", 0.07, 20, 14)
    def f(co):
        # A J: bend the sphere round.
        a = co.z / 0.07 * 0.9
        x, z = co.x, co.z
        co.x = x * math.cos(a) - 0.04 * math.sin(a) + 0.02
        co.z = z * 0.9
        co.y *= 0.65
        return co
    _shape(o, f)
    _smooth(o)
    _colour(o, lambda co, n: (0.62, 0.36, 0.33))
    return o


def main():
    common.clear_scene()
    os.makedirs(OUT, exist_ok=True)
    objs = [heart(), lung("l"), lung("r"), liver(), kidney(), brain("l"), brain("r"), eye(), stomach()]
    # Lay them out for the preview; each keeps its own origin at its centre.
    bpy.ops.object.select_all(action="DESELECT")
    for i, o in enumerate(objs):
        bpy.context.view_layer.objects.active = o
        o.select_set(True)
        for m in list(o.modifiers):
            bpy.ops.object.modifier_apply(modifier=m.name)
        bpy.ops.object.origin_set(type="ORIGIN_GEOMETRY", center="BOUNDS")
        o.location = ((i % 5) * 0.22 - 0.44, 0, (i // 5) * 0.25)
        mat = bpy.data.materials.new(o.name)
        mat.use_nodes = True
        bsdf = mat.node_tree.nodes["Principled BSDF"]
        vc = mat.node_tree.nodes.new("ShaderNodeVertexColor")
        mat.node_tree.links.new(vc.outputs["Color"], bsdf.inputs["Base Color"])
        bsdf.inputs["Roughness"].default_value = 0.25
        o.data.materials.clear()
        o.data.materials.append(mat)
        tris = sum(len(p.vertices) - 2 for p in o.data.polygons)
        print("organ %s: %d tris" % (o.name, tris))
    common.render_preview(os.path.join(common.WORK, "organs.png"), objects_center=(0, 0, 0.12),
                          views=((15, 0), (40, 30)), res=(900, 500), samples=16, dist=1.3, lens=50)
    # Export at the origin, one node each.
    for o in objs:
        o.location = (0, 0, 0)
    bpy.ops.object.select_all(action="SELECT")
    bpy.ops.export_scene.gltf(filepath=os.path.join(OUT, "organs.glb"), export_format="GLB", use_selection=True,
                              export_apply=True)
    print("organs ->", os.path.join(OUT, "organs.glb"))


main()
