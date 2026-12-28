#!/bin/sh
# Run from any directory. Respect Cargo's target directory and build settings.
set -eu
cd "$(dirname "$0")/.."

draw() {
    cargo run --quiet --locked -- "$@"
}

preview() {
    output="gallery/previews/$1.svg"
    shift
    draw --background "$@" -o "$output"
}

mkdir -p gallery/previews
for name in automaton clock euclid orbits parser quicksort recursive; do
    file="gallery/$name/$name.rs"
    draw "$file" -o "gallery/$name/arcanum.html"
    preview "$name" "$file"
done
preview euclid-ink gallery/euclid/euclid.rs --canvas poster --theme ink
preview orbits-calls gallery/orbits/orbits.rs --view calls --item orrery
preview arcanum --view constellation
preview calls --view calls --item art --canvas wallpaper
