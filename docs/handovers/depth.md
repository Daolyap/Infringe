# Handover: length and challenge (2026-12-09)

The owner played the rewrite and said it was too short (about 10 minutes), too easy ("a kill everyone simulator"), supes could be beaten by mashing, building entry was awkward, sand trapped you, and big text dropped frames. They chose a longer campaign plus an endless mode, and all four challenge systems: hunters, hunger, style scoring and a difficulty setting.

## Already in `cac02b1`
- Text frame drops: fonts are baked at fixed sizes and scaled, never baked per frame.
- Sand: loose cells shed off your body.
- Buildings: floor slabs are one-way (jump up through them, S to drop through), fronts open while you're inside, and you can dive through windows at sprint or flight speed.
- Supes: poise, armour while committed to a move, and a counter (red "!") when you mash. Dash out of it. They scale with how many powers you have.

## This change
- **Difficulty** (Settings: Easy, Normal, Hard, Brutal).
- **Hunger.** The BIOMASS bar drains, faster when you're revealed, flying or sprinting. Starving: no regen and weaker blows, then you bleed. Gorged (over 75): faster regen and harder blows. Harvesting a living person gives 32, a corpse 16, absorbing a supe 60, gutting a Warden 50.
- **Style.** A D to SSS rank on the right of the HUD. Each kill method (punch, smash, slam, throw, wall splat, crush, blast, power, harvest, ram) is worth less each time you repeat it within your last six kills. Kills in the air and kills of armed targets are worth more, and getting hit costs rank. The rank multiplies souls per kill (up to x5).
- **DECON hunters.** Netters (orange vests, net launchers) pin you; mash to tear free. Sonic troopers knock you out of the air and strip your disguise. The **Warden** is power armour with lots of poise that drops in at four stars. Break it, then press E to gut the pilot.
- **Campaign.** 21 story directives (Act I 7, Act II 9, Act III 5) and 8 repeatable side jobs, with five new memories. Story replays pay a third of their souls; side jobs pay in full. The directives menu scrolls.
- **The Deep.** On the ship menu, unlocked after THE PARTY or the ending. Floors scale with depth, there's a supe every third floor and the Prime at depth 9, and you pick one of three mutations between floors. Souls bank each floor, and your best depth is saved.
- Fixed: best ranks were compared as strings, so an S never replaced an A.

## Needs the owner's PC (feel)
- Whether hunger burns too fast or too slow. The rates are in `Player::step`: 0.4/s revealed, 0.12 disguised.
- Style decay (`Style::step`) and the values of each kill method (`How::worth`).
- Warden health (520) and poise (190), and how hard netters are to escape (`net` loses 0.22 per press).
- Rough length: about 29 directives at 5-8 minutes each, plus the Deep.
