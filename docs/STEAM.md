# Getting Infringe onto Steam

Everything here is preparation. Nothing in the repository creates a store page, uploads a
build or spends money. Those steps need the owner, a Steamworks account and the
Steam Direct fee, and each is marked **OWNER** below.

## 1. Build what ships

```bash
tools/release
```

That runs the tests, builds Windows and Linux, and stages `build/release/Infringe-<version>-<os>/`
(the game, `assets/music/`, `CREDITS.md`, `LICENSE.txt`, `README.txt`), with a zip of each.
Sound effects are compiled in; only the music sits beside the exe. The version comes from
`Cargo.toml`, so bump it there first.

Saves live in the user's data folder (`%APPDATA%\Infringe`), never in the install folder, so
Steam can replace the install on update. Steam Cloud can sync that folder: in Steamworks, add an
Auto-Cloud rule for `WinAppDataRoaming/Infringe/*.json` (**OWNER**).

## 2. Steamworks setup (**OWNER**)

1. Pay the Steam Direct fee and create the app; Steamworks gives an App ID and depot IDs.
2. Fill those into `tools/steam/app_build.vdf` and `tools/steam/depot_*.vdf` (replace
   `APP_ID`, `WINDOWS_DEPOT_ID`, `LINUX_DEPOT_ID` and `VERSION`).
3. Upload with SteamCMD from the repository root, after `tools/release`:
   `steamcmd +login <builder> +run_app_build tools/steam/app_build.vdf +quit`.
   `SetLive` is empty on purpose: a build goes live only when the owner sets it in Steamworks.
4. Launch options: `Infringe.exe` (Windows), `infringe` (Linux). No arguments.

## 3. Achievements

`src/sim/achieve.rs` lists 24. Each `id` is meant to be the Steamworks **API name**: create
them in Steamworks with the same ids, names and descriptions (the six story ones are "hidden").
They unlock at the debrief today and are stored in the profile (`Profile::achievements`).

Hooking up Steam itself is one small change when an App ID exists: add the `steamworks`
crate, initialise it in `app::main`, and in `App::finish`, where `achieve::unlock` returns the
new ones, call `user_stats().achievement(id).set()` then `store_stats()`. On start, also set
every id already in `Profile::achievements`, so saves from before Steam carry over. That needs
the Steamworks SDK redistributable (`steam_api64.dll`) next to the exe, which is why it is not
in the build yet.

## 4. Store page material

- **Trailer**: in game, F2 hides the HUD and F6 starts or stops recording the game's own
  640x360 frames to `trailer/take_<time>/` (beside where the game was started). Turn a take into
  video with
  `ffmpeg -framerate 60 -i f_%05d.png -vf scale=1920:1080:flags=neighbor -pix_fmt yuv420p take.mp4`.
  The sandbox (Free Descent, Toys: OUT) sets up shots: drop a supe, a crowd, rupture the gas
  main, change the hour and the weather, god mode.
- **Screenshots**: `--shot <scenario>` renders headless at any scale (see CLAUDE.md), e.g.
  `--scale 3` gives 1920x1080.
- **Capsule art and screenshots**: `tools/store` renders them from the engine into
  `build/store/`: header 920x430, small 462x174, main 1232x706, vertical 748x896, library
  capsule 600x900, library hero 3840x1240 (no text, as Steam asks), library logo 1280x720
  (transparent), page background 1438x810, and eight 1920x1080 screenshots. Each capsule is a
  scene from the game cropped close and scaled up with hard pixels, the logo over it. Change
  the scenes and framing in `src/app/store.rs` (`ARTS`). Check Steamworks' current asset sizes
  before uploading (**OWNER**).
- **Icon**: `infringe --icon assets/icon` writes the PNGs and the `.ico` (the exe already
  embeds it). Steam's client icon (32x32 `.ico`) and community icon (184x184) can be cut from
  `assets/icon/`.
- **Content survey**: the game has frequent, detailed gore and violence against civilians; no
  sexual content. Answer the Steam mature content survey honestly (**OWNER**); expect an adult
  content notice.

## 5. Platforms

- Windows is the target. Controller: XInput (Xbox pads) works in menus and play.
- Steam Deck: there is a 1280x800 window size in Settings, and the pad works through Steam
  Input's Xbox layout. It needs testing on a Deck before claiming "Deck Verified".
- Linux builds and runs; test it before ticking the Linux box.

## 6. Crashes

A crash writes `crash.log` beside the saves (`%APPDATA%\Infringe\crash.log`) with the version,
the thread and a backtrace, and on Windows shows a message box saying where it is. Ask players
to attach it to bug reports. `Infringe.exe --crash-test` checks it works.

## 7. Before pressing anything public

- `cargo test --release` passes and `tools/release` finishes.
- Play the practice descent and the first act on a clean profile.
- Every asset has a line in `docs/CREDITS.md` (all CC0).
- The owner decides the price, the release date and the "Coming Soon" page.
