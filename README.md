# cargo-arcanum

Turn Rust source into a spell circle. Zoom into a module, follow a call across crates, or print your favourite part of the map as a wall poster.

<a href="gallery/film/arcanum-tour.mp4?raw=true">
  <picture>
    <source media="(prefers-reduced-motion: no-preference)" srcset="gallery/film/follow-a-call.webp">
    <img src="gallery/film/follow-a-call-still.webp" alt="Watch the Arcanum tour. A gold star follows the thread from main to SemverQuery::all_queries in cargo-semver-checks.">
  </picture>
</a>

[Watch the tour with sound (48 seconds, MP4)](gallery/film/arcanum-tour.mp4?raw=true) · [Captions and film source](gallery/film/)

## Try it

Start with [the clock](gallery/clock/arcanum.html?raw=true). Download the HTML file and open it in a browser. Each [small example](gallery/) pairs a Rust source file with the interactive drawing it produces.

With Rust 1.98 or newer, install from Git or run `cargo install --path . --locked` from a checkout.

```sh
cargo install --locked --config net.git-fetch-with-cli=true --git https://github.com/Uncarnate/cargo-arcanum.git
```

In your Rust project, run

```sh
cargo arcanum
```

Open **`arcanum.html`** in your browser. The whole map works offline. Zoom into a circle or press `/` to find a function. Use `↓` and `↑` to browse matches. Press Enter to visit a function and Enter again to open its calls. Choose **Trace** beside a name to see the whole thread.

## Read the map

| [A constellation of this crate](gallery/previews/arcanum.svg) | [The calls inside a clock](gallery/clock/clock.rs) |
| --- | --- |
| [![Module circles with submodules inscribed inside them](gallery/previews/arcanum.svg)](gallery/previews/arcanum.svg) | [![The functions of a clock connected to their callers](gallery/previews/clock.svg)](gallery/previews/clock.svg) |

A dot marks the caller and an arrow points to the callee. Each curve takes the caller’s colour. Repeated calls from one function to another share a curve. Select it to see how many **call sites** appear in the source. On the small child maps, the dot and arrow appear when you select the curve. Busy areas use finer lines to keep neighbouring paths distinct.

Select a module or crate to see its incoming and outgoing calls. The highlights stop at the rim so you can still read the circles inside. **Shift-click** a thread to trace one call through the rings while keeping the module selected. In **Find**, use **Shift+Enter** to pin another function without moving the map.

Hover over a thread to read both names above the zoom controls. Click or tap to pin it and dim the surrounding artwork. Open the names at the bottom right to **Show trace**, **Zoom to caller** or **Zoom to callee**.

Open a function to see how many functions call it (**Called by**) and how many it calls (**Calls**). Long lists start folded. Choose a name to visit that function, **Trace** to follow one call or **Show traces** to see them all together.

To explore the example on the left without installing anything, run `cargo run --locked` from this checkout. Select `art`, open its details and choose **Zoom here**. Zoom farther into `glyph` to see the functions inside. **Find** (`/`) can take you straight to `art::glyph::glyph`.

| What to draw | Command |
| --- | --- |
| A project without its tests | `cargo arcanum` |
| The same project with unit and integration tests | `cargo arcanum --tests -o with-tests.html` |
| A standalone source file | `cargo arcanum gallery/clock/clock.rs -o clock.html` |
| Available item paths | `cargo arcanum --list` |
| The modules and calls inside `art` | `cargo arcanum --item art -o art.html` |
| One item with its direct callers and callees | `cargo arcanum --item main --view calls -o neighbours.html` |
| The syntax of a function or type | `cargo arcanum --item main -o seal.html` |

Projects and modules open as constellations. An individual function or type opens on its syntax. Use `--view calls` with an item to include its direct callers and callees. You can also request `--view seal` to see a module’s syntax. The same sigils, spokes and bands appear at each scale. Whole projects always use Constellation. There is no function limit on a map or a focused call chart.

### cargo-semver-checks

| [Inside the library](gallery/projects/cargo-semver-checks-lib.webp) | [Calls around `SemverQuery::all_queries`](gallery/projects/cargo-semver-checks-all-queries.webp) |
| --- | --- |
| [![Eleven circles inside the cargo-semver-checks library](gallery/projects/cargo-semver-checks-lib.webp)](gallery/projects/cargo-semver-checks-lib.webp) | [![A thread from main at the top left leads to all_queries in the centre](gallery/projects/cargo-semver-checks-all-queries.webp)](gallery/projects/cargo-semver-checks-all-queries.webp) |

Why does the thread from `main` to `all_queries` say **×2**? In [cargo-semver-checks](https://github.com/obi1kenobi/cargo-semver-checks/tree/f7714a1c3ebfc1ba3e72af7515158df2fcaa8eff), [`--list`](https://github.com/obi1kenobi/cargo-semver-checks/blob/f7714a1c3ebfc1ba3e72af7515158df2fcaa8eff/src/main.rs#L94-L99) loads the lints to list them all. [`--explain`](https://github.com/obi1kenobi/cargo-semver-checks/blob/f7714a1c3ebfc1ba3e72af7515158df2fcaa8eff/src/main.rs#L126-L131) loads them to look up one ID. Both paths call the [same library function](https://github.com/obi1kenobi/cargo-semver-checks/blob/f7714a1c3ebfc1ba3e72af7515158df2fcaa8eff/src/query.rs#L173-L191), so two call sites share one curve.

To follow the route in [Follow a Call (24 seconds, MP4)](gallery/film/follow-a-call.mp4?raw=true), [draw the package](gallery/projects/README.md#make-the-interactive-files) at that revision. Press `/`, search for `cargo_semver_checks_bin::main` and press Enter twice. Expand **Calls (13)** and choose **Trace** beside `all_queries ×2`. Browser Back returns to the list. The travelling star is part of the film.

For the close-up on the right, run this command in the same checkout.

```sh
cargo arcanum --view calls --item SemverQuery::all_queries -o all-queries.html
```

### Cargo workspaces

| [Bevy](gallery/projects/README.md#bevy) | [rust-analyzer](gallery/projects/README.md#rust-analyzer) | [ripgrep](gallery/projects/README.md#ripgrep) |
| --- | --- | --- |
| [![The Bevy workspace](gallery/projects/bevy.webp)](gallery/projects/bevy.webp) | [![The rust-analyzer workspace](gallery/projects/rust-analyzer.webp)](gallery/projects/rust-analyzer.webp) | [![The ripgrep workspace](gallery/projects/ripgrep.webp)](gallery/projects/ripgrep.webp) |

Run `cargo arcanum --workspace -o workspace.html`. Each workspace member gets a hexagon. Zoom into a package with several targets to see a smaller hexagon for each target. Modules are round. A thread between packages means Arcanum resolved a call across that boundary. A dependency declaration alone draws no thread.

To reproduce the tour’s view of [Bevy](gallery/projects/README.md#bevy), run `cargo arcanum --workspace --tests`. Including tests brings the caller count for `World::new` from 6 to 748 at the revision in the gallery.

### Inside a constellation

**Read the counts.** Bigger circles contain more functions, including methods and descendants. A circle’s call count includes sites with both ends inside it. The total at the top of the drawing also includes calls between circles.

**Read the neighbourhood.** Modules or crates that share many threads tend to sit close together. Each extra thread adds a little less pull. Six functions calling the same neighbour pull harder than one function making the same call six times. A busy pair can still sit far apart when several neighbours compete for space.

**Look inside a large module.** Its small circles represent children. A chain of single children can share a title such as `sky::north`. Zoom in to see their own modules and functions. The circles stay in place and the threads keep crossing their rims at the same points.

**Internal calls** curve between function sigils. Each distinct caller–callee pair has a path. Repeated calls at different sites share it. A loop returns to the same function. Many paths meeting at one function can look like a wash of colour. Select the circle and open **Internal calls** to trace an individual pair.

**Each function gets a spoke**, including functions with no calls. Longer names get longer strokes. Select a spoke or find the name under **Functions**. Choose **Zoom to function** to see its sigil and read the name.

**Gold ticks on a function ring** mark functions and methods declared with an unrestricted `pub`. In the [orrery](gallery/orbits/orbits.rs), compare `pub fn velocity` with the plain rim over `fn rate`. The mark describes the declaration. [Module visibility and re-exports](https://doc.rust-lang.org/reference/visibility-and-privacy.html) also affect who can call it.

**The outer bands on a function ring** name types and child modules. Initials and prefixes expand as space permits. Numbers distinguish large groups and repeated prefixes. Functions defined directly in the root belong to `crate`. Inside a module they belong to `self`. Each sibling module gets its own circle on the map. Large flat files split into numbered circles.

**Between circles**, a faint thread continues across the rim and follows the call down to its function. Select a thread to light up the whole route. **Show trace** fits both ends and the bends between them into the window. For a call between top-level circles, **All calls to** lists the pairs in that direction.

**Compare calls.** Hold Shift while clicking a function, a circle or a thread to add it to your selection. Shift-click it again to remove it. This also works on function names in **Find** and the caller and callee lists. In **Find**, press Shift+Enter to toggle the first result. Up to three names appear at the bottom right. At four, they fold into one list. Open a name and choose **Show all selected** to frame the comparison. A plain click picks a new selection.

In [the clock](gallery/clock/), follow the two curves from `clock` in `crate` to `dial::hands::hour` and `dial::hands::minute` in `dial`. Inside `dial`, two more curves lead from those functions to `dial::angle`.

### Follow a sigil

| [The orrery on the map](gallery/previews/orbits.svg) | [The same nine functions up close](gallery/previews/orbits-calls.svg) |
| --- | --- |
| [![An orrery with four methods under the Orbit band](gallery/previews/orbits.svg)](gallery/previews/orbits.svg) | [![Detail chart with the same sigils in the same order](gallery/previews/orbits-calls.svg)](gallery/previews/orbits-calls.svg) |

Open [the orbits example](gallery/orbits/arcanum.html?raw=true). Pick the [orrery](gallery/orbits/orbits.rs), open its details and choose **Zoom here**. Find `position` on the left and follow its arrows to `polar` and `angle`. Shift-click the second thread to see both calls together.

The rose band groups the four methods of `Orbit`. A free function takes its module’s colour. A method takes its type’s colour. As you zoom in, each stroke opens into a sigil and name in the same colour. Colours can repeat, and identical names share a sigil. Check the path to tell them apart.

Select a type band or choose **Types** in **Find** (`T` opens the filter directly) to browse declarations and their `impl` blocks. Try `Point`. It has fields and no methods, so it appears in the list without an extra spoke. Open `Orbit` and compare its method signatures. In `pub fn velocity(&self, day: f64) -> Point`, the method borrows the orbit and returns a point. Select it to see the signature alongside its calls.

The index covers structs, enums, unions, traits and type aliases. Methods stay where their impls were written. When the call resolver can identify a declaration in another module, the two entries link to each other. Impl headings use the paths of the type and trait, omitting generic arguments, bounds and lifetimes.

## Two drawings of the same algorithm

| [Euclid with a loop](gallery/euclid/euclid.rs) | [Euclid with recursion](gallery/recursive/recursive.rs) |
| --- | --- |
| [![The loop, bindings and operators of iterative gcd](gallery/previews/euclid.svg)](gallery/previews/euclid.svg) | [![The branch and recursive call of gcd](gallery/previews/recursive.svg)](gallery/previews/recursive.svg) |

Look for the matching `gcd` sigil in the centre and the little turquoise `%` in both rings. On the left, find `while` in the loop band and `remainder` among the bindings. On the right, the recursive call repeats the centre sigil. Select `a` in the viewer to see its parameter and references together.

**Each spoke** shows one spelling in a named band. The number after × counts occurrences in the source. In the [hex colour parser](gallery/parser/), `channel × 3` counts three calls on the last line of the body. In the operator band, `? × 4` counts four uses of `?`, and `&` borrows a slice of `digits`. Literal values appear by kind, such as `integer` or `string`. Calls here can include external functions and macros. Use the call chart to follow resolved links.

**The name sets the sigil. The code shapes the lines around it.** The [same drawing routine](src/art/chart/weave.rs) takes its colours from the spokes. It repeats once per spoke, with at least four points, halving large counts and rounding up until they fit within twelve. Loops and calls pull one end of each curve, branches and recursive calls pull the other. A module averages this across its functions. These patterns are decorative. Read the labels and arrows for exact relationships.

| [Quicksort](gallery/quicksort/quicksort.rs) | [Hex colour parser](gallery/parser/parser.rs) | [Tidal state machine](gallery/automaton/automaton.rs) |
| --- | --- | --- |
| [![Quicksort with two recursive calls](gallery/previews/quicksort.svg)](gallery/previews/quicksort.svg) | [![The operators and calls inside hex_colour](gallery/previews/parser.svg)](gallery/previews/parser.svg) | [![The four states of Tide and its advance method](gallery/previews/automaton.svg)](gallery/previews/automaton.svg) |

The `Tide` drawing shows an enum with four variants and one method, `advance`. Its [source](gallery/automaton/automaton.rs) spells out the cycle `Low → Flood → High → Ebb → Low`. The picture lists the declarations in their bands. It makes no inference about state transitions.

## Explore and print

[![The drawing functions of cargo-arcanum, between the sun and the moon](gallery/previews/calls.svg)](gallery/previews/calls.svg)

*The `art` module and its neighbours · `cargo arcanum --view calls --item art --canvas wallpaper --background -o calls.svg`*

| Option | Result |
| --- | --- |
| `-o plate.html` | An offline viewer with pan, zoom, tracing, SVG download and printing. The default filename is `arcanum.html`. |
| `-o plate.svg` | A standalone vector drawing. Use `-o -` for SVG on stdout. |
| `--canvas square` | A 2160 × 2160 square, the default. |
| `--canvas poster` | A framed portrait in the A-series paper ratio. See the [ink example](gallery/previews/euclid-ink.svg). |
| `--canvas wallpaper` | A 3840 × 2160 landscape. Seals and call charts have a sun and a crescent moon. |
| `--theme mocha` | [Catppuccin Mocha](https://catppuccin.com/palette/) colours for dark surfaces, the default. |
| `--theme latte` | [Catppuccin Latte](https://catppuccin.com/palette/) colours for light surfaces. |
| `--theme ink` | Black linework for paper. |
| `--background` | Fill the otherwise transparent SVG with the palette’s base colour, or white for Ink. |

`--theme` sets the starting palette in HTML and the fixed colours of a standalone SVG. You can switch between **Mocha**, **Latte** and **Ink** in the viewer.

Drag or use the arrow keys to pan. Pinch, scroll, or press `+` and `-` to zoom. Resizing the window keeps your place. Press `0` to fit the drawing or `Esc` to clear all pins.

Select the key at the bottom left or press `?` for an illustrated guide. On smaller screens the key folds into a book button.

The heading follows the module at the centre of the view. Select an ancestor in the path to zoom back out to it. The up arrow goes one level up. Browser Back restores the view, the pins and your place in the open list. Scrolling and dragging leave browser history alone.

One offline HTML file holds the whole map. The viewer uses [DecompressionStream](https://developer.mozilla.org/en-US/docs/Web/API/DecompressionStream) to unpack nested circles as they come into view. It reuses the canvas during movement, sharpens it when you pause and draws the selection on a separate layer.

Open **Print & export** to preview a drawing without moving the map. Choose what to include.

| Area | What you get |
| --- | --- |
| **Whole drawing** | The original sheet at full contrast, including its title and key. |
| **Current view** | The area you’re looking at, including pinned highlights. Use this after **Show traces** to keep all the connections. For a plain crop, press `Esc` to clear pins before opening **Print & export**. |
| **Selection** | A close-up of your pins, even if they’re offscreen. A call includes both endpoints and the entire thread. Shift-click several items to frame them together. |

**Print / PDF** starts in Ink, with selected items in black against grey surroundings. Choose *Save as PDF* in the browser’s print dialog for a vector copy. Turn off browser headers and footers for a clean page. The browser’s own print shortcut keeps your current framing and pins in Ink.

**SVG** starts with the viewer’s palette and the file’s background setting. Enable **Fill background** for an opaque image. A standalone SVG includes the font and shows a fixed level of detail. Use the HTML file to explore the nested circles.

### Print a wall poster

[![A framed ink print of the orrery above a desk with a brass model and a vase](gallery/film/orrery-poster.webp)](gallery/film/orrery-ink.svg?raw=true)

[Download the orrery from the film (SVG)](gallery/film/orrery-ink.svg?raw=true) or make one from your own code.

Select a module or crate and open **Print & export**. For one circle, **Print / PDF** starts on **Poster · A series**. The circle gets its own border, with the internal calls intact and the neighbouring circles and their wires left off the sheet. Choose **Fit selection** to bring the surroundings back.

For a function on the map, choose **Poster** to put its signature beneath the enclosing circle. A star just outside the rim points to its spoke.

Try it with the [interactive orrery](gallery/orbits/arcanum.html?raw=true). Select its rim and keep **Ink** for black on white, or try **Mocha** for the night sky. The same SVG scales from an A4 proof to an A2 poster. You can also choose **Poster** for the whole drawing. Changing the frame leaves your view untouched.

## What the reader sees

- With no file, Arcanum reads the libraries and binaries of the default Cargo workspace members. `--workspace` includes all members, `-p NAME` selects one package, and `--manifest-path PATH` points to a particular `Cargo.toml`. Examples, benchmarks and build scripts are skipped.
- By default, Arcanum skips functions marked `#[test]` or `#[tokio::test]` and code that requires [`cfg(test)`](https://doc.rust-lang.org/reference/conditional-compilation.html#test). It keeps ordinary modules named `tests` and alternatives like `#[cfg(any(test, feature = "mock"))]`. Pass `--tests` to include test code in a file or project. In Cargo projects this also adds [integration test targets](https://doc.rust-lang.org/cargo/reference/cargo-targets.html#integration-tests) with a `_test` suffix.
- With several packages selected, the title comes from the root package or, for a virtual workspace, the directory containing the workspace manifest. A named re-export can lead directly to another selected crate. Packages outside the selection have no hexagons.
- A file with a single named non-module item opens directly on that item. With several items, the whole file becomes the subject.
- `--list` prints paths. `--item` accepts a full path, a name, or a unique suffix such as `art::glyph::glyph`. For identical paths, `@1` and `@2` distinguish declarations in source order.
- Cargo supplies crate roots through [`cargo metadata --no-deps`](https://doc.rust-lang.org/cargo/commands/cargo-metadata.html). From there, [rust-analyzer’s syntax crate](https://docs.rs/ra_ap_syntax/) reads inline and file modules, including literal `#[path]` overrides. Arcanum does not build the subject project.

The graph is a **source-level approximation**. It follows explicit paths, imports, some re-exports, `Self`, `self` and simple receivers with a visible type. Arcanum skips macro expansion and type checking. It leaves feature and platform choices open, so both sides of a `cfg` choice can appear. Inferred receivers, indirect calls, shadowing and ambiguous names can lead to missing or incorrect links. A missing conventional module produces a warning. The output contains identifiers, so inspect it before sharing private work.

## License and credits

You can use cargo-arcanum under either the [MIT License](LICENSE-MIT) or the [Apache License 2.0](LICENSE-APACHE).

[Almendra Italic](https://github.com/google/fonts/tree/main/ofl/almendra) by Ana Sanfelippo is included under the [SIL Open Font License 1.1](assets/OFL.txt). `cargo arcanum --font-license` prints the license. [Rustybuzz](https://docs.rs/rustybuzz/) measures the inscriptions. Straight and curved labels remain SVG text, with the font embedded once per file. For editors that ignore embedded fonts, install [Almendra Italic](assets/Almendra-Italic.ttf) locally. Very long inscriptions are shortened on the page. Scripts outside Almendra’s coverage use a local serif fallback.

Inspired by [Mystical](https://github.com/denismm/mystical_ps). The geometry and operator glyphs are drawn by the Rust code in [`src/art`](src/art).

## Development

```sh
cargo fmt --all -- --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
./gallery/render.sh
```

The gallery script rebuilds the [offline examples](gallery/) and the [SVG previews](gallery/previews/). The tests also run the examples as Rust code.

For the optional offline viewer checks, install [Playwright for Python](https://playwright.dev/python/docs/intro) and its Chromium and Firefox browsers. Run `python3 tests/viewer.py` from the repository root. The checks load the drawings from disk with networking disabled, trace calls inside and between circles, and verify type and method lookup, touch controls, nested zoom, Shift-click selections, browser history, print styles and the exported SVG.
