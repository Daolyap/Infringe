"""Pack pxl's output into assets/pixel/: facade cells into fixed 64 x 64
slots (one row, in FACADES order: the facade shader addresses slot i), the
surface tiles and blood decals as they are, the pixel sign atlas."""
import os, shutil, sys
from PIL import Image

FACADES = ["fac_render_a", "fac_render_b", "fac_tall_a", "fac_tall_b", "fac_ribbon_a", "fac_ribbon_b",
           "fac_brick_a", "fac_brick_b", "fac_ground_a", "fac_ground_b"]
TILES = ["roof_tar", "asphalt", "pavement", "grass", "leaves", "sand", "sea"]

src, dst = sys.argv[1], sys.argv[2]
os.makedirs(dst, exist_ok=True)
sprites = os.path.join(src, "town", "sprites")
atlas = Image.new("RGBA", (64 * len(FACADES), 64), (0, 0, 0, 255))
for i, n in enumerate(FACADES):
    atlas.paste(Image.open(os.path.join(sprites, n + ".png")).convert("RGBA"), (i * 64, 0))
atlas.save(os.path.join(dst, "facades.png"))
for n in TILES:
    shutil.copy(os.path.join(sprites, n + ".png"), os.path.join(dst, n + ".png"))
blood = Image.new("RGBA", (128, 32), (0, 0, 0, 0))
for i in range(4):
    blood.paste(Image.open(os.path.join(sprites, "blood_%d.png" % i)).convert("RGBA"), (i * 32, 0))
blood.save(os.path.join(dst, "blood.png"))
# Detail tiles, side by side (car paint, glass, tyre, chrome; cloth): 160 x 32.
veh = Image.new("RGBA", (160, 32), (128, 128, 128, 255))
for i, n in enumerate(["car_paint", "car_glass", "car_tyre", "car_chrome", "cloth"]):
    veh.paste(Image.open(os.path.join(sprites, n + ".png")).convert("RGBA"), (i * 32, 0))
veh.save(os.path.join(dst, "vehicle.png"))
shutil.copy(os.path.join(src, "signs", "signs.png"), os.path.join(dst, "signs.png"))
print("pixel assets ->", dst)
