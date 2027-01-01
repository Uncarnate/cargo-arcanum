# Gallery

[Explore the gallery in your browser](https://uncarnate.github.io/cargo-arcanum/) or download a drawing below to use offline. Each small example pairs a Rust file with the `arcanum.html` it produces. On GitHub, use **Download raw file** if you see the HTML source.

| Rust source | Drawing | Try this |
| --- | --- | --- |
| [clock.rs](clock/clock.rs) | [Clock](clock/arcanum.html?raw=true) | Follow the hour and minute hands to the same `angle` function. |
| [beacons.rs](beacons/beacons.rs) | [Harbour lights](beacons/arcanum.html?raw=true) | Select `Beacon` in the [harbour](https://uncarnate.github.io/cargo-arcanum/beacons.html#module=harbour). Follow the dotted outlines to `Lighthouse` and `Buoy` and compare their versions of `lit`. |
| [orbits.rs](orbits/orbits.rs) | [Orrery](orbits/arcanum.html?raw=true) | Open [`Orbit`](https://uncarnate.github.io/cargo-arcanum/orbits.html#type=orrery::Orbit) and compare the gold ticks above `pub fn velocity` with the plain rim above its private helper `rate`. |
| [rover.rs](rover/rover.rs) | [Mars rover](rover/arcanum.html?raw=true) | Follow `Rover::advance` into `Map::clear` to see where the rover checks for rocks. |
| [snowflake.rs](snowflake/snowflake.rs) | [Koch snowflake](snowflake/arcanum.html?raw=true) | Select `edge` and compare the three calls from `outline` with the four recursive calls. |
| [rose.rs](rose/rose.rs) | [Rose window](rose/arcanum.html?raw=true) | Find `petal`. One call inside a loop draws all twelve petals in the [finished window](rose/window.svg). |

To redraw a file, run `cargo arcanum` with its name from the same directory. For example, from the repository root, run

```sh
cd gallery/rover
cargo arcanum rover.rs
```

For larger maps, [explore real Rust projects](projects/). The [illustrated guide](https://uncarnate.github.io/cargo-arcanum/guide.html) pairs interactive examples with [close-ups and standalone SVGs](previews/). You can also [read it in this checkout](../GUIDE.md#read-the-map).

The [film project](film/) includes the 48-second tour in [landscape](film/arcanum-tour.mp4?raw=true) and [portrait](film/arcanum-tour-portrait.mp4?raw=true), the scripts to rebuild it and [the Orbit poster](film/orrery-ink.svg?raw=true) from the last shot.
