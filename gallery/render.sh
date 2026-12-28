#!/bin/sh
# Run from any directory. Respect Cargo's target directory and build settings.
set -eu
cd "$(dirname "$0")/.."

draw() {
    cargo run --quiet --locked -- --background "$@"
}

for name in euclid recursive quicksort parser automaton clock; do
    draw "gallery/source/$name.rs" -o "gallery/$name.svg"
done
draw gallery/source/euclid.rs --canvas poster --theme ink -o gallery/euclid-ink.svg
draw gallery/source/orbits.rs --view constellation -o gallery/orrery.svg
draw gallery/source/orbits.rs --view calls --item orrery -o gallery/orrery-calls.svg
draw --view constellation -o gallery/arcanum.svg
draw --view calls --item art --canvas wallpaper -o gallery/calls.svg
