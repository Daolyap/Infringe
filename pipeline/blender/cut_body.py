"""Cut a generated MPFB body into severable segments for the game.

Reads build/pipeline/body_<variant>.blend (from make_body.py) and writes
assets/bodies/<variant>/<variant>.glb plus <variant>.body.json, and a
contact sheet of every segment, cap and interior to build/pipeline/.

    tools/blender pipeline/blender/cut_body.py -- --variant=townsperson

What it builds, per segment (DESIGN §6.1):
  <seg>.skin        skin, split from the body by dominant bone weight
  <seg>.shell       interior shell (muscle) a little inside the skin; seen through wounds
  <seg>.cap.<other> stump cap where this segment meets <other>, hidden until severed.
                    UV0.x = 0 at the rim to 1 at the centre, UV0.y = bone radius x 10 (m);
                    UV1 = offset from the bone centre in the cap plane, metres
  <seg>.stub.<other> bone (or, for Tallymen, brass gear) poking out of the cap
  <seg>.<garment>   clothes and hair split the same way (no caps)
Metadata: segment bones, parents, masses, collision shapes and joint limits in
Godot model space (Y up, metres).
"""
import os, sys, json, math, random
sys.path.insert(0, os.path.dirname(__file__))
import bpy, bmesh
from mathutils import Vector, Matrix
import common

# name: (bones, parent segment, mass fraction (Winter 2009), bone radius m, shape)
SEGMENTS = {
    "torso_lower": (["Root", "pelvis", "spine_01"], None, 0.281, 0.013, "box"),
    "torso_upper": (["spine_02", "spine_03", "clavicle_l", "clavicle_r"], "torso_lower", 0.216, 0.013, "box"),
    "head": (["neck_01", "head"], "torso_upper", 0.081, 0.010, "capsule"),
    "upperarm_l": (["upperarm_l"], "torso_upper", 0.028, 0.012, "capsule"),
    "forearm_l": (["lowerarm_l"], "upperarm_l", 0.016, 0.010, "capsule"),
    "hand_l": (["hand_l"], "forearm_l", 0.006, 0.007, "box"),
    "upperarm_r": (["upperarm_r"], "torso_upper", 0.028, 0.012, "capsule"),
    "forearm_r": (["lowerarm_r"], "upperarm_r", 0.016, 0.010, "capsule"),
    "hand_r": (["hand_r"], "forearm_r", 0.006, 0.007, "box"),
    "thigh_l": (["thigh_l"], "torso_lower", 0.100, 0.015, "capsule"),
    "shin_l": (["calf_l"], "thigh_l", 0.0465, 0.013, "capsule"),
    "foot_l": (["foot_l", "ball_l"], "shin_l", 0.0145, 0.010, "box"),
    "thigh_r": (["thigh_r"], "torso_lower", 0.100, 0.015, "capsule"),
    "shin_r": (["calf_r"], "thigh_r", 0.0465, 0.013, "capsule"),
    "foot_r": (["foot_r", "ball_r"], "shin_r", 0.0145, 0.010, "box"),
}
# Joint limits for the joint between a segment and its parent, degrees:
# swing (cone half-angle about the bone's perpendicular axes) and twist (about the bone).
# Hinges give (min, max) bend about one axis instead.
JOINTS = {
    "torso_upper": {"type": "cone", "swing": 30, "twist": 25},
    "head": {"type": "cone", "swing": 45, "twist": 60},
    "upperarm_l": {"type": "cone", "swing": 85, "twist": 70},
    "upperarm_r": {"type": "cone", "swing": 85, "twist": 70},
    "forearm_l": {"type": "hinge", "min": 0, "max": 145},
    "forearm_r": {"type": "hinge", "min": 0, "max": 145},
    "hand_l": {"type": "cone", "swing": 60, "twist": 35},
    "hand_r": {"type": "cone", "swing": 60, "twist": 35},
    "thigh_l": {"type": "cone", "swing": 75, "twist": 35},
    "thigh_r": {"type": "cone", "swing": 75, "twist": 35},
    "shin_l": {"type": "hinge", "min": 0, "max": 140},
    "shin_r": {"type": "hinge", "min": 0, "max": 140},
    "foot_l": {"type": "cone", "swing": 35, "twist": 15},
    "foot_r": {"type": "cone", "swing": 35, "twist": 15},
}
BODY_MASS = 75.0
UNDER_CLOTH_INSET = 0.007
UNDER_SHOE_INSET = 0.012
# Victorian working clothes: worsted grey-brown, dark leather. Keyed by MPFB garment name.
# Texture size caps per kind (pixels). The body skin stays at 2048.
TEXTURE_MAX = {"cloth": 2048, "shoes": 1024, "hair": 1024, "eye": 512, "teeth": 512, "brow": 256, "lash": 256}
GARMENT_TINTS = {"male_worksuit01": (0.27, 0.23, 0.19), "shoes02": (0.15, 0.10, 0.07),
                 "male_elegantsuit01": (0.11, 0.10, 0.10), "shoes01": (0.08, 0.06, 0.05),
                 "male_casualsuit03": (0.2, 0.19, 0.16)}
# Body mass by variant (kg); segment masses scale with it.
VARIANT_MASS = {"butcher": 118.0, "clerk": 62.0, "foreman": 140.0, "cuckoo": 56.0,
               "rival_paragon": 125.0, "rival_carrion": 132.0}  # 2 m, heavily muscled
SHELL_DEPTH = {"torso_lower": 0.014, "torso_upper": 0.014, "head": 0.006}
SHELL_DEPTH_DEFAULT = 0.008
CAP_RINGS = 5
CAP_BULGE = 0.004


def to_godot(v):
    """Blender (Z up) to Godot (Y up): (x, y, z) -> (x, z, -y)."""
    return [round(v.x, 5), round(v.z, 5), round(-v.y, 5)]


def bone_to_segment():
    m = {}
    for seg, (bones, *_r) in SEGMENTS.items():
        for b in bones:
            m[b] = seg
    return m


def segment_of_bone(arm, bone_name, b2s):
    """Walk up the bone hierarchy until a bone listed in SEGMENTS (fingers -> hand)."""
    b = arm.data.bones.get(bone_name)
    while b is not None:
        if b.name in b2s:
            return b2s[b.name]
        b = b.parent
    return None


def vertex_segments(obj, arm, b2s):
    """Per-vertex dominant segment from summed bone weights."""
    gi_to_seg = {}
    for g in obj.vertex_groups:
        s = segment_of_bone(arm, g.name, b2s)
        if s:
            gi_to_seg[g.index] = s
    out = []
    for v in obj.data.vertices:
        acc = {}
        for ge in v.groups:
            s = gi_to_seg.get(ge.group)
            if s:
                acc[s] = acc.get(s, 0.0) + ge.weight
        out.append(max(acc, key=acc.get) if acc else None)
    return out


def face_segments(bm, vseg, smooth_passes=3):
    fseg = {}
    for f in bm.faces:
        acc = {}
        for v in f.verts:
            s = vseg[v.index]
            if s:
                acc[s] = acc.get(s, 0) + 1
        fseg[f.index] = max(acc, key=acc.get) if acc else "torso_upper"
    # Majority smoothing over edge neighbours removes jagged single-face spikes.
    for _ in range(smooth_passes):
        changed = 0
        new = dict(fseg)
        for f in bm.faces:
            acc = {}
            for e in f.edges:
                for g in e.link_faces:
                    if g is not f:
                        acc[fseg[g.index]] = acc.get(fseg[g.index], 0) + 1
            if acc:
                best = max(acc, key=acc.get)
                if best != fseg[f.index] and acc[best] >= 3:
                    new[f.index] = best
                    changed += 1
        fseg = new
        if not changed:
            break
    # Keep only the largest connected island of each segment; give strays to their neighbours.
    for _ in range(3):
        islands = {}
        seen = set()
        for f in bm.faces:
            if f.index in seen:
                continue
            s = fseg[f.index]
            stack, comp = [f], []
            seen.add(f.index)
            while stack:
                g = stack.pop()
                comp.append(g)
                for e in g.edges:
                    for h in e.link_faces:
                        if h.index not in seen and fseg[h.index] == s:
                            seen.add(h.index)
                            stack.append(h)
            islands.setdefault(s, []).append(comp)
        moved = 0
        for s, comps in islands.items():
            comps.sort(key=len, reverse=True)
            for comp in comps[1:]:
                acc = {}
                for g in comp:
                    for e in g.edges:
                        for h in e.link_faces:
                            t = fseg[h.index]
                            if t != s:
                                acc[t] = acc.get(t, 0) + 1
                if acc:
                    t = max(acc, key=acc.get)
                    for g in comp:
                        fseg[g.index] = t
                        moved += 1
        if not moved:
            break
    return fseg


def cut_loops(bm, fseg):
    """Edges between two segments' faces, chained into loops: {(a, b): [[vert indices], ...]} with a < b."""
    pairs = {}
    for e in bm.edges:
        if len(e.link_faces) != 2:
            continue
        a, b = fseg[e.link_faces[0].index], fseg[e.link_faces[1].index]
        if a == b:
            continue
        key = tuple(sorted((a, b)))
        pairs.setdefault(key, []).append((e.verts[0].index, e.verts[1].index))
    loops = {}
    for key, edges in pairs.items():
        adj = {}
        for u, w in edges:
            adj.setdefault(u, []).append(w)
            adj.setdefault(w, []).append(u)
        used = set()
        chains = []
        for start in list(adj):
            if all(tuple(sorted((start, n))) in used for n in adj[start]):
                continue
            chain = [start]
            cur = start
            while True:
                nxt = None
                for n in adj[cur]:
                    k = tuple(sorted((cur, n)))
                    if k not in used:
                        used.add(k)
                        nxt = n
                        break
                if nxt is None or nxt == start:
                    break
                chain.append(nxt)
                cur = nxt
            if len(chain) >= 3:
                chains.append(chain)
        loops[key] = chains
    return loops


def new_object(name, bm, arm, materials, coll):
    me = bpy.data.meshes.new(name)
    bm.to_mesh(me)
    for m in materials:
        me.materials.append(m)
    ob = bpy.data.objects.new(name, me)
    coll.objects.link(ob)
    ob.parent = arm
    mod = ob.modifiers.new("Armature", "ARMATURE")
    mod.object = arm
    return ob


def split_object(src, fseg_of_face, arm, coll, name_fmt, keep_groups=True):
    """One new object per segment from the faces assigned to it. Returns {seg: obj}."""
    out = {}
    segs = set(fseg_of_face.values())
    for seg in segs:
        bm = bmesh.new()
        bm.from_mesh(src.data)
        bm.faces.ensure_lookup_table()
        kill = [f for f in bm.faces if fseg_of_face[f.index] != seg]
        bmesh.ops.delete(bm, geom=kill, context="FACES")
        if not bm.faces:
            bm.free()
            continue
        me = bpy.data.meshes.new(name_fmt.format(seg=seg))
        bm.to_mesh(me)
        bm.free()
        for m in src.data.materials:
            me.materials.append(m)
        ob = bpy.data.objects.new(me.name, me)
        coll.objects.link(ob)
        if keep_groups:
            for g in src.vertex_groups:
                ob.vertex_groups.new(name=g.name)
        ob.parent = arm
        mod = ob.modifiers.new("Armature", "ARMATURE")
        mod.object = arm
        out[seg] = ob
    return out


def plane_basis(n):
    a = Vector((1, 0, 0)) if abs(n.x) < 0.9 else Vector((0, 1, 0))
    e1 = n.cross(a).normalized()
    e2 = n.cross(e1).normalized()
    return e1, e2


def fit_normal(points):
    c = sum(points, Vector()) / len(points)
    # Smallest-variance direction of the loop (Newell's method on the polygon).
    n = Vector()
    for i in range(len(points)):
        p, q = points[i] - c, points[(i + 1) % len(points)] - c
        n += p.cross(q)
    return c, (n.normalized() if n.length > 1e-9 else Vector((0, 0, 1)))


def make_cap(name, loop_pts, outward, bone_center, bone_radius, bone_name, tallyman, arm, mat, coll):
    """A domed fan of CAP_RINGS rings closing a cut loop, skinned 100% to bone_name."""
    c, n = fit_normal(loop_pts)
    if n.dot(outward) < 0:
        n = -n
        loop_pts = list(reversed(loop_pts))
    # Bone centre projected into the cap plane.
    bc = bone_center - n * (bone_center - c).dot(n)
    e1, e2 = plane_basis(n)
    bm = bmesh.new()
    uv0 = bm.loops.layers.uv.new("UVMap")
    uv1 = bm.loops.layers.uv.new("BonePos")
    dl = bm.verts.layers.deform.verify()
    rings = []
    radial = {}
    for k in range(CAP_RINGS):
        t = k / CAP_RINGS  # 0 at rim
        ring = []
        for p in loop_pts:
            q = p.lerp(c, t) + n * CAP_BULGE * math.sin(t * math.pi * 0.5)
            v = bm.verts.new(q)
            radial[v] = t
            ring.append(v)
        rings.append(ring)
    centre = bm.verts.new(c + n * CAP_BULGE)
    radial[centre] = 1.0
    m = len(loop_pts)
    for k in range(CAP_RINGS - 1):
        for i in range(m):
            a, b = rings[k][i], rings[k][(i + 1) % m]
            d, cc = rings[k + 1][i], rings[k + 1][(i + 1) % m]
            bm.faces.new((a, b, cc, d))
    for i in range(m):
        bm.faces.new((rings[-1][i], rings[-1][(i + 1) % m], centre))
    bm.normal_update()
    if sum((f.normal.dot(n) for f in bm.faces)) < 0:
        for f in bm.faces:
            f.normal_flip()
    for f in bm.faces:
        f.smooth = True
    gname = bone_name
    for f in bm.faces:
        for lp in f.loops:
            v = lp.vert
            # UV0: x = 0 at the rim .. 1 at the centre, y = bone radius x 10 (m).
            lp[uv0].uv = (radial[v], bone_radius * 10.0)
            off = v.co - bc
            lp[uv1].uv = (off.dot(e1), off.dot(e2))
    for v in bm.verts:
        v[dl][0] = 1.0
    ob = new_object(name, bm, arm, [mat], coll)
    ob.vertex_groups.new(name=gname)
    bm.free()
    # Re-apply weights through the API (bmesh deform layer index 0 -> group 0).
    vg = ob.vertex_groups[gname]
    vg.add(list(range(len(ob.data.vertices))), 1.0, "REPLACE")
    return ob, bc, n


def make_stub(name, centre, n, radius, length, bone_name, tallyman, arm, mat, coll, rng):
    """Broken bone (or brass gear and axle for Tallymen) sticking out of a cap."""
    bm = bmesh.new()
    e1, e2 = plane_basis(n)
    sides = 10
    if tallyman:
        teeth = 14
        rg = radius * 1.9
        ring_lo, ring_hi = [], []
        for i in range(teeth * 2):
            a = i / (teeth * 2) * math.tau
            r = rg if i % 2 == 0 else rg * 0.78
            d = e1 * math.cos(a) * r + e2 * math.sin(a) * r
            ring_lo.append(bm.verts.new(centre + n * (length * 0.35) + d))
            ring_hi.append(bm.verts.new(centre + n * (length * 0.55) + d))
        cnt = len(ring_lo)
        for i in range(cnt):
            j = (i + 1) % cnt
            bm.faces.new((ring_lo[i], ring_lo[j], ring_hi[j], ring_hi[i]))
        bm.faces.new(list(reversed(ring_lo)))
        bm.faces.new(ring_hi)
        # Axle
        lo, hi = [], []
        for i in range(sides):
            a = i / sides * math.tau
            d = e1 * math.cos(a) * radius * 0.45 + e2 * math.sin(a) * radius * 0.45
            lo.append(bm.verts.new(centre - n * 0.01 + d))
            hi.append(bm.verts.new(centre + n * length + d))
        for i in range(sides):
            j = (i + 1) % sides
            bm.faces.new((lo[i], lo[j], hi[j], hi[i]))
        bm.faces.new(hi)
    else:
        lo, hi = [], []
        for i in range(sides):
            a = i / sides * math.tau
            r = radius * (1.0 + rng.uniform(-0.08, 0.08))
            d = e1 * math.cos(a) * r + e2 * math.sin(a) * r
            lo.append(bm.verts.new(centre - n * 0.01 + d))
            # Jagged break: each end vertex at a different length, slightly pinched.
            hi.append(bm.verts.new(centre + n * length * rng.uniform(0.45, 1.0) + d * rng.uniform(0.7, 0.95)))
        for i in range(sides):
            j = (i + 1) % sides
            bm.faces.new((lo[i], lo[j], hi[j], hi[i]))
        tip = bm.verts.new(centre + n * length * 0.55)
        for i in range(sides):
            bm.faces.new((hi[i], hi[(i + 1) % sides], tip))
    bm.normal_update()
    ob = new_object(name, bm, arm, [mat], coll)
    bm.free()
    ob.vertex_groups.new(name=bone_name).add(list(range(len(ob.data.vertices))), 1.0, "REPLACE")
    return ob


def make_shell(name, skin_obj, depth, mat, coll, arm, axis):
    """Copy of a segment's skin pulled toward its bone axis: the muscle layer.
    Moving toward the axis (not along normals) keeps thin parts (lips, eyelids,
    fingers) from poking out through the skin."""
    me = skin_obj.data.copy()
    me.name = name
    ob = bpy.data.objects.new(name, me)
    coll.objects.link(ob)
    for g in skin_obj.vertex_groups:
        ob.vertex_groups.new(name=g.name)
    bm = bmesh.new()
    bm.from_mesh(me)
    p0, p1 = axis
    u = p1 - p0
    L2 = max(u.length_squared, 1e-9)
    for v in bm.verts:
        t = max(0.0, min(1.0, (v.co - p0).dot(u) / L2))
        q = p0 + u * t
        d = v.co - q
        dist = d.length
        if dist > 1e-6:
            v.co -= d / dist * min(depth, dist * 0.5)
    bm.to_mesh(me)
    bm.free()
    me.materials.clear()
    me.materials.append(mat)
    ob.parent = arm
    mod = ob.modifiers.new("Armature", "ARMATURE")
    mod.object = arm
    return ob


def plain_material(name, src_mat=None, color=(0.8, 0.8, 0.8, 1), metallic=0.0, roughness=0.6, tint=None, max_size=2048):
    """A simple Principled material (exports cleanly to glTF), taking the diffuse and
    normal images from an MPFB material when given."""
    m = bpy.data.materials.new(name)
    m.use_nodes = True
    nt = m.node_tree
    bsdf = nt.nodes["Principled BSDF"]
    bsdf.inputs["Base Color"].default_value = color
    bsdf.inputs["Metallic"].default_value = metallic
    bsdf.inputs["Roughness"].default_value = roughness
    if src_mat and src_mat.node_tree:
        diffuse = normal = None
        for nd in src_mat.node_tree.nodes:
            if nd.type == "TEX_IMAGE" and nd.image:
                if "diffuse" in nd.name.lower() and diffuse is None:
                    diffuse = nd.image
                elif "normal" in nd.name.lower() and normal is None:
                    normal = nd.image
        for img in (diffuse, normal):
            if img and max(img.size) > max_size:
                img.scale(max_size, max_size)
        if diffuse:
            tex = nt.nodes.new("ShaderNodeTexImage")
            tex.image = diffuse
            if tint:
                mix = nt.nodes.new("ShaderNodeMix")
                mix.data_type = "RGBA"
                mix.blend_type = "MULTIPLY"
                mix.inputs["Factor"].default_value = 1.0
                mix.inputs[7].default_value = tint
                nt.links.new(tex.outputs["Color"], mix.inputs[6])
                nt.links.new(mix.outputs[2], bsdf.inputs["Base Color"])
            else:
                nt.links.new(tex.outputs["Color"], bsdf.inputs["Base Color"])
            if diffuse.depth == 32 and name.startswith(("hair", "brow", "lash")):
                nt.links.new(tex.outputs["Alpha"], bsdf.inputs["Alpha"])
        if normal:
            tex = nt.nodes.new("ShaderNodeTexImage")
            tex.image = normal
            tex.image.colorspace_settings.name = "Non-Color"
            nm = nt.nodes.new("ShaderNodeNormalMap")
            nt.links.new(tex.outputs["Color"], nm.inputs["Color"])
            nt.links.new(nm.outputs["Normal"], bsdf.inputs["Normal"])
    return m


def apply_shape_keys_and_masks(obj, keep_masks=("Hide helpers",)):
    bpy.context.view_layer.objects.active = obj
    if obj.data.shape_keys:
        obj.shape_key_add(name="baked", from_mix=True)
        keys = obj.data.shape_keys.key_blocks
        baked = keys["baked"]
        coords = [0.0] * (len(obj.data.vertices) * 3)
        baked.data.foreach_get("co", coords)
        obj.shape_key_clear()
        obj.data.vertices.foreach_set("co", coords)
        obj.data.update()
    for mod in list(obj.modifiers):
        if mod.type != "MASK":
            continue
        if mod.name in keep_masks:
            with bpy.context.temp_override(object=obj, active_object=obj):
                bpy.ops.object.modifier_apply(modifier=mod.name)
            continue
        # Skin under clothes stays (a cut or wound shows the body beneath), pulled in a
        # few millimetres so it never pokes through the cloth when limbs bend.
        vg = obj.vertex_groups.get(mod.vertex_group)
        mod_name = mod.name.lower()
        obj.modifiers.remove(mod)
        if vg is None:
            continue
        gi = vg.index
        inset = UNDER_SHOE_INSET if ("shoe" in mod_name or "boot" in mod_name) else UNDER_CLOTH_INSET
        for v in obj.data.vertices:
            for ge in v.groups:
                if ge.group == gi and ge.weight > 0.5:
                    v.co -= v.normal * inset
                    break
        obj.data.update()


def main():
    a = common.args()
    variant = a.get("variant", "townsperson")
    tallyman = variant == "tallyman"
    blend = os.path.join(common.WORK, f"body_{variant}.blend")
    bpy.ops.wm.open_mainfile(filepath=blend)
    rng = random.Random(1889)
    arm = bpy.data.objects[variant]
    body = bpy.data.objects[f"{variant}.body"]
    b2s = bone_to_segment()
    for o in bpy.data.objects:
        if o.type == "MESH":
            apply_shape_keys_and_masks(o)
    # Rest pose for everything below.
    arm.data.pose_position = "REST"
    bpy.context.view_layer.update()

    coll = bpy.data.collections.new("Game")
    bpy.context.scene.collection.children.link(coll)

    # Materials (names are what the game keys its shaders on).
    skin_tint = (0.78, 0.74, 0.7, 1) if tallyman else None
    mats = {
        "skin": plain_material("skin", body.data.materials[0], roughness=0.55, tint=skin_tint),
        "shell": plain_material("flesh", color=(0.35, 0.04, 0.04, 1), roughness=0.4),
        "cap": plain_material("cap", color=(0.45, 0.06, 0.05, 1), roughness=0.35),
        "bone": plain_material("brass" if tallyman else "bone", color=(0.78, 0.58, 0.25, 1) if tallyman else (0.86, 0.82, 0.72, 1),
                               metallic=0.9 if tallyman else 0.0, roughness=0.35 if tallyman else 0.6),
    }

    # --- Body: segments, caps, stubs, shells ---------------------------------
    bm = bmesh.new()
    bm.from_mesh(body.data)
    bm.faces.ensure_lookup_table()
    bm.verts.ensure_lookup_table()
    vseg = vertex_segments(body, arm, b2s)
    fseg = face_segments(bm, vseg)
    loops = cut_loops(bm, fseg)
    vco = [v.co.copy() for v in bm.verts]
    bm.free()
    body.data.materials.clear()
    body.data.materials.append(mats["skin"])
    pieces = split_object(body, fseg, arm, coll, "{seg}.skin")  # bmesh carries the vertex weights

    seg_centroid = {}
    for seg, ob in pieces.items():
        pts = [v.co for v in ob.data.vertices]
        seg_centroid[seg] = sum(pts, Vector()) / len(pts)

    meta_caps = []
    for (sa, sb), chains in loops.items():
        # Parent and child of this joint.
        if SEGMENTS[sa][1] == sb:
            child, parent = sa, sb
        elif SEGMENTS[sb][1] == sa:
            child, parent = sb, sa
        else:
            print(f"cut_body: note: {sa}/{sb} touch but aren't parent and child; no cap")
            continue
        child_bone = SEGMENTS[child][0][0]
        parent_bone = arm.data.bones[child_bone].parent.name
        joint = arm.matrix_world @ arm.data.bones[child_bone].head_local
        chain = max(chains, key=len)
        pts = [vco[i] for i in chain]
        radius = SEGMENTS[child][3]
        for side, other, bone in ((parent, child, parent_bone), (child, parent, child_bone)):
            outward = (sum(pts, Vector()) / len(pts)) - seg_centroid[side]
            cap, bc, n = make_cap(f"{side}.cap.{other}", pts, outward, joint, radius, bone, tallyman, arm, mats["cap"], coll)
            length = 0.022 if side == parent else 0.012
            make_stub(f"{side}.stub.{other}", bc, n, radius, length, bone, tallyman, arm, mats["bone"], coll, rng)
        meta_caps.append({"parent": parent, "child": child, "loop_verts": len(chain), "joint": to_godot(joint)})

    for seg, ob in pieces.items():
        make_shell(f"{seg}.shell", ob, SHELL_DEPTH.get(seg, SHELL_DEPTH_DEFAULT), mats["shell"], coll, arm, _axis(arm, seg))

    # --- Clothes, hair, eyes: split the same way, no caps --------------------
    garments = []
    for o in [o for o in bpy.data.objects if o.type == "MESH" and o.parent == arm and o.name.startswith(variant + ".") and o is not body]:
        part = o.name[len(variant) + 1:]
        kind = _kind(part)
        # Infringe's modern civilians keep their real clothing colours.
        tint = None if variant.startswith(("civ_", "rival_")) else (GARMENT_TINTS.get(part) or {"cloth": (0.30, 0.25, 0.2), "shoes": (0.16, 0.11, 0.08)}.get(kind))
        src = o.data.materials[0] if o.data.materials else None
        m = plain_material(f"{kind}_{part}", src, roughness=0.85 if kind in ("cloth", "shoes") else 0.5,
                           max_size=TEXTURE_MAX.get(kind, 1024))
        if tint:
            for nd in m.node_tree.nodes:
                if nd.type == "TEX_IMAGE" and nd.image and nd.image.colorspace_settings.name != "Non-Color":
                    recolour(nd.image, tint)
        o.data.materials.clear()
        o.data.materials.append(m)
        vs = vertex_segments(o, arm, b2s)
        obm = bmesh.new()
        obm.from_mesh(o.data)
        obm.faces.ensure_lookup_table()
        fs = face_segments(obm, vs, smooth_passes=2) if kind in ("cloth", "shoes") else {f.index: "head" for f in obm.faces}
        obm.free()
        split = split_object(o, fs, arm, coll, "{seg}." + part)
        garments.append({"part": part, "kind": kind, "segments": sorted(split)})
        bpy.data.objects.remove(o)
    bpy.data.objects.remove(body)

    # --- Metadata ------------------------------------------------------------
    total_mass = VARIANT_MASS.get(variant, BODY_MASS)
    segs_meta = {}
    for seg, (bones, parent, frac, bone_r, shape) in SEGMENTS.items():
        ob = pieces.get(seg)
        if ob is None:
            raise RuntimeError(f"segment {seg} has no faces")
        pts = [arm.matrix_world @ v.co for v in ob.data.vertices]
        main = arm.data.bones[bones[0]] if seg not in ("torso_lower",) else arm.data.bones["pelvis"]
        segs_meta[seg] = {
            "bones": bones,
            "main_bone": main.name,
            "parent": parent,
            "mass": round(total_mass * frac, 3),
            "bone_radius": bone_r,
            "shape": _fit_shape(shape, pts, arm, bones),
            "joint": JOINTS.get(seg),
            "verts": len(ob.data.vertices),
        }
    meta = {
        "variant": variant,
        "tallyman": tallyman,
        "units": "metres, kilograms; Godot model space (Y up)",
        "mass": total_mass,
        "segments": segs_meta,
        "caps": meta_caps,
        "garments": garments,
        "materials": {"skin": "skin", "interior": "flesh", "cap": "cap", "bone": mats["bone"].name},
    }

    # --- Contact sheet -------------------------------------------------------
    out_dir = os.path.join(common.ROOT, "assets", "bodies", variant)
    os.makedirs(out_dir, exist_ok=True)
    _contact_sheet(os.path.join(common.WORK, f"{variant}_segments.png"), coll, arm, seg_centroid)

    # --- Export --------------------------------------------------------------
    for o in list(bpy.context.scene.objects):
        o.select_set(o == arm or o.name in coll.objects)
    glb = os.path.join(out_dir, f"{variant}.glb")
    bpy.ops.export_scene.gltf(filepath=glb, export_format="GLB", use_selection=True, export_apply=False,
                              export_skins=True, export_animations=False, export_morph=False,
                              export_yup=True, 
                              export_texcoords=True, export_normals=True, export_image_format="WEBP",
                              export_def_bones=False)
    with open(os.path.join(out_dir, f"{variant}.body.json"), "w") as f:
        json.dump(meta, f, indent=1)
    print("cut_body:", glb, f"{os.path.getsize(glb) / 1e6:.1f} MB,", len(pieces), "segments,", len(meta_caps), "joints,",
          "objects:", len(coll.objects))


def _axis(arm, seg):
    """The segment's bone line in armature space (start, end)."""
    bones = [b for b in SEGMENTS[seg][0] if b != "Root"]
    first, last = arm.data.bones[bones[0]], arm.data.bones[bones[-1]]
    if seg.startswith("hand"):
        last = arm.data.bones[last.name.replace("hand", "middle_02")]
    return first.head_local.copy(), last.tail_local.copy()


def recolour(img, tint, strength=1.0):
    """Bake a period-appropriate colour into a garment texture: keep its luminance
    (weave, seams, wear), replace its hue with `tint`."""
    import numpy as np
    px = np.empty(img.size[0] * img.size[1] * 4, dtype=np.float32)
    img.pixels.foreach_get(px)
    px = px.reshape(-1, 4)
    lum = 0.2126 * px[:, 0] + 0.7152 * px[:, 1] + 0.0722 * px[:, 2]
    lum = lum / max(float(np.percentile(lum, 60)), 1e-3)
    for c in range(3):
        px[:, c] = np.clip(lum * tint[c], 0, 1) * strength + px[:, c] * (1 - strength)
    img.pixels.foreach_set(px.ravel())
    # Save under a new name: Cycles and the glTF exporter read the file, not edited pixels.
    out = os.path.join(common.WORK, "textures", os.path.splitext(img.name)[0] + "_period.png")
    os.makedirs(os.path.dirname(out), exist_ok=True)
    img.filepath_raw = out
    img.file_format = "PNG"
    img.save()
    img.name = os.path.basename(out)


def _kind(part):
    p = part.lower()
    if "shoe" in p or "boot" in p:
        return "shoes"
    if "hair" in p or p.startswith(("short", "long", "bob", "afro", "braid", "ponytail")):
        return "hair"
    if "eyebrow" in p:
        return "brow"
    if "eyelash" in p:
        return "lash"
    if "teeth" in p:
        return "teeth"
    if "eye" in p or "high-poly" in p or "low-poly" in p:
        return "eye"
    return "cloth"


def _copy_weights(src, pieces):
    """Copy vertex weights from src to each piece by matching vertex positions."""
    from mathutils.kdtree import KDTree
    kd = KDTree(len(src.data.vertices))
    for v in src.data.vertices:
        kd.insert(v.co, v.index)
    kd.balance()
    names = {g.index: g.name for g in src.vertex_groups}
    for ob in pieces.values():
        groups = {}
        for v in ob.data.vertices:
            _co, idx, _d = kd.find(v.co)
            for ge in src.data.vertices[idx].groups:
                groups.setdefault(ge.group, []).append((v.index, ge.weight))
        for gi, lst in groups.items():
            vg = ob.vertex_groups.get(names[gi]) or ob.vertex_groups.new(name=names[gi])
            for vi, w in lst:
                vg.add([vi], w, "REPLACE")
        # Drop empty groups to keep exports small.
        used = set(names[g] for g in groups)
        for vg in list(ob.vertex_groups):
            if vg.name not in used:
                ob.vertex_groups.remove(vg)


def _fit_shape(kind, pts, arm, bones):
    """Collision shape in Godot model space. Capsule: endpoints and radius along the
    segment's bone chain. Box: oriented on the first bone, 5th-95th percentile extents."""
    first = arm.data.bones[bones[0] if bones[0] != "Root" else "pelvis"]
    last = arm.data.bones[bones[-1]]
    mw = arm.matrix_world
    if kind == "capsule":
        p0 = mw @ first.head_local
        p1 = mw @ last.tail_local
        axis = (p1 - p0)
        L = axis.length
        u = axis / L
        ds = []
        for p in pts:
            t = max(0.0, min(L, (p - p0).dot(u)))
            ds.append((p - (p0 + u * t)).length)
        ds.sort()
        r = ds[int(len(ds) * 0.6)]
        # Trim the ends so the capsule doesn't poke past the limb.
        return {"type": "capsule", "a": to_godot(p0 + u * r * 0.5), "b": to_godot(p1 - u * r * 0.5), "radius": round(r, 4)}
    y = ((mw @ first.tail_local) - (mw @ first.head_local)).normalized()
    x = y.cross(Vector((0, 0, 1)) if abs(y.z) < 0.9 else Vector((1, 0, 0))).normalized()
    z = x.cross(y).normalized()
    proj = [[p.dot(ax) for p in pts] for ax in (x, y, z)]
    lo, hi = [], []
    for vals in proj:
        vals.sort()
        lo.append(vals[int(len(vals) * 0.04)])
        hi.append(vals[int(len(vals) * 0.96)])
    centre = x * (lo[0] + hi[0]) / 2 + y * (lo[1] + hi[1]) / 2 + z * (lo[2] + hi[2]) / 2
    return {"type": "box", "centre": to_godot(centre), "x": to_godot(x), "y": to_godot(y), "z": to_godot(z),
            "size": [round(hi[i] - lo[i], 4) for i in range(3)]}


def _contact_sheet(path, coll, arm, centroids):
    """Exploded view: every segment pushed out from the body centre with its caps,
    stubs and shell; rendered front and from the side."""
    centre = Vector((0, 0, 0.95))
    hidden = []
    for o in bpy.context.scene.objects:
        if o.type == "MESH" and o.name not in coll.objects:
            o.hide_render = True
            hidden.append(o)
    for o in coll.objects:
        o.modifiers["Armature"].show_render = False
        seg = o.name.split(".")[0]
        c = centroids.get(seg, centre)
        o.location = (c - centre) * 0.45
        # Garments and shells are hidden on the right-hand view by being drawn as-is; keep it simple.
    common.render_preview(path, objects_center=(0, 0, 0.95), views=((15, 0), (15, 140)), res=(900, 1200), samples=24, dist=5.2, lens=50)
    for o in coll.objects:
        o.location = (0, 0, 0)
        o.modifiers["Armature"].show_render = True
    for o in hidden:
        o.hide_render = False
    print("cut_body: contact sheet ->", path)


main()
