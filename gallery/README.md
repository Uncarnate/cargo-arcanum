# Gallery

Each small example pairs a Rust file with the `arcanum.html` it produces. Download a drawing and open it in your browser. It works offline. On GitHub, use **Download raw file** if you see the HTML source.

| Rust source | Drawing | Try this |
| --- | --- | --- |
| [clock.rs](clock/clock.rs) | [Clock](clock/arcanum.html?raw=true) | Follow the hour and minute hands to the same `angle` function. |
| [orbits.rs](orbits/orbits.rs) | [Orrery](orbits/arcanum.html?raw=true) | Compare the gold ticks above `pub fn velocity` with the plain rim above its private helper `rate`. |
| [euclid.rs](euclid/euclid.rs) | [Euclid with a loop](euclid/arcanum.html?raw=true) | Find `while` and the `remainder` binding. |
| [recursive.rs](recursive/recursive.rs) | [Euclid with recursion](recursive/arcanum.html?raw=true) | Find the centre sigil again on the recursive call to `gcd`. |
| [parser.rs](parser/parser.rs) | [Hex colour parser](parser/arcanum.html?raw=true) | Count the three calls to `channel` and the four `?` operators. |
| [quicksort.rs](quicksort/quicksort.rs) | [Quicksort](quicksort/arcanum.html?raw=true) | Find the two recursive calls, one on each side of the pivot. |
| [automaton.rs](automaton/automaton.rs) | [Tides](automaton/arcanum.html?raw=true) | Look for the four variants of `Tide` and its one method, `advance`. |

To redraw a file, run `cargo arcanum` with its name from the same directory. For example, from the repository root, run

```sh
cd gallery/parser
cargo arcanum parser.rs
```

For larger maps, [explore four Cargo projects](projects/). The [SVG previews](previews/) are the still drawings used in the [reader’s guide](../README.md#read-the-map).

The [film project](film/) includes both movies, the scripts to rebuild them and [the printable orrery](film/orrery-ink.svg?raw=true) from the last shot of the tour.
