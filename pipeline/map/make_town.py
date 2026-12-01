"""Write the town plan, data/map/town.json: one character per 100 m block.

    python3 -I pipeline/map/make_town.py

The plan is meant to be edited by hand afterwards (any text editor): the
legend is in the file. This script only lays out the first version.
"""
import json, os, random

ROOT = os.path.abspath(os.path.join(os.path.dirname(__file__), "..", ".."))
W, H = 40, 40
g = [["R"] * W for _ in range(H)]


def fill(c0, r0, c1, r1, ch):
    for r in range(max(0, r0), min(H, r1 + 1)):
        for c in range(max(0, c0), min(W, c1 + 1)):
            g[r][c] = ch


rnd = random.Random(7)
# Industry in the north-west corner and the docks in the south-east.
fill(0, 0, 4, 6, "I")
fill(33, 30, 39, 39, "I")
# The river: wanders north to south between columns ~21 and 25.
col = 23
river = []
for r in range(H):
    prev = col
    col += rnd.choice([-1, 0, 0, 0, 1])
    col = max(20, min(26, col))
    # A sideways step fills across, so the water joins up edge to edge.
    lo, hi = min(prev, col), max(prev, col)
    wide = 1 if r % 3 != 0 else 0
    river.append((r, lo, hi + wide))
# The town centre (west of the river): high street, its square, offices.
fill(4, 16, 13, 23, "H")
g[20][9] = "S"
g[17][6] = "S"
fill(15, 15, 19, 24, "O")
fill(13, 18, 14, 19, "M")     # the shopping centre (two blocks)
fill(10, 13, 11, 13, "T")     # the railway station
# A second high street east of the river.
fill(28, 18, 34, 21, "H")
g[19][31] = "S"
# Parks: the big park south of the centre, a riverside park, a green in the east.
fill(5, 27, 9, 31, "P")
for r in range(24, 31):
    for c in range(18, 28):
        if g[r][c] != "~" and abs(c - 22) <= 3:
            g[r][c] = "P"
fill(35, 9, 36, 10, "P")
# Tower-block estates.
fill(29, 4, 32, 8, "E")
fill(1, 33, 4, 37, "E")
fill(16, 33, 18, 36, "E")
# A few squares and corner greens scattered through the homes.
for (c, r) in [(3, 11), (14, 6), (27, 12), (37, 25), (11, 36), (25, 37)]:
    if g[r][c] == "R":
        g[r][c] = "S" if (c + r) % 2 else "P"
# The river last, over everything.
for (r, lo, hi) in river:
    for c in range(lo, hi + 1):
        g[r][c] = "~"
rows = ["".join(row) for row in g]
plan = {
    "_doc": "The town (owner: 'a more detailed and dynamic city... the map big enough'). One character per 100 m block, row 0 = north edge (lowest z). Edit freely; CityGen reads it at start. Blocks outside the plan are fields.",
    "legend": {"H": "high street (terraced shops)", "R": "residential terraces", "E": "tower-block estate", "O": "offices (towers)",
               "S": "square", "P": "park", "I": "industrial", "~": "river", "M": "shopping centre", "T": "railway station", ".": "fields"},
    "origin_chunk": [3, -20],
    "rows": rows,
}
json.dump(plan, open(os.path.join(ROOT, "data", "map", "town.json"), "w"), indent=1)
print("\n".join(rows))
