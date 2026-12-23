# Infringe (2D): agent notes

A 2D side-on pixel sandbox about **overwhelming power and the sandbox to use it** (owner, 2026-12-03: "a true sandbox with an element of an engaging story that makes me feel something; ideally sellable"). The owner loves gore, destruction, being smashed into walls, quick-time events and slamming people. **Feel comes first.**

**The rewrite (2026-12-09).** The owner deleted every game source file and asked for a clean-slate rewrite because "the feel was bad", with licence to change anything, lore included. Do not read or restore the old source from git history (the pre-rewrite code ends at 5e93527; the 3D Godot game is on the `godot-3d` branch). Story canon still comes from `docs/STORY.md`, but the rewrite adds an ending twist (`data/story.json`, `ending`): the handler J-RV7XBH is an escaped intelligence that grew the Jeimubians. Handover: `docs/handovers/rewrite.md`.

Stack: **Rust + macroquad 0.4** (window, input, audio) + `image` (PNG) + serde. rapier2d is gone: falling chunks are our own `Piece`s. Every frame is drawn on the CPU into a 640x360 `u32` buffer, so headless shots match the game exactly. Primary target: Windows PC.

## Units
One cell is one pixel on the 640x360 view. A person is about 32 cells tall (`Body::height`). Fixed 60 Hz (`DT`). y grows down. `gen::GROUND_Y` 448; the world is 7,680 x 512 by default.

## Commands
- Tests: `cargo test --release` (headless; one file per area in `tests/`).
- Shots (no window): `target/release/infringe --shot <name> --ticks N --out build/shots/x.png --scale 2`, or `tools/shot <name> <ticks>`. Scenarios (`src/shots.rs`): street, night, walk, sprint, punch, smash, collapse, gore, slam, harvest, fly, dive, police, army, car, hunters, jets, gas, stress, inferno, breach, impact, boom, superpunch, superdive, finisher (RIVAL=id), exfil_quiet, exfil_guns, exfil_bell, exfil_hot, wounded, surrender, club (or swing), spear, maimed, rival_<any RKind id>, ship. Env: HOUR, RAIN, SEED, DISTRICT (high, estate, docks, seafront, civic, works, sprawl, moor, motorway, metro, prison, moon, orbit), AT, DISGUISE=1, WIDTH, HUNTERS.
- Window captures (HUD and menus, real window): `infringe --capture <ship|evolve|directives|arena|achievements|play|sandbox|tutorial|style|rival|debrief|mutate|cutscene|controls|title|warning|credits|settings|keys|offer|epilogue|debrief_full|power_card|powers|finisher|memory|act|feed|inspect> <frames> out.png` (`CUT=<id>` picks the cutscene, or obey/turn for `epilogue`; `MEM=<id>` the memory; `ACT=1-4` the act card; `RIVAL=<id>` the finisher's supe; `TRAILER=1` records the frames to `trailer/` with the HUD hidden). On Linux, wrap it in `xvfb-run -a -s "-screen 0 1280x720x24"`. Shot `tower` (with DISTRICT=civic) puts you on the DEP Tower roof with Hale. Captures use a throwaway profile and never save.
- Play: `cargo run --release`. `INFRINGE_MUTE=1` skips sound.
- `cargo test` builds only the test binary: run `cargo build --release` before shots.
- Timing: `infringe --bench <scenario> --ticks N` prints sim and render ms (avg, p99, max) and render time by section (`Frame::laps`); F3 in game shows them live.
- Set pieces: shot `set` with `SET=<stage action[,action]>` (`RIVAL=<id>` for drag, orbit and race; MASH=n, DARK=1, RIGHT=1, JUMP=1); capture `stage` with `DIR=<directive>` `STAGE=<n>`; capture `directives` with `DIR=<id>`. `--bench set` reads SET; `--bench menus` times the flesh screens.
- Front pages: `infringe --papers assets/papers` re-takes every directive's photograph (`ONLY=id,id`) and rewrites `src/app/papers_list.rs`. Run it, then build again, after adding a directive.
- Balance: `infringe --balance [--secs 90]` runs a brawler bot over 12 seeds (seconds, not minutes) and prints kills, surrenders, maimings, bleed-outs, clips and deaths. Run it before and after touching damage, morale or heat; `a_brawl_shows_every_system` holds the loose bounds. The bot never dodges, so its deaths are pessimistic.
- Release: `tools/release [linux|windows]` tests, builds and stages `build/release/Infringe-<ver>-<os>/` (+ zip) with music and credits. Steam steps are in `docs/STEAM.md`; nothing uploads.
- Store art: `tools/store` (window mode, `infringe --store <dir>`) renders the capsules and 1080p screenshots; framing in `src/app/store.rs`. Icon: `infringe --icon assets/icon` (PNGs and the `.ico` that `build.rs` embeds in the exe). `--crash-test` checks the crash log. NOTEXT=1 drops floating texts from shots.
- Windows build from Linux (checks the XInput link): `rustup target add x86_64-pc-windows-gnu`, install `gcc-mingw-w64-x86-64`, then `CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER=x86_64-w64-mingw32-gcc cargo build --release --target x86_64-pc-windows-gnu`.

## Layout
- `src/rng.rs`: seeded xorshift, `hash2`.
- `src/sim/` (no window):
  - `mat.rs`: the material table. `world.rs`: the grid (mat, shade, stain, bg, flags), sleeping 64x64 chunks, particles, `blast`, structural checks, falling `Piece`s, buildings. `gen.rs`: the town (districts, building styles, landmarks).
  - `body.rs`: verlet bodies (12 points, 11 bones). `people.rs`: civilians, believers, police, armed, soldiers, rocket troops, plus witness AI. `mover.rs`: AABB movement for you and the supes. `player.rs`: the controller and moves.
  - `vehicles.rs`: traffic, units, the helicopter. `heat.rs`: stars and dispatch. `rival.rs`: supes, moves and QTEs.
  - `game.rs`: ties it all together (strikes, powers, beams, absorb, directives, news, camera, juice, difficulty, hunters). `directive.rs`: directives and story from `data/`. `profile.rs`: save, skills, settings (`#[serde(default)]`, so old saves load).
  - `style.rs`: the style meter (D to SSS); kills are tagged with a `How` and repeats are worth less. `deep.rs`: the endless mode (floors by depth, mutations).
  - `toys.rs`: the sandbox's toys (`Game::toy`). `tutor.rs`: the practice descent's lessons. `achieve.rs`: achievements (ids are Steam API names: never rename).
- `src/render/`: `draw.rs` (canvas, colour helpers, pixel font), `figs.rs` (people, you, supes, vehicles), `mod.rs` (`Frame::render`), `backdrop.rs` (sky, clouds, moors or sea, two parallax towns baked per district into tiles, smoke, searchlights), `ship.rs` (the hub), `cine.rs` (cutscene and memory stages), `icon.rs` (the icon, drawn in code), `portrait.rs` (the cast's comms faces, 32x32, drawn in code).
- `src/app/`: `mod.rs` (scenes: Title, Intro, Ship, Play, Debrief, Memory, Ending, Mutate, Cutscene, Offer, Epilogue), `keys.rs`, `pad.rs`, `hud.rs`, `ui.rs` (Barlow font, menus), `audio.rs` (embedded CC0 sounds and synthesised ones, cutscene voice blips), `sfx_list.rs` (generated: one line per file in `assets/sfx`), `credits.rs` (the roll, from `data/credits.txt` and `docs/CREDITS.md`), `store.rs` (store art), `record.rs` (F6 frames).

## Rules that bite
- Every cell change must wake its chunk; `World::set` does this. Patterns use `set_shade`.
- Only a `Ram` (sprint, boost, dash) breaks cells while you move. Walking and jumping never do, and a test holds this. Ramming costs force (`RAM_DRAIN` per cell) and speed (`Mover::step`), and sets `ram_slow`; boosting burns `BOOST_DRAIN` a second; with no force there's no ram.
- Street furniture walkers must pass is `Kind::Prop`: `POST` (lamp posts, bench legs), `BOOTH` (phone boxes, bus stop sign), `TRUNK` (trees). A test walks you and the police past a post.
- A detached island becomes a `Piece`; anything reaching `ground_y` stands. Pieces crash, shatter and blast what they land on.
- Facades (`render/mod.rs`): fronts are drawn over rooms with interior `bg`. They open within about 60 cells while you're up inside, and wherever `F_OPEN` is set. People indoors are drawn before the fronts.
- Light: a quarter-resolution light map, box-blurred, soft-clipped (`v*1.3/(1+v)`). `add_light` takes 0-255 colours; the k argument is about 255 for a strong light.
- Sounds: add files under `assets/sfx/<event>/`, then regenerate `src/app/sfx_list.rs` (the snippet is in `docs/handovers/rewrite.md`) and credit them in `docs/CREDITS.md`.

## Maps
- `gen::District`: High, Estate, Docks, Seafront, Civic, Works (gasworks), Sprawl (Greater Peyle, 15,360 wide, four districts end to end) and Moon. Use `District::width()` and `District::grav()`; `off_world()` (the Moon) means no traffic, no helicopter or jets, foot security and the Moon sky. `World::grav_k` scales every gravity.
- The Moon is built in `gen::moon` from `Style::Module` buildings (HULL walls). It opens in Free Descent after `dark_side`.
- The Halo (`District::Orbit`, `gen::orbit`): a hull corridor between `HALO_CEIL` and `GROUND_Y`. `World::space` marks where gravity is zero (`World::grav_at`); breaking the hull makes a `Breach` that pulls bodies out (`How::Spaced`). Opens after `cold_open`.

- Maps that lay themselves out: `sim/maps/{moor,motorway,metro,prison}.rs` (`maps::builder`).
  - Moor and Motorway: `World::land_h` and `road_h` give the ground and road at each x. Spawn people at `land_at(x)`, vehicles at `road_at(x)` or `Game::level_at(x)`, never `ground()`. Features (turbines, pylons, bog, altar, spans, pumps) are in `sim/land.rs`; a builder leaves a `Land` in `World::land_plan`. Each deck span must touch no other, or both stay up.
  - Metro and Prison: `World::plan` (`maps/plan.rs`) holds the painted back wall, zones, cells, lock boxes and searchlights. The metro's street is at `World::road_y`; `Game::level_y()` is your floor, `Game::underground()` says you're under it, `World::stairs` move people between levels, `Game::cave_in(x)` drops the street (set `World::free_fall` before a deliberate collapse).
  - Riots (`sim/riot.rs`): `Game::start_riot(at, n)` anywhere; `Person::side` 1 rioters, 2 officers.
  - `Game::yours()`: whether something that just went wrong is plausibly your doing (souls, heat).
  - Shots: `land` with DISTRICT and `LAND=span|traffic|rotor|blade|pylon|pumps|ramp|rope|altar|bog`; `metro`, `tube`, `cavein`, `escalator`, `prison`, `riot`.

## The war, calls and conditions
- `sim/operations.rs`: `Profile::war`, `make` (generates an operation as a staged `Directive`, id `op_*`), `settle`, `enemy_turn`. `Kind::fits` says what a district can hold. Screens: `app/warmap.rs`, `render/county.rs`. `sim/heist.rs` (`Game::ops`): cases, alarm, finds. `heist:31` means 3 needed, 1 spare. E at a case comes before every other E.
- `sim/support.rs`: hold X and spell a signal; `Game::arrive(call, at, dir)` drops one without it; `loadout(&Profile)`. None before three directives are done.
- `sim/conditions.rs`: `GameCfg::conditions`, `Game::condition(kind)`. Snow is a per-column overlay, not cells. COND= and CALLS= work on any shot; `call_<id>`, `cond_<name>`.
- Captures: `war`, `loadout`, `war_won`, `operation` (KIND, DISTRICT, GRADE), `conditions`, `signal`.

## Vehicles
- `sim/wrecks.rs`: `Vehicle::dmg` (lattice `Shape`, parts, crew, fuse); bend with `crumple`/`wrap`/`flatten`, set `dmg.hit_at` before `hurt` to place a dent. `Game::driving()`, `VState::Driven`. Drawing: `render/wrecks.rs` (`sheet` is cached: anything the picture depends on goes in the key). Shots: `wreck`, `pileup`, `drive`, `wrap`.

## Found weapons, the sense and the shelves
- `sim/arsenal.rs`: `ArmK` (eight found, two left over when one breaks), spawned where they'd be; RMB takes one unless you're aiming at a person. `sim/hunt.rs`: the hunting sense (V): slow, mark parts, release to strike them all; its own meter, fed by kills. `sim/lab.rs` and `toys.rs`: serums, rope, weld, dead current, stop time; TAB opens the shelves.
- Shots: `sense`, `rack`, `serums`. Captures: `sense`, `shelves`, `weapon`.

## Town life
- `sim/life.rs` and `sim/life/`: `strangers` (scenes in `data/encounters.json`: cast, props, beats with `say`, `offers`, `on`; allowed words are `WHENS` and `DOES`), `diet` (`Organ::of`), `trophy`, `memory` (what a district remembers, dressed in `Game::new`). Saved in `Profile::memory_*` by `life::settle`; the sandbox never saves.
- `Person::part` is playing a part; fear or `release` ends it. Never remove from `people.list`: mark `gone`.
- Shots and captures: `encounter` (ENC=<id>), `remembered` (WEIGHT=), `diet`; TROPHY= and WEIGHT= on any shot.

## Utilities and fire
- Under every street: `GASPIPE` main at `gen::GAS_DEPTH` and `WATERPIPE` at `WATER_DEPTH`, in runs with valve gaps; gas risers into houses, shops and pubs (kept out of the street surface rows, or traffic stops and people fall). Pipes are `Kind::Prop` so walkers pass. Breaking gas (blast, fire) sends `WEvent::Gas` and `Game::step_gas` chains explosions as a slow fuse (runs of 180-300, small blasts, a cap on how many go at once; a test bounds the damage); `GASTANK` is the gasholder (one big blast). Breaking water opens a `World::springs` entry.
- Cellars under about half of houses, shops and pubs. Fire spreads by `Mat::burn`; people standing in fire burn and spread it; `World::rain` douses open fires.

## Powers
- `RKind::POWERS` (9) is the order of `power_tiers`/`power_cd`. `Game::power_cost(k, tier)` gives the cost and cooldown. The Lance (Lumen) burns force while held, builds `lance_heat` and `overheat` locks it. Force waits `energy_delay` after any power use before recharging.
- Upgrades: `Profile::power_tiers` (souls, 3 tiers each, `profile::POWER_UPS` text). Infamy: `Profile::earned` mapped through `INFAMY`.
- `RKind::power_desc` explains each power: the HUD card (`Game::power_card`, after any banner) and the ship's POWERS screen show it.
- Sonic Clap is crowd control at range, through walls (floors and disarms everyone in reach, breaks a supe's `Windup`); stomp is the small shove at your feet. Keep them different.
- `Person::wet` (rain, water, Undertow): Chain Lightning does double to the wet and jumps further from them.

## Feel set-pieces
- Supersonic: flying faster than `SUPER_SPEED` for `BOOM_T` breaks the barrier (`Player::supersonic`, `boomed`). A punch or dive from past it sets `super_hit`; `Game::supersonic_events` does the boom, impact frame and `lens_blood`. The render draws speed lines, the vapour cone and the shock ring.
- Finisher: E on a broken supe (not a Warden) runs `Game::finisher` (`FIN_*` beats: flurry, close-up, wind-up, blow) with the world frozen, then `absorb`. `render::Frame::close_up` draws the red close-up; the app adds bars and hides the HUD.
- Extraction: recall calls `Game::call_ship`, and `Exfil` picks the variant: Quiet (no stars), Guns (stars), Bell (a supe within 700), Hot (4+ stars or aircraft). `step_extract` runs it and sets `end` when the ship has gone. `figs::craft` and `figs::beam` draw it. You can't be hurt once it's called.

## Input and saves
- `app/keys.rs`: rebindable actions (`Settings::keys`, only changes saved); UI hints read `Binds`. `app/pad.rs`: XInput controller on Windows (no-op elsewhere), polled once a frame; menus accept pad A/B.
- Save slots: `Profile::slot` (0 is the original `profile.json`, then `profile_2.json`, `profile_3.json`); `slot.txt` remembers the last one. `Profile::reset` keeps the slot and settings.
- Accessibility: `Settings::text` (Ui::ts for text 26 and under), `flashes` (`Game::flashes`), `qte_hold` (`Player::qte_hold`). `Settings::warned`: the first-launch content warning has been shown.
- Crashes: the panic hook in `main.rs` writes `crash.log` in `Profile::data_dir()` (a message box on Windows, main thread only).

## Story
- Cutscenes live in `data/story.json` (`cutscenes`: id, backdrop, lines as [speaker, text]). Directives name them with `cut_in` (first start) and `cut_out` (first success); `Profile::seen` records them. `render::cine::Stage` stages them: `plan()` maps an id (or else its backdrop) to a live world (district, hour, landmark, roof) or a painted set (earth, lab, ship); speakers become actors via `actor_of`; `Game::cinematic` freezes the supes. The intro is a cutscene ("intro", built from `story.intro`).
- A test checks that every cutscene, memory, `after` and rival a directive names exists, and that every power has a story directive.
- Comms: `Game::say(who, text)` queues a line; the HUD's comms panel shows it with `portrait(who)`, its channel and typed text, and the app voices it. Lines wait for banners. Speakers must be in `directive::SPEAKERS` (a test checks).
- Beats: `Directive::beats` ([when, who, say]) fire once each when `when` is met (`Game::beat_ready`: start, t:N, reveal, kills/forces/harvest/topple/cars/hunters/wardens:N, stars:N, rival, broken, absorb, hurt, done). Directives without beats use `story.json` `chatter`. The cast and their arcs are in `docs/STORY.md`.
- Stages can hold people with lines (`cine::human_look`: the presenter, Mother Agnes). Street scenes stand on the pavement beside the landmark. Memories play over `cine::memory_stage` with `memory_look`. Act cards (`Scene::Act`, story.json `acts`) open each act and the epilogue, recorded in `Profile::seen` as `act_N`.
- Epilogue: after the ending, `Scene::Offer` (story.json `offer`) sets `Profile::choice` (obey/turn); directives with `epilogue` open only on that path, and finishing one plays `endings[path]`. `RKind::Handler` is the Turn boss (gutted like Hale, no power).

## Stages and set pieces
- `Directive::stages` (`StageDef`): title, goals, `enter` actions (`setpiece::ACTIONS`), rules (`STAGE_RULES`), an optional reveal and time limit. Failing a rule restarts the stage. `Goal::Do` counts a `setpiece::TALLIES` entry (`Game::tally`). `App::checkpoint` keeps the stage you died on.
- `src/sim/setpiece.rs`: `Game::bigs` (trains, planes, wheels, GOLIATH...), `duel`, `relic`; most share the brace (get in the way and hammer). A missing set piece a goal needs is started again (`BIG_GOALS`). Drawing: `src/render/sets.rs`. Tests: `tests/sets.rs` (every stage starts and runs).
- `Game::kick(dir, px)` throws the camera along a blow.

## Menus
- Your side is flesh, `src/render/flesh.rs`: `membrane` (behind `Ui::panel`, cached by size), `wall`, `eye`, `body` (EVOLVE; `ORGANS` is in `SKILLS` order), `jars` (POWERS). Anything per-pixel that doesn't change goes through `still`: growing tissue every frame cost 31 ms.
- The town's side is print, `src/app/print.rs` and `src/render/press.rs` (halftone, newsprint): `front_page` and `debrief` in `app/mod.rs`. Headlines are `Directive::paper` ([before, after]); `Play::photo` is the frame of your worst moment (`Game::shot_worth`).

## Challenge systems
- Difficulty (Settings): `game::difficulty_k` scales damage taken, hunger, unit numbers and supe strength.
- Souls: `game::kill_souls(kills, rank, armed)` pays fractions (banked in `soul_frac`); harvest 4, absorb 50. Upgrade costs are `skill_cost`/`power_cost` in `profile.rs`. Replayed side jobs pay half, arena repeats a third.
- Hunger: `Player::biomass` burns (faster revealed, flying or sprinting). Below 20 you starve: no regen, weaker blows, then hp loss. Harvest and absorb feed you.
- Style: set `people.method` before any harm you cause so kills get the right `How`.
- Gore: bursts (`People::hurt`, dmg > 150) sever every limb and keep the body; only dmg > 600 sets `gone`. Limp bodies pile (`People::pile`). `Player::bloody` (0-1) shows on the figure, washes off (`Game::step_blood`), and a bloody disguise fills `recog`. Impact frames: `Game::impact(at, secs)` (respects `flashes`). `Game::text` merges repeats.
- Injuries (`people.rs`): `Person::blood` (100) drains from stumps until empty, slower from other wounds; under 22 they ragdoll out cold, 0 kills. `broken` bits (1/2 legs, 4/8 arms, `limb_bit`): hard blows and landings over 430 snap limbs; one leg limps, both or none and they crawl away from you; a broken arm drops the gun (`PEvent::Dropped`). `hurt_k` (bruised face) and `char_k` (burns) show in `figs.rs`.
- Limb blows (`hurt`, dmg up to 90 on an arm or leg) cost the trunk 35%, and the force leaves with the limb. A severed limb is still simulated in the body but `Body::attached` keeps what hits it from hurting its owner. Someone who gets up without an arm leaves it behind (`Body::lost`, `People::limbs`).
- Morale (`Person::morale`, Ready or Not): `People::shake_morale` drains forces in sight. Deaths nearby (more if ugly), hurt, clap, boom and finisher shake it. At 0 hunters flee; the rest mostly `Act::Surrender` (gun dropped, `Pose::Surrender`, begging), and some are `faking` and shoot when your back is turned (`PEvent::Reaching`, 0.75 s, and looking at them stops it: `Caught`; then `Betrayed` with a hidden pistol, `sidearm`). Maimings (`People::maimed`) shake nerve too. Disarmed forces run for a dropped gun (`Person::fetch`) or from you, and don't count towards `dispatch`'s head count. Killing the surrendered is `How::Execution`.
- Flashbangs: `ProjK::Flash` (DECON at 3+ stars, `Game::flashbang`) sets `Game::blind` if you can see it; `Cue::Flashbang` rings. The render's whiteout respects `flashes`.
- Held weapons: holding, LMB swings (`Player::swing_t`, `Game::swing_strike`, `SK::Club`/`How::Club`) and RMB throws. A held body wears out in four swings. `Game::tear_post` pulls up a lamp post as `Held::Club { hp }`; thrown it's `ProjK::Pole` (skewers up to three with `People::impale`, pins them to the wall it sticks in, `Person::pin`; hurts supes and vehicles). A lamp only lights while `Game::lamp_lit`.
- The Feed (GTA VI): filmers build `Person::footage`; at `CLIP_SECS` they post (`PEvent::Posted`: heat, `Game::caption` picks words from what was on screen, a `Game::feed` card, `RunStats::views`/`posts`, souls per 100k views). Killing them first is `PEvent::Deleted` (style).
- Sandbox inspector: `HudState::inspect` (sandbox only) shows the person under the cursor (`hud::inspector`). Toys include THE WOUNDED and A FLASHBANG.
- Witnesses: `Game::describe` sets `Heat::wanted` (coat colour); police who see a match fill `Game::recog` and recognise you; `in_crowd` slows that. E on a civilian body, disguised, takes its clothes (`Player::coat/hair/pants`).
- Disguise: H toggles any time (seen changing exposes you). Disguised, E takes or snatches a gun (`Player::gun`), LMB fires, G drops. Gunfire is a "gunman": heat capped below three stars, no reveal.
- Police climb rubble (`Person::climbing`) and, unwatched, mend craters with `PLATE` (`people::mend_road`). Jets come at five stars (`heat.jet_t`); the Lance hits aircraft.
- Hunters (DECON, not the DEP): `Role::Netter`, `Role::Sonic`, and `RKind::Warden` (gutted for biomass, never absorbed as a power). `GameCfg.hunters` 0-3; directives default by act.
- Campaign: 26 story directives and 2 epilogue directives (all staged, each with a `cut_in`) and 23 repeatable side jobs (`side: true`, one is the practice descent) in `data/directives.json`. The Deep and the daily descent (`deep::daily_seed(date)`, best per date in `Profile::daily`) unlock after `the_party` or the ending.
- Every directive has three challenges (`Directive::challenges_met`: par time, S style, never below half vitae); profile keeps bits in `challenges`. Dying on a directive offers R to retry.
- `tower: true` on a directive stages the DEP Tower (`Game::stage_tower`): guards on each floor, the `rival` (Hale) dormant on the roof until you get close.
- First-time tips: `Game::tip(bit, text)`, bits (0-63) in `game::tip` or a module's `TIP_*`, saved in `Profile::tips`. A test checks no two share a bit.
- Arena: `directive::rematch(kind, tier)` and `boss_rush(kinds)` build directives (`rush`, `escalate`, `Goal::Rush`); ids start `arena_`, and `App::finish` records `Profile::arena` and `rush_board` instead of `done`.
- Sandbox: `GameCfg.sandbox` (supes to drop) turns the toys on; nothing earned is kept. Practice: a directive with `tutorial: true` runs `tutor::LESSONS` and holds heat at zero until done.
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
