# Music (2026-12-09)

The owner chose FreePD and OpenGameArt as sources. Eight CC0 tracks are in, two per layer (credits in `docs/CREDITS.md`):

- ship: Space Graveyard (TinyWorlds), Alien Spaceship Atmosphere (Kevin MacLeod, FreePD)
- explore: EmptyCity (yd), Cold Silence (Eponasoft)
- chase: The Hunt (Sudocolon), Assault (congusbongus)
- boss: Epic Boss Battle (Juhani Junkala), Determined Pursuit (Emma_MA)

FreePD.com closed in 2025; its catalogue survives at archive.org/details/freepd.

## How it plays
- Each was converted to 44.1 kHz OGG and loudness-matched with ffmpeg: ambient layers at -20 LUFS, action layers at -17, so a crossfade into a chase lifts a little. About 17 MB in all.
- **Streaming (`src/app/music.rs`).** macroquad decodes a whole track into memory on the main thread. With these eight that would mean about 500 MB of RAM and a 0.4 s freeze whenever a long track starts. rodio, cpal and tinyaudio can't be added: each claims the `alsa` native link that macroquad already holds. So on Windows a small WASAPI thread (after quad-snd's) streams OGG through lewton and WAV through hound. Starting a track takes under 1 ms. Other platforms fall back to macroquad's whole-file load.
- A layer picks a different track from last time each time it starts. The first pick is seeded from the clock.
- Fades are squared, so they sound even.
- Tests: `app::music::tests` (every track decodes at 44.1 kHz and loops; the mix is silent at gain 0 and audible above it).

## Needs the owner's ears
- Whether the picks suit each layer. Swap any track by replacing the file and its CREDITS line.
- Whether the loops are clean. Space Graveyard, Epic Boss Battle and Determined Pursuit are made to loop; the others may jump at the seam.
- How loud music is against the effects (Settings, Music, default 0.6).
- Whether music and sound effects stay in step (they play through two separate outputs).
