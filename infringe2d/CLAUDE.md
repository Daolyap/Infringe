# Infringe (2D): agent notes

Infringe reborn as a **2D side-on pixel sandbox** (owner, 2026-12-03, after the 3D Godot build "wasn't enjoyable": "a true sandbox with an element of an engaging story that makes me feel something; ideally sellable"). Owner loved: gore, destruction, getting smashed into walls, quick-time events, slamming people. Core fantasy: **overwhelming power and the sandbox to use it.** Story canon carries over: `docs/STORY.md` (Jeimubians, the handler J-RV7XBH, Peyleofshire, rivals, souls); the British setting is optional now.
Stack: **Rust + macroquad 0.4** (window, GL, input, audio) + **rapier2d 0.36** (rigid pieces) + our own falling-sand grid and verlet people. Why: `docs/PLAN.md`. Primary target Windows PC; the owner plays a short session daily.
The old 3D project stays in `Daolyap/Infringe` (Godot); nothing is shared at runtime.

## Units
One cell = 4 cm (`CELLS_PER_M` 25). A person is ~46 cells tall. Gravity 245 cells/s^2. Fixed 60 Hz (`DT`). Grid y grows down. Rapier works in metres (y down too, gravity +9.81).

## Commands (verified here)
- Tests: `cargo test --release` (sim only, headless, seeded).
- Shots: `tools/shot <name> <ticks> [out.png] [scale]` → PNG straight from the pixel buffer (no GPU, no window). Scenarios in `src/shots.rs`: street, wide (whole map 1:1), blast, punch, fly, slam, gore, collapse, fire.
- Run the window: `cargo run --release` (here: `xvfb-run -a`, no sound device: the audio thread panics harmlessly).
- Build: `tools/build` → `build/windows/Infringe.exe` (mingw cross-compile, stripped), `build/Infringe-windows.zip`, `build/linux/infringe`.
- CI (`.github/workflows/ci.yml`): tests + a shot on ubuntu, Windows exe as the `Infringe-windows` artifact.

## Layout
- `src/sim/` (no rendering, no window): `material.rs` (Mat table: kind, density, colour, toughness, debris, flammable, absorbs), `rng.rs` (seeded xorshift, `hash2`), `world.rs` (grid SoA, 64x64 chunks that sleep, powder/liquid/gas/fire rules, blood soaking into absorbent solids, free particles that settle back, `damage()`), `worldgen.rs` (a street of cutaway buildings: terrace, office, pub, tenement, shop; wallpaper/back-wall layer `bg`; furniture flagged `F_PROP`), `player.rs`, `people.rs`, `bodies.rs`, `game.rs` (ties them together).
- `src/render.rs`: world → RGBA buffer (sky, parallax skyline, bg layer, cells with shade/stain/lit edges, particles), `draw_people`, `draw_player`.
- `src/app.rs`: macroquad window (640x360 buffer scaled nearest), input, camera, shake. `src/shots.rs`: headless scenarios. `src/main.rs`: `--shot` or the window.

## Rules that bite
- Cells: `set()` gives a fresh random shade (100..156); patterns (mortar 8, slate rows, floorboard joints) use `set_shade`. Render maps shade-128 × vary/28.
- Every change to a cell must `wake()` its chunk (also marks the rigid-body terrain dirty); body stamping uses `wake_only` (no terrain rebuild).
- Particles landing on a crowded spot settle in the nearest free cell above (`settle`), or debris vanishes.
- Player collision: solids and powder block; at ram speed (or boosting in flight) powder doesn't (you plough rubble). Boosting into something in flight drives through it even from a standstill. Ram damage is applied over the whole body column (feet, middle, head).
- People walk in front of furniture (`F_PROP`) but ragdolls and debris hit it.
- People: 12 points, 11 bones (`BONES`); a severed bone gets its own copy of the joint (`ends[i].0` points past index 11) so pieces don't stretch. `People.log` is cleared by `Game` after reading (hits happen before `People::step`).
- Rigid pieces: `Bodies::check(rect)` after any blow that broke cells; the flood fill must flood whole islands (an early exit left half-marked cells and split standing buildings). Islands reaching `anchor_y` (street level) stand. Crash = velocity change > `CRASH_DV` (3 m/s): the piece returns to the grid where it hit, takes a blow (½v²·18) and is re-checked. Still pieces settle back into the grid. The back wall (`bg`) behind a piece is cleared to sky when it breaks loose.
- `cargo test` builds the test binary only: rebuild (`cargo build --release` / `tools/shot`) before taking shots.
- Steel toughness is 170 (it was 400: office window frames stopped every ram).

## Content rules (from the owner, unchanged)
- No child characters. No sexual content. No real brands or real people. No animal cruelty.
- Gore is detailed and physical; blood has body (pools, stains that stay, spray with a size gradient).
- Free/CC0 assets only, each with a line in `docs/CREDITS.md`. Never paid packs.

## Workflow
1. Rules and physics changes get a test first; `cargo test --release` passes.
2. Look at a shot (`tools/shot`) after any visual change.
3. Feel and performance need the owner's PC: write `docs/handovers/<topic>.md` (what to pull and run, what to look at, what to send back).
4. Commit with the session trailer; ask before anything outward-facing (releases, store pages).
