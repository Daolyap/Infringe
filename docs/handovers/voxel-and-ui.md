# Handover: voxel buildings, the new UI and the terminal on the table

This round covers your three asks from 2026-12-02:
- **option 3:** buildings break into blocks, while people and gore stay realistic;
- **the UI:** it looked AI-made;
- **the terminal:** text spilled off the panels, and you asked whether it could be part of the ship's device rather than a screen overlay.

## Get it
**Easiest: `build.ps1`.** It is new in the repo root. From a PowerShell prompt in your clone, run:
```powershell
git pull
.\build.ps1
```
- **First run:** it downloads the pinned Godot 4.7.2 editor and the Windows export templates, checking every download against Godot's SHA512 sums.
  - The editor goes in `%LOCALAPPDATA%\Godot-4.7.2-stable`.
  - The templates go in `%APPDATA%\Godot\export_templates\4.7.2.stable`.
- **Every run:** it imports the project, exports `build\windows\Infringe.exe` and zips it as `build\Infringe-windows-<version>-<rev>.zip`.
- **Options:**
  - `-Run` launches the build when it's done.
  - `-Bench` runs the physics bench instead of launching the game.
  - `-DebugBuild` uses the debug template (script errors show in `Infringe.console.exe`).
  - `-Godot <path>` uses a Godot you already have.
  - `-NoZip` skips the zip.
- **If PowerShell refuses to run scripts:** run `powershell -ExecutionPolicy Bypass -File .\build.ps1`.
- **Not yet tried on Windows:** the cloud container can't run PowerShell. Tell me if it fails and paste the red text.

**Alternative:** the CI artifact `Infringe-windows` on the PR.

## What changed
- **Buildings are blocks:**
  - Hitting a building swaps it for 0.5 m blocks: walls one block thick, a floor slab every storey, columns inside.
  - Punches, slams, thrown cars, rams and the rival all carve holes.
  - Cut enough of a storey and it fails.
  - Anything no longer connected to the ground falls as rigid pieces and shatters when it lands.
  - Holes show the plaster, floorboards and broken concrete inside.
- **The UI:**
  - Panels are living membranes with veins.
  - Bars are twisted sinew that tears.
  - Words arrive in the Jeimubian script and settle into English.
- **Text spilling off the panels:** fixed. The panel shape cut the corners of wide panels by about 10 %, so corner text sat outside it. It is now a true rounded rectangle drawn slightly outside the panel.
- **The terminal is part of the table:**
  - Press E at the holo-table and the city hologram folds away.
  - A pane of light unfolds from a white seam over the table's rim, fed by a fan of light from the emitter.
  - Your view glides in to frame it, and the mouse works on the pane itself.
  - The pane has fine scanlines, a slight colour split, a sweep of light, the odd torn row and a lit frame, and you can see the ship through the glass.
  - E or Esc pulls your eyes back.
  - In the pixel-art look the 3D is drawn at about 360 lines, which would make the pane unreadable, so there it stays a flat overlay.

- **The HUD is a biological visor** (your pick):
  - The HUD now sits on the inside of a living lens: its edges curve away and split colour slightly.
  - It lags a head turn and settles, and the words' light bleeds into the lens.
  - A thin membrane rim thickens into the corners, with veins that pulse with your heartbeat. The pulse quickens as you lose health, and the rim reddens and swells when you're hit.
  - F2 > hud has the numbers: visor 0 turns it flat, plus bulge, sway and spring.

- **Cars and street furniture break into blocks:**
  - An exploding car tears off its bonnet, boot, roof and doors as pieces made of blocks in its own paint, scorched.
  - A hard blow (a haymaker, a rival, a fast ram) shatters bins, benches and signs into two to four block pieces instead of knocking them loose whole. Trees still topple.

## What to try
1. **The terminal:**
   1. Board the ship and press E at the table.
   2. Click through both tabs and type a seed.
   3. Check whether the text reads well at your resolution and whether the glide feels right (it's 0.55 s).
2. **The voxel buildings:**
   1. Punch holes in a terrace.
   2. Slam a corner.
   3. Throw a car through a shopfront.
   4. Cut a building's ground floor away and watch what falls.
   5. Haymaker a bench and blow up a car.
3. **The visor:** look around fast and take some damage: watch the lens lag, the rim swell and the veins quicken. Switch powers with 1-0.

## What to send back
- **The terminal:** is the pane readable? Should it be bigger, brighter or more see-through?
- **The visor:** does it feel like a lens on your face? Is the lag too much, or the rim too heavy?
- **Collapse performance:** your F3 numbers (fps, and process and physics ms) during a building collapse.
