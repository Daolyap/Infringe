# Handover: M4, the first playable loop

Built overnight while you were away: the first version of the corruption
and heat loop, the police, and two seeded scenarios with ranks. Your M3
questions are still open (at the bottom).

## Get it

Download the `Infringe-windows` artifact from the latest CI run on the PR (or
the zip I send), unzip it, then run `Infringe.exe`.

## What's new

- **Corruption** runs from −100 (Saviour) to +100 (Destroyer) and moves only with what you do:
  - killing an innocent: +4;
  - mutilating the dead: a little;
  - killing police: +2;
  - killing gang members: −1.5;
  - redemption gets harder the further you've gone, and corruption drifts back very slowly.
  - On screen it is a small mark under the heat stars (top right): pale blue on the left, grey in the middle, red on the right.
- **Desensitisation, first cues:**
  - **Clean:** an innocent's death you see *drains* the screen. Colour goes, the edges close in and blur, the view trembles, and sound is muffled (a low-pass on all audio; there's no audio yet, but the hook is in).
  - **Corrupt (from about +40):** the same death gives a *warm*, saturated pulse with a red edge and a longer crunch of hit pause.
  - **In between:** the two blend, so you should feel it change.
  - **Persistent grade:** as corruption rises, the whole picture slowly goes dirtier and sick-tinted. On the saviour side it gets a little cleaner and warmer.
- **Heat** is 0–5 stars:
  - Killing innocents, killing police and wrecking buildings raise it (a collapse counts a full star).
  - After 20 s of quiet it cools; the stars blink while they cool.
- **Police** come at one star or more, 4 officers per star (14 at most):
  - They arrive on foot from 55–95 m away, out of sight when possible, in navy uniforms with pistols.
  - They close in, stop, aim and fire in bursts.
  - Walls block their shots. Moving fast makes you much harder to hit.
- **You have health** (400, the bar bottom left). It regenerates after 4 s without being hit. Hits flash red at the screen edges.
  - **Going down:** your view tips over and the police stand down. You get up after 3 s with heat cleared.
- **Scenarios** (F1 > Scenario > Start). Each start gets a new seed, shown on screen:
  - **Rampage:** 2:30 to score as much chaos as you can. Heat starts at one star. Going down ends it; your score stands.
  - **Takedown:** an armed gang in dark red holds a street 35–70 m away; a red diamond marks them. Put them all down in 3:00 and spare the innocent: innocents cost 400 each, time left earns points. Going down or running out of time fails it. The gang waits until it sees you, gets hit, or hears violence nearby.
  - **The end screen** shows your rank (S to D, or F), the score, the counts, how your corruption moved, and the seed. Your best score per scenario is saved.

## Try

1. **Kill one civilian with a fresh start** (corruption 0) and watch it land. Then F1 > Morality > Set corruption +80 and kill another. Does the difference read? Is it too much or too little?
2. **Keep killing in the street** until police arrive (two or three kills). Fight them; then stand in the open versus behind a wall, and move fast versus stand still.
3. **Play a Takedown,** clean if you can, then one where you don't care. Compare the ranks.
4. **Play a Rampage** and go for the score.
5. **Let them put you down** once (stand still in front of several officers).
6. **F3** has two new lines: Morality (corruption, stage, desensitised %, heat) and Police (officers, health).

Testing shortcuts (F1): **Morality > Set corruption / Set heat / Send police now**, **Scenario > Start / End now**.

## Send back

- **The two kill cues:** do they feel wrong and rewarding respectively? Are they too strong, too weak, or too long? (The tuning panel, F2, under *morality*, has `cue_wrong_s`, `cue_reward_s` and `reward_hitstop_ms`.)
- **Police difficulty:** is it too easy, too punishing, or about right? Their numbers are under *police* in F2: `shot_damage`, `spread_*`, `burst`, `max_per_star`.
- **Scenario feel:** is the timer and the score right? Which kind of scenario would you like next?
- **FPS** with 8–14 police plus the crowd in a fight (V-Sync off).
- **Your M3 answers, still open:**
  - FPS on the street, on a rooftop and in a collapse;
  - hitches crossing the city;
  - a modular building kit next, or more gameplay first.

## Known limits

- **No sound yet.** Shots, sirens, tinnitus and stingers are named events only.
- **Uniforms are tints** on the civilian bodies, not proper police models. Gang members have the same issue.
- **Holstering:** police guns are simple shapes, and officers don't holster.
- **Movement:** police and gangs run straight at you and slide along walls. There is no cover and no pathfinding yet.
- **Scenarios:** there's no menu yet (they start from F1), and only two templates.
- **Blame:** every civilian death counts as yours, wherever it happens (nothing else kills people yet).
