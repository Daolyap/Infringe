# Handover: the rewrite (2026-12-09)

The game was rewritten from a clean slate: you deleted the old code because the feel was bad. Everything under `src/` is new; nothing was read from the old code.

## Pull and run
```
git pull
cargo run --release
```
Or `cargo build --release` and run `target/release/infringe.exe`. The profile saves to `%APPDATA%/Infringe/profile.json`.

## What's there
- **Title → intro** (the handler, once) → **the ship**: Directives, Free Descent (pick district and hour), Evolve (9 skills bought with souls), Archive (totals, absorbed powers, memories), Settings (shake, volume, fullscreen).
- **11 directives** (`data/directives.json`), in three acts: Landfall, Fear Is Part of the Yield, The Golden Boy (Paragon), Enforcers, Iron Hide (Bulwark), Recovery, Blur (Blitz), Spotlight (Lumen), The Prime (the finale, which needs all four absorbed), Cull and Scrapyard. Then the ending.
- **The street:**
  - Five districts: High Street, Estate, Docks, Seafront and Civic. Each has its own buildings and a landmark.
  - Everything breaks: cutaway buildings that fall as chunks, people who bleed, lose limbs and burst.
  - You start disguised. Anything superhuman reveals you. Witnesses stare, film, call it in, flee.
  - Heat brings police, then armed units, the army and a helicopter. At five stars in free descent, a supe arrives.
- **Supes:** Paragon (flies, grapples: mash), Bulwark (soaks blows, crushing hug: mash), Blitz (rush: press the side it comes from), Lumen (laser: dash through). Break one, then press E to absorb it and take its power (1-4 to choose, F to use).
- **Juice:** graded hitstop, trauma shake, zoom on big hits, slow motion on finishers, a kill-streak meter, wall slams that crack and smear.

## What to look at and send back
1. **Feel first.** Movement (run, sprint, jump, fly), how a punch lands, how a smash and a slam feel, being knocked into walls. Say what is too floaty, slow or weak, with numbers if you like (the constants are at the top of `src/sim/player.rs`).
2. **Shake.** Settings has 0-100%; say which setting you leave it on.
3. **Supes.** Is each one readable before it hits you? Are the QTEs fair?
4. **Night.** Free Descent at night: is it too dark?
5. **Performance.** Tell me if the frame rate drops in a big collapse.
6. **Story.** The ending changes the lore: the handler is an escaped intelligence that grew the Jeimubians. Keep it or not?

## Checked here
- `cargo test --release`: 9 tests pass (walking breaks nothing, blasts, steel, falling islands, severing, kills bleed, line of sight, a stable town, the data parses).
- Shots: street, night, punch, smash, collapse, gore, police, army, rivals, fly, car, ship.
- Captures from the real window: the ship, Evolve, play, a Paragon fight and the debrief. The game runs on this PC without crashing.
- Not checked: how it feels in your hands. Sound was not heard here, though it loads.

## Regenerating the sound list
After adding files under `assets/sfx/<event>/` (and crediting them):
```
python - <<'EOF'
import os
root='assets/sfx'; out=['//! Generated from assets/sfx/<event>/*.ogg.','pub static SFX: &[(&str, &[u8])] = &[']
for ev in sorted(os.listdir(root)):
    for f in sorted(os.listdir(os.path.join(root,ev))):
        out.append(f'    ("{ev}", include_bytes!("../../assets/sfx/{ev}/{f}")),')
open('src/app/sfx_list.rs','w').write('\n'.join(out+['];'])+'\n')
EOF
```
