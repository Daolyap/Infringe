# Handover: put the owner's Freesound picks into the game (2026-12-09)

The owner has marked every candidate on the sound picks page (artifact https://claude.ai/artifact/5wNEEaYaEExDN4LWxzaWzr, db collection `picks`, one doc per event `{keep, drop, note}`). Next: bring the kept Freesound sounds into `assets/sfx`, wire them up, and credit them. Read the `picks` collection with ArtifactData first in case anything changed since this was written.

## The picks (as of 2026-12-09 09:46 UTC)

Older OpenGameArt sounds already in the game stay as they are: keep what's there, and remove any file now marked drop. Only these four events change:

| Event | Keep (new, from Freesound) | Keep (already in game) | Drop |
|---|---|---|---|
| `punch_hit` | `punch_10_216772`, `body_fall_2_160740`, `kick_001_648890` | `meat01`, `meat02` | `squish_splat`, `kamen_rider_style_smac_770176`, `hit_punch_cloth_pillow_561655`, `hit_punch_cloth_pillow_561649`, `punch2_411693` |
| `shatter` (wall rip) | `pieceofconcrete01_194688`, `pieceofconcrete02_194687`, `concrete_smash_522098`, `concrete_smash_2_522099`, `smashed_demolished_bri_829103` | `metal_fall`, `thud3` | `wood_hit`, `fall_debris_crash_703248`, `vintage_debris_smash_848472` |
| `siren` | `uk_ambulance_siren_pas_277508`, `alrmsirn_ambulance01_i_699743`, `distant_ambulance_sire_469363`, `ambulance_siren_184623`, `firetrucks_with_sirens_835729` | none | `storm`, `wail`, `washington_siren_75490` |
| `stinger_corrupt` | `deep_metal_hit_1a_636879`, `deep_metal_hit_2_636877`, `dissonant_sting_5_578363`, `sound_design_elements_755054` | none | `crunch03`, `deep1`, `deep4`, `sound_design_elements_749465`, `long_hit_reverb_685732`, `dramatic_heavens_feel_846940` |

The number at the end of each name is the Freesound sound id. Source, author, licence and duration for every candidate: `docs/sound-candidates-freesound.json`.

## Getting the files
Two ways; both give the same audio.
1. **From the picks page.** The processed files are published with it at `sfx/<event>/<name>.ogg`. Use `Artifact` `read` with `url` and `paths` (for example `sfx/punch_hit/punch_10_216772.ogg`). They have already been trimmed and levelled.
2. **From Freesound by id.** `GET /apiv2/sounds/<id>/?fields=previews` with `Authorization: Token <key>`, then download `previews["preview-hq-ogg"]`. Then process each the way the page's files were:
   - trim leading silence: `silenceremove=start_periods=1:start_threshold=-50dB`;
   - set the peak to -1 dB: measure with `volumedetect`, then `volume=<-1 - max>dB`;
   - encode: `-ar 44100 -c:a libvorbis -q:a 6`.

**API key gotcha.** In the old environment the saved freesound.org network secret was broken (saved without the `Token ` prefix), and the proxy put it on every request to `freesound.org`, so the API refused them. The workaround was to call `https://www.freesound.org/apiv2/...` with the key in an `Authorization: Token` header. `tools/freesound_search.py` already does this (key from the `FSK` env var). If the owner has fixed the secret, plain `freesound.org` works too. Never write the key into a file or commit.

## Wiring it up
- Copy the keeps to `assets/sfx/<event>/<name>.ogg` and delete files marked drop.
- Regenerate `src/sfx_files.rs`: keeps only, every file embedded, same format.
- Update its header comment: the siren and stinger now have picks.
- `punch_hit` and `shatter` just get more variants; the bank already picks one at random each time.
- **Siren.** The owner kept five recordings, but the siren is a single loop (`sfx.rs`, which `siren_wav()` currently synthesises).
  - Cut each kept recording to a clean loop of about 4-8 s: steady two-tone, no doppler, crossfaded at the seam. Pass-by recordings need their steady middle.
  - Pick one loop per descent at random, so the town keeps one voice per visit.
  - Keep `siren_wav()` as a fallback only if the bank is missing.
  - The owner hasn't heard the loops: render them onto the picks page as a new "siren loops" strip for a final keep/drop.
- **stinger_corrupt** currently has no files. Its cues are harvesting, absorbing a rival and making a thrall. Add it to the bank and check the `Cue`s that should play it in `sfx.rs` (search for `stinger_corrupt`).
- Mark the new files "in game" on the picks page by updating its `EV` list, and republish it to the same URL.

## Credits (required)
Add a line to `docs/CREDITS.md` for every kept Freesound sound: title, author, Freesound URL, licence. Three keeps are **CC-BY 3.0** and must be credited by name in the game's credits as well:
- `punch 10.aif` by CastIronCarousel (freesound.org/people/CastIronCarousel/sounds/216772), CC-BY 3.0
- `body-fall-2.wav` by CosmicEmbers (freesound.org/people/CosmicEmbers/sounds/160740), CC-BY 3.0
- `UK ambulance siren pass by.wav` by kwahmah_02 (freesound.org/people/kwahmah_02/sounds/277508), CC-BY 3.0

The rest are CC0 (credit anyway, as a courtesy): AudioPapkin (648890, 755054), kingsrow (194688, 194687), magnuswaker (522098, 522099), Squirrel_404 (829103), InMotionAudio (699743), brunoboselli (469363), LanDub (184623), RutgerMuller (835729), MathewHenry (636877, 636879), nomiqbomi (578363). Exact titles and URLs: `docs/sound-candidates-freesound.json`.

## Done means
- `cargo test --release` passes and `tools/release` produces the Windows package.
- Listening isn't possible in the container: check by loading the bank under `xvfb-run -a target/release/infringe` (no panic) and checking `sfx_files.rs` lists every keep.
- The picks page shows the new files as "in game" and has a siren-loops strip for the owner.
- Commit with the session trailer and push to the session branch and `main`.
- Tell the owner what to listen for in game: punches on people, ripping lumps out of walls (RMB on a wall), a police chase, harvesting (E on someone held).
- Remind the owner to regenerate the Freesound key: it was pasted into the previous chat.
