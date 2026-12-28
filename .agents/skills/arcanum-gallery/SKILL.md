---
name: arcanum-gallery
description: Refresh and review cargo-arcanum’s offline HTML examples, SVG previews, public workspace WebPs and films. Use after viewer changes, when Rust changes affect artwork or call counts, or when updating README examples and project captures.
---

# Refresh the gallery

Choose the relevant set below. Review `git status --short` first so you can distinguish your output from existing work.

## Local examples

Run `sh gallery/render.sh` from the checkout. Each [small example](../../../gallery/) pairs `gallery/<name>/<name>.rs` with the default `arcanum.html` in the same directory. The script also draws the SVGs in `gallery/previews/`. Two show the current crate. `arcanum.svg` is the constellation and `calls.svg` is the `art` call chart. The latter can change when one of its neighbours changes.

Review `git diff --stat -- gallery` and inspect affected drawings at fit and up close. Open the HTML files offline and check lettering, clipping, arrow direction and the legend. Fix the generator or source example and rerun the script. For changes to the examples also run `cargo test --locked --test gallery`. Repeating the render on the same source should give identical files.

## Public project images

Use [the gallery’s pinned revisions and example paths](../../../gallery/projects/README.md). Use checkouts named after the repositories, since a workspace directory can supply its title. Keep the large HTML files outside Git.

To exercise the current generator, set `projects` to the parent of those checkouts and run the following from the Arcanum root. The last command uses Python Playwright with Chromium and writes the tracked WebPs beside `capture.py`.

```sh
out=$(mktemp -d)
draw_arcanum_project() {
    cargo run --locked --release -- "$@"
}
draw_arcanum_project --manifest-path "$projects/cargo-semver-checks/Cargo.toml" -o "$out/cargo-semver-checks.html"
draw_arcanum_project --manifest-path "$projects/cargo-semver-checks/Cargo.toml" --view calls --item SemverQuery::all_queries -o "$out/cargo-semver-checks-all-queries.html"
for project in bevy rust-analyzer ripgrep
do
    draw_arcanum_project --workspace --manifest-path "$projects/$project/Cargo.toml" -o "$out/$project.html"
done
draw_arcanum_project --workspace --tests --manifest-path "$projects/bevy/Cargo.toml" -o "$out/bevy-with-tests.html"
python3 gallery/projects/capture.py "$out"
```

For a comparison without overwriting the tracked images, copy `capture.py` into a temporary directory and run that copy against the same HTML folder. Compare the results with `gallery/projects/*.webp`. Playwright 1.62.0 with Chromium 151.0.7922.34 reproduced the current set byte for byte. If captures vary, check the browser version, font availability and whether all visible layers have loaded before changing the reference images.

When updating a specimen, verify its source links, counts and named example calls in both READMEs. Keep the distinction between call sites and distinct caller–callee pairs.

## Films and the wall poster

Use the [film guide](../../../gallery/film/README.md) when a change affects the shots, their captions or the orrery print. The movies use the viewer directly. Refresh the inputs with `prepare.py` before judging the change. Check key frames in both orientations before rendering a full film.

The README loop, reduced-motion still, wall scene and downloadable poster come from `render.py --preview`. Compare the SVG with a fresh **Selection** export of the orrery in **Poster · A series** and **Ink**. Keep the large HTML inputs and high-resolution masters in `target/film/` or outside the repository.
