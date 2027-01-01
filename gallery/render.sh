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
for name in beacons clock orbits rose rover snowflake; do
    file="gallery/$name/$name.rs"
    draw "$file" -o "gallery/$name/arcanum.html"
    preview "$name" "$file"
done
preview orbits-calls gallery/orbits/orbits.rs --view calls --item orrery
preview arcanum --view constellation
preview calls --view calls --item art --canvas wallpaper

# Give readers the actual window to compare with its call map.
bin="${CARGO_TARGET_DIR:-target}/gallery"
mkdir -p "$bin"
rustc --edition=2024 gallery/rose/rose.rs -o "$bin/rose"
"$bin/rose" > gallery/rose/window.svg
