# Game Brief

This document is everything the developer (a person or an AI agent) needs to
know before building your game. Fill in as much as you can. Rough notes are
fine; bullet points are fine; "like the jump in Celeste" is a great answer.

How to answer:

- Replace each `_TODO_` with your answer.
- Sections tagged `required` are the ones that change how the game is built.
  Please answer them, even briefly.
- `DECIDE` is a valid answer anywhere. It means "you choose, and write down
  why". Use it whenever you don't know or don't mind.
- `N/A` means the question doesn't apply to this game.
- Answers marked `(inferred)` were filled in from earlier conversation. Fix
  any that are wrong and delete the marker on ones that are right.
- Links, images and reference videos are welcome anywhere.

---

## 1. Identity

### 1.1 Working title `required`
> A name to use for now. It can change.

Infringe: **codename** for now; the final name is to be decided later.

### 1.2 One-sentence pitch `required`
> What is it, for whom, and why is it fun? e.g. "A cosy fishing roguelite where every lake is a hand-made puzzle."

A first-person, endlessly replayable superpower sandbox: you're an agent in a world of supes with a device that absorbs their powers, and you choose, through what you do, whether to save the world or end it, with physics, gore and consequences you can feel.

### 1.3 Genre and references `required`
> Genre(s), and 2–5 existing games, films or books it should feel like. Say which part of each: "the combat of Hades, the mood of Firewatch".

Open-world superpower action sandbox, first person.
- **Saints Row IV**: power fantasy, super-speed/leap, absurd mayhem.
- **Destroy All Humans!**: mind control and telekinesis on panicking crowds; dark humour.
- **inFamous**: energy powers, karma that changes powers and how the world treats you.
- **Hogwarts Legacy**: talent/skill trees and choosing a path.
- **The Boys / Prototype** (grim pole of the tone): power that corrupts.
- Reference codebase: [isaluki/nightshade](https://github.com/isaluki/nightshade), a Godot 4.7 3D game by the same team; reuse its patterns (dev menu, PolyHaven/Freesound tools, Blender NPC pipeline, perf bench).

### 1.4 What makes it different
> Why would someone play this instead of the games above?

- The morality fork is emergent, not a menu: the same powers can rebuild the world or end it, and the world, the tone and your power tree change with what you do.
- Lore (DOOM-style, minimal): you are a **Reaper** sent to Earth by alien harvesters to cull. What you actually do is up to the player.
- Your device absorbs supes' powers, and absorbed powers open your tree's branches.
- As you corrupt you become desensitised: the same act feels different as you change.
- First-person gore and physics at a scale and detail other superhero games don't reach.
- Endless seeded scenarios mean high replayability.

### 1.5 Is this a jam game, a prototype, a hobby project or a commercial release? `required`

Hobby project, released (itch/Steam) once stable and the owner is satisfied.

---

## 2. Players

### 2.1 Who is it for? `required`
> Age range, gamer or casual, any specific community (speedrunners, kids, people who play on the train).

Adult PC gamers (18+) who enjoy violent sandboxes and power fantasies: Saints Row / Prototype / Teardown / Garry's Mod players, streamers and YouTubers who like chaos clips.

### 2.2 Session length
> A typical play session: 2 minutes? An evening?

20–60 minutes: a few scenarios, or an open sandbox session. DECIDE further.

### 2.3 Difficulty and skill
> Forgiving or punishing? Is there a learning curve you want?

Power-fantasy forgiving at the start; difficulty comes from escalating heat (authorities → other supes) and scenario modifiers. DECIDE tuning.

### 2.4 Content rating and sensitivities
> Violence, gore, language, themes. Anything that must not appear?

Adults only (Mature 17+ / PEGI 18). Heavy gore and violence are a core pillar, including against civilians.
- Settings: gore intensity slider (off → full), humour-bark toggle, blood colour option.
- Must not appear: sexual violence, harm to children (no child NPCs at all), real-world brands or real people. DECIDE anything else and flag it.

---

## 3. Platforms and technology

### 3.1 Target platforms `required`
> Primary first. Windows / macOS / Linux / Web browser / Android / iOS / Switch / PlayStation / Xbox / VR / other.

Windows PC (primary). Linux builds as a cheap extra. No consoles or mobile for now.

### 3.2 Input `required`
> Keyboard and mouse, gamepad, touch, motion, other. Which is primary?

Keyboard and mouse primary; optional gamepad support. Remappable.

### 3.3 Engine, framework or language
> Any preference or requirement (Godot, Unity, Unreal, LÖVE, Phaser, Pygame, Bevy, plain code...)? Languages you know or want to learn? Anything you want to avoid? `DECIDE` is fine.

DECIDE. The owner already uses Godot (4.7, Forward+) on Nightshade, so Godot is the strong default; confirm in PLAN.md after testing physics/ragdoll/crowd performance (Jolt physics).

### 3.4 2D or 3D, and camera `required`
> Side view, top-down, isometric, first person, third person, fixed screen...

3D, first person. **Owner wants to be prompted later, at a good point, to decide for good about a third-person toggle** (for flight/finishers). Keep camera code swappable until then.

### 3.5 Performance and hardware
> Target frame rate, lowest machine it should run on, screen resolutions and aspect ratios, offline or online.

60 fps at 1080p on a mid-range GPU (RTX 3060 / RX 6600 class), with scalable quality presets. Physics, ragdolls, debris and corpses run on budgets that degrade gracefully so frame rate holds *in the chaos*. Offline.
- **Industry-standard efficiency is required from the start:**
  - occlusion culling (generated occluders, as in Nightshade's CullingSystem), distance/visibility culling, LODs, HLOD/impostors for far buildings;
  - MultiMesh/instancing for props, crowds and debris; GPU particles;
  - pooling (no runtime allocation spikes); shader warm-up;
  - physics LOD: only active things simulate. Animated NPCs aren't ragdolls until hit; ragdolls sleep, then freeze, then bake into static corpses; debris sleeps, then merges/fades;
  - crowd/AI LOD (tick rate by distance, simplified far crowds);
  - streaming with time-sliced generation; budgets per system (active ragdolls, corpses, debris, decals) that degrade gracefully.
- Prove the budgets with a stress test first (see 16.3).

### 3.6 Your setup
> What OS do you develop and play-test on? Can you run builds and play them yourself? How should builds reach you (zip, installer, browser link, store beta)?

Windows. Owner's PC: Ryzen 5 5600X, RTX 3070, 32 GB RAM. This is the reference machine for real performance numbers (the cloud container only has a software renderer).
- **Standing offer for all of development:** the owner will run sessions on this PC. When something needs real hardware (GPU timings, feel tests, Windows export checks, anything the cloud can't verify), write a **handover**: what to run, what to look at, and what to report back.
- Build delivery: DECIDE (zipped Windows export from CI / GitHub release artifacts).

---

## 4. Core loop

### 4.1 Moment to moment `required`
> What does the player do every few seconds? Describe the verbs: run, jump, aim, place, talk...

Move fast (leap, fly), pick targets, use powers: punch/slam, telekinetic grab-and-fling, energy blasts (laser eyes, fire, lightning), mind-control crowds; absorb powers from defeated supes; rescue or slaughter; dodge escalating counter-attacks.

### 4.2 Session loop
> What does a full session look like, start to finish? What makes them want "one more go"?

Pick a seeded scenario (crisis, invasion, 'raze the district', survive max heat...) or free sandbox → cause or prevent mayhem → heat escalates and the world reacts → finish with a rank, XP, morality shift → unlock/absorb → new seed or modifier: 'one more go'.

### 4.3 Long-term progression
> Unlocks, levels, story, collection, mastery, none?

- XP from heroics and mayhem; skill trees by path (Hogwarts Legacy-style).
- An absorber device takes powers from defeated supes; absorbed powers open tree branches. Saviour and Destroyer branches have exclusive powers; core upgrades are shared.
- A persistent world morality state changes how the world looks, sounds and reacts.
- Later unlock sets: time control, size/gravity, mind/bio, world-ending powers.

### 4.4 Win, lose and fail states
> How does a run, level or game end? What happens on failure?

Scenarios: objectives with a rank; fail by dying or failing the objective (respawn, keep partial XP). Sandbox: no fail. Long arc: endings for a saved world vs an ended world. DECIDE details.

---

## 5. Mechanics and systems

### 5.1 Mechanics list `required`
> Every mechanic you can think of, most important first. Mark the ones that are essential for the first playable version.

Essential for the first playable (★):
1. ★ First-person movement: snappy run, super leap, ground slam.
2. ★ Super strength: punch/kick with huge knockback, pick up and throw people/cars/props.
3. ★ Telekinesis: grab, hold, fling, crush, pull apart.
4. ★ Ragdolls with mass, plus dismemberment at joints, wounds, blood spray/pools/trails, persistent corpses (capped).
5. ★ Chunked destruction: pre-fractured walls/floors, structural collapse, debris that persists then fades.
6. ★ Streaming seeded endless city (start with ~1 km² active area).
7. ★ Civilians: varied, reactive (panic, flee, film, cheer, riot); police as heat level 1.
8. ★ Morality meter (stub) and a dev menu for everything.
9. Flight.
10. Energy/elemental powers: laser eyes, fire, lightning, ice, shockwaves.
11. Mind control (crowds and individuals, make them fight or jump...).
12. Escalating heat: police → SWAT → military → anti-supe special forces.
13. Rival supes (hunt you on either path; bosses; absorbable).
14. Disasters/threats to stop: fires, collapses, invasions.
15. Absorber device and skill trees.
16. Seeded scenarios with modifiers and ranks.
17. Sandbox mode: all powers, spawner, toggles.
18. Later: time control, size/gravity, mind/bio, world-ending powers.

### 5.2 Controls
> Which input does what? A rough table is fine.

DECIDE (KB+M standard FPS layout, power wheel/hotkeys, gamepad mapping); record in PLAN.md.

### 5.3 Physics and realism
> Arcade or simulated? Real-world numbers (gravity, speeds, masses) or stylised? Any physics that's central (ragdolls, vehicles, destruction, fluids)?

Real units (metres, kg, seconds) with superhuman forces. Central: ragdolls with real mass, dismemberment, thrown vehicles, chunked building destruction and collapse. Must never jitter or explode (bodies vibrating, objects launching to orbit, bodies stuck in walls).

### 5.4 AI and characters
> Enemies, companions, crowds, opponents. How smart, and in what way?

Dense, varied civilians who react to you and to your reputation (flee, film, cheer, riot); escalating authorities who use tactics and cover and, later, anti-supe tech; rival supes with power sets and bosses. NPCs must not repeat: varied looks and many barks.

### 5.5 Procedural or hand-made content
> Levels, items, worlds: generated, designed, or both?

Procedural seeded city (endless, streamed), with hand-authored building/prop kits and scenario templates. Later worlds: dystopias, mixed biomes.

### 5.6 Economy and numbers
> Currencies, stats, damage, scoring. Rough values if you have them.

DECIDE: XP, morality (−100 Destroyer … +100 Saviour), heat level 0–5, chaos score per scenario.

---

## 6. Content and scope

### 6.1 Content for the first playable version `required`
> The smallest set of levels, characters, items and so on that would let someone play the core loop. Be ruthless.

Lean slice:
- one ~1 km² streamed, seeded modern city chunk (streets, buildings, cars, props);
- civilians and police;
- ragdoll + dismemberment + blood;
- chunked walls;
- two powers: super strength/leap and telekinesis;
- morality meter stub;
- dev menu, perf overlay, tuning panel.

Next milestones add flight, energy, mind control.

### 6.2 Content for the full version
> Rough counts: levels, enemies, weapons, hours of play.

All five starter power sets plus four unlock sets; full heat ladder; rival supes; disasters; many scenario templates; endless city plus later worlds (dystopia, mixed biomes); story with morality-dependent endings.

### 6.3 Must / should / could / won't
> Prioritise features. "Won't" is as useful as "must".

- **Must:** physics, gore, performance, replayability, first-person powers, morality that matters.
- **Should:** story, rival supes, full heat ladder, sandbox spawner.
- **Could:** third-person toggle (decide later), other worlds, leaderboards/seed sharing.
- **Won't:** multiplayer; full Garry's Mod-style building/sharing; voxel destruction; layered anatomical gore (for now).

---

## 7. World, story and tone

### 7.1 Setting
> Where and when? How grounded or fantastical?

A world of supes. Beta: a modern, endless procedural city. Future: other worlds, dystopias, mixed biomes.

### 7.2 Story and characters
> Is there a narrative? How is it told (cutscenes, text, environment, none)?

**Premise (locked, DOOM approach):** an ancient alien order of **harvesters** seeded Earth's supes as a crop and an experiment. You are their **Reaper**, sent to Earth to cull: harvest the supes' powers with your absorber device and prune humanity. What you do with that is the player's choice.
- **Destroyer path:** fulfil the harvest.
- **Saviour path:** betray your makers and protect Earth.
- **Protagonist:** mostly silent. The device's AI handler (the harvesters' voice) speaks to you, and its tone changes as you corrupt (approving and intimate when you're corrupt; cold, then hostile, when you defy it).
- **Telling:** handler lines, news/radio chatter, NPC reactions, the world's state. Minimal cutscenes.
- **Redemption gets harder:** corruption decays slowly, and undoing it costs more the further you've gone.
- **Three endings:** Earth saved (makers betrayed); Earth ended (harvest complete); a twisted middle (you take the harvest for yourself).

### 7.3 Tone `required`
> Three adjectives, e.g. "tense, grimy, darkly funny".

Shifts with morality. The core is grounded and brutal.
- Saviour path: hopeful, heroic.
- Destroyer path: chaotic, then bleak. The player should *feel the impact* of a dark path, whether they enjoy it or hate what they've become.
- Violence against the guilty feels gruesomely satisfying ("corrupt smile"). Atrocity against innocents (e.g. mind-controlling civilians off a roof) should feel wrong: the audio, NPC reactions and the world make it land.
- **Desensitisation (core mechanic, driven by corruption):**
  - *Feedback inverts:* early on, killing innocents brings muffled audio, tinnitus, shaky hands and drained colour. Corrupt, the same kills get crunchy hit-stop, rewarding stingers and a warmer grade.
  - *Body changes:* your first-person arms and suit visibly blacken and mutate.
  - *World perception:* at high corruption civilians look and sound less human (masked, distorted voices, DOOM-demon-like), so killing them stops feeling wrong. The player should notice that this happened to them.
- Player-adjustable: gore intensity, humour barks.

---

## 8. Art direction

### 8.1 Visual style `required`
> Pixel art, vector, hand-drawn, low-poly, realistic, stylised 3D... plus reference images or games.

Grounded realistic, PBR (like Nightshade). Gore reads realistic.

### 8.2 Where the art comes from `required`
> You make it / an artist makes it / free asset packs (CC0) / bought packs / AI-generated / procedural / `DECIDE`. Any licence constraints?

As in Nightshade: PolyHaven/CC0 placeholders, Blender-scripted characters, swapped for better assets over time. Track every source and licence in CREDITS.

### 8.3 Resolution, palette and animation
> Native resolution (for pixel art), colour palette or mood, how much animation.

DECIDE. Palette/grade shifts with world morality.

### 8.4 Things you dislike
> Styles or looks to avoid. e.g. "no flat shapes stuck together", "no glossy mobile look".

Clone crowds; flat procedural primitives (from the game-forge lessons). DECIDE others.

---

## 9. Audio

### 9.1 Music
> Style, references, dynamic or looping, or none.

DECIDE; likely dynamic: intensity follows heat, mood follows morality.

### 9.2 Sound effects
> Which sounds matter most (weapons, footsteps, UI, ambience)? How picky are you?

Very important and the owner is picky: no 'mid' sound. Impacts, gore, powers, screams and sirens must hit hard. Offer candidates on review pages.

### 9.3 Voice
> Voice acting, gibberish, text only?

Varied NPC barks (many, non-repeating). DECIDE source.

### 9.4 Where the audio comes from
> You / a composer / free libraries (CC0) / royalty-free bundles / bought / generated / `DECIDE`.

Freesound/CC0 (as in Nightshade's tools) plus processing; review pages for picks.

---

## 10. Interface and accessibility

### 10.1 Screens
> Title, menus, settings, pause, inventory, map, editor...

_TODO_

### 10.2 HUD
> What's on screen during play?

_TODO_

### 10.3 Accessibility
> Remappable controls, subtitles, colour-blind modes, difficulty options, reduced motion...

Remappable controls, gore slider, humour toggle, reduced screen-shake option, subtitles for barks.

### 10.4 Languages
> Which languages at launch? Later?

_TODO_

---

## 11. Multiplayer and online

### 11.1 Multiplayer `required`
> None / local co-op / local versus / online co-op / online versus / asynchronous (leaderboards, ghosts).

None. Single-player only.

### 11.2 Online services
> Accounts, servers, cloud saves, analytics, mod sharing? Any you must avoid?

None.

---

## 12. Saving and settings

### 12.1 Persistence
> Save anywhere, checkpoints, autosave, no saves, permadeath. Should saves survive game updates?

DECIDE (autosave of progression and world morality; settings separate).

### 12.2 Modding and user content
> Level editor, mod support, sharing creations?

Not for now; seeds are shareable.

---

## 13. Business

### 13.1 Price and model
> Free, paid, pay what you want, free with paid extras. (Ads and loot boxes change the design a lot: say if you want them.)

DECIDE later (free or paid). No ads, no loot boxes.

### 13.2 Where it will be published
> itch.io, Steam, app stores, console stores, your website, nowhere.

itch.io / Steam once stable (later).

### 13.3 Store page and marketing assets
> Will you need screenshots, a trailer, capsule art, a press kit?

_TODO_

---

## 14. Constraints

### 14.1 Timeline `required`
> Deadline or milestones (jam end, demo date, launch window), or "no rush".

No rush, milestone-paced. Development is agent-driven, so don't estimate in human time; don't rush either.

### 14.2 Team and budget
> Who else is involved? Budget for assets, tools, store fees?

Owner plus Claude. Budget: none stated (CC0 assets).

### 14.3 Licences and openness
> Code licence, public or private repo, any assets that can't be redistributed.

Repo daolyap/infringe; LICENSE already present. DECIDE asset licensing policy (CC0 preferred).

---

## 15. Feel and quality bar

### 15.1 What "good" means to you `required`
> When you play it, what should it feel like? What would make you say "yes, that's it"?

Gruesome and satisfying: actions feel impactful.
- Weighty impacts (hit-stop, shake, real mass).
- Snappy movement, never floaty.
- A dense, reactive world.
- Consequences that persist (blood trails, wrecked streets, the city remembers).
- Moral weight: laser a gang and you grin; make civilians leap off a building and it should feel wrong.

### 15.2 Pet peeves
> Things in other games that bug you and must not happen here (floaty jumps, input lag, sounds that are "mid", unreadable UI...).

Repetitive NPCs (clone crowds, the same few barks). Mid-sounding audio. Plus (from 5.3/3.5): jittery or exploding physics, frame drops in chaos.

### 15.3 How you want to give feedback
> Play every build? Weekly check-ins? Live tuning sliders you can adjust yourself? Review pages for art and sound choices?

A Windows build at each milestone with 'what to try' notes; a live tuning panel for feel; review pages for sound and art picks.

---

## 16. Working together

### 16.1 Repository and tools
> Where should the code live (GitHub repo name)? Branch and pull-request habits? Issue tracker?

GitHub daolyap/infringe. Tracking: GitHub issues (the owner can't use Pipeline here; a home-grown tracker was offered as the alternative; DECIDE: GitHub issues, since it already exists).

### 16.2 How much autonomy
> Should the developer check in before each feature, each milestone, or only when stuck?

Autonomous within a milestone; check in at milestones and on taste decisions. **Prompt the owner about the camera (FP vs 3P toggle) at a good point.**

### 16.3 Anything else
> Anything not covered above: inspirations, wild ideas, worries, things you've tried before.

Every new content piece should be reachable from a dev menu (a Nightshade convention). Future worlds: dystopias, mixed biomes.

**Prior work to reuse:** [Daolyap/Second-Hand](https://github.com/Daolyap/Second-Hand) (Godot 4.7, Jolt) has OK dismemberment that needs improving: segment rigid-body ragdolls, energy-based break/sever per segment mass (`scripts/sim/body_damage.gd`), and a blood system with splats, runs, arterial spray and pooling. Infringe needs skinned realistic meshes split at joints with cut caps, plus physics LOD at crowd scale.

**Risk tests agreed (run first, then decide):**
1. Physics/gore stress test (hundreds of ragdolls, cars, a collapsing building). If it fails, apply optimisations (simulate only active objects, freeze dead/static ones, bake corpses).
2. Skinned dismemberment prototype.
3. Streamed city plus crowd-variety test.

**Fallback if full 3D models fail:** a high-resolution voxel style (well above WorldBox / Noita / Terraria resolution).
