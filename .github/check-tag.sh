#!/usr/bin/env bash
set -euo pipefail

version=$(cargo metadata --locked --no-deps --format-version 1 |
  jq -er '.packages[] | select(.name == "cargo-arcanum") | .version')
if [[ "$GITHUB_REF_NAME" != "v$version" ]]; then
  echo "::error::Expected tag v$version to match Cargo.toml."
  exit 1
fi
