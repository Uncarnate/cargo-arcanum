"""Capture the project gallery from offline Arcanum files."""

import argparse
from base64 import b64decode
from pathlib import Path

from playwright.sync_api import expect, sync_playwright

PROJECTS = {
    "cargo-semver-checks": "cargo_semver_checks",
    "cargo-semver-checks-all-queries": None,
    "bevy": "bevy_ecs",
    "rust-analyzer": "syntax",
    "ripgrep": "rg",
}


def wait_for_map(page):
    # Each draw can enqueue the next level of visible children.
    page.wait_for_function("snapshot && !moving && !queue.size")


def save(stem, image):
    prefix, data = image.split(",", 1)
    assert prefix == "data:image/webp;base64"
    Path(__file__).with_name(f"{stem}.webp").write_bytes(b64decode(data))


def find(page, title):
    page.locator("#find").click()
    search = page.locator("#lookup input")
    search.fill(title)
    search.press("Enter")


def visible_map(page):
    # The detail canvas includes extra room for panning. Render just
    # the visible rectangle and any pinned trace, without the controls.
    wait_for_map(page)
    return page.evaluate("""() => {
        const canvas = document.createElement('canvas'), view = camera();
        render(canvas, view, innerWidth, innerHeight, view.cx, view.cy);
        if (!overlay.hidden) {
            const ctx = canvas.getContext('2d');
            ctx.resetTransform();
            ctx.drawImage(overlay, 0, 0);
        }
        return canvas.toDataURL('image/webp', 0.94);
    }""")


def world_traces(page, directory, suffix):
    page.goto((directory / f"bevy{suffix}.html").as_uri())
    wait_for_map(page)
    find(page, "bevy_ecs::world::World::new")
    expect(page.locator(".toggle")).to_be_focused(timeout=60000)
    page.keyboard.press("Enter")
    page.get_by_role("button", name="Show traces", exact=True).click()
    expect(page.locator("#relations")).to_be_hidden(timeout=60000)
    save(f"bevy-world-new{suffix}", visible_map(page))


def capture(page, project, member, directory):
    page.goto((directory / f"{project}.html").as_uri())
    sheet = page.locator("#sheet")
    wait_for_map(page)
    root = page.evaluate("regions[0].heading")
    views = [(root, project)]
    if member:
        suffix = "lib" if member == root else member
        views.append((f"{root}::{member}", f"{project}-{suffix}"))
    for title, stem in views:
        if title != root:
            find(page, title)
            expect(page.locator("h1 em")).to_have_text(title)
            image = visible_map(page)
        else:
            # Restore the printed key on the whole sheet.
            image = sheet.evaluate("""canvas => {
                const key = art.querySelector('.map-key');
                if (key) {
                    key.parentElement.omit = false;
                    snapshot = null;
                    draw();
                    key.parentElement.omit = true;
                }
                return canvas.toDataURL('image/webp', 0.94);
            }""")
        save(stem, image)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("directory", type=Path, help="Folder containing the HTML files")
    directory = parser.parse_args().directory.resolve()
    with sync_playwright() as playwright:
        browser = playwright.chromium.launch()
        page = browser.new_page(offline=True, viewport={"width": 2160, "height": 2160})
        for project, member in PROJECTS.items():
            capture(page, project, member, directory)
        page.close()
        # Trace highlights are sized in screen pixels. Keep them legible
        # at README width while saving the same 2160 px as the other maps.
        page = browser.new_page(
            offline=True, viewport={"width": 900, "height": 900}, device_scale_factor=2.4
        )
        for suffix in ("", "-with-tests"):
            world_traces(page, directory, suffix)
        browser.close()


if __name__ == "__main__":
    main()
