"""Generate a base human with MPFB2 (CC0 output), rig it with MPFB's game_engine
rig, dress it, and save a .blend plus a preview render.

    tools/blender pipeline/blender/make_body.py -- --variant=townsperson
"""
import os, sys, json, zipfile
sys.path.insert(0, os.path.dirname(__file__))
import bpy
import common

VARIANTS = {
    # A Gallowgate labourer, 1889: grown man, worn work clothes.
    "townsperson": {
        "phenotype": {"gender": 1.0, "age": 0.72, "muscle": 0.62, "weight": 0.55, "proportions": 0.6,
                      "height": 0.55, "cupsize": 0.5, "firmness": 0.5,
                      "race": {"asian": 0.0, "caucasian": 1.0, "african": 0.0}},
        "skin_mhmat": "middleage_caucasian_male/middleage_caucasian_male.mhmat",
        "clothes": ["male_worksuit01/male_worksuit01.mhclo", "shoes02/shoes02.mhclo"],
        "hair": "short02/short02.mhclo",
    },
    # The Keeper (you): the labourer's build in a dark wool jacket, so your own
    # arms read as coat sleeves in first person (M5 reform).
    "keeper": {
        "phenotype": {"gender": 1.0, "age": 0.66, "muscle": 0.6, "weight": 0.5, "proportions": 0.6,
                      "height": 0.55, "cupsize": 0.5, "firmness": 0.5,
                      "race": {"asian": 0.0, "caucasian": 1.0, "african": 0.0}},
        "skin_mhmat": "middleage_caucasian_male/middleage_caucasian_male.mhmat",
        "clothes": ["male_casualsuit05/male_casualsuit05.mhclo", "shoes02/shoes02.mhclo"],
        "hair": "short02/short02.mhclo",
    },
    # The Butcher: a heavy, bald brute in a worksuit (cleaves through corpse cover).
    "butcher": {
        "phenotype": {"gender": 1.0, "age": 0.8, "muscle": 0.9, "weight": 0.95, "proportions": 0.5,
                      "height": 0.8, "cupsize": 0.5, "firmness": 0.5,
                      "race": {"asian": 0.0, "caucasian": 1.0, "african": 0.0}},
        "skin_mhmat": "old_caucasian_male/old_caucasian_male.mhmat",
        "clothes": ["male_worksuit01/male_worksuit01.mhclo", "shoes02/shoes02.mhclo"],
        "hair": "",
    },
    # The Clerk: thin, in a frock suit, with a rifle.
    "clerk": {
        "phenotype": {"gender": 1.0, "age": 0.6, "muscle": 0.35, "weight": 0.3, "proportions": 0.65,
                      "height": 0.6, "cupsize": 0.5, "firmness": 0.5,
                      "race": {"asian": 0.0, "caucasian": 1.0, "african": 0.0}},
        "skin_mhmat": "young_caucasian_male/young_caucasian_male.mhmat",
        "clothes": ["male_elegantsuit01/male_elegantsuit01.mhclo", "shoes01/shoes01.mhclo"],
        "hair": "short04/short04.mhclo",
    },
    # The Foreman (floor 1 boss): a huge old slaughterman.
    "foreman": {
        "phenotype": {"gender": 1.0, "age": 0.9, "muscle": 1.0, "weight": 1.0, "proportions": 0.45,
                      "height": 1.0, "cupsize": 0.5, "firmness": 0.5,
                      "race": {"asian": 0.0, "caucasian": 1.0, "african": 0.0}},
        "skin_mhmat": "old_caucasian_male/old_caucasian_male.mhmat",
        "clothes": ["male_worksuit01/male_worksuit01.mhclo", "shoes02/shoes02.mhclo"],
        "hair": "",
    },
    # The Cuckoo: a thin, stooped old man who remembers where you went.
    "cuckoo": {
        "phenotype": {"gender": 1.0, "age": 1.0, "muscle": 0.3, "weight": 0.25, "proportions": 0.7,
                      "height": 0.45, "cupsize": 0.5, "firmness": 0.5,
                      "race": {"asian": 0.0, "caucasian": 1.0, "african": 0.0}},
        "skin_mhmat": "old_caucasian_male/old_caucasian_male.mhmat",
        "clothes": ["male_casualsuit03/male_casualsuit03.mhclo", "shoes01/shoes01.mhclo"],
        "hair": "short03/short03.mhclo",
    },
    # Same body plan; the Tallyman's look (brass, stitched meat) is applied in the cut pass.
    "tallyman": {
        "phenotype": {"gender": 1.0, "age": 0.85, "muscle": 0.75, "weight": 0.45, "proportions": 0.55,
                      "height": 0.62, "cupsize": 0.5, "firmness": 0.5,
                      "race": {"asian": 0.0, "caucasian": 1.0, "african": 0.0}},
        "skin_mhmat": "old_caucasian_male/old_caucasian_male.mhmat",
        "clothes": ["male_worksuit01/male_worksuit01.mhclo"],
        "hair": "",
    },
}

# --- Infringe: modern adult civilians (CC0 MakeHuman assets, real colours) ---
def _ph(gender, age, muscle, weight, height, race, proportions=0.55):
    r = {"asian": 0.0, "caucasian": 0.0, "african": 0.0}
    r[race] = 1.0
    return {"gender": gender, "age": age, "muscle": muscle, "weight": weight, "proportions": proportions,
            "height": height, "cupsize": 0.5, "firmness": 0.5, "race": r}

VARIANTS.update({
    "civ_m_casual": {"phenotype": _ph(1.0, 0.55, 0.55, 0.5, 0.55, "caucasian"),
        "skin_mhmat": "young_caucasian_male/young_caucasian_male.mhmat",
        "clothes": ["male_casualsuit01/male_casualsuit01.mhclo", "shoes01/shoes01.mhclo"], "hair": "short01/short01.mhclo"},
    "civ_f_casual": {"phenotype": _ph(0.0, 0.55, 0.45, 0.45, 0.45, "african"),
        "skin_mhmat": "young_african_female/young_african_female.mhmat",
        "clothes": ["female_casualsuit01/female_casualsuit01.mhclo", "shoes03/shoes03.mhclo"], "hair": "bob01/bob01.mhclo"},
    "civ_m_office": {"phenotype": _ph(1.0, 0.72, 0.45, 0.55, 0.5, "asian"),
        "skin_mhmat": "middleage_asian_male/middleage_asian_male.mhmat",
        "clothes": ["male_elegantsuit01/male_elegantsuit01.mhclo", "shoes02/shoes02.mhclo"], "hair": "short04/short04.mhclo"},
    "civ_f_sport": {"phenotype": _ph(0.0, 0.52, 0.6, 0.35, 0.55, "caucasian"),
        "skin_mhmat": "young_caucasian_female/young_caucasian_female.mhmat",
        "clothes": ["female_sportsuit01/female_sportsuit01.mhclo", "shoes05/shoes05.mhclo"], "hair": "ponytail01/ponytail01.mhclo"},
    "civ_m_heavy": {"phenotype": _ph(1.0, 0.68, 0.6, 0.9, 0.62, "african"),
        "skin_mhmat": "middleage_african_male/middleage_african_male.mhmat",
        "clothes": ["male_casualsuit04/male_casualsuit04.mhclo", "shoes04/shoes04.mhclo"], "hair": "short03/short03.mhclo"},
    "civ_f_office": {"phenotype": _ph(0.0, 0.75, 0.4, 0.55, 0.5, "caucasian"),
        "skin_mhmat": "middleage_caucasian_female/middleage_caucasian_female.mhmat",
        "clothes": ["female_elegantsuit01/female_elegantsuit01.mhclo", "shoes06/shoes06.mhclo"], "hair": "bob02/bob02.mhclo"},
    "civ_m_old": {"phenotype": _ph(1.0, 0.92, 0.35, 0.5, 0.48, "caucasian"),
        "skin_mhmat": "old_caucasian_male/old_caucasian_male.mhmat",
        "clothes": ["male_casualsuit03/male_casualsuit03.mhclo", "shoes01/shoes01.mhclo"], "hair": "short02/short02.mhclo"},
    # Clearly adult (an earlier, younger/shorter setting read too young).
    "civ_f_casual2": {"phenotype": _ph(0.0, 0.78, 0.45, 0.5, 0.55, "asian", proportions=0.65),
        "skin_mhmat": "middleage_asian_female/middleage_asian_female.mhmat",
        "clothes": ["female_casualsuit02/female_casualsuit02.mhclo", "shoes03/shoes03.mhclo"], "hair": "long01/long01.mhclo"},
})


def ensure_assets(svc, pack_zip):
    data_dir = svc.LocationService.get_user_data()
    if not os.path.isdir(os.path.join(data_dir, "skins")):
        print("make_body: installing MPFB system assets into", data_dir)
        os.makedirs(data_dir, exist_ok=True)
        with zipfile.ZipFile(pack_zip) as z:
            z.extractall(data_dir)
        svc.AssetService.update_all_asset_lists()


def _height(obj):
    ev = obj.evaluated_get(bpy.context.evaluated_depsgraph_get())
    m = ev.to_mesh()
    h = max((obj.matrix_world @ v.co).z for v in m.vertices)
    ev.to_mesh_clear()
    return h


def main():
    a = common.args()
    variant = a.get("variant", "townsperson")
    pack = a.get("pack", os.path.expanduser("~/.local/blender/makehuman_system_assets_cc0.zip"))
    common.clear_scene()
    svc = common.mpfb()
    ensure_assets(svc, pack)
    v = VARIANTS[variant]
    info = svc.HumanService._create_default_human_info_dict()
    info.update({
        "name": variant,
        "phenotype": v["phenotype"],
        "rig": "game_engine",
        "eyes": "high-poly/high-poly.mhclo",
        "eyebrows": "eyebrow001/eyebrow001.mhclo",
        "eyelashes": "eyelashes01/eyelashes01.mhclo",
        "teeth": "teeth_base/teeth_base.mhclo",
        "hair": v["hair"],
        "clothes": v["clothes"],
        "skin_mhmat": v["skin_mhmat"],
        "skin_material_type": "MAKESKIN",
        "clothes_material_type": "MAKESKIN",
    })
    settings = svc.HumanService.get_default_deserialization_settings()
    settings["subdiv_levels"] = 0
    basemesh = svc.HumanService.deserialize_from_dict(info, settings)
    # Optional uniform scale (beyond what the height macro gives).
    scale = float(v.get("scale", 1.0))
    if abs(scale - 1.0) > 1e-4:
        # Uniform scale of the rig and everything skinned to it, applied, so the
        # cutter and the game see real metres (DESIGN: real units).
        arm = bpy.data.objects[variant]
        arm.scale = (scale, scale, scale)
        bpy.ops.object.select_all(action="DESELECT")
        arm.select_set(True)
        for o in arm.children_recursive:
            o.select_set(True)
        bpy.context.view_layer.objects.active = arm
        bpy.ops.object.transform_apply(location=False, rotation=False, scale=True)
    os.makedirs(common.WORK, exist_ok=True)
    blend = os.path.join(common.WORK, f"body_{variant}.blend")
    bpy.ops.wm.save_as_mainfile(filepath=blend)
    meshes = [o for o in bpy.data.objects if o.type == "MESH"]
    report = {
        "variant": variant,
        "objects": {o.name: {"verts": len(o.data.vertices), "polys": len(o.data.polygons)} for o in meshes},
        "bones": [b.name for b in bpy.data.objects[variant].data.bones] if variant in bpy.data.objects else [],
        # Measure the evaluated mesh: the raw vertices ignore MPFB's shape keys
        # (the height macro), which once made every body read as 1.67 m.
        "height_m": _height(basemesh),
    }
    with open(os.path.join(common.WORK, f"body_{variant}.json"), "w") as f:
        json.dump(report, f, indent=1)
    print("make_body:", json.dumps({k: report[k] for k in ("variant", "height_m")}), "bones:", len(report["bones"]))
    if a.get("preview", "1") == "1":
        common.render_preview(os.path.join(common.WORK, f"body_{variant}_preview.png"))
        print("make_body: preview ->", os.path.join(common.WORK, f"body_{variant}_preview.png"))


main()
