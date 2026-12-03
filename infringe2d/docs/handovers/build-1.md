# Build 1: Infringe as a 2D pixel sandbox

The first playable build of the 2D reform. One street, generated from a seed (R makes a new one), with cutaway buildings full of furniture and people.

## Get it
- From CI: the `Infringe-windows` artifact on the latest run (an `infringe.exe`), or
- build it yourself: install Rust (https://rustup.rs), then in the repo `cargo run --release`.

No installer: run `Infringe.exe`. No sound yet.

## Controls
- A / D: walk. Space or W: jump (on press). Double-tap Space in the air: fly. In flight W/S or Space for up/down, **Shift boosts** (boost into a wall to drive through it).
- Mouse: aim. **LMB**: punch; **hold LMB** until the ring closes, then let go: haymaker.
- S or Ctrl in the air: slam (Shift+S in flight: dive). Land hard to crater.
- Dev keys: F sets fire at the cursor, G a blast at the cursor, RMB a spray of blood, R a new street.

## What to try (5 minutes)
1. Walk into the first building and haymaker someone. Do the limbs, the blood on the floor and the stains on the walls read as gore? Too much, too little?
2. Fly up (double-tap), boost sideways through a building. Does smashing through feel weighty?
3. Knock out a whole ground floor (haymakers along it, or a boosted pass at floor height): the floors above should come down as pieces and break on landing.
4. Slam into a crowd from high up.
5. Set a terraced house on fire (F on the wooden floors) and watch it spread.

## What to send back
- The fps and "sim ms" numbers from the top-left corner: on a quiet street, during a collapse, and after a big massacre.
- What felt good, what felt off (speed, weight, camera, punch range), what you wanted to do and couldn't.
- Pick one: what should come first next: grab-and-throw, sound, police, or the first rival with quick-time clashes?
