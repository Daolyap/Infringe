# Handover: performance run and voxel people

This session covers your answers from 2026-12-02/03:
- **Performance pass first.** You offered to run tests on your PC, and this session gets the numbers to work from.
- **Voxel people.** You confirmed that the pixel look was a filter over realistic bodies. Now people are made of blocks too, and gore carves them.
- **Terminal and HUD.** The terminal was too small and faint, and the HUD was a little faint and small on 1440p. You wanted more visor.

## 1. Get it (about 5 minutes)
From a PowerShell prompt in your clone:
```powershell
git pull
.\build.ps1
```
If PowerShell refuses to run scripts, use `powershell -ExecutionPolicy Bypass -File .\build.ps1`. Paste me any red text.

## 2. The timed run (about 3 minutes, hands off)
It starts in the city with V-Sync off and times four scenes by itself:
- **walk:** 15 s walking down the high street.
- **massacre:** 40 people torn apart, then their fall.
- **corpses:** the same 40 dead, settled.
- **collapse:** three buildings brought down.

Run it twice, once with each kind of body:
```powershell
cd build\windows
```
```powershell
.\Infringe.console.exe -- perf voxel_people=1
```
```powershell
.\Infringe.console.exe -- perf voxel_people=0
```
Each run writes its own file next to the exe:
- `infringe_perf_voxel.txt`
- `infringe_perf_realistic.txt`

Each file has, per scene:
- average, median, 95th/99th percentile and worst frame times;
- render CPU and GPU per frame;
- draw calls, nodes, people and active bodies;
- the per-system script times.

Don't touch the mouse or keyboard while it runs; it quits by itself. It doesn't touch your save.

### What the cloud already shows
These are counts from the same run here. The cloud has no GPU, so its timings mean nothing.

| Scene | Voxel draws | Realistic draws | Voxel shadow draws | Realistic shadow draws |
|---|---|---|---|---|
| Massacre | 742 | 2,260 | 1,022 | 3,134 |
| 40 corpses settled | 768 | 2,082 | 1,074 | 2,884 |

- **Draw calls:** about a third with voxel people. Intact segments of the same body type share one mesh, so the engine draws them together.
- **Settled corpses:** realistic ones spend about 22–34 ms per frame here building their still meshes. Voxel corpses don't need them.
- **Script time per tick** is small here: about 1 ms each for ragdolls and civilian AI, and 0.6 ms for blood in a massacre. The earlier "ms per frame" figures counted several physics ticks per slow cloud frame.

### Performance pass (done overnight, before your run)
I timed this container per physics tick (headless, so scripts and physics only, no rendering) and went after the **hitches**: single long frames you feel as stutter. Worst frames here, before and after:

| What | Before | After |
|---|---|---|
| Walking (a new city block builds) | 30–60 ms | 9 ms (built in stages, 4 ms a frame) |
| A person spawning | 12 ms (48 ms the first of each kind) | 2.3 ms (worst 4.7) |
| Several people spawning in one frame | up to 92 ms | one spawn a tick |
| A building's storey giving way | 65–105 ms | 11 ms (pieces break off over a few ticks) |
| Three buildings collapsing at once (timed run) | 174 ms | ~40 ms |
| A torso re-meshing after a wound | 5 ms on the main thread | worker threads |

How:
- **City blocks** now build in stages within `city.build_ms`. The block under you still builds at once.
- **Trim and street-furniture boxes** are now instances of one cube. Before, each box was 36 vertices written one by one. The trim went from 8.3 to 0.7 ms a block.
- **Voxel people** skip the hidden skinned meshes and gore materials they never show. Each body type's first-use work now happens at boot.
- **Collapse pieces** come away within `voxel.piece_ms`; several buildings share one budget.
- **Carved voxel bodies** re-mesh on worker threads (`body.voxel_threads`, 0 = main thread).

What's left in a massacre is the physics engine itself, with 40 bodies flying at once. I tried fewer solver iterations, but the gain was within this machine's run-to-run noise. It also changes how stiff joints and piles feel, so physics stays at Jolt's defaults.

The timed run's file now gives script times **per physics tick**. It also lists any **hitch** over 33 ms with the systems that ran long in it. Send it as before.

## 3. Play (as long as you like)
- **Voxel people:**
  - Walk the high street.
  - Punch, haymaker and slam people.
  - Use heat vision on a limb and frost on someone, then shatter them.
  - Burst a head.

  Wounds carve real holes, with fat, muscle, bone, skull and brain, lungs and heart, and guts inside. Bursts throw chunks of blocks. F2 > body > `voxel` 0 switches back to realistic bodies to compare (it applies to people spawned after you flip it).
- **The visor:**
  - The HUD now scales with your screen and has a dark backing behind the words, so it should be bigger and clearer on 1440p.
  - Moisture beads on the lens bend what's behind them, and there are more in rain.
  - Below 60% health the lens fogs and blurs from the edges in, and the heartbeat swells it.
  - F2 > hud: `scale`, `gain`, `wet`, `sway`.
- **The terminal:** E at the holo-table. It's drawn at your screen's own resolution now, fills more of the view, and its glass is darker.

### Also new since you went to bed (your order: performance, the ship, then destruction)
- **The ship as a place.** On the ship, walk past the beam pad to the door at the back of the bridge. A corridor leads to:
  - **the specimen lab** (left): two opened bodies on slabs under surgical arms and a red scan, organs in jars, and a turning hologram;
  - **the crew hold** (right): sleep pods, some occupied;
  - **the hangar gallery** (left): look down through the glass at your lander;
  - **the reliquary** (right): six empty plinths for your lost peers' remains (the story's personal goal);
  - **the drive core** at the end: a catwalk round the shaft, with the core turning in its rings.

  Robed crew walk between the rooms. J-RV7XBH remarks once on each room the first time you walk in each visit. These are new lines; `tools/voice_script` has them for when you record.
- **Destruction:**
  - **Cars dent where you hit them**, and hard blows knock bits of panel off in the car's paint. Crashes crumple the end that hit, and blasts dent the cars beside them. Punch one a few times along a door.
  - **Slams and hard landings crater the street**, throwing chunks of asphalt or paving and grit. Crouch in the air over a road.
  - Grab still takes any loose chunk (wall lumps, panel bits, paving) to throw.

### Newer still: shop interiors and Viltrumite flight
- **Shops you can walk into.** About three in four shops open now, each fitted out for its type:
  - **pubs:** a bar with pumps and pints, TVs showing the match, booths, a fruit machine and dartboard, and a pool table in the wide ones;
  - **chippies and kebab shops:** a counter, the fryer range or doner spits behind it, and tables;
  - **the rest:** cafés, corner shops with the cigarette display behind the till, charity and vintage rails, phone and vape counters, estate agents and florists.

  Walk into a pub, then punch something outside the door. The staff duck behind the bar. Customers hide behind the counter or under tables, or run out if the door is clear. Corner one and they bolt. People fleeing in the street run into shops and hide there too.
- **Viltrumite flight (skill tree, FLIGHT & TIME: Burn Rate → Sound Barrier → Meteor → Comet).** It's earned, so nothing changes until you buy it. F1 > Ship > Souls +500 gives you souls to spend at the terminal.
  - **Sound Barrier:** boost flat out and you break it. A vapour ring and a crack: people knocked flat (not killed), shop glass blown out, birds and crowds scattering. It strains you, and when the strain fills you drop back under the barrier until it cools.
  - **Meteor:** dive (Ctrl while boosting) or slam from speed. The crater, the shockwave and the boom grow with the square of your speed.
  - **Comet:** at full speed, rams go through people instead of knocking them down, and punches thrown in flight carry your speed.
- **The Paragon grows into one of them.** Absorb a Paragon and the next one is Paragon II, which crouches with a white glow and a rising whine, then dashes at where you stand. Step aside or dodge, and it overshoots and is left open. Paragon III also rises out of reach and drops on a red ring that tracks you, then locks. Run off the ring or dodge as it lands. F1 > Rivals > Next attack > sonic / meteor forces them on any Paragon.

## 4. Send back
1. Both `infringe_perf_*.txt` files.
2. Your F3 numbers while playing (fps, process ms and physics ms) during:
   - a fight with police;
   - a big collapse.
3. Your taste calls:
   - **The ship:** do the decks feel like a place? Which room should grow next?
   - **Dents and craters:** deep enough? Too many chunks?
   - **Voxel people:** do they work? Are the blocks too coarse or too fine? They're 2.5 cm now; I can go finer or coarser.
   - **The visor:** too much now, or right?
   - **The terminal:** readable now?
   - **Interiors:** which shop types feel right, and which still look empty?
   - **Flight:** does breaking the barrier feel like it should? Do you want the boom bigger, and the strain shorter or longer? Are the Paragon II and III attacks fair?
