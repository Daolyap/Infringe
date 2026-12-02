# Handover: the coast, the clashes and everything on your list

Your list (2026-12-02, "Game is looking far better now! This is definitely the way ahead"):
- a detailed map with uneven edges, different vibes and cultures, and a coastline;
- the story, defined with you (a doc of questions);
- voxelesque physics: performant but physically impressive;
- dynamic NPC reactions;
- dynamic, engaging fights: quick-time events, flying and ground states, slamming each other into the ground;
- detailed interiors;
- ironic spins on real places, never named;
- British culture, globally enjoyable;
- powers: punch, telekinesis, mind control, laser eyes, flight, time, frost, lightning, fire, radiation, poison;
- gore: dismemberment, screams, pain, blood, guts, organs, scorch marks, pale skin;
- the ship's tubes (person, dog, unknown species, dolphin, octopus, a nuke with the code 1337 and its ending);
- story, sandbox, progression, skill tree, upgrades, freedom;
- a detailed police and wanted system;
- dynamic events.

Every item has a first version in this build except the story, which waits on your answers.

## Get it
- **Build:** the zip sent with this page (the CI artifact `Infringe-windows` on the PR is the same build). Unzip it and run `Infringe.exe`.
- **Source:** branch `claude/determined-mendel-lgrxjy`.
- **Look:** ink is the default (Pause > Settings > Look; pixel art is the third option).

## The town: Slackton-on-Sea
- **Smaller and denser.** 16 × 14 blocks (1.6 × 1.4 km) instead of 40 × 40. The edge is ragged: fields where the town thins out.
- **The coast.** The south is the sea, out to the horizon:
  - **Slackton Sands:** a beach under a promenade, with a sea wall, beach huts, groynes, deckchairs, windbreaks and a lifeguard chair.
  - **Slackton Pier:** 140 m out over the sand and the sea, with lamps, a helter-skelter and a domed pavilion at the end.
  - **Fish & Ships Harbour:** boats, crates, lobster pots and nets.
  - **The Tarnished Mile:** pastel seafront terraces with bunting, arcades, rock shops, ice cream and B&Bs ("Sea View B&B (No View)").
  - The River Sludge runs into the sea. No roads run along the water or across the sand, and traffic only uses roads that exist.
- **Quarters with their own feel.** Each has its own paint, street dressing and parody shops:
  - **The Curry Mile:** festoon lights across the street, sari shops, sweet centres, halal butchers.
  - **Chinatown:** red lanterns, a gate over the road, dim sum, karaoke, bubble tea.
  - **Notting Hell:** bright paintwork, carnival bunting, jerk shacks, patties, rum bars, record shops.
  - **The Royal Crescent-ish:** cream stucco, railings, bay trees, a bistro called Smashed Avo, antiques ("Ye Olde Junke").
  - **Freshers' Quarter:** bike racks, flyposting, "The Student Loan" and "The Overdraft".
  - **The rest:** Canary Dwarf (offices), Concrete Gardens Estate, Victorious Park, The Works, Slackton Central station.
  - The name card comes up as you walk or fly into a district. Every name is a spin; no real place is named.
- **Shops you can walk into.** About a third of the pubs and takeaways and some other shops are open: walk through the door.
  - **Inside:** pubs with a bar, taps and a back shelf; chippies and takeaways with counters, fryers and a lit menu; cafés, corner shops with stocked aisles and fridges, bookies, launderettes, barbers and arcades.
  - **People:** someone serves, and a customer or two are in.

## Fights
- **Takedowns (quick-time events).** When a rival is OPEN (it missed, staggered or lost its grip) or BROKEN, get close and press **E** ("E  Takedown"). Time slows and a key comes up with a closing ring:
  1. **LMB:** strike.
  2. **SPACE:** leap. You carry it about 14 m up, turning it upside down.
  3. **RMB:** drive it head-first into the street. The result: a crater, a shockwave, a fifth of its health and it's down.
  - Miss a key on the ground and it throws you off. Miss in the air and it turns it round and slams **you** into the street.
- **Through a wall.** If a building is close behind it, the second key reads THROUGH THE WALL: you charge it backwards through the shopfront.
- **On people.** Get within arm's reach of an officer, a soldier or a gang member and press E: one LMB and they go over your head and into the street.
- **In the air.** Flying, or when it's flying, the same E skips the leap: strike, then RMB drives it straight down from where you are.
- **Its pound.** At the end of its grab (being driven through buildings) it may leap with you instead of throwing you. One **RMB** prompt reverses it. Miss it and you go into the street.
- **Still there:** dodge (V or Alt), the telegraphed attacks, flying rivals, the grab-carry through buildings (mash E).

## Powers
- **1-10:** strength, telekinesis, the beam, heat vision, frost, lightning, **fire (7)**, **mind control (8)**, **radiation (9)**, **poison (0)**, plus **T** to bend time.
  - **Fire:** people catch, run screaming, spread it and char.
  - **Mind control:** a civilian beats people; an officer turns on his own side.
  - **Radiation:** a dose that keeps killing.
  - **Poison:** clouds that hang in the air.
  - **Time bend:** the world slows to a fifth; you don't.
- **Skill tree.** Aboard the ship, at the table: the **SKILL TREE** tab.
  - **Six branches:** body, strength, mind, elements, plague, flight and time.
  - **How it works:** nodes need the ones above them. Gold nodes unlock a power.
  - **Sandbox** (Pause > Settings, on by default) keeps every power open, so the tree only upgrades. Turn it off to play with powers locked behind the tree.

## Physics and gore
- **Voxel debris.** Every smashed building piece throws a spray of cubes in the building's colour, which bounce off the street and lie there for a few seconds. All of it runs on the GPU, so a collapse throws thousands for a few draw calls. Car explosions throw metal and glass; frozen people shatter into ice cubes; a takedown throws up the tarmac.
- **Organs.** A burst chest throws a heart and lungs; a belly throws liver, stomach and kidneys; a head throws two halves of a brain and the eyes. They are modelled, not blobs (`pipeline/blender/make_organs.py`).
- **Already in:** screams and pain sounds, the dead going pale, burns charring the skin, and scorch marks from heat vision.

## Police and the wanted level
- **Nothing happens until it's reported.**
  - A witness has to call it in: a "CALLING 999" tag over their head for a few seconds. Kill or knock out the caller and the call is cut off.
  - Police who see you report at once. Bodies found later get reported too.
- **Escalation:** police, then armed police (2 stars), the helicopter (3), the army (4), rival supers (5).

## Events
- **New:** brawls, bank robberies, police chases, a super's public appearance, two supers fighting, street gigs, and **nights out**. A night out is drinkers outside a pub at night; at chucking-out time it may become a fight.

## The ship
- **The tubes:** a person, a dog, an unknown species, a dolphin, an octopus and a nuke.
- **The nuke:** walk up to its panel and press E, then type **1337**.

## Performance
- **What changed:** after a killing, the bodies' skeleton update now costs about a third of what it did (only the bones that start a body segment are set each frame). Voxels and organs are cheap by design.
- **What I can't measure:** the frame rate. The cloud has no GPU.

## What to try
1. **Coast:** start a run, fly south from the high street to the coast and walk the pier. Check whether the district cards and the sea read well.
2. **Quarters:** walk through the Curry Mile, Chinatown and Notting Hell. Do they feel different?
3. **Interiors:** walk into a pub and a chippy.
4. **Takedowns:**
   1. Raise the alert to 5 stars, or use F1 > Rivals > Send one now.
   2. Dodge its attacks until it's OPEN, then press E for the takedown. Try missing a key on purpose.
5. **Its grab:** let it grab you and drive you through a building; sometimes it leaps with you (RMB to reverse).
6. **Powers:** try 7, 8, 9 and 0, and T.
7. **Debris:** smash a building with a slam or a thrown car and watch the voxels.
8. **The nuke:** type 1337 into its panel aboard the ship.

## What to send back
- Your F3 overlay numbers (fps, and process and physics ms) at three moments:
  - walking the high street;
  - right after killing ten people;
  - during a building collapse.
- Do the takedowns feel good? Are the prompt windows too generous or too tight?
- Which quarters work and which don't.
- The story questions in `docs/Core-Story.md`: answer as many as you like, in any order.
