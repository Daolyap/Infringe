# Handover: gore pass + super strength (overnight build)

What's new since the last build you played:

- **Super strength.** You can now do the violence yourself.
- **Gore**, in your priority order:
  - bodies burst on huge hits;
  - far more blood;
  - wound detail (guts, big chunks, ribs);
  - blood on your view.
- **The dead bake.** Old corpses become static scenery so carnage can pile up.
- **Fixes:**
  - the stretched limb spikes after repeated cuts;
  - pools never forming on the gore pad;
  - the leap: looking straight up now leaps straight up.

## Get there

1. Run `Infringe.exe`.
2. Press F1, then **World > Teleport to > gore_pad**.
3. Press F1, then **Gore pad > Spawn a crowd around me (12)**. ("Clear everyone" resets.)

## Controls

| Input | What happens |
|---|---|
| **LMB tap** | Jab, about 2.5 kJ. Tears off whatever limb you hit; cars rock. |
| **LMB hold, then release** | Haymaker. The ring around the crosshair fills; at full (red) it is about 16 kJ, which bursts a chest or a head. Cars fly. |
| **RMB hold** | Grab the body, car or chunk you're looking at (gold ring). |
| **RMB release** | Throw it (28 m/s). Thrown bodies hurt what they hit. |
| **Ctrl held on the ground, then Space** | Leap. Look straight up to go straight up. |
| **Ctrl in the air** | Slam. The shockwave tears through people around you and throws them. |
| F1 / F2 / F3 | Debug menu / tuning sliders (the "strength" and "gore" numbers are here) / performance overlay |

## Try

1. **Jab arms and legs** on a few people, up close. Check that limbs come off clean, with no spikes, stumps pump blood, and pools spread under the bodies.
2. **Haymaker a chest** at arm's length. The body should burst:
   - the head and arms fly off;
   - mist, chunks and ribs;
   - guts hang out of the remaining pelvis;
   - your view gets splattered.
3. **Leap straight up and slam into the middle of the crowd.**
4. **Grab a corpse** and throw it into the living, or into the wall. The wall keeps spatter and runs.
5. **Gut-punch:** a medium haymaker (ring about 1/3 full) to the belly should open it and spill guts.
6. **Make a mess and wait.** After about 25 corpses, the oldest quietly bake into static meshes. Tell me if you can see the switch.

## Performance check (please)

1. F1 > World > Teleport to `bench`.
2. Turn V-Sync off (F1 > Performance).
3. Press F3 for the overlay.
4. F1 > Bench > Spawn > **massacre**. This puts 80 real people in a field and tears them apart.

Note the FPS, and the "Main draws" and "Shadow draws" lines. In the cloud this was about 3,100 draw calls and 8,400 shadow draws. Each person is about 40 skinned mesh pieces, so crowd size is limited by rendering, not physics, and I want to know how hard that hits your 3070. You can also run the whole bench again: `.\Infringe.console.exe -- bench`.

## Send back

- How the punch, haymaker, throw and slam *feel*. Too strong, too weak, too slow to charge? If you tune them in F2, paste "Copy changes".
- Does the gore read as grounded and brutal now? What's still missing or looks fake? Screenshots help.
- The massacre numbers.
