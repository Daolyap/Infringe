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

## Follow-up (same day): tips, sound, Hale, retry, challenges, rules
- **Tips:** the handler explains each system the first time you meet it: starving, gorged, nets, sonic troopers, Wardens, style, stale kills, counters and hunters. Each tip is said once per profile.
- **Sounds:** nets, tearing free, Warden servos, style rank up and down, and a heartbeat while you starve. These are synthesised like the existing effects, and a CC0 sample in `assets/sfx/<name>/` replaces any of them.
- **Music player:** crossfades the ship, explore, chase and boss layers using whatever tracks are in `assets/music/` (see its README). There's no music yet: the owner picks the tracks. Settings shows "no tracks" until some are added.
- **Director Hale:** the DEP Tower is staged with guards on all 8 floors, and Hale waits on the roof in the white prototype suit (1100 hp, Laser in phase 2). Gut her to finish.
- **Retry:** dying on a directive offers R to try again.
- **Challenges:** each directive has three: par time, S style, and never below half vitae. Each one met for the first time pays 20% of the directive's souls. They show in the directives list, the debrief, and as a par timer on the HUD.
- **The Deep:** five rule-changers (Volatile, Slick Hide, Leech, Showman, Blood Price), with one always offered until you have them all.
- **Bug fixed:** a body that burst apart never counted as a kill (no souls, no style, no streak), so the biggest hits paid nothing.

To check on the owner's PC: Hale's difficulty, how loud the stings and heartbeat are, and whether the par times are fair.
