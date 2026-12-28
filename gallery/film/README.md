# Making the film

The camera follows real paths in the offline viewer. The star, sky, lettering and timing are part of the film. No screen recording, credentials or previous MP4 are needed to render it.

## Set up

Run from the Arcanum root with the project's Rust toolchain, Python 3.12, FFmpeg with libx264, Liberation Mono and a checkout of [cargo-semver-checks at this revision](https://github.com/obi1kenobi/cargo-semver-checks/tree/f7714a1c3ebfc1ba3e72af7515158df2fcaa8eff). Use a Python virtual environment if you like.

```sh
python3 -m pip install -r gallery/film/requirements.txt
python3 -m playwright install chromium
git clone https://github.com/obi1kenobi/cargo-semver-checks.git ../cargo-semver-checks
git -C ../cargo-semver-checks checkout --detach f7714a1c3ebfc1ba3e72af7515158df2fcaa8eff
python3 gallery/film/prepare.py ..
```

Pass the directory containing the example checkout to `prepare.py`. It runs this copy of Arcanum and writes the drawings to `target/film/inputs`. Repeat this step after changing the generator. Chromium loads the files offline.

## Render

```sh
python3 gallery/film/render.py --frames 0 7.5 11 15 17.5 22
python3 gallery/film/render.py --size draft
python3 gallery/film/render.py
python3 gallery/film/render.py --preview
python3 gallery/film/render.py --size hd --portrait
```

Check the output in `target/film` before copying the web MP4 and the two WebPs to this folder. The draft runs at 24 fps. The web, HD and 4K cuts run at 60 fps. Use `--size 4k` for the large master. Rendering streams frames directly to FFmpeg. Nothing in this folder is overwritten.

## Edit

- [stage.js](src/stage.js) loads the two maps and checks the [two calls from main](https://github.com/obi1kenobi/cargo-semver-checks/blob/f7714a1c3ebfc1ba3e72af7515158df2fcaa8eff/src/main.rs#L94-L131) to `all_queries`. If the layout changes, check the close-ups in both orientations.
- [motion.js](src/motion.js) moves the camera and sets the distance travelled along the call.
- [film.js](src/film.js) sets the titles, timing, star and shutter. [art.js](src/art.js) draws the background, ornaments and typography.
- [teaser.js](src/teaser.js) makes an eight-second loop and a matching still for reduced motion.
- [thread.m4a](src/thread.m4a) is the original AI-generated instrumental score. Update the English and Canadian French captions beside the MP4 if the edit changes.
