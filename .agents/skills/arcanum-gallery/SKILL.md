---
name: arcanum-gallery
description: Refresh and review cargo-arcanum’s offline HTML examples, SVG previews, public workspace WebPs and tour. Use after viewer changes, when Rust changes affect artwork or call counts, or when updating README examples and project captures.
---

# Refresh the gallery

Choose the relevant set below. Review `git status --short` first so you can distinguish your output from existing work.

## Local examples

Run `sh gallery/render.sh` from the checkout. Each [small example](../../../gallery/) pairs `gallery/<name>/<name>.rs` with the default `arcanum.html` in the same directory. The script also draws the SVGs in `gallery/previews/`. Two show the current crate. `arcanum.svg` is the constellation and `calls.svg` is the `art` call chart. The latter can change when one of its neighbours changes.

Review `git diff --stat -- gallery` and inspect affected drawings at fit and up close. Open the HTML files offline and check lettering, clipping, arrow direction and the legend. Fix the generator or source example and rerun the script. For changes to the examples also run `cargo test --locked --test gallery`. Repeating the render on the same source should give identical files.

## Public project images

Use [the gallery’s pinned revisions and example paths](../../../gallery/projects/README.md). Use checkouts named after the repositories, since a workspace directory can supply its title. Keep the large HTML files outside Git.

The [Pages test](../../../README.md#development) draws all the pinned projects, captures the site and guide images, then checks the hosted copies under the GitHub Pages subdirectory. Set `ARCANUM_PROJECTS` to a directory of clean, pinned checkouts, or omit it to fetch into temporary storage. Set `ARCANUM_PAGES_DIR` to a separate directory to keep an existing preview in `target/pages/`.

```sh
out=$(mktemp -d)
ARCANUM_PROJECTS="$projects" ARCANUM_PAGES_DIR="$out/site" ARCANUM_IMAGES="$out/images" \
    cargo test --release --locked --test browser -- --ignored --exact gallery::pages
```

Compare `$out/images/projects/` and `$out/images/previews/` with the corresponding WebPs in `gallery/`. To update the tracked images directly use `ARCANUM_IMAGES=gallery`. Chrome for Testing 151.0.7922.34 reproduced all 38 images byte for byte. If captures vary, check the browser version, font availability and whether all visible layers have loaded before changing the reference images.

When updating a specimen, verify its source links, counts and named example calls in both READMEs. Keep the distinction between call sites and distinct caller–callee pairs.

## Illustrated guide

[GUIDE.md](../../../GUIDE.md) supplies the text and picture captions for both GitHub and the gallery. Each picture table has a row of linked titles, a row of images linking to the same destinations and an optional caption row. The gallery stacks these on phones.

The same Pages test captures the overview images and close-ups from the interactive maps before building the guide. Use SVGs for examples of printable sheets and focused call charts. Check the clock trace, the Zola comparison and the two views of Harbour lights at phone width.

## Tour and wall poster

Use the [film guide](../../../gallery/film/README.md) when a change affects the shots, their captions or the orrery print. The tour uses the viewer directly. Refresh the inputs with `prepare.py` before judging the change. Check key frames in both orientations before rendering the full tour.

The README loop, both tour stills, wall scene and downloadable poster come from `render.py --preview`. Compare the SVG with a fresh **Selection** export of [`Orbit`](../../../gallery/orbits/arcanum.html#type=orrery::Orbit) in **Poster · A series** and **Ink**. Keep the large HTML inputs and high-resolution masters in `target/film/` or outside the repository.
