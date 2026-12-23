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

---

# Round five (2026-12-18): your playtest notes

Each heading answers one of your notes.

## "Stuck on lamp posts" (you and the AI)
Lamp posts, bench legs, tree trunks and phone boxes are now props: walkers pass them, bodies and cars still hit them. The bus stop is open-sided. A test walks you and a police officer past a post.

## "Text going off the UI"
The debrief is redesigned. The headline shrinks to fit, stats sit on the left, and rank, souls, challenges and achievements on the right. The handler's line is wrapped. `--capture debrief_full` shows the worst case. I captured the other menus and found no more overflow.

## "Gas lines destroy most of the map"
Gas mains run in shorter sections between valves, each blast is smaller, and the chain is a slow fuse with a cap on how many go at once. In the test street, the first second breaks about a fifth as much as before, and nothing topples.

## "Making souls is too easy" / "linear, easy progression"
- Kills now pay fractions of a soul: armed people and a high style rank pay more, and a massacre pays less per head. A harvest pays 4.
- Upgrades cost more: skills 60 to 650 a tier, powers 120 to 520. Chitin, mass and shell now have five tiers, each worth less.
- Maxing everything costs about 19,000 souls. Replayed side jobs pay half, and arena repeats a third.
- Infamy thresholds are four times higher.

## "Too easy to spam while running or flying and destroy the map"
- Boosting burns force, and with no force you can't ram.
- Every wall you plough through costs force and speed, and for a moment you can't accelerate.
- A boost through town now gets through about four walls before it grinds to a halt. It used to go through all of them.

## "It's not clear what powers do" / "nerfed too hard" / "why would I clap when stomp is better?"
- A card explains each power (what it does, its cost, its cooldown) when you take it or switch to it. The ship's POWERS screen describes each one too.
- The **Sonic Clap** is now crowd control at range: a sphere of sound (190, plus 30 per tier) that goes through walls and works in the air.
  - Everyone in reach goes down and drops their gun; heads burst up close.
  - Glass shatters, cars are thrown and helicopters spin out.
  - A supe winding up a move is broken out of it.
  - It costs 32 force with a 6.5 s cooldown. Stomp stays the small shove at your feet.
- People get wet (rain, standing water, Undertow). Chain Lightning does double damage to the wet and jumps further from them, so Undertow then Lightning is a combo.
- Quake, Undertow, Holy Fire and Lightning reach further or hit harder, and Divine Right makes your blows land 40% harder.

## "A sonic boom when flying fast, with screen visuals; stomping or punching at that speed"
- Boost flat out for most of a second and the barrier breaks: a boom, a shock ring across the screen, glass bursting below you, people thrown flat.
- Past it, speed lines stream by and a vapour cone wraps you.
- A punch or a dive (slam in the air) from past the barrier carries all that speed: several times the damage, an impact frame, a heavy shake, slow motion and blood on the lens.
- Shots: `boom`, `superpunch`, `superdive`.

## "A cool animation when killing a rival, like the punching shot in Invincible"
E on a broken supe now plays a finisher, about three seconds long:
1. The bars come in and the world drains and freezes.
2. A flurry of blows that speeds up: blood, the head snapping back, the ground cracking.
3. A hard cut to a red close-up of your face with burning eyes, in the spirit of your reference (our own figure, drawn in code).
4. Darkness closes in as you wind up, then the last blow goes through the supe and out the other side.
5. Then the absorb.

Wardens are still gutted on the spot. `--capture finisher` and `--shot finisher` (RIVAL=kind) show it.

## "Helldivers-style extraction"
Holding R now calls the ship, which comes four ways:
- **Unseen**: a low fly-by, the beam, gone. The street stops and stares up after it ("?", "WHAT WAS THAT?").
- **Some heat**: it hovers while its guns take the police and soldiers near you, then the grab.
- **A supe on you**: the supe winds up a last blow, time slows, and you're yanked out of it; the blow craters where you stood.
- **High heat or aircraft overhead**: it comes in hot and shoots the helicopters and jets down first. It's under fire the whole time, gets hit on the way out and trails smoke.

You can't be hurt once it's called. A roof in the way comes off. Shots: `exfil_quiet`, `exfil_guns`, `exfil_bell`, `exfil_hot`.

## "Missing cutscenes: text after the first drop with no illustration"
That was a memory, which used to be text on black. Every memory is now illustrated: it plays over a stage (the tanks, the resin hand, the body under the sheet, the Moon relay, and so on), graded as recovered footage. `--capture memory` (MEM=id) shows one.

## "The story is dead"
The story now happens during the missions. See `docs/STORY.md`, "How the story is told".
- **Comms**: every line comes over a channel, with a drawn portrait, a typed line and a voice. The panel sits under your vitals, clear of the street.
- **125 beats**: every story directive reacts as things happen (the reveal, harvests, stars, buildings, the supe arriving and dying, the absorb).
- **A recurring cast with arcs**:
  - Rolo Bancroft-Fry of Peyleofshire Tonight goes from denial to kneeling.
  - Director Hale is on your channel from the party on.
  - Mother Agnes of the Church of the Falling Light is new (I decided her). She gives herself in THE YIELD.
- **Four new cutscenes** (the faithful, on air, Hale's first call, the pier). People now stand on stage beside the supes.
- **Act title cards** open each act and the epilogue (`--capture act`, ACT=1-4).

## Also fixed
- A quick-time struggle went on after its supe was gone. That slowed the world for seconds.

## Check on your PC
1. **The finisher**: too long, or not long enough? The beats are `FIN_*` in `src/sim/game.rs`. Is the close-up the right kind of scary?
2. **The sonic boom**: is 0.8 s of flat-out boost the right wait (`BOOM_T` in `player.rs`)? Do supersonic hits feel like they should?
3. **Extraction**: does each variant read? Is the wait too long when you just want to leave (3 to 5 s)?
4. **The economy**: is it slow enough, or now too slow? The levers are `kill_souls` and `skill_cost`/`power_cost` in `profile.rs`.
5. **Boosting and ramming**: does the grind feel like weight, or like being stuck?
6. **Comms**: read a whole act. Are the beats too chatty? Do any arrive at the wrong moment? Any line can be moved by changing its `when` in `data/directives.json`.
7. **The clap**: is it now the power you reach for when surrounded? Is it too strong?

# Round six (2026-12-19): GoreBox, People Playground, Paint the Town Red, GTA VI, Ready or Not

You asked for these five to be researched and used. The notes and sources are in `docs/RESEARCH.md`, under "Round six". In short: People Playground and GoreBox for injuries, Paint the Town Red for weapons, Ready or Not for morale and flashbangs, GTA VI for being filmed.

## Injuries (People Playground, GoreBox)
People are no longer just alive or dead.
- **Blood.** Everyone has 100. A torn-off limb keeps bleeding until it's gone, over seconds, not at once; other wounds bleed slower and close. Below 60 they go pale; below 22 they collapse, out cold; at 0 they die.
- **Broken bones.** A hard blow or a hard landing can snap a limb, and the bone shows.
  - One broken leg limps.
  - Two broken legs, or no legs, and they crawl away from you on their elbows, smearing blood.
  - A broken arm drops the gun.
- **Faces.** Survivable blows build up: a split lip, a swollen eye, then a face of blood.
- **Fire** chars clothes and skin.

## Morale and surrender (Ready or Not)
Police, soldiers and hunters carry nerve. It drains when they:
- watch their own die nearby, far more when it's ugly (smashed into a wall, ground, harvested, executed);
- get hurt;
- are caught in the clap, a sonic boom or a finisher.

When it breaks:
- DECON hunters run.
- The rest mostly drop the gun, kneel with their hands up shaking, and beg.
- About one soldier in five (fewer police) is faking: turn your back within reach and they come up shooting ("NOW!").
- Killing someone who surrendered is EXECUTED on the style meter. It's rewarded: this game has no good path.
- Dropped guns lie in the street for your disguise to pick up.

## Flashbangs (Ready or Not)
At three stars DECON netters sometimes lob a flashbang instead of a net ("FLASH OUT!"). It bounces, then pops.
- If you can see it, the screen whites out for up to 2.6 s and a ringing tone plays.
- A wall between you and it saves you.
- With flashes turned off in Settings, the whiteout is a grey veil instead.
- Civilians nearby cower.

## Weapons (Paint the Town Red)
- **Holding someone:** RMB throws, LMB swings them through everyone in the arc. The body wears out: the fourth swing ends it ("WORN OUT").
  - This moved the throw from LMB to RMB. Is that right? (See the checklist.)
- **Lamp posts:** with nobody to grab, RMB by a lamp post tears it out of the pavement as a club with seven hits. Then:
  - LMB swings it;
  - slam smashes it down overhead;
  - RMB throws it as a spear that impales whoever it meets and sticks in walls.
- Two new style tags: CLUBBED and IMPALED.

## The Feed (GTA VI)
Witnesses already phoned you in and described your coat. Now the people filming you post the clip after 3.5 s of footage ("POSTED").
- A card at the right shows it going round, views climbing.
- Each clip raises the heat.
- Kill a filmer before they post and it's DELETED, worth style.
- A kill while someone is filming is ON CAMERA, worth style (at most every 3 s).
- The debrief counts your clips and views: a soul per 100,000 views, up to 20.

## Sandbox
- **The inspector:** point at anyone and the panel shows their role, state, blood, broken limbs, missing limbs, nerve, whether they're filming, and burns.
- **Two new toys:** THE WOUNDED (six people already hurt in different ways) and A FLASHBANG.

## For the team
- New shots: `wounded`, `surrender`, `club`/`swing`. New captures: `feed`, `inspect`.
- 11 new tests cover:
  - bleed-out, the crawl, fractures and the limp, and the dropped gun;
  - a squad breaking, the fake surrender, and execution;
  - the flashbang seen and blocked by a wall;
  - the body club and the lamp post;
  - posting a clip and deleting it.
- The full suite passes.
- The Windows build links.

## Check on your PC
1. **Surrender:** too often, or not often enough? It comes from the morale shock per death in `game.rs` (`PEvent::Killed`, 0.32 for police and soldiers, +0.2 if ugly) against starting morale in `people.rs` (soldiers 1.2, police 0.8).
2. **The fake surrender:** fair or cheap? Is there enough warning? The chance is 0.2 (police 0.08), and the trigger is within 220 with your back turned.
3. **Flashbangs:** is 2.6 s at worst too long? Do they come too often (30% of net shots at 3+ stars)?
4. **Swing or throw:** does LMB to swing and RMB to throw feel natural, or should it be the other way round?
5. **The Feed:** is +16 heat a clip too much in a crowd? Is 3.5 s of footage the right wait?
6. **Bleeding:** do the maimed bleed out at the right speed (about 10 to 20 s), and is the crawl grim enough without being a nuisance?

## Round seven: the second look (v0.6.0)

A review of round six rather than new features. A bot (`infringe --balance`) now plays a brawl over 12 seeds, because the tests proved the new systems worked but not that you'd ever see them.

**What it found**

| 12 brawls of up to 90 s, same bot | Before tuning | After |
|---|---|---|
| Lost a limb and lived | 7 | 46 |
| Still alive two seconds later | 2 | 18 |
| Bled out (median 21 s) | 0 | 5 |
| Regular forces who knelt | 5% | 14% |
| Regular forces who ran | 24% | 15% |

The runs end when the bot dies, so they aren't all the same length.

**Fixed**
- A severed limb still counted as its owner: an arm hitting a wall, or a punch at one in the road, killed them.
- A blow that took a limb cost full damage and threw the whole body.
- Kneeling and disarmed forces blocked reinforcements.
- Grabbing at a bench destroyed it; a lamp's light stayed after the lamp went; a club swing flung people backwards; a thrown post passed through supes; E was dead with a post in hand; a faker drew the rifle they'd dropped.
- "it just ATE him" was a stock caption. The Feed now describes what was on screen.

**New**
- Thrown posts skewer up to three people and pin them to a wall.
- A fake surrender has a tell: the hand goes behind the back. Turn round and it stops.
- One-armed people get up and leave the arm. Disarmed forces run for a gun.
- A drawn sky, clouds, moon, moors or sea, and a different far town for each district. Lamp light reaches the road; contact shadows, rain splashes, curtains, dusk light on the brick.

**Check on your PC**
- Frame time (F3), especially at night: rendering costs 1 to 2 ms more on average than v0.5.0 on the build machine, and about 2 to 2.6 ms more at the 99th percentile (10.4 ms worst case there, of 16.7).
- Is a night street too dark or too bright on your screen?
- Do the wounded feel right, or is there now too much crawling?
- The bot died in 9 of 12 brawls at normal difficulty, but it never dodges. Does five stars feel fair to you?

## Round eight: staged missions, the living ship and the Post (v0.7.0)

You asked for menus that match the game, cutscenes where they're needed, and missions that aren't samey. You chose big set pieces, "living ship + tabloids", and a rebuild of the story missions. The research is in `docs/RESEARCH.md`.

**Missions**
- All 26 story directives and both epilogues run in three or four stages, each with its own goal, rule or twist. Side jobs have a trick each (the practice descent is unchanged).
- Set pieces are physical things in the town: a tram you stop with your body, freight and royal trains, a falling airliner you steer, a Ferris wheel that rolls, a church bell, falling blocks to catch, a cargo ship, a tidal wave, an artillery barrage, a rolling fireball, GOLIATH (a walking machine with knees), blackouts, live TV, a race with Blitz, and a fight dragged along the street or up into orbit.
- Fail a stage's rule and that stage starts again. Die and R puts you back at the stage you reached.
- 22 new cutscenes: every story directive now has one before it.

**Menus**
- Title: an eye in the wall follows the cursor.
- EVOLVE is your own body, opened up. Pick an organ, feed it. POWERS are what you took, in jars.
- Every panel is a membrane whose veins light on the ship's pulse.
- Directives are front pages of the Peyle Post. Later stages show as ??? until you've finished that directive once.
- The debrief is tomorrow's edition, with a photograph of your worst moment. P saves the page as a PNG in a `front_pages` folder beside your saves.

**Feel**
- The camera lurches the way a blow went.

**Check on your PC**
- The brace (hammering to hold a train or a plane): too much mashing, too little? "QTEs: hold" in Settings applies to it.
- Which stages drag, and which end before they've got going? Name the directive and stage.
- Steering the airliner, and catching falling blocks: fair, or fiddly?
- The camera kick: Screen shake in Settings scales it. Is 100% too much?
- Frame time (F3) during trains, GOLIATH and the fireball, and on the title and EVOLVE screens.
- The menus on a controller: arrows and the stick move between organs and jars. I can't test a pad here.

## Round nine: maps, the war for the county, and nine games' best ideas (v0.8.0)

You asked for map diversity, replayability, and the best features of nine games. Seven agents built it in parallel; I merged, tested and balanced it. Sources: `docs/RESEARCH.md`.

**Maps** (Free Descent, the war, the Deep, and a side job each)
- **Peyle Moor:** hills, a village, a farm, an abbey, standing stones, a bog. Fell a wind turbine and its rotor rolls.
- **The Peyle Orbital:** a motorway on piers. Break a pier and the span comes down with its traffic.
- **The Peyle Underground:** stations and trains with a live street on top. Break the roof and the street falls in.
- **HMP Dreadnought:** break a red lock box and the prison riots.

**The county** (ship's table, after The Party): eleven districts, three generated operations in each, a side that hits back, a heist with a clock you start yourself, and a new war when you win.

**The ship** (hold X, spell the signal, throw the marker): six calls. **The night:** ten conditions.

**Vehicles:** they crumple, shed parts and throw their drivers out. In disguise, E gets you in; hold SHIFT to go through buildings.

**Found weapons** (right click to pick up): fire axe, sledgehammer, road sign, pub stool, bottle, hook and chain, gas bottle, disc cutter. Each does something the others don't, wears out, and can be thrown.

**The hunting sense** (hold V): the world slows, hearts show through walls. Draw the cursor over heads, arms, legs and guts to mark them, let go, and you take every one. Kills refill it.

**Town life:** 24 street scenes, some of which remember how you left them; organs that give you something (three at once); a trophy to wear from each supe; districts that remember what you did.

**Sandbox:** TAB opens the shelves: serums, rope, weld, dead current, stop time, a weapon rack.

**Balance:** the bot survives 55 s on average (57 in v0.6.0) and makes 68 kills a minute (74). It died in all 12 fights (9 before), and doesn't use anything new.

**Check on your PC**
- The hunting sense: is marking quick enough to use in a fight, and is it too strong?
- Do strangers turn up often enough, and can you read them before they've gone?
- Which organs and trophies do you ignore?
- Frame time (F3) in the Underground, during a cave-in and in a pile-up. Here the 99th percentile was 4 to 11 ms of 16.7.
- Sounds nobody has heard: engine, skids, horn, wind, the calls.
- Driving: pace, weight, and whether SHIFT for buildings feels right.
- Controller: L3 and the d-pad to signal.
- Heist: is 60 to 90 seconds tight or cruel?
- The war: is about 30 to 50 descents to win too long?
