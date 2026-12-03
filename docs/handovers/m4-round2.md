# Handover: M4 round 2 (your test run, fixed; flight, sound, buildings)

**Test page:** https://claude.ai/artifact/1Govz6tN3YNUnT4tMRHJYK (now round 2; round 1's answers are kept separately). Build: `Infringe-windows-0.0.1-c1cc1ff.zip` from the PR's CI or the zip I send; unzip and run `Infringe.exe`.

## What your round 1 said, and what changed

| You said | Change |
|---|---|
| Fell off the map leaping far | The range's reserved area was 150 m wider than its ground: a ring with no ground. Now exact; the block under you always builds at once; falling out of the world puts you back on a street. |
| Stutter on first kills | The shader warm-up existed but was never run. It runs at startup now (gore, guts, mist, dust, tracers, the morality grade). |
| 160 fps → 40 after killing | Settled corpses near you draw as one static mesh with grouped materials (40 → ~11 surfaces) and wake back to real pieces when touched; far ones cast no shadow. 16 dead: draws 893 → 428, shadow draws 3,341 → 1,463 (cloud counts; real fps is yours to measure). |
| 30 fps in a police fight | The corpse change helps here too; please measure again. |
| Clean-kill cue is binary | The drain eases in (~0.35 s), holds, then fades smoothly. |
| Guns held strangely | Officers keep facing you while backing off; guns are aimed every frame, at you while engaging. Armed units are fully clothed. |
| Missing: sirens, screams, voices, ambience, gunshots, impact, agony | 19 CC0 packs, 70 new candidates: panic screams, pain and death voices (by body, a different one each time), sirens toward the police scaling with heat, traffic/wind/panic beds, glass, collapse rumble, car crunches, heavy impact thuds, louder gunshots. |
| Buildings are squares; collapse looks like Turbo Dismount | Cornices, parapets, ledges, shop signs and awnings, rooftop plant; four facade styles with recessed windows. Facades crumble as they come loose, rubble is irregular lumps, dust clouds billow. |
| Blood (spotted in my own shots) was flat red | Pools have thick dark middles, bright thin edges, a wet sheen and raised rims. |

## New: flight

Double-tap Space in the air. Fly where you look, Space up, Ctrl down, Shift boost (72 m/s). At speed you ram through people, cars and buildings. Ctrl while boosting dives into a slam. Touch down to land, or double-tap again to drop.

## Send back

Fill in the test page. The one question I must ask now that flight works: **do you want a third-person camera toggle?**
