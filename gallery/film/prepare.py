"""Generate the offline film inputs from the current checkout and public examples."""

import argparse
from pathlib import Path
import subprocess

ROOT = Path(__file__).resolve().parents[2]
BUILD = ROOT / "target" / "film"
SEMVER = "f7714a1c3ebfc1ba3e72af7515158df2fcaa8eff"


def prepare(projects):
    inputs = BUILD / "inputs"
    inputs.mkdir(parents=True, exist_ok=True)

    def draw(name, *args):
        subprocess.run(
            ["cargo", "run", "--locked", "--release", "--", *args, "-o", inputs / f"{name}.html"],
            cwd=ROOT, check=True,
        )

    def checkout(name, revision):
        project = projects / name
        head = subprocess.check_output(["git", "rev-parse", "HEAD"], cwd=project, text=True)
        if head.strip() != revision:
            raise SystemExit(f"Expected {name} at {revision}, found {head.strip()}")
        return project / "Cargo.toml"

    manifest = checkout("cargo-semver-checks", SEMVER)
    draw("arcanum")
    draw("cargo-semver-checks", "--manifest-path", manifest)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("projects", type=Path, help="Parent directory of the public checkouts")
    prepare(parser.parse_args().projects.resolve())
