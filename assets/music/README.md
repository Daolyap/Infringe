# Music

Drop OGG or WAV tracks into these folders. The game streams them from disk (only the track playing is open, a few hundred KB of memory however long it is) and crossfades between them by intensity:

- `ship/`: the hub, menus and debriefs.
- `explore/`: in the town, while nobody is after you.
- `chase/`: two or more stars, or an A style rank or better.
- `boss/`: while a supe, a Warden or Hale is fighting you.

A folder can hold several tracks; one is picked at random each time that layer starts. Loop-friendly tracks work best. Use 44.1 kHz (other rates are resampled, less cleanly). To match the others, convert and loudness-match with ffmpeg: `-af loudnorm=I=-20` for ship and explore, `I=-17` for chase and boss, then `-c:a libvorbis -q:a 4`. Every track needs a line in `docs/CREDITS.md` with its source and licence (CC0, or a licence the owner has approved).
