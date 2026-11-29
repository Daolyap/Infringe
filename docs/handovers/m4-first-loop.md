# Handover: M4, the first playable loop (one big test)

Everything since the city, in one build:
- the corruption and heat loop;
- the police;
- two seeded scenarios with ranks;
- **then, in a second pass:** telekinesis, a pause menu, sound, fair blame and saved corruption.

Your M3 questions are still open (at the bottom).

**Test page:** https://claude.ai/artifact/1Govz6tN3YNUnT4tMRHJYK (source: `docs/handovers/m4-test-run.html`). It holds every check in one list; mark each one there and add notes, and the results save for the agent to read.

## Third pass: also new

- **Traffic:** cars drive the streets. They keep to their lanes, turn at junctions, brake for you, people and other cars, and run over anyone in the road (not counted against you). Touch one with any power and it becomes a wreck.
- **Heavy units:** from three stars, near-black units with rifles join the police. They hit harder and engage from further away.
- **Civilians:** some cower in a crouch before running, and the hurt limp away.

## Second pass: also new

- **Telekinesis (press 2; press 1 for strength).** The HUD bottom right shows which is active. The crosshair gets a violet ring.
  - **RMB hold:** lift what's under the crosshair (up to 45 m away) and up to 6 loose things around it: people, cars, rubble. They float in front of you; let go of RMB to drop them.
  - **LMB tap while lifting:** fling everything at the crosshair.
  - **LMB hold while lifting:** squeeze. The ring fills red; arms tear off, then legs, then the bodies burst.
  - **LMB tap empty-handed:** a push, a cone of force that throws people and things.
- **Esc opens a pause menu:**
  - start Rampage or Takedown with a new seed, or type one to replay or share;
  - see your best scores;
  - abandon a running scenario;
  - the controls;
  - quit.
- **Sound, at last:**
  - **Where it comes from:** the sounds you picked for Second-Hand (punches, bone breaks, severs, bursts, body falls, gunshots, swings), re-used for our events. Added: building shatter, a slam, a low stinger on corrupt kills, and a synthesised tinnitus ring on clean ones.
  - **Picking:** F2 now starts with a *Sounds* list. Pick a candidate per event (it plays) and *Copy changes* includes your picks.
  - **Still silent:** sirens, screams and voices.
- **Fair blame:** a death counts against you only if you touched that body, or it died in your violence: punches, slams, flings, pushes, bodies you threw, buildings you brought down.
- **Corruption is saved** between sessions, with your best scores (`%APPDATA%\Godot\app_userdata\Infringe\infringe_profile.json`). Set it back with F1 > Morality > Set corruption.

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

0. **Telekinesis:** on the gore pad (F1 > World > Teleport to gore_pad, then spawn a crowd), lift a group and squeeze them. Lift a car, then fling it into people. Push a crowd.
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
- **Telekinesis:** does lift/fling/squeeze feel powerful and readable? Is the hold too floaty or too stiff? (F2 *tk*: `hold_stiffness`, `fling_speed`, `squeeze_s`)
- **Sound:** which events need other candidates? What's missing that hurts most?
- **Scenario feel:** is the timer and the score right? Which kind of scenario would you like next?
- **FPS** with 8–14 police plus the crowd in a fight (V-Sync off).
- **Your M3 answers, still open:**
  - FPS on the street, on a rooftop and in a collapse;
  - hitches crossing the city;
  - a modular building kit next, or more gameplay first.

## Known limits

- **Sound has gaps:** no sirens, screams, voices or ambience. It all comes from re-used CC0 packs.
- **Uniforms are tints** on the civilian bodies, not proper police models. Gang members have the same issue.
- **Holstering:** police guns are simple shapes, and officers don't holster.
- **Movement:** police and gangs run straight at you and slide along walls. There is no cover and no pathfinding yet.
- **Scenarios:** only two templates.
- **Squeezed bodies:** their clothes can look very dark. It might be lighting or blood on the clothes; I couldn't tell which here.
