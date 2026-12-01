# Handover: the stylised look (ink) and lighter rendering

You chose stylised 3D. I took **ink** as the base: soft bands of light and inked outlines, with blood kept full red. It suits the "grounded and brutal" brief (comic-book violence, as in The Boys) and keeps wounds readable. Pixel stays available as an option. You said you're not home, so this is ready for whenever you are.

## Get it
The zip sent with this page (`Infringe-windows-0.0.1-<commit>.zip`): unzip it and run `Infringe.exe`. It is also on the branch `claude/determined-mendel-lgrxjy`.

## What changed
- **The look is part of the game now, not a test overlay:**
  - outlines from both silhouettes and creases (where a surface turns), fading with distance;
  - light in soft bands that never crush shadows to black;
  - strong reds (blood) untouched;
  - the sky left clean;
  - rain, mist, blood in flight and other effects draw on top of it.
- **Settings > Look:** Ink (default), Ink + pixel, Pixel, or Plain (the old look). F1 > Look switches it live.
- **Nights are a comic-book navy instead of black**, so the ink lines still read.
- **Anti-aliasing is FXAA instead of TAA.** TAA's jitter made thin outlines crawl.
- **Lighter rendering:**
  - The sun's shadows now cover 120 m in 2 splits; before, they covered 220 m in 4, so most of the city was redrawn into shadow maps four times a frame. In a slaughter scene that cut shadow draws from 3,631 to 1,339.
  - Flying gibs cast no shadows.
  - Bodies flung far away or behind you update their skeletons and wounds less often.
- From the round before (in case you haven't tried it yet): rivals fly after you, and they stand back up after a heavy hit instead of hanging stooped.

## What to try
1. Walk the city by day, at dusk and at night (F1 > World > Time of day), then with rain on (F1 > World > Weather). Do the outlines help or clutter? Is night readable?
2. Do a massacre up close. Does the gore still read as grounded and brutal, or does the style soften it?
3. Fight a rival (F1 > Rivals > Send one now), and switch Settings > Look between Ink, Ink + pixel and Plain.
4. **Performance (same as before):** in the busy scene, screenshot F3 with V-Sync off (F1 > Performance). Then compare a normal launch with `Infringe.exe --render-thread separate`, and switch F1 > Performance > Physics interpolation off and on.

## What to send back
- The look: keep ink? Thicker or thinner lines? More or less banding? Should the pixel option go?
- The F3 screenshot and the FPS from the two launches. With those I'll know what to cut next: render threading, body detail up close, or moving the per-body work (bones, wounds) into C++.
