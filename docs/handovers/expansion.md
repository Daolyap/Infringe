# Handover: the expansion (2026-12-10)

Everything on your list, plus a few extras. Pull, `cargo run --release`, and play.

## What changed

### Powers: nerfed, then made upgradable
- **The Lance (laser eyes)** no longer regenerates while you hold it. Hold F: it burns 30 force a second and builds heat. When the heat bar fills it **overheats** and locks until it has cooled right down. Force only starts recharging 1.6 s after any power use. At tier 0 you get about 2 s of beam before the lock.
- **Sonic clap**: smaller radius, less damage, 7 s cooldown. **Quake**: shorter waves, weaker strikes, 8 s cooldown. Every power now has a cooldown, shown on its HUD slot.
- **Upgrades**: the ship's new **POWERS** screen spends souls on three tiers per power (40/90/160). Each tier is described on the screen (bigger clap, longer Lance, slower heat, longer time bend, and so on).
- **Infamy**: every soul you ever earn counts toward 10 infamy ranks (VISITOR to JUDGEMENT), shown under your souls. Each rank adds 3% vitae and power.
- **Four new skills in Evolve**: Predator (biomass burns slower), Iron Grip (throws hit harder), Bullet Hide (bullets hurt less) and Reflex (dash recharges faster).

### Five new supes, each with a story directive, a power and a memory
| Supe | Where | Their move (and the QTE) | Your new power |
|---|---|---|---|
| Saint Static | Gasworks | lightning from the sky: JUMP | Chain lightning |
| Riptide | The Front | pulls the tide back: JUMP the wave | Undertow (a flood) |
| Pontifex | St Ragnar's | holy fire from above: DASH out | Holy fire |
| Gravitas | The Moon | pins you flat: MASH to stand | Gravity well |
| Sir Regal | Greater Peyle | shrugs off blows until staggered | Divine right (brief invulnerability) |

They also turn up at five stars in Free Descent and as bosses in the Deep.

### Maps
- **Peyle Gasworks**: warehouses and the No. 2 Gasholder.
- **Greater Peyle**: twice as long (15,360 cells), running High Street, then Estate, then the centre (with the DEP Tower), then the Docks.
- **Tranquillity Relay (the Moon)**: gravity is 0.3, so you jump about four times as high and bodies and debris drift. It has regolith and craters, pressurised DECON modules, the relay dish, and the Earth in a black sky. There is no traffic; security comes out of the airlocks on foot. It opens in Free Descent once you finish DARK SIDE.
- The Deep adds the gasworks from floor 4 and the Moon from floor 10.

### Story and cutscenes
- There are cutscenes, with painted backdrops, for the drop, your first absorb, the hand in resin, the peer on the table, the yield, Hale's tower and her fall, the Moon and the relay's reply, each new supe's entrance, the Prime, and the walk home with the hand. Each plays once; **ARCHIVE → SCENES** replays them.
- Act III is now: The Yield → Last Rites → **High Mass** → Convergence → Hale → **Dark Side** (the Moon) → **The Procession** → The Prime → ending.
- The ending answers the open threads. Hale's intercept was the handler's message. The first scout ("the first light") was opened in a garden shed and kept as the hand in resin. You were woken first because you were the original. The ship never came for the peers because it wanted to see what humans would do with them.

### Police, army and jets
- **Police and soldiers climb rubble** and walls instead of stopping at them.
- **Police repair roads**: when nobody's watching (you're far off or disguised), an officer walks to a crater or rubble pile, shovels it and lays a steel **road plate**. Traffic now stops at holes instead of driving into them.
- **Fighter jets** come at five stars (40 s apart; two at once on Hard and above). They strafe with cannons and drop bombs. Each one shot down is worth +10 souls.
- **The Lance hits aircraft** now: helicopters and jets take damage, and a flying vehicle stops the beam.

### Disguise and guns
- **H toggles the disguise whenever you like.** If someone sees you change, you're exposed and they report it.
- **While disguised you can carry a gun**: E takes one off a body, or snatches it from a living cop or soldier, who flees. LMB fires it (pistol: semi-auto; rifle: full auto) and G drops it. Shooting someone in front of witnesses makes you a "gunman": police come, but the heat stays below three stars and doesn't reveal what you are. Downed police and soldiers drop their guns 60% of the time.

### Controls
- **CONTROLS** is on the ship menu and the pause menu. **F1** shows the controls card in play, and it opens automatically on your first descent.
- The HUD gives context hints: E ABSORB beside a broken supe, E to take a gun, and the gun controls while you're armed.
- **Off-screen markers**: an arrow on the screen edge, with the distance, for every supe and jet out of view.

### Settings
- **Reset progress** in Settings. It needs two clicks, and it keeps your settings.

## What to check and send back
1. **The Lance and the clap.** Are they still fun, but no longer map-clearing? The numbers are in `Game::power_cost` and `use_power` (`src/sim/game.rs`).
2. **The Moon feel.** Is a 0.3 gravity jump too floaty or just right? The value is `District::grav` in `src/sim/gen.rs`.
3. **Jets.** Too punishing at five stars? Bomb damage and the 40 s gap are in `game.rs` (`VEvent::Bomb`, `heat.jet_t`).
4. **Gunplay while disguised.** Does it feel like being a person with a gun? Is the "gunman" heat cap of two stars right?
5. **Performance on Greater Peyle** (twice the width): watch the frame rate in big collapses.
6. **The new story beats**, especially the ending text.

## Not done
- I didn't add an orbital-platform map; the Moon covers off-planet for now.
- New supes have no unique sounds yet: they reuse the existing hit, zap and boom sounds.

---

# Round two (2026-12-11): destruction, slams, polish, the epilogue, a review

## Destruction
- **Gas mains** run under every street (14 cells down) in runs of 360-560 with **valves** (gaps) between them. Break one, or let fire reach it, and it goes off in a chain along the run. **Risers** climb into every house, shop and pub (a yellow pipe and meter by the left wall), so the chain blows out their kitchens. A house that collapses onto the next run can carry the chain on past a valve, which is deliberate.
- **The gasholder** at Peyle Gasworks goes up all at once: an 80-cell fireball, secondary blasts, slow motion.
- **Water mains** (22 down) burst into springs that pour into craters and **cellars** (about half of houses, shops and pubs have one).
- **Fire spreads** much faster through wood, furniture and fabric. People catch fire standing in it and spread it as they run; **rain** puts out fires in the open.

## Throws and slams
- A thrown body keeps 80% of its speed through each wall it breaks, up to about three (a "THROUGH THREE WALLS" bonus). It stops dead if thrown into the ground.
- **Q facing a wall** while holding someone smashes them into it; you keep hold for three.
- **Grind**: sprint or fly with someone pressed against a wall or ceiling (or the road, while airborne).
- **Wall kick**: SPACE in the air by a wall. **Wall run**: hold SPACE and push into a wall. A dive within moments of either is a **WALL-RUN SLAM**, the hardest landing in the game.

## Polish
- **Title menu**: Continue / New game, **Save slots** (3; your old save is slot 1), Settings, Quit.
- **Settings**: text size (100/115/130%), screen flashes on/off, QTEs mash or hold, and **Keys: rebind...** (every keyboard action; mouse buttons stay on the mouse).
- **Controller** (XInput, Xbox-style pads): left stick moves, right stick aims, A jump, X punch, B grab/throw, Y slam, RB dash, LB power, LT eat/absorb, RT punch, d-pad up disguise, down drop gun, left/right cycle powers, Back held recalls, Start pauses. Menus work on the pad. **I can't test a pad here**, so please plug one in and try it.

## The epilogue
After the ending, J-RV7XBH makes an offer (you can say "not yet"):
- **Obey**: YIELD DAY on Greater Peyle; hold the town while the ship drinks. Ending: THE YIELD.
- **Turn**: THE CRADLE at the gasworks, against **J-RV7XBH's grown body** (a new boss with everyone's moves). Ending: THE LAST LIGHT.
The choice is per save slot; use another slot to see the other path.

## Code review
A full review of the branch found 8 issues, all fixed with tests. The worst: the first version of the gas risers holed the street, so cars stopped at every house and people fell over there. Also fixed: chain lightning hit one car on every hop, a stale flag made any late dive count as a wall-run slam, carrying someone at a sprint ground them to death on the floor, thrown bodies tunnelled into the road, two upgrade texts gave the wrong numbers, hints ignored rebound keys, and B didn't cancel a rebind.

## Check on your PC
1. Gas chains and the gasholder: spectacular or too much? (`GAS_DEPTH` in `gen.rs`, chain delay in `Game::on_world`.)
2. Wall kick and wall run feel (`WALL_RUN` and the kick velocity in `player.rs`).
3. A controller, if you have one.
4. Frame rate during a big fire.
