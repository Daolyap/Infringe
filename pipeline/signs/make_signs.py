"""Render every shop name in data/shops.json into one sign atlas.

    python3 -I pipeline/signs/make_signs.py

Writes assets/signs/signs.png (4 x N cells of 512 x 64) and
assets/signs/signs.json ({"cols", "rows", "cell": [w, h], "names": {name: index}}).
Fonts: DejaVu Sans Bold / DejaVu Serif Bold (Bitstream Vera licence) from the
system font directory; the atlas is an image, the fonts are not shipped.
"""
import json, os, sys
from PIL import Image, ImageDraw, ImageFont

ROOT = os.path.abspath(os.path.join(os.path.dirname(__file__), "..", ".."))
FONTS = {
    "bold": "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf",
    "sans": "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf",
    "serif": "/usr/share/fonts/truetype/dejavu/DejaVuSerif-Bold.ttf",
}
CW, CH, COLS = 512, 64, 4


def hexcol(s):
    s = s.lstrip("#")
    return tuple(int(s[i:i + 2], 16) for i in (0, 2, 4))


def main():
    data = json.load(open(os.path.join(ROOT, "data", "shops.json")))
    cells = []
    for tname, t in data["types"].items():
        for name in t["names"]:
            cells.append((name, t))
    rows = (len(cells) + COLS - 1) // COLS
    img = Image.new("RGB", (CW * COLS, CH * rows), (0, 0, 0))
    d = ImageDraw.Draw(img)
    index = {}
    for i, (name, t) in enumerate(cells):
        x0, y0 = (i % COLS) * CW, (i // COLS) * CH
        bg, fg = hexcol(t["bg"]), hexcol(t["fg"])
        d.rectangle([x0, y0, x0 + CW - 1, y0 + CH - 1], fill=bg)
        # A thin inner border in the lettering colour (a fascia's edging).
        d.rectangle([x0 + 3, y0 + 3, x0 + CW - 4, y0 + CH - 4], outline=fg, width=2)
        size = 44
        font = ImageFont.truetype(FONTS.get(t.get("font", "bold"), FONTS["bold"]), size)
        while size > 14:
            font = ImageFont.truetype(FONTS.get(t.get("font", "bold"), FONTS["bold"]), size)
            bb = d.textbbox((0, 0), name, font=font)
            if bb[2] - bb[0] <= CW - 36 and bb[3] - bb[1] <= CH - 18:
                break
            size -= 2
        bb = d.textbbox((0, 0), name, font=font)
        tx = x0 + (CW - (bb[2] - bb[0])) // 2 - bb[0]
        ty = y0 + (CH - (bb[3] - bb[1])) // 2 - bb[1]
        d.text((tx, ty), name, font=font, fill=fg)
        index[name] = i
    out = os.path.join(ROOT, "assets", "signs")
    os.makedirs(out, exist_ok=True)
    img.save(os.path.join(out, "signs.png"))
    json.dump({"cols": COLS, "rows": rows, "cell": [CW, CH], "names": index},
              open(os.path.join(out, "signs.json"), "w"), indent=1)
    print("make_signs:", len(cells), "signs,", rows, "rows")


main()
