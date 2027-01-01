# Working on cargo-arcanum

Arcanum draws Rust source as SVG and as a single offline HTML file. Start with [the reader’s guide](GUIDE.md#read-the-map) for the vocabulary and expected interactions. Use `cargo run --locked -- --list` to try the checkout.

## Where to work

- `src/source/` reads Rust and Cargo inputs, resolves calls and groups the graph. Counts are estimates from source. Several call sites between the same two functions share one thread.
- `src/art/` lays out and draws the map and call chart. `src/svg/` handles lettering. Keep a function’s sigil and colour consistent across scales.
- `src/viewer.rs` assembles the HTML, drawing, indexes and JavaScript. The viewer keeps one map in place as the reader zooms. Preserve offline use, vector print and SVG download.
- [`gallery/film/`](gallery/film/) holds the editable 48-second tour and its README preview. The [rebuild guide](gallery/film/README.md) covers the pinned projects, camera shots, captions, score and the poster on the wall.

Prefer small changes to the shared code over another rendering mode. Reproduce problems with a small Rust example before reaching for a whole workspace. Only check in generated HTML for the small public examples in [the gallery](gallery/). Keep private source, paths, screenshots and drawings out of Git.

## Checks

From the repository root, run the relevant checks in [Development](README.md#development). Respect `rust-version` in `Cargo.toml` and use the lockfile. For a regression, add a test at the layer where it is visible.

- [arcanum-viewer](.agents/skills/arcanum-viewer/SKILL.md) covers browser interactions, lazy detail, tracing, print and export.
- [arcanum-gallery](.agents/skills/arcanum-gallery/SKILL.md) covers the offline examples, SVG previews and pinned public projects. Rebuild the examples after viewer changes. Two SVGs depict this crate, so even a Rust refactor can change them.
