# Handover: the reform (2026-12-08)

The six steps from `docs/REVIEW-2026-12-08.md`, in the approved order, each answering a point from your playtest. All of it is on `main`.

## Get it
- Windows: the `Infringe-windows` artifact from the latest CI run on `main` (or `tools/release` → `build/release/Infringe-<version>-windows/`).
- Old street saves are ignored: the town and the save format changed.

## What changed, and what to try

**1. Movement ("caught on buildings, then it breaks; it feels awful")**
- What was wrong: a hidden "buried" blast fired whenever your box touched anything. It was what smashed the shop window and killed someone at spawn.
- Now you slide out of overlaps instead, and step up kerbs, sills and rubble (about half a metre) without jumping.
- A ledge you clip mid-jump pops you onto it. You get coyote time and a jump buffer, and you slide round ceiling corners.
- Walking and jumping never break anything.
- **Shift on the ground is a sprint/charge:** that, and boosting in flight, are what smash through walls and people. A sprint leaves scuffed footprints.
- The camera leads where you face and aim, and holds its height through hops.
- *Try:* walk and hop along the high street touching shopfronts, run up steps, then Shift into a wall.

**2. Consequence ("I moved and everyone was scared; police came")**
- You come down in your human form (canon H), on an empty stretch of pavement.
- To everyone else you're a pedestrian. You can spot yourself by a teal eye and a small teal mark overhead.
- **H** drops the disguise. Anything superhuman drops it too: a punch, a power, a sprint, a leap, flight, lifting something.
- People who see you as you are stop and stare. Then they film you or back away, and they run if you close in. Being seen is not a crime.
- Alarms (screams, crashes) reach only those who saw or heard them. Wreckage is called in only by someone who watched it happen.
- That caller is on the phone in plain sight: stop them and there's no report. Damage nobody saw stays anonymous.
- H puts the disguise back on only where nobody is watching. In human form the police can't pick you out, and the alert cools.
- The HUD (top right) says HUMAN FORM, SEEN AS YOU ARE, or UNWATCHED.
- *Try:* walk about disguised; drop it in front of a few people; duck behind a building, press H, and walk past an officer.

**3. Readability ("where is it looking, what are my limbs?")**
- A dark outline and a pale rim around you and the rivals. They're laid on after the lighting, so they hold at night.
- Your near limbs are lighter than your body and the far limbs are darker.
- Your head nods toward your aim, and the eye slit's glow points where you aim.
- You're drawn slightly bigger than anyone on the street.
- *Try:* night (the clock in the pause menu or late descents) against a dark wall.

**4. Depth ("cars drive through buildings")**
- Buildings have street fronts now: brick or render, sash windows, shopfronts, doors, and the shop sign.
- Cars and passers-by go along the road in front of them.
- The building you're at (about 2 m around it) opens to the cutaway. Anyone upstairs in the others is hidden behind its front.
- At night the fronts take street light and some windows glow.
- *Try:* watch traffic pass a row of shops; walk into a shop and back out.

**5. The town ("tiny, samey, meaningless")**
- The street is now 1 km, eight times longer.
- A district about every 100 m, never the same twice running: high street, terraces, offices, a new industrial estate with corrugated sheds, parks, and sometimes the seafront at the far end.
- A landmark about every 110 m to steer by: the clock tower, the works chimney, the memorial, the water tower, the radio mast.
- Landmark names show as you reach them. All of them are solid and breakable; try toppling the chimney.
- Costs measured here:
  - 0.9 ms a tick;
  - 0.23 s to lay a street down;
  - 0.34 s to save as you leave (a short pause on Recall).
- *Not done:* streaming beyond 1 km and side streets you can go down. Next, if the 1 km feels right.

**6. Juice, with restraint**
- The shake is smooth rather than jittery, and a punch that hits nothing doesn't shake at all.
- Hitstop is graded: a jab that lands gets a frame or two, a haymaker through a wall up to a tenth of a second, and a slam scales with its speed.
- A hard landing squashes you; rising fast stretches you slightly.
- The shake slider is in Settings.

## What to send back
1. Does movement still snag anywhere? Note where (district and landmark).
2. Does arriving disguised fit the fantasy? Does the stare, film, back off, run ladder feel believable?
3. Can you read yourself (facing, limbs, aim) at night and in fights?
4. Do the fronts sell "a road in front of buildings"? Is the cutaway radius right? Does it ever hide something you needed to see?
5. Is 1 km enough before streaming and side streets, and which districts or landmarks do you want next?
6. Frame rate on your PC on the long street, and how long the pause is on Recall.

## For the next session
- `cargo run --release --example town_perf` prints the 1 km numbers.
- Shots:
  - `arrive`, `reveal` (DISGUISE=1 shows you disguised in any shot);
  - `town` (MARK=<n> or AT=<x>);
  - `street` and `HOUR=22 street` for fronts by day and night.
- Freesound: the key is now connected for this environment (freesound.org). Next is fetching candidates (punch thuds, wall-rip impacts, a siren, a corruption sting) onto the sound picks page for you to choose from.
