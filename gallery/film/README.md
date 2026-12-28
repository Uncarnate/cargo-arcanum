# Making the Arcanum films

| Film | Captions |
| --- | --- |
| [A Rust workspace tour · 48 seconds](arcanum-tour.mp4?raw=true) | [English](arcanum-tour.en.vtt) · [Français (Canada)](arcanum-tour.fr-CA.vtt) |
| [Follow a Call · 24 seconds](follow-a-call.mp4?raw=true) | [English](follow-a-call.en.vtt) · [Français (Canada)](follow-a-call.fr-CA.vtt) |

The tour dives into Bevy, finds `World::new` and lights up its callers. This shot uses `--workspace --tests` to include the many tests that create a world. It follows one thread across the two targets of cargo-semver-checks, then looks at a public method on the [orrery](../orbits/orbits.rs). The [ink poster](orrery-ink.svg?raw=true) is the sheet you see on the wall. [Print one from your own code](../../README.md#print-a-wall-poster).

The camera reads the paths, labels and sigils from Arcanum’s offline viewer. The star, search animation, titles and room belong to the films. Both MP4s include the two caption tracks and an original instrumental score. You can rebuild them from source without the previous movies or a screen recording.

## Set up

Run from the Arcanum root with the project’s Rust toolchain, Git, Python 3.12, FFmpeg with libx264 and Liberation Mono. In a Python virtual environment, run

```sh
python3 -m pip install -r gallery/film/requirements.txt
python3 -m playwright install chromium
```

Prepare a directory of public examples at the [same revisions as the gallery](../projects/README.md#make-the-interactive-files). If you already have those checkouts, pass their parent directory to `prepare.py` and skip the clones.

```sh
git clone --filter=blob:none --no-checkout https://github.com/obi1kenobi/cargo-semver-checks.git ../cargo-semver-checks
git -C ../cargo-semver-checks checkout --detach f7714a1c3ebfc1ba3e72af7515158df2fcaa8eff
git clone --filter=blob:none --no-checkout https://github.com/bevyengine/bevy.git ../bevy
git -C ../bevy checkout --detach 257d66e43afe776153eedb680bbf9171cd712f27
python3 gallery/film/prepare.py ..
```

For just *Follow a Call* and the README previews, skip the Bevy checkout and use `python3 gallery/film/prepare.py .. --short`. Preparation checks each revision and draws the inputs in `target/film/inputs`. Run it again after changing Arcanum or the examples. Chromium reads the files offline.

## Render

Inspect key frames and a small draft first. Times are in seconds. Add `--portrait` to check the phone composition.

```sh
python3 gallery/film/render.py --frames 0 6 9 13 15.5 22 27 31.3 34.6 39 42.68 46
python3 gallery/film/render.py --size draft
python3 gallery/film/render.py --short --frames 5.8 11 17.5 22
```

The renderer streams frames to FFmpeg. Output goes to `target/film`, leaving the tracked files alone. Drafts run at 24 fps. The web, HD and 4K cuts run at 60 fps.

```sh
python3 gallery/film/render.py
python3 gallery/film/render.py --short
python3 gallery/film/render.py --preview
python3 gallery/film/render.py --size hd --portrait
python3 gallery/film/render.py --size 4k
```

Check the web films with sound, both subtitle tracks, the preview loop, its still for reduced motion and the poster. Then copy the reviewed files back. Keep the larger masters outside Git.

```sh
cp target/film/arcanum-tour.mp4 target/film/follow-a-call.mp4 gallery/film/
cp target/film/follow-a-call.webp target/film/follow-a-call-still.webp gallery/film/
cp target/film/orrery-poster.webp target/film/orrery-ink.svg gallery/film/
```

## Edit a shot

- **0–24 s** · [workspace.js](src/workspace.js) finds the two Bevy rings and the function, then fits its traces. Watch the rim of `bevy_ecs` at 2–3 seconds and the function names around `World` at 13–14 seconds. Both should come into focus gradually. Check the name, signature and caller count against the captions after updating Bevy.
- **24–32 s** · [tour.js](src/tour.js) condenses [Follow a Call](src/film.js). [stage.js](src/stage.js) checks the [two calls in main](https://github.com/obi1kenobi/cargo-semver-checks/blob/f7714a1c3ebfc1ba3e72af7515158df2fcaa8eff/src/main.rs#L94-L131) and measures their shared thread. [motion.js](src/motion.js) frames the endpoints. Check that the star lands on `all_queries` after a layout change.
- **32–48 s** · [poster.js](src/poster.js) follows the ticks over `velocity`, then asks the viewer for colour and ink proofs. Check the full sheet at 39 and 40 seconds. The ink proof also goes into the frame and the README.
- **Across both films** · [art.js](src/art.js) draws the sky and lettering. [teaser.js](src/teaser.js) animates the eight-second README loop. [tour.m4a](src/tour.m4a) and [thread.m4a](src/thread.m4a) are the reusable AI-generated scores. Update the WebVTT files beside each movie when the timing changes.

### Change the room

The renderer uses [a prepared set](src/room.webp), with a blank sheet of A2 paper. Only changes to the room itself require Blender. To rebuild it with Blender 4.3, run

```sh
blender --background --factory-startup -t 4 --python-exit-code 1 -P gallery/film/src/room.py -- target/film/room.webp 3600 128
```

The last two arguments control width and samples. Use `640 5` for a quick check. If you move the frame or camera in [room.py](src/room.py), match the page coordinates in [poster.js](src/poster.js). Review the result before copying it to `gallery/film/src/room.webp`.
