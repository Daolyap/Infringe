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
- **The heaviest scripts in both:**
  - the ragdolls' physics step;
  - civilian AI;
  - blood during a massacre.

  These are the next targets for the performance pass. Your numbers will say how much they cost on a real CPU.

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

## 4. Send back
1. Both `infringe_perf_*.txt` files.
2. Your F3 numbers while playing (fps, process ms and physics ms) during:
   - a fight with police;
   - a big collapse.
3. Your taste calls:
   - **Voxel people:** do they work? Are the blocks too coarse or too fine? They're 2.5 cm now; I can go finer or coarser.
   - **The visor:** too much now, or right?
   - **The terminal:** readable now?
