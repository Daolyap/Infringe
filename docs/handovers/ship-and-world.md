# Handover: the ship, assignments and a fuller world

This round follows your direction: drop the GTA wanted look for alien tech, build a ship where assignments are given (Destroy All Humans, more violent), and keep building out the world and core systems without stopping to ask you to test.

**Play-test: today, 18:00.** Everything is on the branch `claude/determined-mendel-lgrxjy` (draft PR Daolyap/Infringe#1).

## Getting the build
- **Easiest:** the newest zip sent with this handover, `Infringe-windows-0.0.1-7837168.zip` (commit 7837168: everything below, including the rebuilt rival fight and the dodge). An earlier zip, `a91f425`, came before the rival work. Unzip it and run `Infringe.exe`. Use `Infringe.console.exe` if you want to see log output.
- **CI artifact:** not available today. CI builds and checks the Windows zip on every push (green), but the account's GitHub artifact storage quota is full ("Artifact storage quota has been hit"), so the upload is skipped. Deleting old artifacts (repository Settings or Actions) frees space once GitHub recalculates, which takes 6-12 hours. I haven't deleted anything.
- **From the repository:** pull the branch, then run `tools/build windows` (in Git Bash or WSL). It writes `build/windows/Infringe.exe`.
- **To see the first-launch intro again,** or to start your corruption, essence and specimens fresh: quit, delete `%APPDATA%\Godot\app_userdata\Infringe\infringe_profile.json`, and launch again. Settings live in `infringe_settings.json` in the same folder.
- **Debug and tools:**
  - **F1** debug menu:
    - World: time of day, weather, ignite the nearest car;
    - Rivals: send one now, or pick its next attack;
    - Ship: board or descend at once;
    - Ship: +500 essence;
    - Scenario: start any assignment.
  - **F2** tuning panel; **F3** performance overlay.
  - **Esc** pause menu: Settings (sensitivity, field of view, volumes, fullscreen, V-sync), Controls, Recall to the ship.

## Since this page was first written (today)
- **Settings** in the pause menu.
- **Powers 4-6:** heat vision (cuts), frost (statues that shatter), chain lightning.
- **Rival supers:**
  - the Paragon if you lean Destroyer, Carrion otherwise;
  - a boss bar and armour until broken;
  - kill one and absorb its power (hold E over the body) for a permanent perk;
  - the new assignment Put It Down sends one at you.
- **CI fix:** the Windows artifact builds again (an exit-time audio leak report failed the boot check). Quitting now stops all sound first.
- **A soak test** (everything at once for minutes) passes with no script errors, and body and node counts stay within budget.
- **This afternoon (your note on fights):**
  - the rivals got real, heavy bodies in armoured suits;
  - a dodge for you (V or Alt);
  - a rival fight built on readable tells and openings;
  - the grab that drives you through buildings, with a mash-E escape.

  See "Rival supers" and "Dodge" below.

## Is this still the testing ground?

Yes. This is a vertical-slice prototype: the systems are real, but most of the art and audio is placeholder:
- box-built cars, trees and props;
- procedural ship panels;
- CC0 sound packs;
- subtitles instead of a voice.

Final art, models, sound and voice come later, once the systems are right. Judge the systems and the feel, not the look.

## What's new

### The mothership (the game starts here)
- **The bridge:** you wake on the harvesters' bridge. It has a plated hull with glowing seams, and a long window onto the world below (a shader planet with continents, clouds, city lights on the night side, and an atmosphere).
  - At its centre is the **holo-table**, showing a hologram of the city.
  - Above it hangs **the Eye**, the handler's presence. It swells and pulses while it speaks.
- **Drones** tend the bridge, drifting between the consoles, the table and the tanks and pausing to scan the specimens. Readouts turn over the table: what you've harvested and spared, your specimens, essence and resonance.
- **Specimen tanks** line the walls. People you abduct end up floating in them, as real bodies. Two were taken before you woke.
- **E at the table** opens the terminal:
  - Assignments, each with the handler's briefing, a reward, a seed to replay or share, and your best rank.
  - **Augments:** spend essence on Dense Frame (health), Hunger (regen), Heavier Hands (punch, slam and throw), Wider Grasp (telekinesis) and Burn Rate (flight).
- **E in the beam at the back** takes you down. You descend into the city in a column of light, armed if you took an assignment, otherwise free roam.
- **After an assignment, a debrief** shows your rank (large), what you did, the essence earned, how your resonance (corruption) moved, and the handler's spoken verdict.
  - Press E to beam up, or Esc to stay down.
- **Esc > Recall to the ship** brings you back at any time. It abandons a running assignment.

### Assignments (data in `data/scenarios/`)
| Assignment | What you do | Notes |
|---|---|---|
| Harvest | End a quota of lives (any role; abductions count) before time runs out | The first one |
| Cull | Score chaos in the time (the old Rampage) | |
| Terror | Bring down 2-3 buildings | Sealed until the handler's first story beat |
| Break Their Guard | Kill 10-15 enforcers; the alert starts high | Sealed until "who you were" |
| Specimen | Take the marked person **alive**: grab or lift them and hold on while the ship's beam locks on. Kill them and you fail | They go to the ship's tanks |
| Panic | Make 25-35 people break and run; kill more than 8 and you fail | Fear without a massacre: a different verb |
| Burn Their Response | Destroy 4-6 police vehicles: cruisers, army trucks, the helicopter | Sealed until "who you were"; uses burning cars |
| Takedown (unsanctioned) | The old gang takedown; the harvesters didn't ask for it | Pays less |

### Story
- The handler tells the story aboard, one beat each time you return:
  - your first harvest;
  - the dreaming specimens and the name the city has for you;
  - who you were (dying in a hospital bed when they offered you this);
  - threats if you keep defying them;
  - the broadcasts;
  - that there were other Reapers;
  - the tally that brings them down themselves.
- Which beats you get depends on your harvest and your corruption. Data is in `data/story.json`.

### Voice (you said you'd act it)
- **`docs/voice/handler_script.md`** is your recording script: 195 lines, grouped by when they're said. It gives direction per tone (corrupt, neutral, cold, hostile) and the exact file name for each take.
- Save takes as `assets/voice/handler/<file>.wav` (or .ogg): mono, 44.1 or 48 kHz, about 0.2 s of silence at each end, no effects. The game adds a light chorus and a small room.
- Any line without a take stays a subtitle, so record in any order. Run `tools/voice_script` afterwards to tick off what's done.

### The alert (was the wanted stars)
- An alien threat arc, top right, labelled DORMANT, STIRRING, HUNTED, MOBILISED, MARTIAL, TOTAL.
- Your corruption shows as a thin "Resonance" line under it.
- **Police come in cruisers:** dark cars with a flashing red and blue light bar that lights the street. They drive in through the streets, park short of you, and two officers get out. The siren rides the nearest cruiser.
- **Witnesses:** the alert rises with who sees what you do. A kill nobody living can see barely registers ("UNSEEN" under the alert), an officer watching counts double, and at night or in the rain people see less far. You can harvest quietly. Your corruption still counts every deed, seen or not.
- **SWAT** from alert 3.
- **From MARTIAL, a police helicopter** circles you with a searchlight (you see the beam at night) and a marksman in the door. Punch it, lift it, beam it or ram it and it comes down spinning; its crew die in the crash (on you).
- **At TOTAL, the army:** soldiers in olive drab with rifles (better shots, harder hits) arrive four at a time in armoured trucks with an amber beacon.

### Disguise (H)
- Wear a human form: the police lose you, and the alert cools fast while you walk among people.
- They still search where you were. If an officer gets close and gets a good look (the red arc at the crosshair fills), you're seen through.
- Any power, flight, a leap or getting hurt breaks it, and it takes a few seconds before you can put it on again.

### Power 4: heat vision (new)
- Press 4, then hold LMB: a searing beam from your eyes to whatever you look at.
- It cuts: hold it on a limb and the limb comes off, on a neck and the head does. It sets cars burning, breaks street furniture, chips walls and leaves scorch marks.
- It overheats (the orange ring at the crosshair). Past the top it locks until it cools.

### Power 5: frost (new)
- Press 5, then hold LMB: freezing mist pours from your hand.
- Anyone in it for about a second freezes solid: an ice statue in the pose they died in, which topples like the rigid thing it now is.
- Hit a statue hard (a punch, a throw, telekinesis, a fall) and it shatters into ice and frozen meat.
- It runs on a charge like heat vision.

### Power 6: chain lightning (new)
- Press 6, then hold LMB: a bolt leaps from your hand to whoever is nearest your aim, then jumps on to the next nearest, up to five.
- People held in it jerk, scorch and die. Cars catch fire and carry the chain.
- It runs on a charge.

### Rival supers (new, then rebuilt this afternoon)
- Someone else with powers comes for you once the alert has been high a while. Which one depends on you:
  - lean towards Destroyer and **the Paragon** (the city's hero: steel-blue armoured suit, gold piping) comes to stop you;
  - otherwise it's **Carrion** (a killer: oxblood suit, bone piping).
- **Real bodies now:** both are built by the same Blender pipeline as everyone else (MakeHuman's CC0 armoured bodysuit, recoloured), about 2 m tall and 125-132 kg, and they tear and ragdoll like anyone once broken.
- **A fight, not a punching bag** (your note: impactful, dodgeable, dynamic). It circles you at a distance and sometimes feints. Every attack has a **tell** you can read:
  - the real wind-up, slowed;
  - its glow flaring orange;
  - a sound;
  - for a leap, a **red ring on the ground** where it will land;
  - for a throw, a car **lifted overhead** first.
- Its attacks:
  - a **combo** of two or three quick strikes up close;
  - a slow **haymaker** that sends you flying;
  - a straight **lunge** (sidestep it);
  - a **leap slam**;
  - a **car throw**.
- **Its signature, the grab:** a roar, then a charge. If it catches you, your view turns to its face and it **drives you through the buildings in its way**: each wall bursts open around you and hurts. **Mash E** to fill the bar and break free (it staggers back, open). Fail and it hurls you.
- **Openings:** an attack that misses leaves it stumbling and **OPEN** (its bar's edge flickers, its glow dims). Your blows count 2.5 times over until it recovers. Light blows make it flinch (and stop a combo); heavy ones stagger it.
- Its health shows as a bar across the top. Blows wear it down without tearing it apart (the beam can't take it either); when the bar is gone it's **broken**, and from then on it dies like anyone.
- **Stand over the body and hold E to absorb its power:** a permanent perk (the Paragon's: a quarter less damage; Carrion's: heal twice as fast, richer harvests) plus essence. A rival you've absorbed never comes back.
- The assignment **Put It Down** sends one at you. **F1 > Rivals > Send one now**, and **F1 > Rivals > Next attack** to make it do a given attack next (the grab, say).

### Dodge (new: V or Alt)
A quick dash along your move keys (straight back with none), with a moment in it where nothing can hurt you. Dodge a heavy blow at the last instant and time slows for a breath. There's a short cooldown, so you can't chain it forever.

### The harvest (Strength)
- Grab someone living (RMB) and **hold E**. They thrash, their skull gives way, and a glowing wisp of what the harvesters want flies into you.
- It pays more essence than a kill, and weighs more on your corruption.

### Power 3: the ship's beam (key 3)
- Hold LMB: a crimson column comes down where you aim and follows your aim with some weight.
- People in it go limp and float up, turning slowly. Cars, debris and street furniture it tears out go up too.
- What reaches the top is taken:
  - the living are abducted (a cruel act; essence for the ship);
  - the dead and objects are harvested.
- Let go and everything drops, hard.
- It runs on a charge (the crimson ring at the crosshair) that refills when the beam is off.

### The world
- **Day and night:** a 24-minute day by default.
  - The sun crosses the sky, then a dim blue moon takes over.
  - At night, windows light up (warm, some TV-blue, shops brighter), and street lamps have heads and pools of light.
  - Fewer people walk at night, and some of them drunk.
  - F1 > World > Time of day jumps to dawn, noon, dusk or night.
- **Cars burn and explode:** wreck a car hard (a punch, a throw into something, a crash) and it catches fire, then blows: a flash, a boom, a dust cloud, and people thrown, street furniture smashed and nearby cars set off in turn. It hurts you if you're close. Whatever it kills is on you. A crashed helicopter goes up too. F1 > World > Ignite the nearest car.
- **The city remembers:** what you break stays broken. Street furniture you knock down is still gone when you come back, and buildings you brought down are heaps of rubble with stumps standing, across sessions too.
- **Rain:** clear spells and rain spells come and go. The streets darken and shine with puddles, the walls darken, reflections switch on, the fog closes in, and the rain hisses. Fewer people are out, and daytime rain is overcast. F1 > World > Weather.
- **Breakable street furniture and trees:**
  - A punch, slam or ram knocks trees over (they topple), and sends benches, bins, hydrants, bus shelters, traffic lights, planters, the plaza monument and containers flying.
  - **Grab (RMB with Strength) rips one out of the ground** to carry or throw.
  - A broken hydrant gushes water for a while.
- **Crowds react differently:**
  - those close dive out of the way;
  - some freeze in shock, some cower;
  - a bold few stand and shout at you until you come close;
  - kind ones kneel by a body until fear wins.
  - The same face always reacts the same way.

### Fixes
- Engine errors from freed objects after Clear (loose building pieces, tank bodies), and a cruiser unloading officers from a car that was already gone.
- Descents now face you along the street.

## When you do play: what to try
1. **Start a new game.** You wake aboard, and the intro plays at the table.
   - Watch the drones, walk to the window, and read the readouts over the table.
   - Open the terminal (E at the table) and look at the augments.
   - Take Harvest and walk into the beam at the back (E).
2. **On Harvest:** use all three powers. Try the beam on a crowd: let go halfway, then hold it until they're taken. Read the debrief and beam up. Did the handler tell you a story beat on the way back?
3. **Specimen:** find the marked person, grab them (RMB) and hold on through the beam lock. Back aboard, look at the tanks.
4. **Disguise (H)** at alert 2-3 and slip away while they search. Then let one walk up to you.
5. **Quietly:** kill someone where nobody can see (an empty side street at night) and watch for "UNSEEN". Then do it in front of a crowd.
6. **Raise the alert to TOTAL** and watch who comes: cruisers, SWAT, the helicopter (knock it down), then army trucks.
7. **Wreck a car:** throw it into a wall, or punch it until it burns, and stand back. Try a chain of parked cars.
8. **F1 > World > Time of day > Night,** then **F1 > World > Weather > Rain now:** walk the wet streets under the lamps.
9. **Punch a tree, rip out a bench, throw it, and break a hydrant.** Bring a building down, fly far away, come back: it's a ruin.
10. **Heat vision (4):** sweep it across a crowd, then across a row of parked cars.
11. **Lightning (6):** into a crowd, then into a street of parked cars.
12. **Frost (5):** freeze a group, then punch through them, or lift them with telekinesis and drop them.
13. **A rival:** F1 > Rivals > Send one now (or the Put It Down assignment).
    - Fight it with the dodge (V or Alt): read its tells, slip the haymaker and the lunge, and punish the opening.
    - Let it grab you (F1 > Rivals > Next attack > grab): ride it through a wall, then mash E. Next time, don't mash.
    - Stand inside a leap's red ring, then step out of one.
    - Break it, kill it, absorb it.
14. **Panic:** make the city run without killing more than eight.

## What to send back (when you want to)
- The six powers: which do you reach for, and which feel weak or pointless?
- The rival: too tough, too weak, too fast? Are the tells readable (too slow, too subtle)? Does the dodge feel snappy? Is the grab a highlight or a nuisance (how often, how long, how many presses)?
- Does the ship feel like a place you want to come back to? What's missing: crew, other alien figures, more rooms?
- The beam: is the weight right? Too slow, too fast, too strong?
- Which assignments are fun and which are chores.
- Any lines in the voice script you want rewritten before recording.
- Performance on your 3070: at night with lamp lights, with the beam full of people, and with cruisers and trucks arriving. The F3 overlay shows the numbers.
