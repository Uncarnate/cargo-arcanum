# Making the Arcanum tour

[Watch the 48-second tour](https://uncarnate.github.io/cargo-arcanum/#tour) · [Landscape MP4](arcanum-tour.mp4?raw=true) · [Portrait MP4](arcanum-tour-portrait.mp4?raw=true)

The gallery picks the cut that fits your screen when you open the tour. Turning your phone during playback keeps the current cut. Both versions include [English captions](arcanum-tour.en.vtt) and [French subtitles](arcanum-tour.fr-CA.vtt) (Français du Canada).

The tour dives into Bevy, finds `World::new` and lights up its callers. This shot uses `--workspace --tests` to include the many tests that create a world. Follow one thread across the two targets of cargo-semver-checks, then visit the [harbour](https://uncarnate.github.io/cargo-arcanum/beacons.html#module=harbour) to see how the parameters of `lights()` relate to the `Beacon` trait.

The tour ends with the [orrery’s `Orbit` type](https://uncarnate.github.io/cargo-arcanum/orbits.html#type=orrery::Orbit). The [ink poster](orrery-ink.svg?raw=true) is the sheet you see on the wall. [Print one from your own code](../../GUIDE.md#print-a-wall-poster).

The camera reads the paths, labels and sigils from Arcanum’s offline viewer. The film adds the travelling star, search animation, titles, room and an original instrumental score. You can rebuild the tour from source without a screen recording.

## Set up

Run from the Arcanum root with the project’s Rust toolchain, Git, Chrome or Chromium, Python 3.12, FFmpeg with libx264 and Liberation Mono. The [frame renderer](frames.rs) uses the same [thirtyfour setup](../../README.md#development) as the viewer tests. Only `--preview` needs Pillow. Install it in a Python virtual environment.

```sh
python3 -m pip install -r gallery/film/requirements.txt
```

Prepare a directory of public examples at the [same revisions as the gallery](../projects/README.md#make-the-interactive-files). If you already have those checkouts, pass their parent directory to `prepare.py` and skip the clones.

```sh
git clone --filter=blob:none --no-checkout https://github.com/obi1kenobi/cargo-semver-checks.git ../cargo-semver-checks
git -C ../cargo-semver-checks checkout --detach f7714a1c3ebfc1ba3e72af7515158df2fcaa8eff
git clone --filter=blob:none --no-checkout https://github.com/bevyengine/bevy.git ../bevy
git -C ../bevy checkout --detach 257d66e43afe776153eedb680bbf9171cd712f27
python3 gallery/film/prepare.py ..
```

Preparation checks each revision and draws the inputs in `target/film/inputs`. Run it again after changing Arcanum or the examples. Chromium reads the files offline. For just the tour stills, README loop and poster, skip the Bevy checkout and use `python3 gallery/film/prepare.py .. --preview`.

## Render

Inspect key frames and a small draft first. Times are in seconds. Add `--portrait` to check the phone composition.

```sh
python3 gallery/film/render.py --frames 0 2 6 9.5 13 15.5 19 22 25 26 27.4 31 32.3 36 39 42.68 46
python3 gallery/film/render.py --size draft
```

The renderer streams frames to FFmpeg. Output goes to `target/film`, leaving the tracked files alone. Drafts run at 24 fps. Web, HD and 4K exports run at 60 fps.

```sh
python3 gallery/film/render.py
python3 gallery/film/render.py --portrait
python3 gallery/film/render.py --preview
python3 gallery/film/render.py --size hd
python3 gallery/film/render.py --size hd --portrait
python3 gallery/film/render.py --size 4k
```

Check both web cuts with sound and captions. The `--preview` command makes both video stills, the README loop and the poster. Copy the reviewed files back and keep the larger masters outside Git.

```sh
cp target/film/arcanum-tour.mp4 target/film/arcanum-tour.webp target/film/arcanum-tour-still.webp gallery/film/
cp target/film/arcanum-tour-portrait.mp4 target/film/arcanum-tour-portrait-still.webp gallery/film/
cp target/film/orrery-poster.webp target/film/orrery-ink.svg gallery/film/
```

## Edit a shot

- **0–16 s** · [workspace.js](src/workspace.js) finds the two Bevy rings and the function, then fits its traces. Watch the rim of `bevy_ecs` at 2 seconds and the function names around `World` at 9–10 seconds. Both should come into focus gradually. Check the name, signature and caller count against the captions after updating Bevy.
- **16–24 s** · [stage.js](src/stage.js) checks the [two calls in main](https://github.com/obi1kenobi/cargo-semver-checks/blob/f7714a1c3ebfc1ba3e72af7515158df2fcaa8eff/src/main.rs#L94-L131) and traces their shared thread from the free function’s sigil into the `SemverQuery` diamond. [thread.js](src/thread.js) draws the star and [motion.js](src/motion.js) follows it across the rims. Check that it stays in frame as `query` comes into view and reaches `all_queries` at 22 seconds.
- **24–34 s** · [harbour.js](src/harbour.js) turns on **Show signature** for `lights()`, then selects `Beacon`. Follow the glints to `Lighthouse` and `Buoy` at 26 and 27.4 seconds. The same two diamonds should have dotted outlines at 31 and 32.3 seconds.
- **34–48 s** · [poster.js](src/poster.js) follows the ticks over `velocity`, then asks the viewer for colour and ink proofs of `orrery::Orbit`. Check the full sheet at 39 and 40 seconds. The ink proof also goes into the frame and the README.
- **Throughout the tour** · [tour.js](src/tour.js) handles the transitions. [art.js](src/art.js) draws the sky and lettering. [teaser.js](src/teaser.js) uses a fixed camera on the cross-crate call for the eight-second README loop. The [instrumental score](src/tour.m4a) was AI-generated. Update both WebVTT files when the timing changes.

### Change the room

The renderer uses [a prepared set](src/room.webp), with a blank sheet of A2 paper. Only changes to the room itself require Blender. To rebuild it with Blender 4.3, run

```sh
blender --background --factory-startup -t 4 --python-exit-code 1 -P gallery/film/src/room.py -- target/film/room.webp 3600 128
```

The last two arguments control width and samples. Use `640 5` for a quick check. If you move the frame or camera in [room.py](src/room.py), match the page coordinates in [poster.js](src/poster.js). Review the result before copying it to `gallery/film/src/room.webp`.
