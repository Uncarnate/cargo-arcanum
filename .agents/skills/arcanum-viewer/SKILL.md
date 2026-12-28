---
name: arcanum-viewer
description: Diagnose and test cargo-arcanum’s offline HTML viewer. Use for changes to zoom, nested detail, hit testing, navigation, pinned calls, print or SVG download.
---

# Check the offline viewer

## Reproduce from the checkout

Use a fresh HTML file after each change. The viewer script and drawing are embedded at generation time. From the repository root in a POSIX shell, run

```sh
out=$(mktemp -d)
cargo run --locked -- gallery/clock/clock.rs -o "$out/clock.html"
cargo run --locked -- -o "$out/map.html"
```

Use the clock for `clock → dial::hands::hour`. Use the self-map for nested circles and Find (`art::glyph::glyph`). For a focused chart add `--view calls --item hands::hour` to the clock command. For syntax use `--view seal --item dial`. Give each output its own filename.

## Locate the problem

- A wrong count or endpoint in both formats usually starts in `src/source/`. Check the directed pair and its site count. For misplaced routes inspect `src/art/overview/` and `src/art/routes.rs`.
- For a viewer-only failure, check the data attributes in the generated SVG and the script order in `src/viewer.rs`. The scripts share one scope. `src/viewer.js` parses the drawing off the document. The canvas displays it and the original SVG remains available for export.
- For a jump at a zoom threshold, compare the same rim crossing before and after detail loads. Check `src/viewer/inset.js`, `lens.js` and `detail.js` for transforms and hit testing. A child can share a circle with its siblings. Search and breadcrumbs must work even before its layer loads.
- For a missing highlight, compare `trace.js` and `sidebar.js` with `export.js` and `window.js`. Hover is temporary. **Current view** and **Selection** keep pinned highlights. **Whole drawing** uses the original SVG.

## Verify the interaction

Run `python3 tests/viewer.py` from the root with Python Playwright, Chromium and Firefox installed. If setting up a fresh Python environment, use `python3 -m pip install playwright` and `python3 -m playwright install chromium firefox`. The suite generates its own fixtures and opens them offline.

Add a small fixture or extend an existing one in `tests/viewer.py`. Use `on_path` for clicks on real curves and wait for the visible result. For a settled map, follow `wait_for_map` in `gallery/projects/capture.py`. A first paint can still have nested detail queued.

For navigation changes, find a function with `/`. Press Enter to visit it and Enter again to open its calls. Choose **Show traces** to frame all direct calls. Go Back, expand a long list and use **Trace** to frame one call. Resize the window and go Back to check the original list and scroll position. For selection changes, try Shift+Enter in Find and cross the three-to-four pin boundary in both directions.

For export, pan away from a pin and compare **Selection**, **Current view** and **Whole drawing** in **Print & export**. Check the downloaded SVG, the browser print shortcut and the camera after cancel. Verify a one-page PDF when switching between portrait and landscape. In Firefox a viewport height in print CSS can refer to the previous paper orientation.

For a poster, select the rim of the [orrery](../../../gallery/orbits/arcanum.html). Check that zooming leaves the printed circle the same size and that the PDF includes the weave, the sun and the ticks over public functions. Firefox can snapshot new SVG `<use>` elements before their contents appear. Inspect the actual PDF as well as the preview.
