# Build 2: the 3D game, ported to the 2D street

Everything the 3D Infringe had that fits a side-on street is in. You start aboard the ship, take a directive (or a free hunt) at the terminal, descend, and come back up to a debrief and the skill tree. Gemini's proposal branch was reviewed: its systems stay (faster world updates, water/steam/toxin chemistry, crippled limbs, organs, police cover), and its story changes were dropped, as you asked.

## Get it
- From CI: the **`Infringe2D-windows`** artifact on the latest "CI 2D" run of the PR branch (the `Infringe-windows` artifact is the old 3D game), or
- build it yourself: install Rust (https://rustup.rs), then in `infringe2d/` run `cargo run --release`.

One file, `Infringe.exe` (sound included). It writes `infringe_profile.json` next to itself (souls, skills, best scores, the street's clock). Delete that file to see the intro again.

## Controls
- A / D walk, Space or W jump (on press), double-tap Space: fly. **Shift boosts** in flight (boost into a wall to drive through it).
- Mouse aims. **LMB** punch; hold until the ring closes, then let go: haymaker. **RMB** grab a person, a body or a lump of wall; RMB again throws.
- S or Ctrl in the air: slam. Hold S on the ground, then jump: leap. **V** or Alt: dodge (brief invulnerability).
- **E**: hold on someone in your grip to harvest; on a broken rival: absorb; at a takedown prompt: as shown.
- **1-0** powers: 1 strength, 2 telekinesis, 3 the ship's beam, 4 heat vision, 5 frost, 6 chain lightning, 7 pyre, 8 dominion (thralls), 9 fallout, 0 miasma. **T** time bend.
- Z slow motion, Esc pause (Recall to the ship is there), F3 numbers.
- Dev keys: F fire at the cursor, G a blast, B blood, N send a rival, M its next attack, R a new street, **F6 rain on/off, F7 three hours on, F8 a street event now**.

## New since build 1 (the short list)
- The ship: DIRECTIVES and SKILL TREE tabs at the terminal; story beats on boarding; the debrief banks souls and best ranks. Sandbox (every power open) is on by default and can be turned off on the tree tab.
- Police, witnesses who phone it in, cruisers, SWAT, the helicopter, the army; cars that wreck, burn and explode.
- Rivals (Paragon and Carrion) with telegraphed attacks, the grab-carry through buildings (mash E), takedown QTEs, absorbing them.
- **Falls kill**: a body hitting the ground at terminal speed dies; a short drop doesn't.
- **Sound Barrier** is a skill now (FLIGHT & TIME, after Burn Rate, 38 souls): boost a quarter faster; break the barrier and it booms (people knocked flat, glass blown out).
- **The hour and the weather**: the street's clock runs at 2 hours a minute and carries on between visits. Night falls around 19:00-21:00: lit storeys in the buildings, dark streets, fire glow, headlights, sirens flashing red and blue. Rain comes in spells: streaks, wet tops, fire in the open goes out, fewer people out, witnesses see less far.
- **Street events** every minute or so, off to one side: a mugging (stop it: the handler notices), a brawl (more likely after dark), a gang and the police shooting it out. None of it is blamed on you.
- **Sound**: your picks from the 3D game (punches, bone, bursts, screams, deaths, gunshots, glass, crashes, the siren, traffic and wind), louder the closer they are to the middle of the screen; a rain bed made in code.

## What to try (10 minutes)
1. Take **Harvest** at the terminal, descend, and play it out. Does the debrief and coming back aboard feel like a loop you'd repeat?
2. Press **F7** until it's night (about 22:00). Is it too dark to play, or not dark enough? Do the lit storeys and fire glow read?
3. **F6** for rain: do the streaks read as rain, and do they get in the way?
4. **F8** a few times and go and look: a mugging, a brawl, a shootout. Step into one: does the street feel alive?
5. Buy **Sound Barrier** (turn Sandbox off on the tree tab first if you want to earn it) and boost through the street.
6. Throw someone off a roof, and slam someone from high up: falls now kill. Too much?
7. Listen: anything that sounds wrong, too loud, too quiet, too repetitive?

## What to send back
- The fps and "sim ms" from F3: on a quiet street, during a collapse, in a police fight at night in the rain.
- Night darkness: too dark / right / too light. Rain: too much / right / too little.
- Events: too often / right / too rare, and which one you liked.
- Sounds you'd swap (name what you heard and when).
- Anything that crashed or stuck (what you were doing).
