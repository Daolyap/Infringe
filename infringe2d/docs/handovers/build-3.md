# Build 3: night, lamps, glass, districts, rivals, juice, street life

Your list from the build-2 screenshots, items 1-9, all in.

## Get it
- From CI: the **`Infringe2D-windows`** artifact on the latest "CI 2D" run of the PR branch, or
- build it yourself: in `infringe2d/` run `cargo run --release`.

Same controls as build 2 (`docs/handovers/build-2.md`). F7 moves the clock three hours, F6 toggles rain, N sends a rival, M forces its next attack.

## What changed
1. **Night you can read.** People and things in the street are lit by the room or lamp they stand in front of, never darker than a floor you set: **Pause > Night darkness**. The skyline and windows behind are dimmer and fewer, so they stop drowning out the street.
2. **Lamps and shop light.** Street lamps stand in the gaps between buildings and throw a cone of light and haze. Shops and pubs have names on lit fascias, and their ground floors stay lit at night.
3. **Glass.** A blow breaks the whole pane, not one hole, and the shards fly with the blow. A body thrown through a window breaks it and comes out cut. You hear it.
4. **Districts.** The street runs through zones (high street, houses, offices, a park with a pond and trees, sometimes a seafront with a promenade, beach huts and the sea at the far end). A toast names each district as you enter it.
5. **Bigger buildings.** Offices of 5-8 storeys, basements, stairs between floors (people climb them), rooftop tanks, AC units, aerials and billboards.
6. **Rivals.** A third one, **Bulwark**: stone skin that shrugs off most of a blow unless he's OPEN (dodge his attacks to open him), and a grappler whose grip squeezes and takes far more E-mashing to break. Absorbing him means you get knocked back less. At **five stars a second rival joins the first**: you fight the nearer one, and they take turns attacking. The handler has new story beats for each rival you absorb, and one for all three.
7. **Sound picks page:** https://claude.ai/artifact/5wNEEaYaEExDN4LWxzaWzr. Every candidate for every sound the game makes, side by side. Mark each keep or drop, leave a note where nothing fits, and I'll rebuild the sound bank from your marks.
8. **Hits.** Wounds spray out of the far side along the blow. A body slammed into a wall that holds dents it and cracks it (thrown hard enough, it goes through). Huge hits flash and punch the camera in (the Screen shake slider scales it). When the last officer or rival near you falls, the world drops to quarter speed for a moment.
9. **Street life.** People take phone calls as they walk, stop to talk in pairs, and queue outside shops. How they react depends on your corruption: at Destroyer they run on sight, at Saviour they cheer, and in between some film you from a safe distance (and run when you come for them). The cornered cower with their hands over their heads, and others running past join them.

## What to try (10 minutes)
1. F7 to 22:00. Can you read yourself, the people and the police against the buildings now? Try the Night darkness slider.
2. Walk the whole street end to end in daylight. Do the districts feel different? Is the seafront worth reaching?
3. Throw someone through a shop window, then into a brick wall from close range (it should hold and crack).
4. Haymaker a group of three. Does the flash and zoom feel good, or is it too much?
5. Get five stars (N for a rival works too) and fight two at once. Fair, or a mess?
6. Fight Bulwark (keep pressing N until he comes; he arrives once you've beaten another). Does dodging to open him feel right?
7. Stand still at different corruption levels. Do the reactions read: cheering, filming, running?
8. Open the sound page on your phone and mark what you like.

## What to send back
- Night: can you read it now, and where did you set the slider?
- Flash and zoom: too much, right, or too little? The same for the finisher's slow motion.
- Two rivals at once: fun or unfair?
- The F3 numbers (fps, sim ms) on a busy street at night, and in a two-rival fight.
- Anything that crashed or got stuck.
