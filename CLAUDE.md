# Infringe (2D): agent notes

A 2D side-on pixel sandbox about **overwhelming power and the sandbox to use it** (owner, 2026-12-03: "a true sandbox with an element of an engaging story that makes me feel something; ideally sellable"). The owner loves gore, destruction, being smashed into walls, quick-time events and slamming people. **Feel comes first.**

**The rewrite (2026-12-09).** The owner deleted every game source file and asked for a clean-slate rewrite because "the feel was bad", with licence to change anything, lore included. Do not read or restore the old source from git history (the pre-rewrite code ends at 5e93527; the 3D Godot game is on the `godot-3d` branch). Story canon still comes from `docs/STORY.md`, but the rewrite adds an ending twist (`data/story.json`, `ending`): the handler J-RV7XBH is an escaped intelligence that grew the Jeimubians. Handover: `docs/handovers/rewrite.md`.

Stack: **Rust + macroquad 0.4** (window, input, audio) + `image` (PNG) + serde. rapier2d is gone: falling chunks are our own `Piece`s. Every frame is drawn on the CPU into a 640x360 `u32` buffer, so headless shots match the game exactly. Primary target: Windows PC.

## Units
One cell is one pixel on the 640x360 view. A person is about 32 cells tall (`Body::height`). Fixed 60 Hz (`DT`). y grows down. `gen::GROUND_Y` 448; the world is 7,680 x 512 by default.

## Commands
- Tests: `cargo test --release` (`tests/sim.rs`, headless).
- Shots (no window): `target/release/infringe --shot <name> --ticks N --out build/shots/x.png --scale 2`, or `tools/shot <name> <ticks>`. Scenarios (`src/shots.rs`): street, night, walk, sprint, punch, smash, collapse, gore, slam, harvest, fly, dive, police, army, car, hunters, rival_<paragon|bulwark|blitz|lumen|prime>, ship. Env: HOUR, RAIN, SEED, DISTRICT, AT, DISGUISE=1, WIDTH, HUNTERS.
- Window captures (HUD and menus, real window): `infringe --capture <ship|evolve|directives|play|style|rival|debrief|mutate> <frames> out.png`. Shot `tower` (with DISTRICT=civic) puts you on the DEP Tower roof with Hale. Captures use a throwaway profile and never save.
- Play: `cargo run --release`. `INFRINGE_MUTE=1` skips sound.
- `cargo test` builds only the test binary: run `cargo build --release` before shots.

## Layout
- `src/rng.rs`: seeded xorshift, `hash2`.
- `src/sim/` (no window):
  - `mat.rs`: the material table. `world.rs`: the grid (mat, shade, stain, bg, flags), sleeping 64x64 chunks, particles, `blast`, structural checks, falling `Piece`s, buildings. `gen.rs`: the town (districts, building styles, landmarks).
  - `body.rs`: verlet bodies (12 points, 11 bones). `people.rs`: civilians, believers, police, armed, soldiers, rocket troops, plus witness AI. `mover.rs`: AABB movement for you and the supes. `player.rs`: the controller and moves.
  - `vehicles.rs`: traffic, units, the helicopter. `heat.rs`: stars and dispatch. `rival.rs`: supes, moves and QTEs.
  - `game.rs`: ties it all together (strikes, powers, beams, absorb, directives, news, camera, juice, difficulty, hunters). `directive.rs`: directives and story from `data/`. `profile.rs`: save, skills, settings (`#[serde(default)]`, so old saves load).
  - `style.rs`: the style meter (D to SSS); kills are tagged with a `How` and repeats are worth less. `deep.rs`: the endless mode (floors by depth, mutations).
- `src/render/`: `draw.rs` (canvas, colour helpers, pixel font), `figs.rs` (people, you, supes, vehicles), `mod.rs` (`Frame::render`), `ship.rs` (the hub).
- `src/app/`: `mod.rs` (scenes: Title, Intro, Ship, Play, Debrief, Memory, Ending, Mutate), `hud.rs`, `ui.rs` (Barlow font, menus), `audio.rs` (embedded CC0 sounds and synthesised ones), `sfx_list.rs` (generated: one line per file in `assets/sfx`).

## Rules that bite
- Every cell change must wake its chunk; `World::set` does this. Patterns use `set_shade`.
- Only a `Ram` (sprint, boost, dash) breaks cells while you move. Walking and jumping never do, and a test holds this.
- A detached island becomes a `Piece`; anything reaching `ground_y` stands. Pieces crash, shatter and blast what they land on.
- Facades (`render/mod.rs`): fronts are drawn over rooms with interior `bg`. They open within about 60 cells while you're up inside, and wherever `F_OPEN` is set. People indoors are drawn before the fronts.
- Light: a quarter-resolution light map, box-blurred, soft-clipped (`v*1.3/(1+v)`). `add_light` takes 0-255 colours; the k argument is about 255 for a strong light.
- Sounds: add files under `assets/sfx/<event>/`, then regenerate `src/app/sfx_list.rs` (the snippet is in `docs/handovers/rewrite.md`) and credit them in `docs/CREDITS.md`.

## Challenge systems
- Difficulty (Settings): `game::difficulty_k` scales damage taken, hunger, unit numbers and supe strength.
- Hunger: `Player::biomass` burns (faster revealed, flying or sprinting). Below 20 you starve: no regen, weaker blows, then hp loss. Harvest and absorb feed you.
- Style: set `people.method` before any harm you cause so kills get the right `How`.
- Hunters (DECON, not the DEP): `Role::Netter`, `Role::Sonic`, and `RKind::Warden` (gutted for biomass, never absorbed as a power). `GameCfg.hunters` 0-3; directives default by act.
- Campaign: 21 story directives and 8 repeatable side jobs (`side: true`) in `data/directives.json`. The Deep unlocks after `the_party` or the ending.
- Every directive has three challenges (`Directive::challenges_met`: par time, S style, never below half vitae); profile keeps bits in `challenges`. Dying on a directive offers R to retry.
- `tower: true` on a directive stages the DEP Tower (`Game::stage_tower`): guards on each floor, the `rival` (Hale) dormant on the roof until you get close.
- First-time tips: `Game::tip(bit, text)`, bits in `game::tip`, saved in `Profile::tips`.
- The Deep's rule-changers (`deep::RULES`) set `game::Rules`; one is always offered while any are left.
- Music is never synthesised: CC0 OGG/WAV files in `assets/music/<ship|explore|chase|boss>/`, crossfaded by intensity (`Audio::music`). `app/music.rs` streams them on its own WASAPI thread: macroquad decodes a whole file on the main thread (a 0.4 s freeze), and rodio/cpal/tinyaudio won't link beside macroquad (`links = "alsa"`).

## Content rules (from the owner)
- No child characters. No sexual content. No real brands or real people. No animal cruelty.
- Gore is detailed and physical; blood pools and stains stay.
- Free/CC0 assets only, each with a line in `docs/CREDITS.md`. Never paid packs.

## Workflow
1. Rules and physics changes get a test first; `cargo test --release` passes.
2. Look at a shot or capture after any visual change.
3. Feel and performance need the owner's PC: write `docs/handovers/<topic>.md`.
4. Commit with the session trailer. Ask before anything outward-facing (releases, store pages).
