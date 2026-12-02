// The town in pixel art (owner, 2026-12-02: "stylised, detailed 3D pixel
// art", "it shouldn't be upscaled textures": use claude-pxl). Authored at
// 16 px per metre, so a texel is about one art pixel on screen at street
// distance. Build: tools/pixel (clones claude-pxl into build/, renders into
// assets/pixel/).
//
// Facade cells are one window bay by one storey (3.5 m = 56 px) for each
// facade style in shaders/facade.gdshader; the shader picks a cell per bay.
// Alpha marks glass (alpha 128): the shader lights it at night.

pal({
  k: "#1b1626",                                            // ink
  q: "#4a2526", r: "#7a3a32", R: "#9c4d3b", s: "#b86a4f",   // brick dark -> light
  m: "#7e766c", M: "#a39a8c",                              // mortar
  n: "#8f8a86", N: "#b9b4ae", w: "#d6d1c9", W: "#eeeae2",   // render (tinted in game)
  o: "#9c9384", O: "#cfc6b3",                              // stone sills, lintels
  g: "#1a2633", G: "#2b4458", h: "#4f7488", H: "#9cc0cc",   // glass dark -> glint
  f: "#e6e2d8", F: "#3a3940",                              // frames: white uPVC, dark metal
  c: "#8e3b4c", C: "#c4ad7a", v: "#46668a", V: "#6d8db0",   // curtains, blinds
  z: "#5a5f66", Z: "#767c84",                              // concrete spandrels
  p: "#5d5955", P: "#6f6a65", l: "#827d77", L: "#958f88",   // pavement slabs
  a: "#202127", A: "#2a2b32", i: "#363841", I: "#454852",   // asphalt grit
  x: "#34333a", X: "#43424a", j: "#56545c",                // roof tar + gravel
  d: "#2c4526", D: "#3b5d2f", t: "#4f7a3a", T: "#6b9446",   // grass
  "1": "#2e080c", "2": "#5c1015", "3": "#8e1a1f", "4": "#b8302c", "5": "#d9554a", // blood
  u: "#5b4636", U: "#7a5f48",                              // door wood
  e: "#2d2a30",                                            // reveal shadow
  b: "#a88d64", y: "#c9ad7e", Y: "#ddc596",                // sand: wet, dry, sunlit
  S: "#1d4652", Q: "#2a6370", K: "#4a8c92", E: "#b4dcd6",   // sea: deep -> foam
  "0": "#404040", "6": "#666666", "7": "#7a7a7a", "8": "#8c8c8c", "9": "#a8a8a8", // detail greys (x2 multiply, 128 = 1)
})
ramps("qrRs", "mM", "nNwW", "oO", "gGhH", "zZ", "pPlL", "aAiI", "xXj", "dDtT", "12345", "uU", "byY", "SQKE", "06789")

// ---- helpers -------------------------------------------------------------

// A window: reveal shadow, frame, glass with a diagonal glint, glazing bars.
// x, y: top-left of the frame; w, h: frame size. `bars`: "cross" | "sash" | "none".
function windowAt(c, x, y, w, h, frame, bars, curtains) {
  c.rect(x - 1, y - 1, w + 2, h + 2, "e")                 // reveal (in shadow)
  c.rect(x, y, w, h, frame)
  const gx = x + 2, gy = y + 2, gw = w - 4, gh = h - 4
  c.rect(gx, gy, gw, gh, "g")
  c.rect(gx, gy, gw, Math.floor(gh / 2), "G")             // sky reflected in the top half
  // Two clean diagonal reflections across the pane (not speckle).
  for (let yy = gy; yy < gy + gh; yy++)
    for (let xx = gx; xx < gx + gw; xx++) {
      const d = (xx - gx) + (yy - gy)
      const k = Math.floor((gw + gh) * 0.3)
      if (d >= k && d < k + 3) c.px(xx, yy, "h")
      if (d === k + 5) c.px(xx, yy, "h")
    }
  c.px(gx + 1, gy + 1, "H"); c.px(gx + 2, gy + 1, "H"); c.px(gx + 1, gy + 2, "H")
  if (curtains) {
    const cw = Math.max(2, Math.floor(gw / 5))
    c.rect(gx, gy, cw, gh, curtains)
    c.rect(gx + gw - cw, gy, cw, gh, curtains)
    c.vline(gx + cw - 1, gy, gh, curtains === "C" ? "o" : "q")
    c.vline(gx + gw - cw, gy, gh, curtains === "C" ? "o" : "q")
  }
  if (bars === "cross") {
    c.vline(x + Math.floor(w / 2), y, h, frame)
    c.hline(x, y + Math.floor(h * 0.4), w, frame)
  } else if (bars === "sash") {
    c.hline(x, y + Math.floor(h / 2), w, frame)
    c.hline(x, y + Math.floor(h / 2) + 1, w, frame)
  }
}

// Glass gets alpha 128 so the shader can light it at night.
function markGlass(c, x, y, w, h) {
  for (let yy = y; yy < y + h; yy++)
    for (let xx = x; xx < x + w; xx++)
      if (c.is(xx, yy, "gGhHcCvV")) {
        const col = c.get(xx, yy)
        c.px(xx, yy, "#" + ((col >>> 8) & 0xffffff).toString(16).padStart(6, "0") + "80")
      }
}

function sillAndLintel(c, x, y, w, h, stone) {
  c.rect(x - 2, y + h + 1, w + 4, 2, stone)               // sill, proud
  c.hline(x - 2, y + h + 3, w + 4, "e")                   // its shadow on the wall
  c.rect(x - 1, y - 3, w + 2, 2, stone)                   // lintel
}

// Rain streaks under a sill: two thin dark runs fading down the wall.
function streaks(c, x, y, len, wallDark) {
  for (let k = 0; k < len; k++) {
    if (k % 3 !== 2) c.px(x, y + k, wallDark)
    if (k < len - 3 && k % 2 === 0) c.px(x + 3, y + k, wallDark)
  }
}

// The slab line between storeys (bottom rows of a cell).
function slabLine(c, w, col, dark) {
  c.hline(0, 54, w, dark)
  c.hline(0, 55, w, col)
}

// ---- facade cells (16 px/m; storey 56 px) ---------------------------------

// Style 0: render (painted stucco, tinted per building), punched window.
for (const [name, curtains] of [["fac_render_a", null], ["fac_render_b", "c"]]) {
  sprite(name, { w: 52, h: 56 }, (c) => {
    c.rect(0, 0, 52, 56, "w")
    c.hline(0, 0, 52, "W")
    windowAt(c, 10, 12, 32, 30, "f", "cross", curtains)
    sillAndLintel(c, 10, 12, 32, 30, "W")
    streaks(c, 14, 47, 6, "N"); streaks(c, 34, 47, 5, "N")
    slabLine(c, 52, "N", "n")
    markGlass(c, 10, 12, 32, 30)
  })
}

// Style 1: tall narrow sash windows (Georgian/Victorian), close set.
for (const [name, curtains] of [["fac_tall_a", null], ["fac_tall_b", "C"]]) {
  sprite(name, { w: 36, h: 56 }, (c) => {
    c.rect(0, 0, 36, 56, "w")
    windowAt(c, 11, 8, 14, 39, "f", "sash", curtains)
    sillAndLintel(c, 11, 8, 14, 39, "O")
    streaks(c, 13, 52, 2, "N")
    slabLine(c, 36, "N", "n")
    markGlass(c, 11, 8, 14, 39)
  })
}

// Style 2: office ribbon glazing: a band of glass with mullions over a
// concrete spandrel.
for (const [name, blind] of [["fac_ribbon_a", null], ["fac_ribbon_b", "v"]]) {
  sprite(name, { w: 26, h: 56 }, (c) => {
    c.rect(0, 0, 26, 56, "Z")
    c.rect(0, 0, 26, 2, "z")
    c.rect(0, 10, 26, 28, "g")
    c.rect(0, 10, 26, 12, "G")
    for (let k = 0; k < 26; k += 6) c.px(k + 2, 12 + (k % 4), "h")
    c.px(3, 12, "H"); c.px(4, 12, "H")
    if (blind) { c.rect(0, 10, 26, 9, blind); for (let k = 11; k < 19; k += 2) c.hline(0, k, 26, "V") }
    c.rect(24, 10, 2, 28, "F")                            // mullion
    c.hline(0, 10, 26, "F"); c.hline(0, 37, 26, "F")
    c.hline(0, 38, 26, "e")
    slabLine(c, 26, "Z", "z")
    markGlass(c, 0, 10, 24, 28)
  })
}

// Style 3: brick (stretcher bond, offset joints), stone sill and lintel.
function brick(c, w, h, seed) {
  const rng = c.rng(seed)
  c.rect(0, 0, w, h, "m")
  for (let row = 0; row * 4 < h; row++) {
    const off = row % 2 === 0 ? 0 : 4
    for (let bx = -off; bx < w; bx += 8) {
      const tone = rng() < 0.18 ? "q" : rng() < 0.25 ? "R" : "r"
      c.rect(bx + 1, row * 4, 7, 3, tone)
      if (rng() < 0.3) c.hline(bx + 1, row * 4, 7, tone === "q" ? "r" : "R")   // lit top edge
    }
  }
}
for (const [name, curtains, seed] of [["fac_brick_a", null, 3], ["fac_brick_b", "v", 7]]) {
  sprite(name, { w: 52, h: 56 }, (c) => {
    brick(c, 52, 56, seed)
    windowAt(c, 12, 13, 28, 29, "f", "sash", curtains)
    sillAndLintel(c, 12, 13, 28, 29, "O")
    // A soldier-course arch over the lintel.
    for (let k = 0; k < 30; k += 2) c.vline(11 + k, 8, 2, k % 4 === 0 ? "R" : "r")
    streaks(c, 16, 48, 5, "q")
    slabLine(c, 52, "m", "q")
    markGlass(c, 12, 13, 28, 29)
  })
}

// Ground floor: a shop window with a stall riser, or a front door + window.
sprite("fac_ground_a", { w: 52, h: 56 }, (c) => {
  c.rect(0, 0, 52, 56, "n")
  c.rect(0, 46, 52, 10, "F")                              // stall riser
  c.hline(0, 46, 52, "z")
  windowAt(c, 3, 6, 46, 38, "F", "none", null)
  // Goods on display: shelves of colour.
  for (let s = 0; s < 3; s++) {
    c.hline(6, 18 + s * 9, 40, "z")
    for (let k = 0; k < 9; k++) c.rect(7 + k * 4, 14 + s * 9, 3, 4, ["c", "C", "v", "T", "5"][(k + s) % 5])
  }
  markGlass(c, 3, 6, 46, 38)
})
sprite("fac_ground_b", { w: 52, h: 56 }, (c) => {
  brick(c, 52, 56, 11)
  c.rect(6, 12, 15, 44, "e")
  c.rect(7, 13, 13, 43, "u")                              // the door
  c.rect(9, 16, 9, 10, "U"); c.rect(9, 30, 9, 12, "U")    // panels
  c.px(17, 36, "O")                                       // handle
  c.rect(7, 9, 13, 4, "g"); c.hline(7, 9, 13, "h")        // fanlight
  windowAt(c, 27, 13, 20, 26, "f", "sash", "C")
  sillAndLintel(c, 27, 13, 20, 26, "O")
  c.rect(4, 52, 19, 4, "o")                               // the step
  markGlass(c, 27, 13, 20, 26)
  markGlass(c, 7, 9, 13, 4)
})

// ---- surfaces (tiles, 16 px/m) --------------------------------------------

// Flat roofs: tar with gravel (a granular material: speckle is right here).
sprite("roof_tar", { w: 32, h: 32 }, rect(0, 0, 32, 32, "x"),
  noise(0, 0, 32, 32, "X", 0.25, 2), noise(0, 0, 32, 32, "j", 0.06, 5))

// Asphalt: dark, low-contrast grit (a granular material: sparse speckle).
sprite("asphalt", { w: 32, h: 32 }, rect(0, 0, 32, 32, "A"),
  noise(0, 0, 32, 32, "a", 0.16, 3), noise(0, 0, 32, 32, "i", 0.025, 9))

// Foliage: leaf clusters, lit tops, dark gaps between them (trees, hedges).
sprite("_leaf", ".tT\ntTT\nDt.")
sprite("_leaf2", "Tt\nDt")
sprite("leaves", { w: 32, h: 32 }, rect(0, 0, 32, 32, "D"), noise(0, 0, 32, 32, "d", 0.22, 5),
  scatter("_leaf*", 0, 0, 32, 32, 30, { rflip: "x", seed: 9 }))

// Pavement: 600 mm slabs (~10 px), joints, each slab its own tone, one crack.
sprite("pavement", { w: 32, h: 32 }, (c) => {
  const rng = c.rng(5)
  c.rect(0, 0, 32, 32, "p")
  for (let sy = 0; sy < 32; sy += 8)
    for (let sx = 0; sx < 32; sx += 8) {
      const tone = rng() < 0.3 ? "P" : rng() < 0.5 ? "l" : "P"
      c.rect(sx + 1, sy + 1, 7, 7, tone)
      c.hline(sx + 1, sy + 1, 7, tone === "l" ? "L" : "l")  // lit leading edge
    }
  c.line(17, 9, 21, 14, "p")                              // a crack from a corner
  c.px(22, 15, "p")
})

// Grass: tufts of blades, lighter tips, a few darker clumps.
sprite("_tuft", "..T\n.Tt\nTtD")
sprite("_tuft2", "T.T\ntDt")
sprite("grass", { w: 32, h: 32 }, rect(0, 0, 32, 32, "D"), noise(0, 0, 32, 32, "d", 0.12, 7),
  scatter("_tuft*", 0, 0, 32, 32, 26, { rflip: "x", seed: 4 }))

// ---- gore: blood splats (decals; alpha outside) ---------------------------

for (let i = 0; i < 4; i++) {
  sprite("blood_" + i, { w: 32, h: 32 }, (c) => {
    const rng = c.rng(17 + i * 13)
    const cx = 16, cy = 16
    // A pool: irregular overlapping blobs; lit along the top-left of each
    // edge (wet), darker along the bottom-right (it has depth), a glint.
    const blobs = []
    for (let b = 0; b < 7; b++) {
      const r = 2 + Math.floor(rng() * 5)
      const x = cx + Math.floor((rng() - 0.5) * 14), y = cy + Math.floor((rng() - 0.5) * 10)
      blobs.push([x, y, r])
      c.circ(x, y, r, "3")
    }
    // Body dark (blood on the ground is near-black red); edge shading from
    // the shape itself: a lit wet lip top-left, a deep edge bottom-right.
    const inside = (x, y) => c.is(x, y, "3")
    const shape = []
    for (let y = 0; y < 32; y++) for (let x = 0; x < 32; x++) if (inside(x, y)) shape.push([x, y])
    const isIn = new Set(shape.map(([x, y]) => x + y * 32))
    const at = (x, y) => isIn.has(x + y * 32)
    for (const [x, y] of shape) {
      let k = "2"
      if (!at(x + 1, y + 1) || !at(x, y + 1)) k = "1"
      else if (!at(x - 1, y - 1) || !at(x, y - 1)) k = "4"
      else if (!at(x - 2, y - 2) || !at(x - 1, y - 2)) k = "3"
      c.px(x, y, k)
    }
    const [bx, by, br] = blobs[0]
    // Spatter: droplets flung out, smaller further out, each with a tail.
    for (let d = 0; d < 12; d++) {
      const ang = rng() * Math.PI * 2, dist = 11 + rng() * 5
      const x = Math.round(cx + Math.cos(ang) * dist), y = Math.round(cy + Math.sin(ang) * dist * 0.8)
      c.px(x, y, "3")
      if (dist < 13) { c.px(x + 1, y, "2") }
      c.px(Math.round(x - Math.cos(ang) * 2), Math.round(y - Math.sin(ang) * 1.6), "2")
    }
    c.px(bx - 1, by - 2, "5"); c.px(bx, by - 2, "5"); c.px(bx - 1, by - 1, "4")   // wet glint
  })
}

sheet("facades", ["fac_*"], { pad: 0 })
sheet("blood", ["blood_*"], { pad: 0 })


// Sand: fine grain, a few shell flecks, wind ripples.
sprite("sand", { w: 32, h: 32 }, (c) => {
  c.rect(0, 0, 32, 32, "y")
  for (let r = 0; r < 4; r++)
    for (let x = 0; x < 32; x++) {
      const y = (r * 8 + Math.round(Math.sin((x + r * 5) / 5) * 1.5) + 32) % 32
      c.px(x, y, "b")
      c.px(x, (y + 31) % 32, "Y")
    }
})

// Sea: a deep base, lighter swell lines, sparse glints (the shader scrolls it).
sprite("sea", { w: 32, h: 32 }, (c) => {
  c.rect(0, 0, 32, 32, "S")
  for (let r = 0; r < 4; r++)
    for (let x = 0; x < 32; x++) {
      const y = (r * 8 + Math.round(Math.sin((x * 2 + r * 7) / 6) * 1.2) + 32) % 32
      c.px(x, y, "Q")
      if ((x + r * 3) % 9 === 0) c.px(x, (y + 31) % 32, "K")
    }
  c.px(5, 3, "E"); c.px(21, 13, "E"); c.px(12, 26, "E")
})


// ---- vehicles: multiplicative detail (grey: #808080 leaves the colour) ---
// Projected in the car's own space at 16 px/m (2 m a tile): the game
// multiplies the material's colour by 2x this, in pixel-art mode only.

// Paint: a door seam, a swage crease along the side, a handle. (Flake
// speckle read as mould spots at 16 px/m.)
sprite("car_paint", { w: 32, h: 32 }, (c) => {
  c.rect(0, 0, 32, 32, "8")
  c.vline(15, 0, 32, "0")                                 // door shut line
  c.vline(16, 0, 32, "9")                                 // its lit edge
  c.hline(0, 11, 32, "9")                                 // swage line catching the light
  c.hline(0, 12, 32, "7")
  c.rect(20, 17, 3, 1, "6")                               // a door handle
})

// Glass: dark with two clean diagonal glints.
sprite("car_glass", { w: 32, h: 32 }, (c) => {
  c.rect(0, 0, 32, 32, "7")
  for (let y = 0; y < 32; y++)
    for (let x = 0; x < 32; x++) {
      const d = (x + y) % 32
      if (d >= 6 && d < 9) c.px(x, y, "9")
      if (d === 12) c.px(x, y, "9")
    }
})

// Tyre: tread blocks.
sprite("car_tyre", { w: 32, h: 32 }, (c) => {
  c.rect(0, 0, 32, 32, "8")
  for (let y = 0; y < 32; y += 4)
    for (let x = (y / 4) % 2 * 2; x < 32; x += 4) c.rect(x, y, 2, 2, "6")
})

// Chrome and rims: bright with dark banding.
sprite("car_chrome", { w: 32, h: 32 }, (c) => {
  c.rect(0, 0, 32, 32, "9")
  for (let y = 0; y < 32; y += 6) c.hline(0, y, 32, "6")
  for (let y = 2; y < 32; y += 6) c.hline(0, y, 32, "8")
})


// ---- people: cloth detail (multiplicative, like the vehicles) -----------
// Folds and weave for clothes, tiled over the body's UVs in pixel mode.
sprite("cloth", { w: 32, h: 32 }, (c) => {
  c.rect(0, 0, 32, 32, "8")
  for (let y = 0; y < 32; y += 2)
    for (let x = (y / 2) % 2; x < 32; x += 2) c.px(x, y, "7")    // weave
  // Two soft folds: a lit ridge over a shadowed crease.
  for (const [x0, y0] of [[4, 3], [18, 17]]) {
    c.line(x0, y0, x0 + 8, y0 + 10, "9")
    c.line(x0 + 1, y0, x0 + 9, y0 + 10, "6")
  }
  c.hline(0, 30, 32, "7")                                  // a seam
})
