# Infringe: agent notes

Infringe (codename) is a Godot 4.7.2-stable game (typed GDScript, Jolt physics, Forward+). Primary target: Windows PC.
Units: metres, kilograms, seconds (a person ~75 kg, a car ~1,400 kg, gravity 9.81). Simulation ticks at a fixed 60 Hz.
Design: `docs/GAME_BRIEF.md` (the contract). Decisions, architecture, milestones: `docs/PLAN.md`.
Workflow: the game-forge skill in `skills/game-forge`. Current phase: **3 (Build)**. Plan approved. M0 done (owner played it). M1 done: on the owner's 3070 every bench scene stays above 220 fps; "all" (3,600 bodies spawned in one frame) dips to 24 fps briefly (report file still to come). **Now M2 (body tech) + early strength power:** body stack ported; gore pass done in the owner's order (bursts, more blood, guts/chunks, screen blood); super strength (punch/haymaker/grab/throw/slam) brought forward from M4 so the owner can test gore by hand; old corpses bake. Latest handover: `docs/handovers/m2-gore-and-strength.md`. A1–A3 and B (M3 first city) are built (owner check-in `docs/handovers/m3-city.md` still unanswered). **Ship hub + assignments built (D25-D28): the game starts aboard the mothership.** Then (overnight, owner asleep, "add tasks and keep going"): day/night, cruisers and the army, breakable props, power 3 (the ship's beam), crowd reactions, story beats. Latest handover: `docs/handovers/ship-and-world.md` (no test requested). **M4 first loop built overnight** (corruption/heat/desensitisation cues, police + player health, Rampage/Takedown scenarios with ranks): then telekinesis, Esc pause menu, sound (Second-Hand's picks) and fair blame: all in one handover, waiting on the owner (`docs/handovers/m4-first-loop.md`).

## Sister projects (same owner, reuse freely)
- **Second-Hand** (`Daolyap/Second-Hand`): Godot 4.7.2 + Jolt first-person gore sandbox. Source of the body/ragdoll/dismemberment code, `body_damage`, the blood system, gibs, hitstop, the Blender MPFB2 body pipeline (`make_body.py`, `cut_body.py`), Mixamo retargeting and the whole `tools/` chain. Its CLAUDE.md "Rules that bite" apply here too; read it when porting.
- **Nightshade** (`isaluki/nightshade`): Godot 4.7 3D horror. Reference only for ideas (generated occluders, perf benchmarking, sound occlusion, look-as-data grading). **Don't copy its code or UI** (the owner's wish, out of respect): write our own.

## Owner's PC and handovers (standing, whole project)
The owner will run sessions on their own PC: Ryzen 5 5600X, RTX 3070, 32 GB RAM, Windows.
This container has no GPU: lavapipe gives draw counts, not timings. Whenever something needs real hardware (GPU/frame timings, feel, Windows-build checks, audio), write a **handover** in `docs/handovers/<topic>.md` covering:
- what to pull and run, with exact commands;
- what to look at;
- what to send back.

Then tell the owner. Don't guess at performance from cloud numbers.

## Commands (all verified working here)
- Blender 4.5 + MPFB2 + CC0 MakeHuman assets for the body pipeline: `tools/install_blender`; run scripts with `tools/blender <script.py> -- --variant=<name>` (previews in `build/pipeline/`).
- Install the pinned engine (SHA512-checked) and export templates: `tools/install_godot` (`--no-templates` for test-only machines). Pinned version: `tools/_env.sh` only.
- Run: `tools/run`
- Tests (headless, fixed 60 fps, deterministic seed; filter with `TEST=a,b`): `tools/test`
- Smoke (drives the real game under `xvfb-run -a`, exercises every debug menu row): `tools/smoke`
- Screenshot a scenario: `tools/shot <scenario> <seconds> out.png [WxH]` (scenarios in `tests/shots.gd`: range, towers, tower_top, leap, perf, bench_*, gore, gore_multi, burst, wall_burst, rampage, face_burst, guts, baked, conscience (CORRUPTION=-100..100), city_police, city_takedown (SEED=n)). `WARP=<s>` simulates first with drawing off; `INF_FAST_RENDER=1` drops SSAO.
- Record: `tools/record <scenario> <seconds> out.mp4 [fps] [WxH]` → also `out.sheet.png` (contact sheet)
- Build: `tools/build [windows|linux]` → `build/windows/Infringe.exe`, `build/linux/Infringe.x86_64`, zips in `build/`; boots the Linux build as a check. Exports carry the `dev_menu` feature, so the debug menu ships in milestone builds.
- CI (`.github/workflows/ci.yml`): test + smoke on every PR and on pushes to main, then a Windows build uploaded as the `Infringe-windows` artifact.
- Physics bench: `tools/bench [seconds]` (report to `user://infringe_bench.txt`; counts only here). On the owner's PC: `Infringe.console.exe -- bench` writes `infringe_bench.txt` next to the exe. Shots: `tools/shot bench_<heap|cars|collapse|debris|all|pileup|massacre> ...` (`LOD=off`, `CLOSE=x,z,yaw` to stand near).
- In game: F1 debug menu, F2 tuning panel, F3 perf overlay, Z slow motion, Esc frees the mouse.

## Layout
- `scripts/sim/`: rules only (RefCounted, no nodes): `tuning.gd`, `game_rng.gd`.
- `scripts/core/`: `input_setup.gd` (default bindings in code), `hitstop.gd` (the one owner of `Engine.time_scale`), `real_clock.gd`, `fx_rng.gd`.
- `scripts/core/physics_lod.gd` (`PhysicsLod`: active → frozen → baked, budgets in `data/tuning.json` "lod") and `mesh_batcher.gd` (MultiMesh batches for baked things).
- `scripts/bench/`: M1 bench: `bench.gd` (scenes, debug rows, `-- bench` command line), `bench_ragdoll.gd` (11-segment capsule test body; not content), `bench_building.gd` (chunked building with support graph, shattering and progressive collapse).
- `scripts/body/` (from Second-Hand): `ragdoll.gd` (severable 15-segment body: kinematic on animation while healthy, physical when hit or dead; its own settle/freeze), `segment_body.gd`, `anim_rig.gd`, `body_poser.gd`, `posed_body.gd`, `body_rig.gd`. Rules: `scripts/sim/body_plan.gd`, `body_damage.gd` (energy-based break/sever per segment mass), `ballistics.gd`, `game_settings.gd` (gore level).
- `scripts/fx/`: `blood_mist.gd` (pooled GPU blood mist for bursts), `blood_system.gd` + `blood_canvas.gd` (+ `blood_grid.gd`), `gibs.gd`, `body_look.gd` (gore materials), `shader_warmup.gd`, `sfx.gd` (pooled sound player, see M4 loop). Shaders: `wound_layers`, `stump_cap`, `flesh_shell`, `bone`, `blood_surface`, `gib_flesh`.
- `scripts/world/gore_pad.gd`: 30 m blood-keeping slab with two blood-keeping walls (debug rows: spawn a person / a crowd of 12, clear, tear a limb off, burst the nearest).
- `scripts/powers/strength.gd` (`Strength`, child of the Reaper; reads `reaper.intent`): punch/haymaker, grab/throw, slam and landing shockwaves. Numbers in `data/tuning.json` "strength".
- `scripts/body/corpse_keeper.gd`: bakes old frozen corpses into one static mesh (CPU-skinned pose, one surface per material) + one static body; shadow and count budgets.
- Per-person look: `Ragdoll.look_seed` → `BodyLook.variation` tints clothes, shoes, skin and hair (every piece of a person shares it). A stopgap against clone crowds until real civilian variants exist.
- `scripts/fx/viscera.gd` (guts ropes), `scripts/fx/screen_blood.gd` + `shaders/screen_blood.gdshader` (blood on the view).
- `scripts/city/` (M3): `city.gd` (`City`: streams `CityGen` blocks around the camera, one build per frame, unloads far ones, keeps ~24 civilians on nearby pavements; skips the range area `RESERVED`; `START`), `city_chunk.gd` (ground + raised pavement, buildings, lamp MultiMesh, frozen parked cars), `city_building.gd` (intact proxy: box collider + shared-material box + occluder; `damage()` swaps in a `ChunkedBuilding`), `chunked_building.gd` (extends BenchBuilding: columns/slabs/facade panels built a few storeys per frame), `rubble.gd`. Rules: `scripts/sim/city_gen.gd`. Shaders `facade.gdshader` (world-space storeys/windows, instance tint), `street.gdshader`.
- `scripts/npc/`: `civilian.gd` (`Civilian`: drives a Ragdoll via `home` + AnimRig clips, role "civilian"; calm → panic/flee; AI LOD by distance) and `crowd.gd` (`Crowd`: hears deaths, cuts, bursts and punches and alarms civilians in range with a distance delay; "crowd" tuning).
- M4 loop: `scripts/sim/morality.gd` (corruption −100..+100, redemption cost, `innocent_feel`), `heat.gd` (0–5 stars, cools after a quiet spell), `scenario_state.gd` (+ `data/scenarios/*.json`: rampage, takedown). `scripts/game/conscience.gd` (`Conscience`: binds deaths by role, desecration and building damage to the rules; emits `acted`, `innocent_died`), `scripts/game/scenario.gd` (`Scenario`: runs one, F1 > Scenario; best scores in `user://infringe_profile.json`). `scripts/fx/desensitisation.gd` + `shaders/grade.gdshader` (morality grade, drain/warm cues, master-bus low-pass, tremor), `scripts/fx/tracers.gd` (one MultiMesh), `scripts/ui/hud.gd` (health, heat stars, corruption mark, objective line, marker, toasts). `scripts/npc/police.gd` (`Police` extends Civilian: pistol clip set, hitscan bursts; `passive` = gang waiting for contact), `scripts/npc/dispatch.gd` (officers per heat star). Reaper: `health`, `take_damage`, `down`, `revive`, `power` ("strength"/"telekinesis", keys 1/2). `scripts/powers/telekinesis.gd` (lift cluster, fling, squeeze = pull apart then burst, push; "tk" tuning). `scripts/ui/pause_menu.gd` (Esc: scenarios with seeds, best scores, abandon, controls, quit). `scripts/game/profile.gd` (versioned profile: corruption + best scores). `scripts/city/traffic.gd` (`Traffic`, child of City: kinematic cars in right-hand lanes, turn at junctions, brake for what's ahead, run people down (not blamed on you), wreck into rigid bodies once unfrozen; "traffic" tuning; `CityChunk.make_car`). Police `unit` "swat" (rifles, from `police.swat_from_stars`). Civilians cower (crouch set) and the hurt limp (injured set). `scripts/fx/sfx.gd` is now a real pooled player (`data/sfx.json`, `assets/sfx/<event>/` candidates from Second-Hand, F2 Sounds rows to pick).
- `assets/bodies/<variant>/` (generated; regenerate, never hand-edit), `assets/anim/mpfb_clips.glb` (Mixamo-derived: private repo only).
- `scripts/player/reaper.gd`: first-person controller (intent-driven: `intent_source` for scripts and tests).
- `scripts/world/test_range.gd`: M0 grey-box range (towers of known height, ramps, steps, walls with occluders, viewpoints).
- `scripts/dev/`: `debug_menu.gd` (autoload `Debug`) + `debug_hook.gd`, `perf_overlay.gd` (F3, `counts()`, `measure()`).
- `scripts/ui/tuning_panel.gd` (F2). `scripts/main.gd` + `scenes/main.tscn`: the root.
- `shaders/grid.gdshader`: grey-box metre grid (placeholder only).
- `data/tuning.json`: every feel number. `tests/`: `run.gd`, `test_case.gd`, `sim/`, `game/`, `smoke.gd`, `shot.gd`, `shots.gd`.
- `docs/`: brief, plan, credits, `handovers/`. `skills/`: the game-forge skill (ignored by Godot).

## Efficiency rules (owner requirement, from day one)
- Physics LOD: animated → active → settling → frozen → baked. Only what is being touched simulates. Every system (active ragdolls, corpses, debris, decals, blood drops) has a budget in `data/tuning.json` and evicts oldest/farthest first.
- Occlusion culling with generated occluders; visibility ranges, LOD/HLOD/impostors; MultiMesh for repeated things; GPU particles; cached shadows with budgets.
- Pools for everything spawned in play; shader warm-up for first-drawn materials.
- Crowd/AI LOD by distance; time-sliced streaming and generation (no frame over budget).
- Measure before and after any optimisation; real timings come from a handover.

## Conventions
- Simulation code (`scripts/sim/`) never touches nodes, rendering or audio, so tests run it headless.
- Gameplay randomness uses `GameRng` (seeded per scenario/chunk); cosmetic effects use `FxRng`.
- Create or free physics bodies only after the step (deferred), never in callbacks.
- Destroying or removing anything must wake (`PhysicsLod.wake_sphere`) what rests on or against it, or frozen things hang in mid-air.
- PhysicsLod evicts over-budget items only once they have simulated a while (`lod.evict_min_active_s`): "slow" is not "resting": they must also have been nearly still for `lod.evict_min_still_s`. Moving items over budget stay active.
- Tunable numbers live in `data/tuning.json` (the tuning panel reads them live).
- **Debug menu (F1, autoload `Debug`, `scripts/dev/debug_menu.gd`, our own):** add rows through `DebugHook.button/toggle/pick` from the owning script. **Keep it lean:** only rows actively needed for testing (spawn/trigger something, a bench, a switch you must flip to compare). Feel numbers go in the tuning panel, counts in the perf overlay. Don't add rows "just in case".
- Every asset added gets a line in `docs/CREDITS.md` (source, author, licence). Free/CC0 only unless the owner says otherwise.
- The repo is private: Mixamo-derived clips may live in it only while it stays private.
- Track work in GitHub issues (daolyap/infringe), one label per milestone.

## Animations
Reuse Second-Hand's 99 retargeted Mixamo clips (`assets/anim/mpfb_clips.glb` on Second-Hand `main`, on the same MPFB rig) when bodies arrive in M2; the owner does not want to download them again. Clips still needed, to ask the owner for when M2 needs them (not before): cower, panicked flee, filming with a phone, hands up, cheering, falling/flailing.

## Content rules
- No child characters anywhere. No sexual violence. No real brands or real people.
- Gore is detailed and physical: never primitives as people, blobs for blood, or flat red smears.

## Rules that bite
- The game starts in the city (`City.START`, blocks built at boot); the range is F1 > World > Teleport. `tools/test`, `tools/shot` and `tools/record` set `INF_RANGE=1` (start in the range) except for shot scenarios named `city*`; `tools/smoke` runs in the city.
- A hidden OccluderInstance3D still occludes: when a CityBuilding swaps to its chunked version, the proxy's children are freed, or every chunk (inside the occluder box) is culled and the building "vanishes".
- Progressive collapse: a slab that shatters on landing also crushes the columns/panels of the storey above it (`BenchBuilding._physics_process`), otherwise the stack just settles one storey down.
- City blood is decals (`BloodSystem._decal`): capped (`gore.max_decals`), recycled oldest-first, nearby hits grow an existing decal into a pool; decal textures are the canvas splats with alpha boosted (single splats were invisible on dark asphalt). Corpse pools on city floors grow a decal.
- Debrief pauses the tree only without `INF_FIXED_FPS` (scripted runs keep going). Delays that outlive a node use a member countdown, not `get_tree().create_timer` with a lambda (fires after the node is freed in tests).
- A Ragdoll's look is `look_seed` (int, `Ragdoll.spawn` setup "look_seed"); setup "look" is a look_override Dictionary.
- Typed lambdas in `Array.filter` error on freed objects ("Cannot convert argument 1 from Object to Object"): loop and `is_instance_valid` instead.
- Body textures must import VRAM-compressed with mipmaps (`compress/mode=2` in each `assets/bodies/*/*.webp.import`; normal maps `compress/normal_map=2` + `process/size_limit=1024`: with normal_map=1 they stayed uncompressed at 22 MB each): the pipeline's extracted textures default to lossless (uncompressed), which took 8 civilians to 1.7 GB VRAM (788 MB compressed). After generating a body, fix its `.import` files and reimport.
- Civilian bodies: `Ragdoll.CIVILIANS` / `random_civilian()`; generate with `tools/blender pipeline/blender/make_body.py -- --variant=civ_x` then `cut_body.py` (civ_* keep real clothing colours). All weigh 75 kg (plan mass) for now. Keep every variant clearly adult (one read too young and was regenerated older).
- Massacre physics (cloud, `PERF_MASSACRE=1 TEST=massacre_breakdown tools/test`): 47 → 24.5 ms avg, 102 → 44 ms worst after: bleeders capped (`gore.max_bleeders`) and distance-scaled (`BloodSystem._distance_k`: far gore emits fewer drops, bleeds briefly, corpses don't seep), shorter/damped guts with a rope cap, gib bodies pooled (spawning nodes per gib was the spike) and fewer per burst, ragdoll settle checks every 3rd tick. The rest is the ragdolls themselves.
- Corpses near you must stay real (the owner mutilates the dead): CorpseKeeper bakes only corpses beyond `lod.corpse_bake_m` (30 m), restores baked ones within `lod.corpse_restore_m` (18 m) via `Ragdoll.capture()` / `Ragdoll.restore()` (pose, missing parts, wounds, look; no blood or hit pause because systems register after rebuilding), and bakes the farthest only past a hard cap (≥ 40).
- A corpse freezes only when every separate piece (trunk and each torn-off part) is touching something and nothing moves faster than 1 m/s: "at most one moving segment" let a flying torn-off arm freeze in mid-air.
- Gibs rest only after touching something and being still ~0.35 s (a gib at the top of its arc is slow too: the old 'slow after 4 s' rule and freezing the oldest at the cap left gibs hanging in the sky). Resting gibs become MeshBatcher instances (no nodes); over the live cap the oldest is removed unless it has landed.
- "Clear" (Bench.clear, gore pad) clears every gore system: ragdolls, corpses, gibs, guts, blood in flight and bleeders, screen blood. Blood on surfaces stays. New gore systems need a `clear()` and a place in that list.
- A living person grabbed or thrown must be knocked out (`Ragdoll.knock_out`): the standing pose otherwise fights the hold (stiff floating pose) and drags a thrown body back to `home`.
- Bodies thrown by the Reaper (and slam-thrown) get `Ragdoll.boost_impacts` for a couple of seconds: the impact energy counts the whole body, not one segment's mass. Ordinary falls aren't boosted.
- Blood drops are packed arrays; each drop raycasts every 3rd tick over all travel since its last check; drawn via one MultiMesh buffer upload. 2,000 drops ≈ 2.6 ms/tick on the cloud CPU.
- Real bodies are ~40 skinned MeshInstances each (segment skin/cap/stub/shell/garment). An intact body now draws as ONE merged skinned mesh (`Ragdoll._merge_intact`, 8 surfaces, built once per variant, LODs via ImporterMesh.generate_lods) and splits back on the first wound/cut/burst (`unmerge`). 80 people: 651 draws / 2,588 shadow draws merged vs 2,810 / 11,228 split. Anything that changes a body's look must call `unmerge()` first. Merged meshes built from surface arrays lose the imported LODs unless regenerated (×6.5 triangles).
- `MeshInstance3D.bake_mesh_from_current_skeleton_pose` fails headless (no registered skin): use `CorpseKeeper.skin_pose` (CPU skinning, tangents included).
- Shot timelines get `t = -1` while `WARP` runs and usually return early: scripted actions don't happen during a warp.
- Reaper intents now include `primary`/`secondary`; scripted intents must set them (or leave them out = false).
- Ragdoll registration groups: blood_system, gibs, hitstop, viscera, corpse_keeper. Systems added after a body spawns don't hear from it.
- Body hits: `Ragdoll.take_hit(seg, joules, hits_bone, point, dir, momentum)`. One hit ≥ `BodyDamage.burst_threshold` (3 kJ × √kg: head ~6.7 kJ, chest ~13 kJ) bursts the segment (`Ragdoll.burst`: children fly off as pieces, neighbours show torn stumps, blood/mist/gibs listen to the signal). A sever piece must only take segments still attached at the cut (else a stretched duplicate limb). Second-Hand's guns put ~100s of J into a limb; superpowers are kJ (4 kJ severs a forearm, 5–6 kJ a head). Sever thresholds scale with sqrt(segment mass).
- BloodCanvas is a SubViewport per flat surface at up to 128 px/m: fine for rooms and the gore pad, impossible for the endless city. City blood needs decals or a moving canvas window (M3).
- Jolt never sleeps a jointed ragdoll whose limbs jitter: without PhysicsLod every corpse simulates forever (M1 bench: 2,200 bodies still active after settling, 22 ms vs 1.8 ms physics).
- Jolt doesn't fill Godot's `PHYSICS_3D_ACTIVE_OBJECTS` monitor (reads 0): count with `PhysicsLod.active_bodies()`.
- Godot's Forward+ already instances identical meshes (200 capsule ragdolls = ~10 draw calls), so baking mostly saves nodes and physics, not draws.
- A building column carries tens of tonnes: you can't push it out, friction pins it. Destruction removes pieces (`shatter`), it doesn't shove them.
<!-- Add a line the moment you hit a pitfall. Future sessions read this first. -->
- Screenshots need `xvfb-run -a` and Mesa lavapipe (`apt-get install -y mesa-vulkan-drivers`); without it Godot falls back to OpenGL. A 720p frame takes ~0.7 s here.
- No audio device here: pass `--audio-driver Dummy`.
- The `Debug` autoload IS loaded under `--script` runs (tests, smoke, shots): look it up at `/root/Debug` rather than adding a second one.
- Release exports drop the debug menu unless the preset has the `dev_menu` custom feature (both presets do).
- `InputSetup.ensure()` must run before anything reads actions; `Main._ready` and the Reaper tests call it.
- Spawning the player exactly on a 10 m grid line shows a thick dark stripe in perspective; the spawn is offset to x 2.5.

- Roles: `Ragdoll.spawn(parent, variant, xf, {"role": ..., "look": ...})` sets meta "role" (civilian, police, guilty) and `look_override` BEFORE build, so registered systems see them; capture/restore keep both. Untagged bodies (bench) never count for morality or heat.
- Morality numbers follow PLAN D18: +100 is Destroyer. `innocent_feel` is judged before the kill is added.
- Police shots raycast mask 1 only (world + the Reaper's capsule): bodies don't block or take police rounds.
- Spawns (city people, police, gang) check `Civilian.spot_is_clear` (sphere at chest height vs world+bodies) and street level (< 0.5 m): bodies spawned inside a car or a person explode into the scenery.
- Blame: Conscience counts a death only if `Conscience.blame(r)` was called on it within `conscience.blame_s` or it died inside a `violence(at, radius, s)` zone. Every Reaper verb must blame what it touches or leave a zone; tests that kill with `take_hit` directly must call `Conscience.blame` first.
- Strength and Telekinesis both read the mouse; each acts only while `reaper.power` names it.
- `Profile.enabled = false` in tests/run, shot and smoke: tools never write the real profile.
- `Sfx.at` plays for real now (group "sfx") and still records `Sfx.recent`; new events need a `data/sfx.json` entry and a folder (or `dir`), plus a credits line.
- Traffic cars are kinematic: they push nothing and healthy people are kinematic too, so `Traffic._run_down` applies the hit itself. Anything that sets a traffic car's `freeze = false` wrecks it for good.
- Building collapse is chaotic run to run (more bodies in the world change Jolt's ordering): judge "it came down" by the pile (90th percentile height), not the one piece lodged highest.
- Owner test run (M4 test page, 2026-11-29): 160 fps in the city, 40 after killing, 30 in a police fight, a stutter on first kills; fell off the map leaping far. Fixed: RESERVED now equals the range ground (it left a 150 m void ring), the block under you builds at once, a fall rescue in Main; ShaderWarmup was never called (now at boot, covering the grade, guts, mist, tracers and static gore meshes); settled corpses draw as one static mesh (`Ragdoll.make_still`, materials grouped by look with all wounds in model space: 40 surfaces -> ~11; 16 dead: 893 -> 428 draws, 3,341 -> 1,463 shadow draws) and wake back to real pieces on any touch.
- Wound shader (`wound_layers`) works in model (skeleton) space: any static copy of a body must sit at the skeleton's transform and get wounds in that space (`Ragdoll.wound_arrays`).
- `ShaderMaterial.get_shader_parameter` returns null for a uniform never set: identify materials by `shader`, not by reading a parameter.
- City blood decals carry colour, gloss (ORM) and relief (normal) from the splat thickness (`BloodSystem._ensure_decal_textures`); modulate stays white.
- Sounds: `pipeline/audio/` (prepare.py from Second-Hand + "loop" beds; sources.json = 19 CC0 OpenGameArt packs; candidates.json). Fetch the packs into a scratch dir (untrusted), unpack, then `python3 -I pipeline/audio/prepare.py <dir>`. Voices (`scripts/fx/voices.gd`, group "voices": pain/death by body gender, heavy impacts), panic screams from Civilian, `scripts/fx/ambience.gd` (traffic/wind/panic beds, siren toward the police by heat). "pool" events play a random candidate each time unless the player picked one in F2. Freesound's API is not reachable from the cloud container (no key passes the proxy).
- ffmpeg: `asplit` into `amix` came out empty here; feed the same file twice as two inputs. `atrim=a:b` positional args are not start:end; name them.
- Looping players still playing at exit leak their playback ("resources still in use"): stop them in `_exit_tree`.
- Buildings (owner: "just squares", collapse "looks like Turbo Dismount"): `scripts/city/building_trim.gd` (cornice, parapet, ledges, shop sign/awnings, rooftop plant as boxes; solid ones collide on the CityBuilding) merged into ONE vertex-coloured mesh per block (`CityChunk.rebuild_trim`, redone when a building breaks or leaves); facade shader `style` instance uniform (punched, tall, ribbon, brick) with recess/frame/sill shading; `Rubble` lumps (jittered subdivided boxes, convex colliders, half wearing the facade); facade panels crumble on release (`destruction.panel_crumble`); `scripts/fx/dust.gd` (pooled one-shot GPU clouds; an emitter is reused only after `dust_reuse_ms` unless the plume is big).
- GPU particles: scaling the emitter node scales spread and particles; changing a ParticleProcessMaterial's scale per plume did nothing visible. Throttles that sit next to particles must use `RealClock.ms()` (frames under the tools), not `Time.get_ticks_msec()`: the tools run ~0.3 s of wall time per frame and the dust pool kept wiping its own clouds.
- ShaderWarmup must not fire real effects (a real mist puff showed as red clouds at boot): it shows tiny private copies of emitters.
- Flight (M5 brought forward, in `reaper.gd`): double-tap jump toggles (`flight.double_tap_s`); `_fly` replaces walking (thrust + quadratic drag, carving turns, gravity trade at speed, S brakes, banking; owner wanted weight, not "Minecraft creative"); `_ram` at > `flight.ram_min` knocks people flying (capped hit, no burst: owner), hits cars and buildings once per 0.5 s each; Ctrl while boosting dives into the slam; touching down lands. Letting go eases vertical speed hard (no drift). Owner: no third-person toggle for now (asked, round 2).
- CPU profiling: `Prof` (scripts/core/prof.gd; off by default) wraps the per-frame callbacks of ragdoll, civilian, police, blood, gibs, lod, corpse_keeper, traffic, city, conscience; `PERF_CITY=1 TEST=perf_city tools/test` prints ms/frame per system. Total physics/process times on this cloud CPU swing by 10x (medians of 15 vs 100 ms in back-to-back runs): attribute with Prof, never with totals.
- Animation LOD (`Ragdoll.lod_every`, `lod.anim_near_m`/`anim_mid_m`): healthy bodies far or out of view pose/drive/animate every 2-8 ticks; their skeletons redraw only when posed. Halved ragdoll+civilian script time (2.4+2.3 -> 1.1+1.1 ms with 24 walking).
- Rubble: box colliders on lumpy meshes, at most `destruction.rubble_max` per piece (1 far away), spawned `rubble_per_frame` at a time from a queue; debris/chunk active budgets 120/160 (owner: debris lag).
- Districts and greenery: `CityGen.chunk` has `kind` (downtown, residential, industrial, park, plaza; own random streams "kind:"/"deco:" so building layouts didn't change), `trees` and `props`; `scripts/city/street_props.gd` builds them per block as ONE vertex-coloured mesh (+ water surface) and ONE static body. Parks use a grass shader on the lot slab. Residential favours brick (`style` in the building spec).
- Owner directive (round 2, repeated at bedtime): keep building out the world and core systems; add tasks and keep going; do NOT pause or ask the owner to test until they say so. Third-person: not now.
- Events: `scripts/game/event_director.gd` (`EventDirector`: mugging, shootout, police_raid, crash every 45-90 s, 50-120 m away, one at a time, not during scenarios; "events" tuning; F1 > Events > Start now). NPCs fight NPCs through `Police.foe`/`foes`/`hostile_to_player` (rounds then hit any body in the line: `police.round_j`); hitting one with a power `provoke()`s it onto you. Stopping a mugging is a `Conscience.saved`.
- A `for side: Array[Police] in _sides` loop over an untyped Array of typed arrays silently miscounted (the shootout "ended" at 1.5 s): iterate untyped and cast.
- **Ship and assignments (PLAN D25–D28, owner: "an alien ship where we're given our assignment"; Destroy All Humans):** the game wakes aboard `Mothership` (`scripts/ship/mothership.gd`, at `ORIGIN` y 3000: plated hull shader, window onto a `planet` shader world, `space_sky`, holo-table, the Eye (pulses with `Handler.level()`), beam pad, specimen tanks with floating real bodies from the profile's "specimens"). `Voyage` (`scripts/game/voyage.gd`) runs board/descend (beam + fade, city `streaming`/visible off aboard, environment swap via groups "world_env"/"sun", Reaper `restrained` aboard, `input_locked` in menus), essence and augments in the profile, and the debrief after an assignment. `ShipTerminal` (E at the table: assignments by `order`, seed, augments), `Debrief`, `Beam` (`scripts/fx/beam.gd`). Assignments are `data/scenarios/*.json` with kinds score/targets/quota/specimen, `briefing`/`debrief` lines, `essence`, `sanctioned`. `Augments` (`scripts/sim/augments.gd`) scale tuning from remembered bases. Start: `INF_START` ship|city|range (tools: `city*` shots city, `ship*`/`debrief` aboard, else range; tests range). Pause menu: Recall to the ship. Interact is E (`interact`).
- Day and night: `scripts/world/daylight.gd` (`Daylight`: hour at `day.hours_per_min`, from `day.start_hour`; sun/moon on the group "sun", procedural sky, fog, ambient; the `night` shader global in project.godot [shader_globals] drives lit facade windows and `lamp_glow` lamp heads/light pools; a few real OmniLights hop to the nearest lamps at night; `Daylight.people_k()` thins the crowd). F1 > World > Time of day; `HOUR=23 tools/shot city ...`.
- Police cruisers: `Traffic.spawn_cruiser(goal, arrive)` (a Car with `goal`: faster, turns toward you at junctions, parks `police.cruiser_stop_m` short, `on_arrive` -> `Dispatch._unload` puts two officers out). `police.cruiser_share` of dispatches come by car; the light bar (`lightbar.gdshader`) and a flashing OmniLight; Ambience's siren prefers the nearest "siren_car".
- Breakable props: StreetProps colliders carry meta "item" (`t<i>` tree, `p<i>` prop); `PropBody.smash(at, radius, push, max)` marks `spec["broken"]`, spawns `StreetProps.debris` rigid bodies (trees topple; PhysicsLod "debris") and `CityChunk.rebuild_props()` (deferred). Punch (`strength.prop_break_j`), slam shockwave, flight ram break them; grab `rip()`s one out to hold and throw. Colliders are built relative to `StreetProps._off`.
- Power 3, the ship's beam: `scripts/powers/abduct_beam.gd` (`AbductBeam`, `reaper.power == "beam"`, key 3): hold LMB, a `Beam` follows the aim; `_gather` takes ragdolls/loose bodies in the column (not building structure), `_lift` carries them up with a swirl, at `beam.harvest_h` they're taken (`Conscience.abducted` -> act "abduct" for the living, essence via `Voyage.save_soon`), `_rip_props` tears furniture out; release drops everything with boosted impacts. Charge drains/refills (crosshair ring). "beam" tuning.
- Story beats: `data/story.json` (id, `when` {harvested, spared, specimens, stage}, lines, unlock). `Handler.next_beat()`/`tell()` (remembered in profile story.beats); the Voyage tells one on boarding instead of the greeting. Assignments with `locked_until` show "[sealed]" in the terminal until that beat is told. F1 > Story > Tell the next beat. The arc: first harvest, the tanks dream, who you were (a dying patient the harvesters took), defiance threatened, the broadcasts, there were others (Destroyer), their saviour, the tally (they come themselves).
- Army at the top alert: `Police` unit "army" (`Police.ARMY` olive, `heavy()` covers swat+army; per-unit numbers `police.<unit>_<name>` falling back to `swat_`). `Dispatch._officer` picks police/swat/army by stars (`swat_from_stars`, `army_from_stars`); at `army_from_stars` cruisers become `Traffic.make_truck()` trucks (meta "truck", amber beacon) unloading four soldiers. Descents face along the street (no wall in your face).
- Synthesised alien-tech sounds: `scripts/fx/synth.gd` (`Synth.hum()` bridge, `beam()` the beam's loop (louder/higher with load), `sweep()` the transport), rendered once into seamless 16-bit loops (whole cycles in the loop length; noise from a seeded local RNG). ~0.3 s to build all, at boot.
- Police helicopter: `scripts/npc/helicopter.gd` (`Helicopter`, a frozen kinematic RigidBody; Dispatch `_heli` from `heli.from_stars`, one at a time; orbits, searchlight (+ a short additive cone: a long one is a tunnel from inside), marksman hitscan; anything unfreezing it shoots it down -> falls spinning -> on contact `_crash` (dust, crew spawned and killed with blame); leaves when calm). `Synth.rotor()` loop. "heli" tuning.
- Voice: the owner records the handler. `tools/voice_script` writes `docs/voice/handler_script.md` (every line, its file id `<key>-<md5:6>`, direction per tone); takes go in `assets/voice/handler/<id>.ogg|wav` and play on the "Handler" bus (chorus + small room) instead of only the subtitle. Editing a line's text changes its id; re-run the script (a test checks it's current).
- Story: `scripts/game/handler.gd` (`Handler`: first-launch intro, lines from `data/handler.json` by trigger and tone (corrupt/neutral/cold/hostile from corruption), no repeat of the last 12, `handler` tuning gaps/cooldowns; harvest tally in the profile "story"); `Hud.subtitle` types it on. Any key skips the intro. Text only (voice later). Tools never see the intro (Profile disabled; `INF_NO_INTRO=1` for a real build).
- `Crowd.alarm` reaches the "police" group too (it tells them where you are; gangs wake on it).

## User preferences
- Pillars: replayability, physics, performance, gore, engagement, detail.
- Feel: gruesome and satisfying, weighty impacts, snappy movement (never floaty), a dense reactive world, persistent consequences, moral weight that shifts with corruption (desensitisation).
- Controls: jump fires on press, never on release (the owner noticed a delay when the hop waited for release). Leap is charged by holding crouch on the ground, then jump; slam is a crouch *press* in the air.
- Super strength verbs were brought forward from M4 (overnight, owner asleep and asked for as much progress as possible) so gore can be tested by hand.
- Gore (owner, after the first M2 build: "a great start to dismemberment, but not gore in general"): wants much more. Priority order: (1) bodies burst on huge hits, (2) far more blood, (3) wound detail, (4) first-person splatter. Style: **grounded and brutal** (The Boys, Dead Island 2), not cartoonish.
- Pet peeves: repetitive NPCs (clone crowds, recycled barks); mid-sounding audio. Offer sound candidates on review pages.
- Agent-driven project: never estimate in human time (weeks/months), but don't rush.
- Feedback: a Windows build at each milestone with concrete "what to try" notes, plus a live tuning panel.
- Autonomous within a milestone; check in at milestones and on taste decisions.
- **Ask the owner about a third-person toggle when flight works (M5).**
- Ask before anything outward-facing (releases, store pages, posting).
- Don't watch the repo or PRs (no PR subscriptions, no check-in tasks).

## Workflow
1. Rules and physics changes get a test first; tests must pass.
2. The smoke test must pass.
3. Check visuals with a screenshot and look at the PNG.
4. Feel and performance need the owner's PC: write a handover and say exactly what to try.
