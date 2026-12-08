# Infringe (2D): agent notes

Infringe reborn as a **2D side-on pixel sandbox** (owner, 2026-12-03, after the 3D Godot build "wasn't enjoyable": "a true sandbox with an element of an engaging story that makes me feel something; ideally sellable"). Owner loved: gore, destruction, getting smashed into walls, quick-time events, slamming people. Core fantasy: **overwhelming power and the sandbox to use it.** Story canon carries over: `docs/STORY.md` (Jeimubians, the handler J-RV7XBH, Peyleofshire, rivals, souls); the British setting is optional now.
Stack: **Rust + macroquad 0.4** (window, GL, input, audio) + **rapier2d 0.36** (rigid pieces) + our own falling-sand grid and verlet people. Why: `docs/PLAN.md`. Primary target Windows PC; the owner plays a short session daily.
The old 3D project stays in `Daolyap/Infringe` (Godot); nothing is shared at runtime.

## Units
One cell = 4 cm (`CELLS_PER_M` 25). A person is ~46 cells tall. Gravity 245 cells/s^2. Fixed 60 Hz (`DT`). Grid y grows down. Rapier works in metres (y down too, gravity +9.81).

## Commands (verified here)
- Tests: `cargo test --release` (sim only, headless, seeded).
- Shots: `tools/shot <name> <ticks> [out.png] [scale]` → PNG straight from the pixel buffer (no GPU, no window, no HUD). Scenarios in `src/shots.rs`: street, wide (whole map 1:1), blast, punch, fly, slam, gore, collapse, fire, police/heli/army, p_* (powers), rival_* (rival_bulwark, rival_team), clash*, wall_slam, life (`CORRUPTION=` for any shot), a_<directive> (a directive under way), event_<mugging|brawl|shootout>. Shots hold the clock and turn events off; `HOUR=23 RAIN=0.8` for night and weather.
- Window captures (HUD, ship, debrief): `xvfb-run -a -s "-screen 0 1280x720x24" target/release/infringe --capture <scene|shot name> <frames> out.png` (scenes: ship, ship_tree, debrief; anything else is a shot scenario).
- Run the window: `cargo run --release` (here: `xvfb-run -a`; no sound device: the ALSA thread dies, sounds still load and play into nothing). `INFRINGE_MUTE=1` skips sound; captures never load it.
- Build: `tools/build` → `build/windows/Infringe.exe` (mingw cross-compile, stripped), `build/Infringe-windows.zip`, `build/linux/infringe`.
- CI: while the 2D game lives in `Daolyap/Infringe`, the root `.github/workflows/ci-2d.yml` runs it (tests + a shot on ubuntu, the Windows exe as the `Infringe2D-windows` artifact). `infringe2d/.github/workflows/ci.yml` is for its own repo later.

## Layout
- `src/sim/` (no rendering, no window): `material.rs` (Mat table: kind, density, colour, toughness, debris, flammable, absorbs, glow), `rng.rs` (seeded xorshift, `hash2`), `world.rs` (grid SoA, 64x64 chunks that sleep with a dirty rect each, powder/liquid/gas/fire rules, chemistry (water quenches to steam, toxin flashes), blood soaking in, free particles, `damage()`, `rain`), `worldgen.rs` (a street of cutaway buildings; back-wall layer `bg`; furniture `F_PROP`), `player.rs`, `people.rs` (verlet people, wounds, crippling, organs, fall damage), `bodies.rs` (rapier pieces), `game.rs` (ties them together; `Cue`s for sound and HUD).
- The ported 3D game: `police.rs`/`response.rs`/`wanted.rs`/`vehicles.rs` (alert, witnesses, dispatch, cars, helicopter, army), `handler.rs` + `data/handler.json`/`story.json` (the handler, beats), `profile.rs`, `powers.rs` (powers 2-0, time bend), `rival.rs`/`clash.rs` (rivals, QTEs, absorb), `skills.rs` (the tree, `Mods`), `assignment.rs` + `data/scenarios/*.json` (directives, ranks, souls), `sky.rs` (hour, rain, `set_hour`), `events.rs` (street events: people with a `foe`), `life.rs` (civilian activities `Act` and reactions by corruption stage).
- `src/render.rs`: `frame()` = world (sky by `Look`, skyline, bg, cells, particles) → people, vehicles, rival, player → `light()` (ambient by hour, lit storeys, a blurred light map from glowing cells/fire/cars/searchlight, rain streaks, wet tops) → tracers, powers, marks.
- `src/sfx.rs` (+ generated `sfx_files.rs`): embedded CC0 sounds by `Cue`, distance-scaled, min gaps; ambience loops (traffic, wind, synthesised rain, siren).
- `src/ui/`: `organ.rs` (the biological UI kit), `hud.rs` (visor HUD, clock), `ship.rs` (hub, terminal, tree), `debrief.rs`.
- `src/app.rs`: macroquad window (640x360 buffer scaled nearest), scenes Ship → Street → Debrief, input, camera, shake, pause menu. `src/shots.rs`: headless scenarios. `src/main.rs`: `--shot` or the window.

## Rules that bite
- Cells: `set()` gives a fresh random shade (100..156); patterns (mortar 8, slate rows, floorboard joints) use `set_shade`. Render maps shade-128 × vary/28.
- Every change to a cell must `wake()` its chunk (also marks the rigid-body terrain dirty); body stamping uses `wake_only` (no terrain rebuild).
- Particles landing on a crowded spot settle in the nearest free cell above (`settle`), or debris vanishes.
- Player collision: solids and powder block; at ram speed (or boosting in flight) powder doesn't (you plough rubble). Boosting into something in flight drives through it even from a standstill. Ram damage is applied over the whole body column (feet, middle, head).
- People walk in front of furniture (`F_PROP`) but ragdolls and debris hit it.
- People: 12 points, 11 bones (`BONES`); a severed bone gets its own copy of the joint (`ends[i].0` points past index 11) so pieces don't stretch. `People.log` is cleared by `Game` after reading (hits happen before `People::step`).
- Rigid pieces: `Bodies::check(rect)` after any blow that broke cells; the flood fill must flood whole islands (an early exit left half-marked cells and split standing buildings). Islands reaching `anchor_y` (street level) stand. Crash = velocity change > `CRASH_DV` (3 m/s): the piece returns to the grid where it hit, takes a blow (½v²·18) and is re-checked. Still pieces settle back into the grid. The back wall (`bg`) behind a piece is cleared to sky when it breaks loose.
- `cargo test` builds the test binary only: rebuild (`cargo build --release` / `tools/shot`) before taking shots.
- Blame: `people.blame` is true by default; anything not your doing (police rounds, events, traffic) sets it false around its `hit` and back. A knocked-down officer raises the alert only if `p.blamed`.
- Street events: anyone with `foe` is driven by `Game::feud`; `fighters()` skips them. Events end after 6 s with fewer than two standing (knocked-down people get up), at 45 s, or 1,800 cells behind you.
- The sky: `Game::set_hour` thins the pavement at night; the profile keeps `hour` across visits. Shots set `sky.hold`.
- Light: `light()` treats a pixel as sky only if the cell is air with an open back and the pixel is unchanged since `render()` (people over the sky still get lit). What glows (`props().glow`) keeps its own colour.
- Fall damage uses a swept ground check along the velocity (the collision step moves points back up before the check).
- Rivals: `self.rival` is always the one you're fighting (nearest living; `rival_focus` swaps it with `self.ally`, the second rival at five stars). `rival_step` ticks the ally by swapping it into `rival`; the ally never grabs and waits while the front one attacks. Bulwark soaks blows unless open (`Rival::soak`), needs `mash_needed()` presses. Kinds come from `pick_kind` (the moral one first, then whoever you've beaten least). Story beats can require `absorbed` kinds.
- Juice: `Game::impact(k)` sets `flash`/`zoom` (the window decays them); `finisher` slows the world (via `slow_k`) when the last officer/rival near you dies. Thrown bodies that hit a wall that holds call `World::crack` (dent, cracks, smear) and push `world.slams` → `Cue::Slam`.
- Civilian life: `Person.act` (Walk, Phone, Chat, Queue, Film, Cheer, Cower) with `act_t` and `look_x`; `People.film_k` (set by life.rs from the stage) decides who films an alarm instead of running. Event fighters and police are left alone. Single-target blows (events, thralls) set `people.only`.
- The sound picks page (artifact https://claude.ai/artifact/5wNEEaYaEExDN4LWxzaWzr) keeps the owner's marks in db collection `picks`, one doc per event `{keep, drop, note}`: read it with ArtifactData before changing `assets/sfx`.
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
