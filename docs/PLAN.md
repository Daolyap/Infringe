# Plan: Infringe 2D

## Why 2D, why this stack (2026-12-03)
The 3D build had the systems but read as "simple shapes everywhere with nothing to do". A side-on pixel world plays to what the owner liked (gore, destruction, slamming, being smashed through walls) and to what an agent can make look good: every pixel is simulated, so detail comes from the simulation rather than from hand-made art.

Engines considered:
- **Godot (GDScript)**: too slow for a per-pixel simulation; it would need a C++ GDExtension for the grid (as sand-slide does), plus our own rigid-body bridge. We'd fight the engine for the core.
- **Bevy**: ECS fits a dense cell grid poorly (the grid is one big array, not entities); compile times and churn are high. sandengine shows Bevy + Rapier can work, but most of its code bypasses the ECS anyway.
- **Custom C++ like Noita (Falling Everything + Box2D)**: proven architecture, but more fragile to build and test agentically than Rust.
- **Rust + macroquad + rapier2d (chosen)**: one fast language for the grid, the people and the glue; macroquad is a thin window/GL/input/audio layer; rapier2d gives rigid pieces (the role Box2D plays in Noita). Everything under `src/sim` runs headless in `cargo test`, and shots render straight from the pixel buffer, so the cloud container (no GPU) can check every change by eye. Windows builds cross-compile with mingw.

Architecture (Noita's, adapted): a cell grid in 64x64 chunks that sleep; powder/liquid/gas rules; free particles for anything flying; islands cut off from the ground become rigid bodies stamped into the grid each tick; people are verlet stick figures drawn as pixel limbs, posed while healthy and limp when hit.

## Build 1 (done)
One generated street with 4-6 cutaway buildings, people inside and out, and the core verbs: walk, jump on press, double-tap flight with boost, punch and haymaker, slam craters, ramming through walls, collapse, blood that pools and stays.

## The port of the 3D game (done, 2026-12-08)
Everything the 3D Infringe had that fits a side-on street, in seven steps: (1) combat feel: health, dodge, leap, grab/throw/rip, harvest, hitstop, slow motion; (2) police, alert, witnesses, dispatch, cars, fires, helicopter, army; (3) the organ/visor HUD, the handler, pause menu, profile; (4) powers 2-0 and time bend; (5) rivals, clash QTEs, absorbing; (6) the ship hub, directives, skill tree (with Sound Barrier), story beats, souls, the debrief; (7) the hour and rain, street events, sound, build 2. Gemini's proposal branch was reviewed: its systems were kept (dirty rects, chemistry, crippling, organs, cover), its story changes were dropped (the owner's call). Handover: `docs/handovers/build-2.md`.

## Next (the owner's sessions decide)
1. Feel and balance from the owner's build-2 session (fall damage, Sound Barrier speed, event frequency, how dark night is).
2. Street lamps and lit shop signs (night has light only from rooms, fire and cars now).
3. More street variety: a seed per day already; districts, a park, the coast from the 3D town plan.
4. Sound review page with candidates (the owner is picky about sound).
5. Rivals and the story arc carried further (the tally, the broadcasts) as the owner plays them.

## Sources
- Noita tech: https://gdcvault.com/play/1025695/Exploring-the-Tech-and-Design , https://80.lv/articles/noita-a-game-based-on-falling-sand-simulation/ , https://gamedeveloper.com/design/video-understanding-the-remarkable-tech-and-design-of-i-noita-i- , https://benlau6.github.io/notes/noita
- Godot falling sand via C++: https://github.com/kiwijuice56/sand-slide
- Bevy: https://github.com/100-tomatojuice/bevy_falling_sand , https://github.com/sgshea/sandengine
- Box2D 3: https://box2d.org/posts/2024/08/releasing-box2d-3.0 , https://box2d.org/posts/2025/04/box2d-3.1
- Rapier: https://rapier.rs/docs/
- Rust engines compared: https://www.reddit.com/r/rust_gamedev/comments/1g1oib1/ggez_vs_macroquad_vs_bevy_vs/
- Verlet ragdolls: https://code.tutsplus.com/simulate-tearable-cloth-and-ragdolls-with-simple-verlet-integration--gamedev-519t
