# cargo-arcanum

Turn Rust source into a spell circle. Zoom into a module, follow a call across crates, or print your favourite part of the map as a wall poster.

<a href="https://uncarnate.github.io/cargo-arcanum/#tour">
  <picture>
    <source media="(prefers-reduced-motion: no-preference)" srcset="gallery/film/arcanum-tour.webp">
    <img src="gallery/film/arcanum-tour-still.webp" alt="Watch the 48-second Arcanum tour. A gold star follows the thread from main to SemverQuery::all_queries in cargo-semver-checks.">
  </picture>
</a>

[Explore the gallery](https://uncarnate.github.io/cargo-arcanum/) · [Reader’s guide](https://uncarnate.github.io/cargo-arcanum/guide.html) · [Watch the 48-second tour](https://uncarnate.github.io/cargo-arcanum/#tour)

[Landscape MP4](gallery/film/arcanum-tour.mp4?raw=true) · [Portrait MP4](gallery/film/arcanum-tour-portrait.mp4?raw=true) · [Captions and film source](gallery/film/)

## Try it

[Open the clock in your browser](https://uncarnate.github.io/cargo-arcanum/clock.html) or [download it for offline use](gallery/clock/arcanum.html?raw=true). It maps [five Rust functions](gallery/clock/clock.rs) that turn elapsed time into the angles of two clock hands.

1. Choose **Find**, search for `clock()` and open the function’s details. On a keyboard, press `/`, type `clock()` and press Enter twice.
2. Choose **Zoom to traces** to see how `clock` calls `split`, `hour` and `minute`.
3. Choose **Trace** beside `hour` to follow the hour hand.

In [Harbour lights](https://uncarnate.github.io/cargo-arcanum/beacons.html#module=harbour), find `lights()` and choose **Show signature** in its details. Dashed lines lead to the parameter types `Lighthouse` and `Buoy`. Then choose **Find → Trait → Beacon** to see which types implement it. The [offline examples](gallery/) include the Rust source.

## Draw your project

With Rust 1.98 or newer, install a [tagged release](https://github.com/Uncarnate/cargo-arcanum/releases) from Git.

```sh
cargo install --locked --git https://github.com/Uncarnate/cargo-arcanum.git --tag v0.1.0
```

For releases published on [crates.io](https://crates.io/crates/cargo-arcanum), you can use `cargo install --locked cargo-arcanum`.

If your project pins an older Rust version, use `cargo +stable install` in place of `cargo install` above. [Rustup](https://rust-lang.github.io/rustup/overrides.html#toolchain-override-shorthand) will use stable for that command and leave your project’s toolchain alone.

In a Rust project, run

```sh
cargo arcanum --open
```

This writes `arcanum.html` and opens it in your browser. Omit `--open` to save the file for later. The viewer works offline.

| To draw | Run |
| --- | --- |
| Every workspace member | `cargo arcanum --workspace` |
| The project with its tests | `cargo arcanum --tests` |
| A single source file | `cargo arcanum src/lib.rs` |
| A function and its direct callers and callees | `cargo arcanum --item main` |
| A standalone SVG | `cargo arcanum -o map.svg` |

Use `cargo arcanum --list` to find item paths. The reader’s guide covers [drawing options](https://uncarnate.github.io/cargo-arcanum/guide.html#choose-a-drawing), [worked examples](https://uncarnate.github.io/cargo-arcanum/guide.html#follow-a-rover-and-a-snowflake) and [print settings](https://uncarnate.github.io/cargo-arcanum/guide.html#print-and-export). A copy lives in [GUIDE.md](GUIDE.md).

## Read the map

| [Arcanum’s own modules](https://uncarnate.github.io/cargo-arcanum/arcanum.html) | [Clock · five functions](https://uncarnate.github.io/cargo-arcanum/clock.html) |
| --- | --- |
| [![Explore the modules of cargo-arcanum](gallery/previews/arcanum.webp)](https://uncarnate.github.io/cargo-arcanum/arcanum.html) | [![Explore the functions of a clock and their callers](gallery/previews/clock.webp)](https://uncarnate.github.io/cargo-arcanum/clock.html) |

Hexagons mark Cargo crates. Each module has a circle. Free functions appear as individual sigils inside it. Methods sit on spokes inside a type’s diamond or a trait’s scalloped frame.

A dot marks the caller, and an arrow points to the function it calls. In [Clock’s `dial` module](https://uncarnate.github.io/cargo-arcanum/clock.html#module=dial), follow `hour` and `minute` out of the smaller `hands` circle to `angle`. Several calls from one function to another share a thread. [See why two calls can look like one](https://uncarnate.github.io/cargo-arcanum/guide.html#cargo-semver-checks).

Drag to pan, scroll or pinch to zoom, and press `0` to fit the map. Press `?` for the illustrated key.

To share a module, type or trait on a hosted map, zoom to it and copy the address. Try [Arcanum’s `art` module](https://uncarnate.github.io/cargo-arcanum/arcanum.html#module=art) or [the orrery’s `Orbit` type](https://uncarnate.github.io/cargo-arcanum/orbits.html#type=orrery::Orbit).

| [Bevy](gallery/projects/README.md#bevy) | [rust-analyzer](gallery/projects/README.md#rust-analyzer) | [ripgrep](gallery/projects/README.md#ripgrep) |
| --- | --- | --- |
| [![Explore the Bevy workspace](gallery/projects/bevy.webp)](https://uncarnate.github.io/cargo-arcanum/bevy.html) | [![Explore the rust-analyzer workspace](gallery/projects/rust-analyzer.webp)](https://uncarnate.github.io/cargo-arcanum/rust-analyzer.html) | [![Explore the ripgrep workspace](gallery/projects/ripgrep.webp)](https://uncarnate.github.io/cargo-arcanum/ripgrep.html) |

In the [project gallery](gallery/projects/), follow a call through [resvg’s path renderer](https://uncarnate.github.io/cargo-arcanum/resvg.html#module=resvg::path) or explore Bevy’s 101 packages.

Arcanum reads source without building your project. It skips macro expansion and type checking, so some connections may be missing or incorrect. [How Arcanum resolves calls](https://uncarnate.github.io/cargo-arcanum/guide.html#what-arcanum-reads).

## Print a wall poster

[![A framed ink print of Orbit above a desk with a brass orrery and a vase](gallery/film/orrery-poster.webp)](gallery/film/orrery-ink.svg?raw=true)

Open [`Orbit` in the orrery](https://uncarnate.github.io/cargo-arcanum/orbits.html#type=orrery::Orbit), select its diamond and choose **Print & export**. Choose **Selection**, **PDF**, **Poster** and a paper size, then download the file. The [ink version from the film](gallery/film/orrery-ink.svg?raw=true) is ready to print. You can also [make a poster of a single function](https://uncarnate.github.io/cargo-arcanum/guide.html#print-a-wall-poster) or save a trace as PNG or SVG.

## License and credits

You can use cargo-arcanum under either the [MIT License](LICENSE-MIT) or the [Apache License 2.0](LICENSE-APACHE).

[Almendra Italic](https://github.com/google/fonts/tree/main/ofl/almendra) by Ana Sanfelippo is included under the [SIL Open Font License 1.1](assets/OFL.txt). Run `cargo arcanum --font-license` to read it. [Rustybuzz](https://docs.rs/rustybuzz/) measures the lettering.

Inspired by [Mystical](https://github.com/denismm/mystical_ps). The Rust code in [`src/art`](src/art) draws the sigils, rings and threads.

## Development

Omit the `--tag` option to install the latest commit on `main`, or run `cargo install --path . --locked` from a checkout.

With Chrome or Chromium installed, `cargo test` runs the Rust and [viewer tests](tests/browser/) together. [thirtyfour](https://docs.rs/thirtyfour/latest/thirtyfour/manager/) starts the browser headlessly and downloads a matching driver if needed. The viewer opens local HTML files with networking disabled.

```sh
cargo fmt --all -- --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
./gallery/render.sh
```

List the browser tests, run a single case, or try the whole suite in Firefox.

```sh
cargo test --test browser -- --list
cargo test --test browser viewer::downloads
ARCANUM_BROWSER=firefox cargo test --test browser
```

Set `CHROME_BINARY` or `FIREFOX_BINARY` for a browser in a nonstandard location. To use an existing driver without a download, set `CHROMEDRIVER_BINARY` or `GECKODRIVER_BINARY` to its path. [CI](.github/workflows/ci.yml) runs stable Rust with Chrome and Rust 1.98.0 with Firefox.

`./gallery/render.sh` rebuilds the [offline examples](gallery/) and [SVG previews](gallery/previews/). Commit any changes with the code that produced them.

The [GitHub Pages build](.github/workflows/pages.yml) runs one ignored test. It fetches the [pinned projects](gallery/pages/drawings.json), draws the maps, captures the images, builds the reader’s guide from [GUIDE.md](GUIDE.md) and checks the site at desktop and phone widths.

```sh
cargo test --release --locked --test browser -- --ignored --exact gallery::pages
```

The test writes the site to `target/pages/`. Set `ARCANUM_PAGES_DIR` to choose another directory or `ARCANUM_PROJECTS` to reuse clean, pinned checkouts. To refresh the checked-in WebPs too, prefix the command with `ARCANUM_IMAGES=gallery`. It copies the images only after the site checks pass.

To **make a release**, update the version in `Cargo.toml`, `Cargo.lock` and the Git install example above. Push an annotated `v<version>` tag with the release notes as its message. Once CI passes, review the [draft release](.github/workflows/release.yml). Publishing a stable release from the public `Uncarnate/cargo-arcanum` repository [uploads the crate to crates.io](.github/workflows/publish.yml).
