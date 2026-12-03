# Infringe: Plan

Source: `docs/GAME_BRIEF.md` (read it first). This file records what was
decided, how the game is built and in what order. Update it when a decision
changes; never silently diverge from it.

## Summary

Infringe (codename) is a first-person superpower sandbox for Windows PC. You
are a Reaper, sent to Earth by alien harvesters to cull a world of supes. The
absorber device on your arm takes their powers. What you do with them is up to
you: protect Earth and betray your makers, or finish the harvest.

There is no morality menu. Corruption rises and falls with your actions and
changes everything:
- your power tree;
- how the world treats you;
- how killing feels: you become desensitised, your arms mutate, and civilians
  start to look and sound less human.

Levels are seeded scenarios in an endless procedural city; sandbox mode has
every power and a spawner. The pillars are physics, gore, performance,
replayability, engagement and detail, at 60 fps on an RTX 3060/3070-class PC.

The first playable version (M4) contains:
- a streamed, seeded city of about 1 km²;
- civilians and police;
- ragdolls with full dismemberment and persistent blood;
- breakable walls;
- super strength/leap and telekinesis;
- a stub of the corruption meter.

Riskiest assumptions (each gets its own milestone before the slice):
1. **Physics and gore at crowd scale fit 60 fps** on the owner's RTX 3070.
   Retired by M1 (stress test and physics LOD).
2. **Realistic skinned bodies can be dismembered at every major joint** with
   good stumps and wounds, at crowd counts. Retired by M2 (port and extend
   Second-Hand's body pipeline).
3. **An endless seeded city streams without hitches and looks dense and
   varied** (no clone crowds). Retired by M3.

Fallback if 1 or 2 fail outright: a high-resolution voxel art style (well
above Noita / Teardown resolution), decided with the owner, not alone.

## Decision log

| # | Decision | Choice | Why | Brief ref |
|---|---|---|---|---|
| D1 | Engine | **Godot 4.7.2-stable**, Forward+ | Owner's engine on Nightshade and Second-Hand. Verified here: installs (SHA512-checked), runs headless, renders screenshots under xvfb + lavapipe. Exports Windows from Linux. Lets us port Second-Hand's gore code and tooling directly. | 3.1, 3.3 |
| D2 | Language | Typed GDScript. C++ GDExtension only for hot paths that profiling proves need it (candidates: city generation, crowd LOD, physics-LOD bookkeeping). | Fast iteration, same as the sister projects. Escape hatch for CPU-bound systems. | 3.3, 3.5 |
| D3 | Rendering | 3D first person; 1080p reference. Quality presets Low/Medium/High/Ultra. Scaling: FSR 2 / TAA. Vulkan Forward+. | Mid-GPU 60 fps target, grounded PBR look. | 3.4, 3.5, 8.1 |
| D4 | Physics | **Jolt** (Godot built-in); metres, kg, s; gravity 9.81; fixed 60 Hz simulation. Superhuman forces are just large real numbers (a punch in kJ, a car is 1,400 kg). | Jolt is the fastest and most stable option in Godot; Second-Hand already tuned it for ragdolls. | 5.3 |
| D5 | Physics LOD (efficiency rule) | Every body is in one of five states: **animated** (kinematic, no simulation) → **active** (simulated) → **settling** → **frozen** → **baked**. Baked corpses and debris become static meshes or MultiMesh, with no collision beyond a cheap proxy. Per-system budgets with oldest/farthest-first eviction. | Only what you're touching moves. This is how the target fits 60 fps. | 3.5, risk test 1 |
| D6 | Rendering efficiency (efficiency rule) | Generated occluders (OccluderInstance3D, generated from geometry; own implementation). Visibility ranges and LODs (auto mesh LOD plus authored HLOD/impostors for far blocks). MultiMesh for props, debris, crowds-at-distance and blood drops. GPU particles. Shadow budgets with cached shadows (light distance/cascade limits). Shader warm-up. Object pools (no spawn-time allocation). Time-sliced streaming. | Owner requires industry-standard efficiency from day one. | 3.5 |
| D7 | AI efficiency | Crowd LOD: full AI within ~40 m; reduced tick rate to ~120 m; beyond that, vertex-animated or impostor crowds with no AI. Navigation from a baked navmesh per city chunk. | A dense, reactive world without CPU collapse. | 5.4 |
| D8 | Input | Godot InputMap, remappable, saved to user settings. KB+M primary, gamepad optional. Layout in D17. | Brief 3.2, 10.3. | 3.2 |
| D9 | Audio | Godot audio buses (Master/SFX/Voice/Music/Ambience); positional AudioStreamPlayer3D with occlusion by walls (own implementation); voice pooling and priority. | "No mid audio" is a pet peeve, so the audio needs a real mixer and pooling. | 9.x |
| D10 | UI | Godot Control nodes; one UI kit; our own lean debug menu (F1), perf overlay (F3) and tuning panel (F2) reading `data/tuning.json` live. | The owner tunes feel themselves; debug rows only where testing needs them. | 10.x, 15.3 |
| D11 | Save format | Versioned JSON in `user://`: profile (unlocks, corruption, absorbed powers, stats), settings separately. Autosave at scenario end and on quit. Migration function per version bump. | Brief 12.1 DECIDE; simple and diffable. | 12.1 |
| D12 | Art pipeline | Bodies: Blender 4.5 + MPFB2, scripted, cut at the joints (port Second-Hand `make_body.py` / `cut_body.py`). Crowd variety from body/face/clothing/hair variants. Animation: Mixamo clips the owner downloads, retargeted by script. Environment: Poly Haven / ambientCG (CC0), plus a scripted modular building kit in Blender. Credits written automatically. No primitives standing in for people. | Same free-asset pipeline the owner already uses; avoids clone crowds and programmer art. | 8.2, 15.2 |
| D13 | Audio pipeline | Freesound (proxy-authenticated here) + OpenGameArt CC0, processed by a script. Review pages with play buttons for every important sound; the owner picks. | "Mid audio" pet peeve. | 9.2, 9.4 |
| D14 | Tooling | Port Second-Hand's `tools/` (`install_godot`, `run`, `test`, `smoke`, `shot`, `record`, `build`) and test harness. CI on GitHub Actions runs test + smoke. | Proven, verified here today. | 3.6 |
| D15 | Build delivery | `tools/build windows` → zip; CI uploads it as a workflow artifact on milestone PRs. GitHub release only when the owner says so. | Owner plays on Windows. Outward-facing releases need the owner's OK. | 3.6 |
| D16 | Tracking | GitHub issues in daolyap/infringe, one label per milestone. | Owner can't use Pipeline here; issues already exist, a custom tracker would be extra work. | 16.1 |
| D17 | Controls (DECIDE; revised after M0 play) | WASD move; Space jump (instant on press, 0.1 s buffer and coyote time); hold Ctrl on the ground to charge a super leap, Space launches it; Ctrl pressed in the air slams; Shift sprint; LMB primary power, RMB secondary; Q/E absorb device / power-wheel; 1–5 power sets; F grab/throw; Tab spawn menu (sandbox); F1 debug menu; F2 tuning panel; F3 perf overlay; Z slow-mo (sandbox). Gamepad mirrors it. | Standard FPS layout plus a power wheel. | 5.2 |
| D18 | Numbers (DECIDE) | Corruption −100 (Saviour) to +100 (Destroyer), starting at 0. Heat 0–5. XP per act. Chaos score per scenario. All in `data/tuning.json`. Redemption cost grows with \|corruption\| (brief 7.2). | Simple, tunable, testable. | 5.6 |
| D19 | Palette and grade (DECIDE) | Neutral grounded daylight. A morality grade (look defined as data): Saviour warmer and cleaner; Destroyer dirtier and sick-tinted, then desaturated, smoky and bleak as the world ends. The desensitisation grade is a separate layer. Animation: Second-Hand's 99 retargeted Mixamo clips (same MPFB rig) reused; extra clips requested from the owner when needed; procedural IK for powers. | Tone shifts with morality. | 8.3, 7.3 |
| D20 | Music (DECIDE) | Dynamic layers: intensity follows heat; mood/key follows corruption; silence after atrocities on the low-corruption path. CC0 / owner-picked stems. | Consequence and tone. | 9.1 |
| D21 | Screens/HUD/languages (defaults) | Title, scenario select, sandbox, settings, pause, skill tree. HUD: health, power energy, power wheel, heat stars, a subtle corruption indicator. English only, strings in one table. | Game-forge defaults. | 10.x |
| D22 | Price (DECIDE) | Deferred until release; no ads, no loot boxes. | Brief 13.1. | 13.1 |
| D23 | Camera | First person. **Prompt the owner to decide on a 3P toggle once flight works (M5).** Camera code goes through a `CameraRig` interface so 3P can be added. | Brief 3.4, 16.2. | 3.4 |
| D25 | Structure (owner, round 2) | **Destroy All Humans-shaped, more violent.** The game starts aboard the harvesters' ship: the handler gives assignments at a holo-table; you descend to the city for a mission or free roam, and return for a debrief and rewards. Missions frame a detailed sandbox (events, crowds, police, destruction) rather than replace it. | Owner: "Think more Destroy All Humans... bound by missions... does the sandbox element with the detail and fun very well." | 2, 5 |
| D26 | Alien presentation (owner) | No GTA conventions: the wanted stars become the Reaper device's **Alert** gauge (human mobilisation, 5 levels); UI reads as the harvesters' tech. | Owner: "play into the alien technology". | 10 |
| D27 | Voice (owner) | The owner will voice-act. Every handler line has an ID; `docs/voice/handler_script.md` is the recording script; recordings dropped in `assets/voice/handler/<id>.ogg` play in place of (with) the subtitle. | Owner offered. | 9 |
| D28 | Owner directive | Build out the world and core systems without pausing for tests until the owner says so; tune powers later. Third-person: not now. | Round 2 test page. | - |
| D29 | Core of the game (owner, 2026-12-02) | A chaos sandbox at its core, with missions, escalation and bosses layered on it. The owner found it "mid", "boring and empty": nothing to do, the world empty, powers samey; NPCs, police, story, performance, art, gore, fights, player damage, progression and the loop all need work. | Owner's answers after playing the British-town build. | all |
| D30 | Map size (owner, 2026-12-02) | Smaller and much denser than the 4 x 4 km plan: about 1 km, every street packed, enterable shops. | Owner chose "smaller, denser". | 3 |
| D31 | Art direction (pending owner) | Prototype a stylised, detailed 3D pixel-art look (authored pixel textures via claude-pxl, low-res crisp render, realistic physical gore kept) beside the ink look; the owner decides from the comparison page. | Owner: "show me all systems with the new art"; "shouldn't be upscaled textures". | 2 |
| D24 | Real-hardware checks | This container has no GPU (lavapipe only counts draws; timings are meaningless). Performance and feel are measured on the owner's PC (5600X / RTX 3070 / 32 GB) through a **handover** (`docs/handovers/<milestone>.md`: what to run, what to look at, what to report). | Owner's standing offer; brief 3.6. | 3.6 |

## Architecture

```
project.godot
tools/                 install_godot, run, test, smoke, shot, record, build, bench (ported from Second-Hand)
data/                  tuning.json, powers/*.json, npcs/*.json, scenarios/*.json, city/*.json, input_map.json
scripts/
  sim/                 rules only (RefCounted, no nodes): corruption, heat, xp/skill tree, absorb,
                       body_damage (from Second-Hand), scenario state, city_gen (seed → chunk spec), save
  core/                PhysicsLod, Budgets, Pools, GameRng/FxRng, RealClock, Streaming
  world/               city_streamer, chunk builder, destructible (fracture pieces + support graph), culling
  body/                ragdoll, segment_body, anim_rig, body_poser (from Second-Hand), crowd_lod
  npc/                 civilian, police, (later) swat/military/supes; perception, reactions, barks
  player/              reaper (FP controller), camera_rig, fp_arms, absorber
  powers/              power base + strength, leap, telekinesis, (later) flight, energy, mind
  fx/                  blood_system, gibs, hitstop, decals, morality grade, desensitisation layer
  ui/                  hud, dev_menu, perf_overlay, tuning_panel, menus
  dev/                 debug menu (F1), perf overlay (F3)
pipeline/              Blender (bodies, building kit, fracture), audio processing
assets/                generated bodies, buildings, sfx, textures (all credited)
tests/                 sim/ and game/ tests, smoke.gd, shots.gd, bench scenes
docs/                  GAME_BRIEF, PLAN, CREDITS, handovers/
```

- **Main loop**: Jolt at a fixed 60 Hz; rendering at display rate with physics
  interpolation. Slow motion and hit-stop go through one `HitStop` owner of
  `Engine.time_scale` (Second-Hand rule).
- **Simulation vs presentation**: `scripts/sim/` never touches nodes,
  rendering or audio. Corruption, heat, damage, absorb, skill tree, city
  generation and saving are all unit-tested headless. Presentation listens to
  sim events ("severed", "innocent_killed", "corruption_changed").
- **Desensitisation** is presentation driven by one sim value (corruption)
  plus the act's moral weight (guilty/innocent, method). A kill emits an
  event; the feedback layer picks recoil (tinnitus, drained colour, shaky
  arms) or reward (crunch, stinger, warm grade) from a curve. Arm mutation and
  the "less human" crowd look are shader and material parameters on the same
  value.
- **State ownership**: the scene tree. The city streamer owns chunks; chunks
  own static geometry and spawners. Bodies register with `PhysicsLod`, which
  owns their state transitions and enforces budgets. Every entity has a
  stable id. Physics bodies are created and freed only after the step.
- **Data**: powers, NPC archetypes, scenarios and city rules are JSON;
  tunables live in `data/tuning.json`. Things that need testing on demand get a debug-menu row (lean: only what testing needs).
- **Randomness**: `GameRng` (seeded per scenario/chunk: same seed, same
  city) for gameplay; `FxRng` for cosmetics.
- **Saving**: D11.
- **Debug modes**: `tools/test`, `tools/smoke`, `tools/shot`,
  `tools/record`, `tools/build`, `tools/bench` (stress scenes printing counts
  and timings; meaningful timings only on real hardware).

## Milestones

Each milestone is a playable build. "Done" means its checks pass and the
owner has played it (real-hardware numbers via handover where noted). M1–M3
retire the three risks before the slice.

### M0: Scaffold (done: played on the 3070, 165 fps capped / ~580 uncapped at 1440p)
- **Player can:** launch, see a grey-box test range in first person, open the
  debug menu (F1), tuning panel (F2) and perf overlay (F3), and quit.
- **Checks:**
  - test, smoke, shot, record and build all run here;
  - CI green;
  - Windows zip builds;
  - CREDITS file present.

### M1: Physics stress test (risk 1) (done)
- **Player can:** open bench scenes from the debug menu:
  - 200 ragdolls dropped in a heap;
  - 50 cars thrown;
  - a 6-storey chunked building collapsing;
  - 500 debris pieces;
  - each with physics LOD on or off.
- **Checks:**
  - tests for the LOD state machine and budgets;
  - `tools/bench` prints active/frozen counts and step times here;
  - **handover:** the owner runs `tools/bench` on the 3070 and sends the
    report.
- **Output:** budgets written into `data/tuning.json` and this plan.
- **Gate:** 60 fps at 1080p High in the worst bench, or a written fallback
  (lower budgets, GDExtension, voxel style) agreed with the owner.
- **On the owner's 3070 (1440p):** every individual scene stays above 220 fps. "all" (heap + cars + collapse + debris, ~3,600 bodies created in a single frame) dips to ~24 fps for a moment and otherwise holds well. Gate passed for individual events. For the burst: spawn in time slices (no system creates hundreds of bodies in one frame), and confirm from the report whether the dip is spawning or the physics peak.
- **Found in the cloud (counts and physics only):**
  - Jolt never sleeps jittering ragdolls, so without the LOD every corpse
    simulates forever; with it, aftermath physics drops 12× (heap) and 3×
    (everything at once).
  - Godot already instances identical meshes, so baking saves nodes and
    physics more than draw calls.
  - Building pieces must shatter (be removed), not be pushed. Destruction
    must wake what rests on it. Over-budget freezing must only take things
    that have come to rest.
  - Open for M2: shadows of hundreds of corpses are heavy (3M shadow
    primitives with capsules; real skinned bodies are heavier). Plan: mesh
    LODs for bodies, and no shadows from baked/distant corpses.

### M2: Body tech (risk 2) (in progress)
- **Done:** Second-Hand's body stack ported (`townsperson` variant, 15 segments, energy-based sever, wounds, stumps, blood onto a canvas, gibs); tests for standing, death, settling, a super-punch tearing off a forearm, decapitation with blood on the floor; gore pad on the range.
- **Owner review of the first build:** good start on dismemberment, wants far more gore. Fixed a stretched-limb glitch on repeated severs. Gore order agreed: bursts (done: head/chest/limb bursts with blast, mist, gibs, arterial stumps), then far more blood, wound detail, first-person splatter. Grounded and brutal.
- **Overnight (owner asleep):** far more blood (impact sprays, longer stumps, corpse seep, pools on real floors, wall spatter and runs); guts ropes, big chunks and ribs; blood on the view; super strength brought forward from M4 (jab/haymaker/grab/throw/slam shockwave); corpses bake into merged static meshes past a budget; massacre bench scene with 80 real bodies.
- **Found:** real bodies are ~40 skinned mesh pieces each → ~3,100 draws for 80 people (cloud count). Crowds are render-bound. Needed before M3 crowds: a merged body mesh while intact (split only on a cut), distance LOD/impostors.
- **Done after:** intact bodies draw as one merged mesh (4.3× fewer draws and shadow draws for 80 people, LODs regenerated); corpses bake from it too.
- **Owner's play of the overnight build (3070):** loves the haymaker; one torso burst stays above 280 fps; the massacre (80 real bodies torn apart at once) dips to ~3 fps while everything bursts, ~30 fps after, 30–80 fps walking through. Fixed after: gibs frozen mid-air (floating body parts), Clear not clearing gore, grabbed living people stiff, thrown bodies dragged back home, weak wall impacts (now prints, spatter, wounds, boosted impact damage), blood-drop CPU cost.
- **Next:** modern civilian variants from the MPFB pipeline (Blender install here); crowd of 100 with variety; PhysicsLod owning body freeze/bake (baking skinned corpses needs pose baking); body mesh LODs and shadow budgets; blood for open ground (decals); close-up gore review with the owner.
- **Player can:** punch, rip and throw realistic skinned people:
  - every major joint severable (head, arms at shoulder/elbow, legs at
    hip/knee, torso split);
  - stump caps and wound layers;
  - glossy blood that pools, sprays and trails, never blobs.
- **Checks:**
  - damage tests at superhuman energies;
  - shots of each sever, with close-ups;
  - 20 body/clothing variants;
  - crowd of 100 with no visible clones (contact sheet).
- **Start from:** Second-Hand `body/`, `body_damage`, `blood_system`, `gibs`,
  `cut_body.py`.

### Agreed with the owner: M2 close-out + M3, one check-in
The owner chose to have both done before the next check-in (build + handover):
- **A1** Massacre physics cost (their 3070 screenshot: 67 ms physics, 664 bodies simulating, 600 gibs flying, 2,000 drops): fewer live gibs, shorter guts, faster freezing, bursts spread over frames.
- **A2** Blender + MPFB2 pipeline here; 6–8 modern adult civilians (men and women, varied builds and ages, everyday CC0 clothes).
- **A3** Crowd reactions: panic and flee from violence (existing clips).
- **B** M3 below: seeded streaming city blocks, roads, chunk-destructible buildings, occlusion culling, decal blood for any surface, crowd in the streets.

### M3: Endless city (risk 3) (first version built; owner check-in pending)
- **Built:** seeded 100 m blocks streamed around the camera (7x7, one per frame), roads/pavements/lamps/parked cars, buildings as cheap intact proxies (box collider, shared instanced material, occluder) that break into chunked structure when hit and pancake-collapse, rubble, decal blood, ~24 civilians on the pavements who panic and flee. Placeholder facades (world-space shader) until a modular building kit.
- **Not yet:** traffic, interiors, a modular art kit, building activation budget, per-chunk navmesh (civilians steer by raycasts), hitch measurement on real hardware.
- **Player can:** run and leap through a seeded, streamed modern city in any
  direction. Buildings are from a modular kit; there are streets, traffic,
  street furniture, and a crowd with LOD.
- **Checks:**
  - same seed gives the same city (test);
  - no frame over 25 ms while streaming (hitch probe, here for counts; on the
    3070 via handover);
  - occluder coverage shot;
  - draw-call budget per preset.

### M4: Vertical slice (first playable) (first loop built overnight; owner check-in pending)
- **Built (owner asleep, asked for progress):** corruption + heat rules with tests; Conscience (deaths by role); desensitisation cues (drain/muffle/tremor when clean, warm pulse + crunch when corrupt) and a morality grade; HUD (health, heat stars, corruption mark, objective, marker); police by heat (Dispatch, hitscan bursts, tracers); player health, regen, down/revive; scenarios Rampage and Takedown (seeded, ranks S–F, best score saved). Handover: `docs/handovers/m4-first-loop.md`.
- **Second pass (owner away):** telekinesis (lift/fling/squeeze/push), Esc pause menu with seeded scenarios, first sound (Second-Hand's owner-picked CC0 sounds + F2 picker), fair blame, corruption saved in the profile.
- **Still to do for M4:** civilians filming/screaming (clips + audio), real police/gang bodies, sirens/screams/ambience.
- **Player can:** in a ~1 km² seeded city chunk:
  - leap and slam, punch people and cars through walls;
  - grab, fling, crush and pull apart with telekinesis;
  - see civilians react (flee, film, scream);
  - fight police (heat 1);
  - watch the corruption meter move with innocent vs guilty kills, with first
    desensitisation cues;
  - finish one seeded scenario with a rank.
- **Checks:**
  - corruption/heat/scenario tests;
  - smoke drives a scripted run;
  - shots and clips;
  - Windows build to the owner with "what to try";
  - tuning panel exposes the feel numbers.

### M5: Flight, then the camera decision (first flight built early, with the M4 round-2 fixes; camera decision asked)
Flight and speed-based impacts. **Ask the owner: keep first-person only, or
add a third-person toggle?**

### M6: Energy and elemental
Laser eyes, fire, lightning, ice, shockwaves; fire spreads to props.

### M7: Mind control and full desensitisation
- Control individuals and crowds (fight, flee, jump).
- Full feedback inversion, arm mutation, the "less human" world perception.
- Handler voice reacting to corruption.

### M8: Heat ladder
SWAT → military → anti-supe special forces with counter-tech.

### M9: Supes, absorber and skill trees
- Rival supes on both paths (bosses).
- Absorbing their powers opens tree branches (Saviour, Destroyer, shared).
- Unlock sets queued: time, size/gravity, mind/bio, world-ending.

### M10: Scenarios and sandbox
- Scenario templates and modifiers, ranks, seeds you can share.
- Sandbox: all powers, spawner, toggles.
- Disasters to stop.

### M11: Story and endings
- Harvesters' arc, news/radio chatter.
- Three endings; redemption cost curve.

### M12: Polish and release candidate
- Audio review passes, art swaps, accessibility, store media.
- Release only when the owner says so.

## Risks and experiments

| Risk | Why it matters | Cheapest experiment | When |
|---|---|---|---|
| Physics/gore cost at scale | It's the core game | M1 bench scenes + handover on the 3070 | M1 |
| Skinned dismemberment quality | Gore pillar; ugly gore is worse than none | Port Second-Hand bodies, sever every joint, shoot close-ups | M2 |
| Streaming hitches / clone crowds | Performance, detail, pet peeve | Seeded chunk streamer + hitch probe + crowd contact sheet | M3 |
| No GPU here | Perf can't be verified in the cloud | Handovers to the owner's PC at every milestone | Always |
| Scope (5 power sets, heat ladder, supes, story) | Endless work | Strict milestone order; each one playable | Always |
| Jolt instability at superhuman forces | "Exploding physics" | Clamp impulses, CCD for fast bodies, tests at max power | M1–M2 |
| Mind control + civilian violence content | Must stay within limits (no children, no sexual violence) | Content rules in CLAUDE.md, enforced by NPC data | M7 |

## Open questions

- Final title (Infringe is the codename).
- Third-person toggle: ask at M5.
- Price and store: decide near release.
- Handler voice: the owner is happy to voice some lines; the rest depends on how good open TTS sounds (e.g. Kokoro or Piper, processed to sound alien). Bake off candidates on a review page at M7.
