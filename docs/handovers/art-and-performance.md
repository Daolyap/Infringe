# Handover: art direction and performance (the call you asked for)

Your question (2026-12-01): performance is poor; should we switch to detailed pixel art, or some other style than realistic, given what I can and can't make?

## What your screenshot shows
- **50 fps, 20.5 ms a frame on average, GPU only 33 % busy.** The graphics card is waiting: what we draw is not what's slow. A simpler art style mostly saves GPU work, and GPU work isn't the limit.
- **"CPU process 18.7 ms, physics 19.1 ms" are not per-frame costs.** Godot reports the *worst* frame of the last second for those two, refreshed once a second. They add up to more than your whole average frame for that reason.
- **I rebuilt a scene like yours here** (night, rain, a rival, 56 cut-up dead, the city's crowd) and timed it without drawing: every script plus physics comes to about **4.6 ms a frame** on this cloud CPU (scripts ~3.4, physics ~1.2). Your 5600X is faster than that.
- So most of your 20 ms is engine work on the main thread around the drawing (preparing ~50 skinned bodies, lights and shadows, ~34,000 nodes, physics interpolation), plus spikes. I can't see that part here (no GPU), so the new F3 overlay measures it on your PC.

## The options
1. **Keep the realistic look, fix performance by engineering.** Keeps everything. But realistic art is where I'm weakest: I can't hand-model, and the MakeHuman bodies only go so far. That's why things look "placeholder".
2. **Stylised 3D (my recommendation).** Keep the engine, the 3D physics, the bodies, the gore and the city. Commit to a deliberate look that hides the limits instead of chasing realism: bold banded light and inked outlines, or 3D rendered low-res as chunky pixels (the "pixel art in 3D" look). Both suit what I do well: procedural geometry, shaders, pipelines. They make simple models look intended, and they're cheaper to draw. A real low-resolution render would also cut GPU cost a lot. Performance still needs the engineering plan below; style alone doesn't fix the CPU.
3. **Detailed 2D pixel art.** A rewrite from scratch, and a different game: no first-person city, flight or 3D ragdolls. Detailed pixel art means hand-drawn sprites and animation frames for every body, wound and gib, which is the thing I can do *least* well. Pixel-level gore like Noita runs on a custom C++ per-pixel engine, a project in itself. And it isn't automatically faster: 2D physics sandboxes slow down with many bodies too. **Not recommended.**

## Try the looks yourself (in this build)
**F1 > Look test > Art direction:**
- **As built**: what you have now.
- **Pixel art (240p, posterised)**: 3D rendered as chunky pixels with a limited palette.
- **Ink (banded light, outlines)**: graphic-novel shading with inked silhouettes.
- **Pixel + ink**: both.

This is a quick screen-space overlay, so it costs a little, and a chosen look would be built properly. Walk around the city, fight, look at gore at night and in rain. Tell me which one you'd want, or "none of these, more like X".

## Performance: what to run and send back
1. **F3** now shows per-frame numbers:
   - **Render CPU / GPU**: the renderer's own time per frame;
   - **Scripts**: our game code, total and the biggest systems;
   - the worst-in-a-second figures, now labelled as such.

   Screenshot F3 in the same busy scene as before (night, rain, dead around, a rival).
2. **Render on its own thread.** Launch from a command prompt in the game folder:

   ```
   Infringe.exe --render-thread separate
   ```

   This moves the drawing preparation off the main thread. Compare FPS against a normal launch in the same scene.
3. **F1 > Performance > Physics interpolation (compare)**: switch it off in the busy scene and watch FPS.
4. **F1 > Performance > V-Sync** off while you compare (V-Sync locks to 60/30 and hides differences).

With those numbers I'll know whether the fix is threading, fewer bodies drawn at full detail, fewer lights and shadows at night, or moving our hottest code to C++.

## Also in this build
- **Rivals no longer freeze in a stooped pose after a heavy hit.** Their heavy torso could hang folded over the legs, neither down (so they never got up) nor close enough to recover. Now a body on its feet re-anchors and stands back up within about a second.
- **Rivals fly.** When you fly, or stand on a roof well above them, they take off after you: pitched forward, heavy, steering after you. They ram you in the air (dodge it, V/Alt), smash through buildings in the way, and come down on you with a landing slam when you land.
