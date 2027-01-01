"""Generate the offline film inputs from the current checkout and public examples."""

import argparse
import subprocess
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
BUILD = ROOT / "target" / "film"
BEVY = "257d66e43afe776153eedb680bbf9171cd712f27"
SEMVER = "f7714a1c3ebfc1ba3e72af7515158df2fcaa8eff"


def prepare(projects, preview):
    inputs = BUILD / "inputs"
    inputs.mkdir(parents=True, exist_ok=True)

    def draw(name, *args):
        subprocess.run(
            ["cargo", "run", "--locked", "--release", "--", *args, "-o", inputs / f"{name}.html"],
            cwd=ROOT,
            check=True,
        )

    def checkout(name, revision):
        project = projects / name
        head = subprocess.check_output(["git", "rev-parse", "HEAD"], cwd=project, text=True)
        if head.strip() != revision:
            raise SystemExit(f"Expected {name} at {revision}, found {head.strip()}")
        return project / "Cargo.toml"

    manifest = checkout("cargo-semver-checks", SEMVER)
    if not preview:
        draw("bevy", "--workspace", "--tests", "--manifest-path", checkout("bevy", BEVY))
        draw("beacons", "gallery/beacons/beacons.rs")
    draw("orbits", "gallery/orbits/orbits.rs")
    draw("arcanum")
    draw("cargo-semver-checks", "--manifest-path", manifest)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("projects", type=Path, help="Parent directory of the public checkouts")
    parser.add_argument("--preview", action="store_true", help="Prepare only the tour stills, README loop and poster")
    args = parser.parse_args()
    prepare(args.projects.resolve(), args.preview)
