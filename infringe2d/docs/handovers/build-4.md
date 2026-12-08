# Build 4: news, believers, lost peers, the lab, set pieces, heavy throws, the train, rampage, a town that remembers

Your list after build 3: items 1, 2, 4-12 and 14 are in. Item 3 wasn't on it.

## Get it
- From CI: the **`Infringe2D-windows`** artifact on the latest "CI 2D" run of the PR branch, or
- build it yourself: in `infringe2d/` run `cargo run --release`.

The controls are as in build 3 (`docs/handovers/build-3.md`), with one change: **RMB** grabs, and once you're holding something, **RMB throws it and LMB swings it**.

## What changed
1. **Blood pools flat.** Liquids run to the lowest place they can reach, and a body holds about 250 cells of blood, so a death leaves a real pool on the pavement rather than a heap.
2. **Safer traffic.** People walking keep to the pavement. Drivers brake and honk for anyone in the road. Traffic still kills people who are thrown or fleeing into it, and none of those deaths count against you.
3. **Blitz**, the speedster rival. He crosses the street in a blur. Dodge as he passes and time slows for your counter.
4. **Peyleofshire Tonight.** What you do becomes news: a headline crawls along the visor, and TVs in pubs and shops show the story. Your debrief lists the night's headlines. They change with what you did and how corrupt you are.
5. **The Church of the Falling Light.** Once you're Ruthless or Destroyer, some people turn into believers in white. They walk towards you, kneel or film, never run and never call the police, and they die without a sound. The handler has something to say if you kill them.
6. **Lost peers.** Each street hides the remains of one of the Jeimubians who came before you. Get close and the visor feels them; hold **E** to take them in. You get souls and one of six memories, which lead toward the twist. The ship shows PEERS RECOVERED n/6.
7. **The lab.** Everyone the beam takes alive now waits aboard as a subject (the ship's LAB tab).
   - **Extraction:** hold LMB to keep the needle in the drifting band.
   - **Mapping:** watch the nerves light up in order, then click them back in that order.
   - The better you do, the more souls you get. Botch it and the subject dies on the slab.
8. **Set pieces under the street.**
   - **Gas main** (yellow pipe under the pavement): crack it and it flares for a second, then a chain of blasts runs both ways down the street.
   - **Water main** (blue pipe): it gushes for half a minute and floods basements and craters.
   - **Fire** now climbs from floor to floor.
9. **Heavy throws.** RMB on a car or a double-decker bus lifts it overhead; LMB swings it through people, RMB throws it where you aim. RMB on a wall tears out a much bigger chunk than before.
10. **The train.** Every street now has an elevated railway on brick piers, and a three-carriage train crosses about every 40 s with people aboard. Cut the rails, ram it, throw a car into it or blast the viaduct, and the span collapses: the carriages and everyone in them come down into the street.
11. **Rampage meter.** Kills in quick succession build a chain (right edge of the visor). Every five kills raise the multiplier, and every kill above x1 adds souls to a pot, which pays out when the chain breaks. The window to keep it going gets shorter as the chain grows. The handler speaks up at chains of 10, 25, 50 and 100.
12. **The town remembers.** Peyleofshire is now **five streets that come round in turn**: descent 1 is street 1, descent 6 is street 1 again. A street keeps everything you did to it between visits:
    - holes, rubble and stains;
    - the dead, where they fell (the newest 160);
    - burst mains;
    - a fallen viaduct (no more trains on that street).

    Fires have burnt out by the time you return. The handler remarks on the state of the street when you come back. Each street is saved as `infringe_street_<n>.bin` next to the exe; delete those files to get clean streets back.

## Honest notes
- The news does not play on car radios (I left that out).
- The subject on the lab slab is drawn with flat shapes, not the street's pixel people.
- A derailed train takes its whole span of viaduct down, piers included. Carriages near the ends of the span can hang off the broken deck instead of reaching the street.
- Anything in flight when you leave (loose rigid chunks, a thrown car) is not saved. What's lying in the grid is.
- Closing the window with the X does not save the street; leave through Recall, R or Quit instead.

## What to try (15 minutes)
1. Find the yellow pipe under the pavement and punch down into it (G at the mouse also works). Stand back and watch the fireball run.
2. Lift a bus with RMB, swing it into a crowd with LMB, then throw it at the train as it passes.
3. Bring the viaduct down with a train on it. Then Recall, descend four more times (R also moves you to the next street) until you're back on that street. Is it still wrecked, with the bodies still there?
4. Chain ten kills quickly and let the chain break. Did the souls pay out? Does the counter read well during a fight?
5. Beam up two people (power 3), board the ship, and try both experiments in the LAB tab.
6. Push corruption past Ruthless and watch for people in white.
7. Look for the TV in a pub after doing something terrible.

## What to send back
- The train: does it come often enough, and is the derail a spectacle or a mess?
- The rampage counter: right place, right size? Is the window too short or too long?
- A returning street: does seeing your old damage and dead feel good, or should the town clear some of it up between visits?
- The F3 numbers (fps, sim ms) during a gas-main run and during a derail.
- Anything that crashed or got stuck.
