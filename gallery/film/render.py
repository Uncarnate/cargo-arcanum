"""Render the film from offline Arcanum drawings. Run prepare.py first."""

import argparse
from base64 import b64decode
from io import BytesIO
from pathlib import Path
import subprocess

from playwright.sync_api import sync_playwright

from prepare import BUILD

SRC = Path(__file__).resolve().parent / "src"
INPUTS = BUILD / "inputs"
SIZES = {"draft": 640, "web": 1024, "hd": 1920, "4k": 3840}


def js(name):
    return (SRC / f"{name}.js").read_text()


def stage(browser, width, portrait, preview):
    w, h = (720, 1280) if portrait else (1280, 720)
    page = browser.new_page(
        offline=True, viewport={"width": w, "height": h}, device_scale_factor=width / 1280
    )
    page.goto((INPUTS / "cargo-semver-checks.html").as_uri())
    page.wait_for_function("snapshot && !queue.size && !document.body.inert")
    # Use the exact name sigil Arcanum drew for its own map.
    brand = (INPUTS / "arcanum.html").read_text()
    svg = brand.split('id="drawing">', 1)[1].split("</script>", 1)[0]
    cut = js("teaser" if preview else "film")
    page.evaluate(
        f"""async options => {{
          {js("stage")}
          {js("motion")}
          {js("art")}
          {cut}
          const scene = await stageFilm(options);
          window.frameAt = makeFrames(scene, cameraMoves(scene), lettering(scene));
        }}""",
        {"width": w, "height": h, "sigil": svg},
    )
    return lambda time: b64decode(page.evaluate("t => frameAt(t)", time))


def teaser(frame):
    """The README animation and its reduced-motion still share an opening frame."""
    from PIL import Image

    fps = 24
    pictures = []
    for i in range(8 * fps):
        image = Image.open(BytesIO(frame(i / fps + 3.08))).convert("RGB")
        pictures.append(image.resize((1024, 576), Image.Resampling.LANCZOS))
    pictures[0].save(BUILD / "follow-a-call-still.webp", quality=94, method=6)
    times = [round(i * 1000 / fps) for i in range(len(pictures) + 1)]
    pictures[0].save(
        BUILD / "follow-a-call.webp", save_all=True, append_images=pictures[1:],
        duration=[b - a for a, b in zip(times, times[1:])], loop=0, quality=88,
        method=5, minimize_size=True, allow_mixed=True,
    )


def movie(frame, size, portrait):
    # Supersample the lettering and the fine lines together. Send lossless
    # frames straight to the encoder without writing a directory of stills.
    side = SIZES[size]
    w, h = side, side * 9 // 16
    if portrait:
        w, h = h, w
    draft = size == "draft"
    fps = 24 if draft else 60
    quality = {"draft": 25, "web": 24, "hd": 16, "4k": 16}[size]
    name = "follow-a-call" + ("-portrait" if portrait else "")
    dest = BUILD / (name + ("" if size == "web" else "-" + size) + ".mp4")
    temp = dest.with_suffix(".part.mp4")
    command = [
        "ffmpeg", "-y", "-loglevel", "error", "-f", "image2pipe", "-framerate", str(fps),
        "-vcodec", "png", "-i", "pipe:0", "-i", SRC / "thread.m4a",
        "-map_metadata", "-1", "-filter_threads", "2",
        "-vf", f"scale={w}:{h}:out_color_matrix=bt709:flags=lanczos+accurate_rnd,format=yuv420p,setsar=1",
        "-c:v", "libx264", "-crf", str(quality), "-preset", "veryfast" if draft else "fast",
        "-colorspace", "bt709", "-color_primaries", "bt709", "-color_trc", "bt709",
        "-c:a", "copy", "-movflags", "+faststart", temp,
    ]
    with subprocess.Popen(command, stdin=subprocess.PIPE) as ffmpeg:
        for i in range(24 * fps):
            ffmpeg.stdin.write(frame(i / fps))
            if i % fps == 0:
                print(f"{name} {i // fps}s", flush=True)
    if ffmpeg.returncode:
        raise SystemExit("FFmpeg failed")
    temp.replace(dest)
    print(dest)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--size", choices=SIZES, default="web")
    parser.add_argument("--portrait", action="store_true")
    mode = parser.add_mutually_exclusive_group()
    mode.add_argument("--frames", type=float, nargs="+", metavar="SECOND")
    mode.add_argument("--preview", action="store_true", help="Make both README WebPs")
    args = parser.parse_args()
    if not (INPUTS / "cargo-semver-checks.html").exists():
        parser.error("Run prepare.py first.")
    if args.preview and args.portrait:
        parser.error("The README preview is landscape.")
    width = 1920 if args.preview else {"draft": 1280, "web": 1920, "hd": 3840, "4k": 3840}[args.size]
    with sync_playwright() as playwright:
        browser = playwright.chromium.launch(
            args=["--disable-gpu", "--font-render-hinting=none", "--force-color-profile=srgb"]
        )
        frame = stage(browser, width, args.portrait, args.preview)
        if args.frames:
            for t in args.frames:
                (BUILD / f"frame-{t:g}.png").write_bytes(frame(t))
        elif args.preview:
            teaser(frame)
        else:
            movie(frame, args.size, args.portrait)
        browser.close()


if __name__ == "__main__":
    main()
