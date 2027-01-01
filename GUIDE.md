# Arcanum reader’s guide

[Illustrated guide](https://uncarnate.github.io/cargo-arcanum/guide.html) · [Try the clock](https://uncarnate.github.io/cargo-arcanum/clock.html) · [Draw your project](README.md#draw-your-project)

- [Read the map](#read-the-map) and [look inside a constellation](#inside-a-constellation)
- [Trace a signature](#trace-a-functions-signature) or [find a trait’s implementations](#one-trait-two-implementations)
- [Trace a call across crates](#cargo-semver-checks) and [explore Cargo workspaces](#cargo-workspaces)
- [Follow a rover and a snowflake](#follow-a-rover-and-a-snowflake)
- [Choose a drawing](#choose-a-drawing)
- [Print and export](#print-and-export)
- [What Arcanum reads](#what-arcanum-reads)

## Read the map

Start with the clock. One function turns elapsed time into the angles of two hands. Open the drawing and follow a thread from `clock` to `hour`. You can use the same controls to explore Arcanum’s own source.

| [Clock · five functions](https://uncarnate.github.io/cargo-arcanum/clock.html) | [Arcanum · modules and calls](https://uncarnate.github.io/cargo-arcanum/arcanum.html) |
| --- | --- |
| [![The five functions of a clock connected by calls](gallery/previews/clock.webp)](https://uncarnate.github.io/cargo-arcanum/clock.html) | [![The modules of cargo-arcanum with child circles inside them](gallery/previews/arcanum.webp)](https://uncarnate.github.io/cargo-arcanum/arcanum.html) |

Drag or use the arrow keys to pan. Pinch, scroll or press `+` and `-` to zoom. Resizing the window keeps your place. Press `0` to fit the drawing or `Esc` to clear all pins.

Select the key at the bottom left or press `?` for an illustrated guide. On smaller screens the key folds into a book button.

The heading follows the module at the centre of the view. Select an ancestor in the path to zoom back out to it. The up arrow goes one level up. Browser Back restores the view, the pins and your place in the open list. Scrolling and dragging never add history entries.

To share a module or type, zoom to it and copy the address from your browser. For example, [`#module=art::chart`](https://uncarnate.github.io/cargo-arcanum/arcanum.html#module=art::chart) opens the `chart` circle inside `art`. Pins and zoom level stay local to your session. If you drew the map on your computer, share the HTML file too.

### Find a function

Press `/` to open **Find**. Try `dial hour` to find `dial::hands::hour` without typing every part of the path. Add `()` to match a function by name. For example, `clock()` skips the project overview. Capitalization breaks ties, so in Bevy, `World` favours the struct and `world` the module.

Choose **Crate**, **Module**, **Type**, **Trait** or **Fn** to narrow the results without retyping your search. **Crate** includes Cargo packages, **Type** includes impls and **Fn** includes methods. Only kinds present in the drawing appear. Choose **All** to clear the filter.

Use the arrow keys to browse results. Click a result or press Enter to go straight to its place on the map. The viewer keeps the whole ring in view when the name is readable and moves closer on crowded rings. An impl with no mark of its own opens in **Find** instead.

Open the selected name at the bottom right to see its details. After jumping to a function, type or trait, you can also press Enter again. Details follow your selection until you fold them, even when you use Back or Forward. Clearing the selection hides the panel until you pick something else.

### Follow a call

A dot marks the caller and an arrow points to the callee. Each curve takes the caller’s colour. Inside a function ring, a faint line connects each rim marker to the function’s name. Repeated calls from one function to another share a curve. Select it to see how many **call sites** appear in the source. On the small child maps, the dot and arrow appear when you select the curve.

Select a type, module or crate to see its incoming and outgoing calls. Choose **Zoom to traces** to fit the circle and its connected neighbours in view. The highlights stop at the rim so you can still read the circles inside. **Shift-click** a thread to trace one call through the rings while keeping the circle selected. In **Find**, use **Shift+Enter** to pin another function without moving the map.

Hover over a thread to read both names above the zoom controls. Click or tap to pin it and dim the surrounding artwork. Open the names at the bottom right to **Zoom to trace**, **Zoom to caller** or **Zoom to callee**.

Open a function to see how many functions call it (**Called by**) and how many it calls (**Calls**). Long lists start folded. Choose a name to visit that function, **Trace** to follow one call or **Zoom to traces** to see them all together.

Try it in [Clock](https://uncarnate.github.io/cargo-arcanum/clock.html). Find `clock()`, open its details and choose **Zoom to traces**. You’ll see `split`, `hour` and `minute`. Choose **Trace** beside `hour` to isolate the thread to the hour hand.

### Inside a constellation

A module has a round rim. Inside it, **diamond frames** mark types and **scalloped frames** mark traits. Open either picture to explore that module in Zola.

| [Zola · `processor`](https://uncarnate.github.io/cargo-arcanum/zola.html#module=imageproc::processor) | [Zola · `format`](https://uncarnate.github.io/cargo-arcanum/zola.html#module=imageproc::format) |
| --- | --- |
| [![Three diamond frames inside the round processor module](gallery/previews/processor.webp)](https://uncarnate.github.io/cargo-arcanum/zola.html#module=imageproc::processor) | [![A single diamond named Format inside its module](gallery/previews/format.webp)](https://uncarnate.github.io/cargo-arcanum/zola.html#module=imageproc::format) |
| The largest diamond belongs to `Processor`. The smaller ones are `ImageOp` and `EnqueueResponse`. | One type fills this module. Open `Format` to see its three methods, then use the up arrow to return. |

**Read the counts.** Larger circles contain more functions, including methods and descendants. A circle counts call sites with both ends inside it. The total at the top of the drawing also includes calls between circles.

**Read the neighbourhood.** Modules with many shared threads tend to sit close together. Six functions calling the same neighbour pull harder than one function making the same call six times. Other neighbours can still draw a busy pair apart.

**Look inside a type.** Both of these structs are public. Compare what the [orrery source](gallery/orbits/orbits.rs) puts inside them.

| [Orrery · `Orbit`](https://uncarnate.github.io/cargo-arcanum/orbits.html#type=orrery::Orbit) | [Orrery · `Point`](https://uncarnate.github.io/cargo-arcanum/orbits.html#type=orrery::Point) |
| --- | --- |
| [![Four method spokes in Orbit with gold ticks above two of them](gallery/previews/orbit.webp)](https://uncarnate.github.io/cargo-arcanum/orbits.html#type=orrery::Orbit) | [![A compass at the centre of Point with no method spokes](gallery/previews/point.webp)](https://uncarnate.github.io/cargo-arcanum/orbits.html#type=orrery::Point) |
| Each method gets a spoke. Gold ticks above `velocity` and `position` mark `pub`. The rim over `rate` and `angle` is plain. | A compass with no spokes means there are no methods here. The small diamond at the top marks the type itself as `pub`. |

Only unrestricted `pub` gets a gold mark in Mocha. Look for ticks above a spoke or a small diamond at the upper right of a free function drawn on its own. Private functions and restricted ones like `pub(crate)` leave the rim plain. Press `T` to check a type’s visibility. An `impl` takes its mark from the type declaration when Arcanum can find it. Otherwise the viewer reports unknown visibility. [Module visibility and re-exports](https://doc.rust-lang.org/reference/visibility-and-privacy.html) also affect who can use a type.

**Find a function.** Look inside the circle of the module that declares it. A free function has its own sigil there. A method sits on a spoke inside a type or trait. To find a function declared at the crate root, look for the source filename, such as `main.rs` or `lib.rs`.

**Read a crowded circle.** Zoom in until the short strokes resolve into names, or pick a name under **Functions** or **Methods** and choose **Zoom to selection**. Open **Internal calls** to pick a pair. A loop returns to its caller.

**Between circles**, a faint thread continues across the rim and follows the call down to its function. Select a thread to light up the whole route. **Zoom to trace** fits both ends and the bends between them into the window. For a call between top-level circles, **All calls to** lists the pairs in that direction.

**Compare calls.** Shift-click a function, circle or thread to add it to the selection. Repeat to remove it. In **Find** and the caller and callee lists, you can also press Shift+Enter. A coloured mark beside a name or trace shows it’s pinned.

At four pins, the names at the bottom right fold into a list. If you’re adding pins from an open list, it stays open so you can keep comparing. Open a name and choose **Show all selected** to frame the comparison. A plain click picks a new selection.

### Functions alongside child modules

Each child module gets its own circle. Follow the path `dial::hands::hour` from left to right. Start at `dial`, step into [`hands`](https://uncarnate.github.io/cargo-arcanum/clock.html#module=dial::hands) and look for the sigil labelled `hour`.

| [Clock · `dial`](https://uncarnate.github.io/cargo-arcanum/clock.html#module=dial) | [Arcanum · `art`](https://uncarnate.github.io/cargo-arcanum/arcanum.html#module=art) |
| --- | --- |
| [![The hands circle contains hour and minute. Both call angle in the surrounding dial circle.](gallery/previews/dial.webp)](https://uncarnate.github.io/cargo-arcanum/clock.html#module=dial) | [![Child modules and free functions share the art circle](gallery/previews/art.webp)](https://uncarnate.github.io/cargo-arcanum/arcanum.html#module=art) |
| Both `hour` and `minute` call `angle`. Their threads cross the rim of `hands` because `angle` belongs directly to `dial`. | Look between the child circles for the sigils of `star` and `diamond`. Both functions belong directly to `art`. |

In [Bevy’s `message` module](https://uncarnate.github.io/cargo-arcanum/bevy.html#module=bevy_ecs::message), look for the [`MessageId` diamond](https://uncarnate.github.io/cargo-arcanum/bevy.html#type=bevy_ecs::message::MessageId). Its seven methods belong to a type in `message`. Zoom in to see them on spokes. Choose **Methods** to compare the two implementations of `fmt`.

In [Bevy’s `io` module](https://uncarnate.github.io/cargo-arcanum/bevy.html#module=bevy_asset::io), compare the scalloped frame of [`pub trait AssetReader`](https://uncarnate.github.io/cargo-arcanum/bevy.html#type=bevy_asset::io::AssetReader) with the diamond frame of [`pub enum AssetWriterError`](https://uncarnate.github.io/cargo-arcanum/bevy.html#type=bevy_asset::io::AssetWriterError). Both have a gold diamond. The private [`struct EmptyPathStream`](https://uncarnate.github.io/cargo-arcanum/bevy.html#type=bevy_asset::io::EmptyPathStream) has a plain tip. A type can appear in parameters and return values without a single thread reaching it. Threads show calls.

### Follow a sigil

Look beside the name on a module ring, type diamond or crate hexagon. Its sigil matches the one at the centre of its miniature and stays beside the name as you zoom in.

| [The orrery as a standalone SVG](gallery/previews/orbits.svg) | [The same nine functions on a call chart](gallery/previews/orbits-calls.svg) |
| --- | --- |
| [![An orrery with four methods under the Orbit band](gallery/previews/orbits.svg)](gallery/previews/orbits.svg) | [![Detail chart with the same sigils in the same order](gallery/previews/orbits-calls.svg)](gallery/previews/orbits-calls.svg) |

The rose band in the SVG groups the four methods of `Orbit`. On the [interactive orrery](https://uncarnate.github.io/cargo-arcanum/orbits.html#module=orrery), open [`Orbit`](https://uncarnate.github.io/cargo-arcanum/orbits.html#type=orrery::Orbit) and trace `position`. One arrow goes to `angle` inside the diamond. The other crosses its rim to the free function `polar`. Shift-click the second thread to see both calls together.

A free function takes its module’s colour. A method takes its type’s colour. As you zoom in, each stroke opens into a sigil and name in the same colour. Colours can repeat, and identical names share a sigil. Check the path to tell them apart.

Select a diamond or a scalloped frame, or press `T` to browse types, traits and `impl` blocks. The [source](gallery/orbits/orbits.rs) declares `pub fn velocity(&self, day: f64) -> Point`. Returning a point adds no call to `Point`, which has no methods of its own.

The index covers structs, enums, unions, traits and type aliases. Methods stay where their impls were written. Impl headings use the paths of the type and trait, omitting generic arguments, bounds and lifetimes.

Try [Arcanum’s own `Svg` diamond](https://uncarnate.github.io/cargo-arcanum/arcanum.html#type=svg::Svg). Select the diamond, open its details and choose **pub struct svg::Svg**. Under **Impls in other modules**, follow **svg::lettering::Svg** to see the lettering methods. Choose **pub struct svg::Svg** to return to the declaration.

### Trace a function’s signature

Find `drive()` on the [rover map](https://uncarnate.github.io/cargo-arcanum/rover.html) and open its details. Choose **Show signature** to trace the parameters `Map` and `Command` and the return type `Cell` inside `Result`. Hover over a call on the map or in the details panel to preview it alongside the dashed lines. **Zoom to traces** fits the callers and callees in view. **Zoom to selection** brings you back to the function. Both leave the signature on until you turn it off or select something else.

Select an underlined name to follow just that type. The panel stays open so you can try another name. On large maps, a label like `+3 types` zooms in on types too close together to label separately.

Each type gets one dashed line. In Mocha, mint marks a parameter, peach marks a return type and gold marks a type used in both places. In the [orrery](https://uncarnate.github.io/cargo-arcanum/orbits.html), `offset()` takes two `Point` values and returns a third. All three names lead to the same diamond. Open the diamond’s **Used in signatures** list to see which other functions mention `Point`.

Arcanum links the names it can resolve in written parameters and return values. These links add no call sites and stay off printed and exported drawings.

### One trait, two implementations

In [Harbour lights](https://uncarnate.github.io/cargo-arcanum/beacons.html#module=harbour), a lighthouse flashes once every six seconds. A buoy flashes twice. Watch the [switch at 0:29 in the tour](https://uncarnate.github.io/cargo-arcanum/arcanum-tour.mp4#t=29) or compare the same three shapes below.

| [Parameters of `lights`](https://uncarnate.github.io/cargo-arcanum/beacons.html#module=harbour) | [Implementations of `Beacon`](https://uncarnate.github.io/cargo-arcanum/beacons.html#type=harbour::Beacon) |
| --- | --- |
| [![Two dashed lines lead from lights to the Lighthouse and Buoy diamonds](gallery/previews/lights.webp)](https://uncarnate.github.io/cargo-arcanum/beacons.html#module=harbour) | [![The Beacon trait is selected and dotted outlines surround the same two types](gallery/previews/beacon.webp)](https://uncarnate.github.io/cargo-arcanum/beacons.html#type=harbour::Beacon) |
| Find `lights()` and choose **Show signature**. Dashed lines lead to `Lighthouse` and `Buoy` because the function takes a reference to each. | Choose **Find → Trait → Beacon**. Zoom out to see dotted outlines around the same two types. Both implement the trait. |

Open **Implemented by** in the trait’s details and choose `Buoy` to see its `impl` block. Select `Buoy` on the map to follow the relationship back to `Beacon`. You can also search for `impl Beacon` in **Find**.

For the calls themselves, find `lights()` and choose **Zoom to traces**. Its two calls lead to the two versions of `lit`. Inside [`Beacon`](https://uncarnate.github.io/cargo-arcanum/beacons.html#type=harbour::Beacon), the default method `pattern` calls `lit` to sample each second of the cycle.

Arcanum links written `impl` blocks when it can identify both declarations in the drawing. Dotted outlines mark visible matches. The selection lists matches in other modules too. Blanket implementations and external traits can still appear as written headers in **Find**. These relationships add no call sites.

The [standalone chart](gallery/previews/beacons.svg) puts all five functions on one ring. Here a double band marks the trait and single bands mark the two structs. To see which light is on at second two, compare the two `lit` bodies in the [Rust source](gallery/beacons/beacons.rs).

## cargo-semver-checks

| [Inside the library](https://uncarnate.github.io/cargo-arcanum/cargo-semver-checks.html#module=cargo_semver_checks) | [Calls around `SemverQuery::all_queries`](gallery/projects/cargo-semver-checks-all-queries.webp) |
| --- | --- |
| [![Eleven circles inside the cargo-semver-checks library](gallery/projects/cargo-semver-checks-lib.webp)](https://uncarnate.github.io/cargo-arcanum/cargo-semver-checks.html#module=cargo_semver_checks) | [![A thread from main at the top left leads to all_queries in the centre](gallery/projects/cargo-semver-checks-all-queries.webp)](gallery/projects/cargo-semver-checks-all-queries.webp) |

Why does the thread from `main` to `all_queries` say **×2**? In [cargo-semver-checks](https://github.com/obi1kenobi/cargo-semver-checks/tree/f7714a1c3ebfc1ba3e72af7515158df2fcaa8eff), [`--list`](https://github.com/obi1kenobi/cargo-semver-checks/blob/f7714a1c3ebfc1ba3e72af7515158df2fcaa8eff/src/main.rs#L94-L99) loads the lints to list them all. [`--explain`](https://github.com/obi1kenobi/cargo-semver-checks/blob/f7714a1c3ebfc1ba3e72af7515158df2fcaa8eff/src/main.rs#L126-L131) loads them to look up one ID. Both paths call the [same library function](https://github.com/obi1kenobi/cargo-semver-checks/blob/f7714a1c3ebfc1ba3e72af7515158df2fcaa8eff/src/query.rs#L173-L191), so two call sites share one curve.

At [0:16 in the tour](https://uncarnate.github.io/cargo-arcanum/arcanum-tour.mp4#t=16), a gold star follows this thread. To trace it yourself, [open the map](https://uncarnate.github.io/cargo-arcanum/cargo-semver-checks.html) or [draw the package](gallery/projects/README.md#make-the-interactive-files) at that revision. Press `/`, search for `cargo_semver_checks_bin::main` and press Enter twice. Expand **Calls (13)** and choose **Trace** beside `all_queries ×2`. Browser Back returns to the list. The travelling star is part of the film.

For the close-up of `all_queries`, run this command in the same checkout.

```sh
cargo arcanum --view calls --item SemverQuery::all_queries -o all-queries.html
```

## Cargo workspaces

| [Bevy](https://uncarnate.github.io/cargo-arcanum/bevy.html) | [rust-analyzer](https://uncarnate.github.io/cargo-arcanum/rust-analyzer.html) | [ripgrep](https://uncarnate.github.io/cargo-arcanum/ripgrep.html) |
| --- | --- | --- |
| [![The Bevy workspace](gallery/projects/bevy.webp)](https://uncarnate.github.io/cargo-arcanum/bevy.html) | [![The rust-analyzer workspace](gallery/projects/rust-analyzer.webp)](https://uncarnate.github.io/cargo-arcanum/rust-analyzer.html) | [![The ripgrep workspace](gallery/projects/ripgrep.webp)](https://uncarnate.github.io/cargo-arcanum/ripgrep.html) |

Run `cargo arcanum --workspace -o workspace.html`. Each workspace member gets a hexagon. Zoom into a package with several targets to see a smaller hexagon for each target. Modules are round, types have diamond frames and traits have scalloped frames. A thread between packages means Arcanum resolved a call across that boundary. A dependency declaration alone draws no thread.

To reproduce the tour’s view of [Bevy](gallery/projects/README.md#bevy), [open the map with tests](https://uncarnate.github.io/cargo-arcanum/bevy-with-tests.html) or run `cargo arcanum --workspace --tests`. Including tests brings the caller count for `World::new` from 6 to 748 at the revision in the gallery.

## Follow a rover and a snowflake

| [Mars rover](https://uncarnate.github.io/cargo-arcanum/rover.html) | [Koch snowflake](https://uncarnate.github.io/cargo-arcanum/snowflake.html) |
| --- | --- |
| [![A thread from the rover’s mission to the terrain map](gallery/previews/rover.webp)](https://uncarnate.github.io/cargo-arcanum/rover.html) | [![Four functions with a loop on edge](gallery/previews/snowflake.webp)](https://uncarnate.github.io/cargo-arcanum/snowflake.html) |

**Which move checks for rocks?** In the [rover](gallery/rover/rover.rs), `drive` can turn left, turn right or advance. Select the thread between the two circles. Only `Rover::advance` asks `Map::clear` about the next cell. Choose **Zoom to callee** to see how the map checks that cell.

**Why does one loop count as four calls?** In the [snowflake](gallery/snowflake/snowflake.rs), find `edge` and open its details. The three calls from `outline` draw the sides of a triangle. Each side splits into four shorter segments, so `edge` calls itself in four places. Those four call sites share a single loop marked **× 4**. The number of calls at runtime depends on the depth.

The [weave around a sigil](src/art/chart/weave.rs) is decorative. Its colours come from the spokes. Loops, calls and branches bend its threads.

## Choose a drawing

Run these commands from the cargo-arcanum checkout to try them on Arcanum’s own source.

| What to draw | Command |
| --- | --- |
| A project without its tests | `cargo arcanum` |
| The same project with unit and integration tests | `cargo arcanum --tests -o with-tests.html` |
| A standalone source file | `cargo arcanum gallery/clock/clock.rs -o clock.html` |
| Available item paths | `cargo arcanum --list` |
| The modules and calls inside `art` | `cargo arcanum --item art -o art.html` |
| A function with its direct callers and callees | `cargo arcanum --item main -o neighbours.html` |
| A type’s methods and their direct neighbours | `cargo arcanum --item source::graph::Graph -o graph.html` |
| A module with calls crossing its boundary | `cargo arcanum --item art --view calls -o art-calls.html` |

Projects, files and modules open as constellations. Select a function or type to explore its calls in place. From the command line, `--item` draws a focused call chart for a function or a type with methods. A type without methods, like `Point`, gets its own frame. Use `--view constellation` to map only the selected subtree.

### A module and its neighbours

Open [Arcanum’s `art` module](https://uncarnate.github.io/cargo-arcanum/arcanum.html#module=art) to explore its child circles. To see calls crossing the module boundary on one ring, combine `--view calls` with `--item art`.

[![Focused call chart of art with its neighbours between the sun and crescent moon](gallery/previews/calls.svg)](gallery/previews/calls.svg)

```sh
cargo arcanum --view calls --item art --canvas wallpaper --background -o calls.svg
```

In this chart the outer bands group related functions. A standalone SVG or a whole project drawn with `--view calls` fits more names on one sheet by grouping child modules and types into bands. Long lists can span numbered circles. Use the default HTML map to explore each module separately.

### Output options

| Option | Result |
| --- | --- |
| `-o plate.html` | An offline viewer with pan, zoom, tracing, printing and PDF, PNG and SVG downloads. The default filename is `arcanum.html`. |
| `-o plate.svg` | A standalone vector drawing. Use `-o -` for SVG on stdout. |
| `--open` | Open the saved file with `BROWSER` or the system’s default application for that file type. |
| `--color auto` | Colour terminal messages automatically. Use `always` or `never` to override detection. |
| `--canvas square` | A 2160 × 2160 square, the default. |
| `--canvas poster` | A framed portrait in the A-series paper ratio. See the [ink example](gallery/film/orrery-ink.svg). |
| `--canvas wallpaper` | A 3840 × 2160 landscape. Focused call charts have a sun and a crescent moon. |
| `--theme mocha` | [Catppuccin Mocha](https://catppuccin.com/palette/) colours for dark surfaces, the default. |
| `--theme latte` | [Catppuccin Latte](https://catppuccin.com/palette/) colours for light surfaces. |
| `--theme ink` | Black linework for paper. |
| `--background` | Fill the otherwise transparent SVG with the palette’s base colour, or white for Ink. |

`--theme` sets the starting palette in HTML and the fixed colours of a standalone SVG. You can switch between **Mocha**, **Latte** and **Ink** in the viewer.

## Print and export

Open **Print & export** to preview a drawing without moving the map. Choose what to include.

| Area | What you get |
| --- | --- |
| **Whole drawing** | The original sheet at full contrast, including its title and key. |
| **Current view** | The area you’re looking at, including pinned highlights. After **Zoom to traces**, the pane starts here so the callers and callees stay in frame. For a plain crop, press `Esc` to clear pins before opening **Print & export**. |
| **Selection** | A close-up of your pins, even if they’re offscreen. A call includes both endpoints and the entire thread. Shift-click several items to frame them together. |

For a crop, choose **Square**, **Poster** or **Wallpaper** to draw a fresh border around the view. The frame can reveal more of the map on one axis. **As shown** keeps the current view’s proportions.

| Format | When to use it |
| --- | --- |
| **Print** | Send the page to your printer. Turn off browser headers and footers for a clean page. The browser’s print shortcut keeps your current framing and pins in Ink. |
| **PDF** | Download a single page at the exact paper size for a print shop. The lines and Almendra lettering stay sharp at any scale. |
| **PNG** | Save an image for a screen or print. Pick a paper size and resolution, or choose **Custom** and enter pixels. Uncheck **Fill background** for transparency. |
| **SVG** | Save a scalable drawing with the font embedded. It starts with the viewer’s palette and the file’s background setting. |

**PDF** and **PNG** work offline without opening the print dialog. Choose A5 through A0, a US paper or poster size, or custom dimensions in millimetres or inches. PNGs can be up to 150 megapixels and 32,767 pixels per side.

Arcanum picks an orientation to fit the drawing. Choose **Portrait** or **Landscape** under **Size** to keep that orientation as you change the frame or the area you’re exporting. The menu lists the dimensions in the chosen orientation. The preview shows the margins and final dimensions.

Each SVG embeds Almendra Italic. For editors that ignore embedded fonts, install [the font](assets/Almendra-Italic.ttf) locally. Very long inscriptions are shortened on the page. Scripts outside Almendra’s coverage use a local serif fallback.

Cropped PDFs and SVGs may contain names outside the frame. Check them before sharing private work.

### Print a wall poster

[![A framed ink print of Orbit above a desk with a brass model and a vase](gallery/film/orrery-poster.webp)](gallery/film/orrery-ink.svg?raw=true)

[Download the Orbit poster from the film (SVG)](gallery/film/orrery-ink.svg?raw=true) or make one from your own code.

Select a type, module or crate and open **Print & export**. Choose **PDF**, set **Frame** to **Poster**, then pick a size such as A2 and download the file. The circle gets its own border, with the internal calls intact and the neighbouring circles and their wires left off the sheet. Choose **Fit selection** to bring the surroundings back.

For a function on the map, choose **Poster** to put its signature beneath the enclosing circle. A star just outside the rim points to its spoke.

To print the circle in the film, open [`Orbit`](https://uncarnate.github.io/cargo-arcanum/orbits.html#type=orrery::Orbit), select its rim and choose **Selection**. Keep **Ink** for black on white, or try **Mocha** for the night sky. The same SVG scales from an A4 proof to an A2 poster. You can also choose **Poster** for the whole drawing. Changing the frame leaves your view untouched.

## What Arcanum reads

- With no file, Arcanum reads the libraries and binaries of the default Cargo workspace members. `--workspace` includes all members, `-p NAME` selects one package, and `--manifest-path PATH` points to a particular `Cargo.toml`. Examples, benchmarks and build scripts are skipped.
- By default, Arcanum skips functions marked `#[test]` or `#[tokio::test]` and code that requires [`cfg(test)`](https://doc.rust-lang.org/reference/conditional-compilation.html#test). It keeps ordinary modules named `tests` and alternatives like `#[cfg(any(test, feature = "mock"))]`. Pass `--tests` to include test code in a file or project. In Cargo projects this also adds [integration test targets](https://doc.rust-lang.org/cargo/reference/cargo-targets.html#integration-tests) with a `_test` suffix.
- With several packages selected, the title comes from the root package or, for a virtual workspace, the directory containing the workspace manifest. A named re-export can lead directly to another selected crate. Packages outside the selection have no hexagons.
- A standalone file keeps its module even if it contains just one function. Types without methods are still listed in **Find → Type**.
- `--list` prints paths. `--item` accepts a full path, a name, or a unique suffix such as `art::glyph::sigil`. For identical paths, `@1` and `@2` distinguish declarations in source order. When a module and a function share a name, the module keeps the plain path.
- Cargo supplies crate roots through [`cargo metadata --no-deps`](https://doc.rust-lang.org/cargo/commands/cargo-metadata.html). From there, [rust-analyzer’s syntax crate](https://docs.rs/ra_ap_syntax/) reads inline and file modules, including literal `#[path]` overrides. Arcanum does not build the subject project.

One offline HTML file holds the whole map. The viewer uses [DecompressionStream](https://developer.mozilla.org/en-US/docs/Web/API/DecompressionStream) to unpack nested circles as they come into view.

The graph is a **source-level approximation**. It follows explicit paths, imports, some re-exports, `Self`, `self` and simple receivers with a visible type. Arcanum skips macro expansion and type checking. It leaves feature and platform choices open, so both sides of a `cfg` choice can appear. Inferred receivers, indirect calls, shadowing and ambiguous names can lead to missing or incorrect links. A missing conventional module produces a warning. The output contains identifiers, so inspect it before sharing private work.
