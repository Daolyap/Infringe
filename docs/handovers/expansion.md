# Handover: the expansion (2026-12-10)

Everything on your list, plus a few extras. Pull, `cargo run --release`, and play.

## What changed

### Powers: nerfed, then made upgradable
- **The Lance (laser eyes)** no longer regenerates while you hold it. Hold F: it burns 30 force a second and builds heat. When the heat bar fills it **overheats** and locks until it has cooled right down. Force only starts recharging 1.6 s after any power use. At tier 0 you get about 2 s of beam before the lock.
- **Sonic clap**: smaller radius, less damage, 7 s cooldown. **Quake**: shorter waves, weaker strikes, 8 s cooldown. Every power now has a cooldown, shown on its HUD slot.
- **Upgrades**: the ship's new **POWERS** screen spends souls on three tiers per power (40/90/160). Each tier is described on the screen (bigger clap, longer Lance, slower heat, longer time bend, and so on).
- **Infamy**: every soul you ever earn counts toward 10 infamy ranks (VISITOR to JUDGEMENT), shown under your souls. Each rank adds 3% vitae and power.
- **Four new skills in Evolve**: Predator (biomass burns slower), Iron Grip (throws hit harder), Bullet Hide (bullets hurt less) and Reflex (dash recharges faster).

### Five new supes, each with a story directive, a power and a memory
| Supe | Where | Their move (and the QTE) | Your new power |
|---|---|---|---|
| Saint Static | Gasworks | lightning from the sky: JUMP | Chain lightning |
| Riptide | The Front | pulls the tide back: JUMP the wave | Undertow (a flood) |
| Pontifex | St Ragnar's | holy fire from above: DASH out | Holy fire |
| Gravitas | The Moon | pins you flat: MASH to stand | Gravity well |
| Sir Regal | Greater Peyle | shrugs off blows until staggered | Divine right (brief invulnerability) |

They also turn up at five stars in Free Descent and as bosses in the Deep.

### Maps
- **Peyle Gasworks**: warehouses and the No. 2 Gasholder.
- **Greater Peyle**: twice as long (15,360 cells), running High Street, then Estate, then the centre (with the DEP Tower), then the Docks.
- **Tranquillity Relay (the Moon)**: gravity is 0.3, so you jump about four times as high and bodies and debris drift. It has regolith and craters, pressurised DECON modules, the relay dish, and the Earth in a black sky. There is no traffic; security comes out of the airlocks on foot. It opens in Free Descent once you finish DARK SIDE.
- The Deep adds the gasworks from floor 4 and the Moon from floor 10.

### Story and cutscenes
- There are cutscenes, with painted backdrops, for the drop, your first absorb, the hand in resin, the peer on the table, the yield, Hale's tower and her fall, the Moon and the relay's reply, each new supe's entrance, the Prime, and the walk home with the hand. Each plays once; **ARCHIVE → SCENES** replays them.
- Act III is now: The Yield → Last Rites → **High Mass** → Convergence → Hale → **Dark Side** (the Moon) → **The Procession** → The Prime → ending.
- The ending answers the open threads. Hale's intercept was the handler's message. The first scout ("the first light") was opened in a garden shed and kept as the hand in resin. You were woken first because you were the original. The ship never came for the peers because it wanted to see what humans would do with them.

### Police, army and jets
- **Police and soldiers climb rubble** and walls instead of stopping at them.
- **Police repair roads**: when nobody's watching (you're far off or disguised), an officer walks to a crater or rubble pile, shovels it and lays a steel **road plate**. Traffic now stops at holes instead of driving into them.
- **Fighter jets** come at five stars (40 s apart; two at once on Hard and above). They strafe with cannons and drop bombs. Each one shot down is worth +10 souls.
- **The Lance hits aircraft** now: helicopters and jets take damage, and a flying vehicle stops the beam.

### Disguise and guns
- **H toggles the disguise whenever you like.** If someone sees you change, you're exposed and they report it.
- **While disguised you can carry a gun**: E takes one off a body, or snatches it from a living cop or soldier, who flees. LMB fires it (pistol: semi-auto; rifle: full auto) and G drops it. Shooting someone in front of witnesses makes you a "gunman": police come, but the heat stays below three stars and doesn't reveal what you are. Downed police and soldiers drop their guns 60% of the time.

### Controls
- **CONTROLS** is on the ship menu and the pause menu. **F1** shows the controls card in play, and it opens automatically on your first descent.
- The HUD gives context hints: E ABSORB beside a broken supe, E to take a gun, and the gun controls while you're armed.
- **Off-screen markers**: an arrow on the screen edge, with the distance, for every supe and jet out of view.

### Settings
- **Reset progress** in Settings. It needs two clicks, and it keeps your settings.

## What to check and send back
1. **The Lance and the clap.** Are they still fun, but no longer map-clearing? The numbers are in `Game::power_cost` and `use_power` (`src/sim/game.rs`).
2. **The Moon feel.** Is a 0.3 gravity jump too floaty or just right? The value is `District::grav` in `src/sim/gen.rs`.
3. **Jets.** Too punishing at five stars? Bomb damage and the 40 s gap are in `game.rs` (`VEvent::Bomb`, `heat.jet_t`).
4. **Gunplay while disguised.** Does it feel like being a person with a gun? Is the "gunman" heat cap of two stars right?
5. **Performance on Greater Peyle** (twice the width): watch the frame rate in big collapses.
6. **The new story beats**, especially the ending text.

## Not done
- I didn't add an orbital-platform map; the Moon covers off-planet for now.
- New supes have no unique sounds yet: they reuse the existing hit, zap and boom sounds.

---

# Round two (2026-12-11): destruction, slams, polish, the epilogue, a review

## Destruction
- **Gas mains** run under every street (14 cells down) in runs of 360-560 with **valves** (gaps) between them. Break one, or let fire reach it, and it goes off in a chain along the run. **Risers** climb into every house, shop and pub (a yellow pipe and meter by the left wall), so the chain blows out their kitchens. A house that collapses onto the next run can carry the chain on past a valve, which is deliberate.
- **The gasholder** at Peyle Gasworks goes up all at once: an 80-cell fireball, secondary blasts, slow motion.
- **Water mains** (22 down) burst into springs that pour into craters and **cellars** (about half of houses, shops and pubs have one).
- **Fire spreads** much faster through wood, furniture and fabric. People catch fire standing in it and spread it as they run; **rain** puts out fires in the open.

## Throws and slams
- A thrown body keeps 80% of its speed through each wall it breaks, up to about three (a "THROUGH THREE WALLS" bonus). It stops dead if thrown into the ground.
- **Q facing a wall** while holding someone smashes them into it; you keep hold for three.
- **Grind**: sprint or fly with someone pressed against a wall or ceiling (or the road, while airborne).
- **Wall kick**: SPACE in the air by a wall. **Wall run**: hold SPACE and push into a wall. A dive within moments of either is a **WALL-RUN SLAM**, the hardest landing in the game.

## Polish
- **Title menu**: Continue / New game, **Save slots** (3; your old save is slot 1), Settings, Quit.
- **Settings**: text size (100/115/130%), screen flashes on/off, QTEs mash or hold, and **Keys: rebind...** (every keyboard action; mouse buttons stay on the mouse).
- **Controller** (XInput, Xbox-style pads): left stick moves, right stick aims, A jump, X punch, B grab/throw, Y slam, RB dash, LB power, LT eat/absorb, RT punch, d-pad up disguise, down drop gun, left/right cycle powers, Back held recalls, Start pauses. Menus work on the pad. **I can't test a pad here**, so please plug one in and try it.

## The epilogue
After the ending, J-RV7XBH makes an offer (you can say "not yet"):
- **Obey**: YIELD DAY on Greater Peyle; hold the town while the ship drinks. Ending: THE YIELD.
- **Turn**: THE CRADLE at the gasworks, against **J-RV7XBH's grown body** (a new boss with everyone's moves). Ending: THE LAST LIGHT.
The choice is per save slot; use another slot to see the other path.

## Code review
A full review of the branch found 8 issues, all fixed with tests. The worst: the first version of the gas risers holed the street, so cars stopped at every house and people fell over there. Also fixed: chain lightning hit one car on every hop, a stale flag made any late dive count as a wall-run slam, carrying someone at a sprint ground them to death on the floor, thrown bodies tunnelled into the road, two upgrade texts gave the wrong numbers, hints ignored rebound keys, and B didn't cancel a rebind.

## Check on your PC
1. Gas chains and the gasholder: spectacular or too much? (`GAS_DEPTH` in `gen.rs`, chain delay in `Game::on_world`.)
2. Wall kick and wall run feel (`WALL_RUN` and the kick velocity in `player.rs`).
3. A controller, if you have one.
4. Frame rate during a big fire.

---

# Round three (2026-12-14): sounds, the Halo, speed, disguise, arena, sandbox, practice, Steam prep

## Sounds
New CC0 sounds (credited in `docs/CREDITS.md`) for chain lightning, water (the flood, burst mains), fire, grinding, gas leaks and the station hum, plus synthesised jet and cannon sounds. A test decodes every embedded sound.

## The Halo (orbit)
A new map: a station corridor in orbit with viewports onto the Earth. Break the hull (a smash, a throw, a blast) and the **breach** pulls everyone loose toward the hole and out into space, you included if you're close; it weakens as the deck runs out of air. The side job **COLD OPEN** (after DARK SIDE) asks you to vent eight. It opens in Free Descent after that, and the Deep reaches it from floor 13.

## Speed
F3 in game shows frame, sim and draw times. `infringe --bench <scenario>` prints them headless. The worst scenes I could make (a gas chain with fires at five stars, a whole street burning, a breach) stay under 3 ms for the sim and under 5 ms to draw, against a 16.7 ms budget, so there was nothing worth optimising. **Your PC is the real test**: watch F3 in a big collapse on Greater Peyle.

## Disguise
- Witnesses **describe you**: the news and the HUD show "WANTED: RED COAT", and police who see that coat watch you; a bar fills ("THEY'RE LOOKING AT YOU") and at full they recognise you.
- **Take clothes** from a body: E next to a dead or downed civilian, disguised. If nobody sees, the description no longer matches; if someone does, they describe the new clothes.
- **Crowds hide you**: standing still among three or more people slows recognition right down ("IN THE CROWD").

## Arena
**ARENA** on the ship (once you've absorbed a supe):
- **Rematches** against any supe you've taken, in three tiers: RETURN (1.3x), HUNGRY (1.7x), MERCILESS (2.2x). Each win pays souls, and beating a tier opens the next.
- **Boss rush**: every supe you've taken, one after another, on a timer. A local top-ten board shows on the arena screen.

## Sandbox
In **Free Descent**, set **Toys: OUT**. In game, Tab or the mouse wheel picks a toy, T or the middle button uses it at the cursor, and C picks which supe to drop. The 14 toys:
- any supe you've taken (plus Wardens, and Hale and the Prime after the ending)
- a crowd, police, soldiers, DECON hunters, traffic
- fire, ruptured gas mains, a bomb
- heat up or down, the hour, rain, god mode

Nothing earned in the sandbox is kept: no souls, no powers, no achievements.

## Practice descent
The first entry in DIRECTIVES. It has ten lessons: walk, take off the skin, fly, punch, grab, throw, feed, smash, slam, and dress again out of sight.
- Each lesson moves on when you do it, and the card shows your own keys.
- Police don't come until you've finished.
- Souls are paid the first time only.

## Steam preparation (nothing public)
- **`tools/release`** runs the tests, then builds and packages Windows and Linux into `build/release/` with music, credits and a readme. It replaces `tools/build`, which left the music out. The CI Windows artifact now includes the music too.
- **Achievements**: 24 in `src/sim/achieve.rs`, with stable ids that become the Steamworks API names. They unlock at the debrief and are listed under ARCHIVE → ACHIEVEMENTS; the six story ones stay hidden until earned.
- **Window size** in Settings: 720p, 900p, 1080p, 1440p, 1280x800 (Steam Deck) or 540p. The window opens at the saved size, and fullscreen if that's set.
- **Trailer tools**: F2 hides the HUD. F6 records the game's own frames to `trailer/take_<time>/`; the ffmpeg line is in `docs/STEAM.md`.
- **`docs/STEAM.md`** is the checklist: what ships, Steam Cloud, the depot templates in `tools/steam/`, wiring achievements to Steam once there's an App ID, and capsule art sizes. Every step that needs your account or money is marked **OWNER**.

## Check on your PC
1. **Breaches**: is being sucked out satisfying, too strong, or too weak? The pull strength is in `Game::step_breaches`.
2. **Recognition**: how fast police see through a matching coat. The rate is in `Game::step_recognition`.
3. **MERCILESS** rematches: too hard, or not hard enough?
4. **The practice descent** on a fresh save slot: is anything unclear?
5. Play the sandbox for fun, and try F6 recording.

---

# Round four (2026-12-18): research, gore, feel, cutscenes, content, Steam polish

The research behind this round is in `docs/RESEARCH.md`, with sources.

## Gore
- **Harvest** leaves the trunk at your feet in a pool, with the limbs torn a short way off. It used to throw the whole body across the street.
- **Bursts** tear every limb off (sometimes the trunk in two) and leave the pieces to bleed. Only a truly huge hit still vaporises someone.
- The gibs now include **bone shards**.
- **Blood on you**: eating, absorbing, gutting and close kills redden your figure (hands first, then mouth, chest, arms).
  - It fades slowly, and washes off in rain or water.
  - Taking new clothes leaves only your hands red.
  - While disguised and bloody, a cop who sees you starts to recognise you even without a description, and the HUD says so.
- **Bonus texts merge** ("THROUGH TWO WALLS x6") instead of stacking up.

## Feel and physics
- **Impact frames**: a two-tone frame (your shape white on black, blood red, lines bursting from the hit). They fire on a killing smash, slam or wall-run slam, a supe breaking, or four kills at once. They're off when screen flashes are off.
- Four or more kills at once also get a beat of slow motion.
- **Bodies pile up**: the dead rest on each other instead of sharing cells.
- I fixed a crash that was already there: fire on the world's top row wrote outside the grid.

## Cutscenes
All 18 cutscenes, plus the intro, the ending and both epilogues, are now staged in the game's own pixels.
- Street, tower, Moon and church scenes are a live world at the right landmark and hour. You and the supe who is talking stand in it, and the camera opens wide, then cranes in close.
- The Earth, the DECON lab and the ship are painted.
- The dialogue sits in the letterbox, with a portrait taken from the frame and a voice blip per letter in three synthesised voices.
- A tap finishes a line. Skipping needs a hold, so a stray tap can't throw a scene away.

## Content
- **Six side jobs**: LUNCH HOUR, RUSH HOUR, HIGH RISE, FIRST LIGHT, SUNDAY BEST and WRECKING CREW. That makes 18 side jobs in total.
- **DAILY DESCENT** on the ship: a run of the Deep seeded by the date, so everyone gets the same floors and towns that day. Your best depth per day is kept.
- **Credits** roll after the ending and the epilogues, and from CREDITS on the title. They're built from `data/credits.txt` and `docs/CREDITS.md`. **Edit `data/credits.txt`**: it says "The Infringe team" until you put your own name or studio in.

## Steam polish
- **Icon**: your crested head with the teal eye and a drip of blood. It's the window icon and is embedded in the Windows exe. `infringe --icon assets/icon` regenerates the files.
- **Crash reports**: a crash writes `crash.log` beside the saves and shows a message box on Windows. `Infringe.exe --crash-test` checks it.
- **First-launch content warning**, with the flash and shake settings on the same screen.
- The version number is on the title screen.
- **Store art**: `tools/store` renders every Steam capsule, the library hero and logo, the page background and eight 1080p screenshots into `build/store/`. Re-frame them in `src/app/store.rs`.
- I also fixed save paths when APPDATA is set but empty: saves went to the working folder.

## Check on your PC
1. **Cutscenes**: play the intro on a new save slot, then reach THE TOWER. Is the camera crane too slow or too fast? Do the voice blips annoy you? The blip volume is in `Audio::blip`.
2. **Impact frames**: too much, or the right punch? The trigger rules are at the end of `Game::resolve`.
3. **Blood on you**: does washing it off in the rain feel worth doing?
4. **Body piles** in a big massacre: watch F3 for the frame time.
5. **The exe icon** in Explorer and the taskbar. If it's missing, look for an "exe icon was not embedded" warning in the build output.
6. Look at the store art in `build/store/`: it's usable for a Coming Soon page, and you may want to re-frame it.
