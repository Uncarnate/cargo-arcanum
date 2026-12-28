"""Render the film from offline Arcanum drawings. Run prepare.py first."""

import argparse
import subprocess
from base64 import b64decode, b64encode
from io import BytesIO
from itertools import pairwise
from pathlib import Path

from playwright.sync_api import sync_playwright
from prepare import BUILD

SRC = Path(__file__).resolve().parent / "src"
INPUTS = BUILD / "inputs"
SIZES = {"draft": 640, "web": 1024, "hd": 1920, "4k": 3840}


def js(name):
    return (SRC / f"{name}.js").read_text()


def stage(browser, width, portrait, short, preview):
    """Keep only the current workspace in the browser, including at 4K."""
    w, h = (720, 1280) if portrait else (1280, 720)
    brand = (INPUTS / "arcanum.html").read_text()
    sigil = brand.split('id="drawing">', 1)[1].split("</script>", 1)[0]
    options = {"width": w, "height": h, "sigil": sigil}
    scripts = ["stage", "motion", "art", "teaser" if short and preview else "film"]
    if not short:
        scripts += ["tour", "workspace", "poster"]
    source = "\n".join(map(js, scripts))
    page = playing = None

    def frame(time):
        nonlocal playing, page
        project = "cargo-semver-checks"
        if not short and time < 24:
            project = "bevy"
        elif not short and time >= 32:
            project = "orbits"
        if project != playing:
            if page:
                page.close()
            page = browser.new_page(
                offline=True, viewport={"width": w, "height": h}, device_scale_factor=width / 1280
            )
            page.goto((INPUTS / f"{project}.html").as_uri())
            page.wait_for_function("snapshot && !queue.size && !document.body.inert")
            if project == "orbits":
                options["room"] = b64encode((SRC / "room.webp").read_bytes()).decode()
            page.evaluate(
                f"""async options => {{
                  {source}
                  await document.fonts.ready;
                  const scene = stageFilm(options);
                  if (options.short) {{
                    const shot = await stageThread(scene);
                    window.frameAt = makeFrames(shot, cameraMoves(shot), lettering(shot));
                  }} else {{
                    window.frameAt = await tour(scene, lettering(scene), options);
                  }}
                }}""",
                dict(options, short=short, project=project),
            )
            if preview and project == "orbits":
                (BUILD / "orrery-ink.svg").write_text(page.evaluate("inkProof"), encoding="utf-8")
            playing = project
        return b64decode(page.evaluate("t => frameAt(t)", time))

    return frame


def previews(browser, width):
    """Make the README loop, its reduced-motion still and the framed poster."""
    from PIL import Image

    def picture(frame, t):
        image = Image.open(BytesIO(frame(t))).convert("RGB")
        return image.resize((1024, 576), Image.Resampling.LANCZOS)

    wall = stage(browser, width, portrait=False, short=False, preview=True)
    picture(wall, 42.68).save(BUILD / "orrery-poster.webp", quality=94, method=6)

    frame = stage(browser, width, portrait=False, short=True, preview=True)
    fps = 24
    pictures = [picture(frame, i / fps + 3.08) for i in range(8 * fps)]
    pictures[0].save(BUILD / "follow-a-call-still.webp", quality=98, method=6)
    times = [round(i * 1000 / fps) for i in range(len(pictures) + 1)]
    # Coarser WebP frame differences leave a dim trail where the star was,
    # especially visible when the loop returns to its first frame.
    pictures[0].save(
        BUILD / "follow-a-call.webp",
        save_all=True,
        append_images=pictures[1:],
        duration=[b - a for a, b in pairwise(times)],
        loop=0,
        quality=98,
        method=5,
        minimize_size=True,
    )


def movie(frame, size, portrait, short):
    # Supersample the lettering and the fine lines together. Send lossless
    # frames straight to the encoder without writing a directory of stills.
    side = SIZES[size]
    w, h = side, side * 9 // 16
    if portrait:
        w, h = h, w
    draft = size == "draft"
    fps = 24 if draft else 60
    quality = {"draft": 25, "web": 25, "hd": 16, "4k": 16}[size]
    film = "follow-a-call" if short else "arcanum-tour"
    name = film + ("-portrait" if portrait else "")
    title = "Arcanum · Follow a Call" if short else "Arcanum · A Rust workspace tour"
    score = "thread.m4a" if short else "tour.m4a"
    dest = BUILD / (name + ("" if size == "web" else "-" + size) + ".mp4")
    temp = dest.with_suffix(".part.mp4")
    # Chromium supplies RGB stills. Tag the converted frames as well as
    # choosing the conversion matrix so players agree on the night sky.
    filters = (
        f"scale={w}:{h}:out_color_matrix=bt709:flags=lanczos+accurate_rnd,"
        "format=yuv420p,setsar=1,setparams=color_primaries=bt709:color_trc=bt709:colorspace=bt709"
    )
    # fmt: off
    command = [
        "ffmpeg", "-y", "-loglevel", "error", "-f", "image2pipe", "-framerate", str(fps),
        "-vcodec", "png", "-i", "pipe:0", "-i", SRC / score,
        "-i", SRC.parent / f"{film}.en.vtt", "-i", SRC.parent / f"{film}.fr-CA.vtt",
        "-map", "0:v", "-map", "1:a", "-map", "2:s", "-map", "3:s",
        "-map_metadata", "-1", "-metadata", "title=" + title, "-filter_threads", "2",
        "-vf", filters,
        "-c:v", "libx264", "-crf", str(quality), "-preset", "veryfast" if draft else "fast",
        "-c:a", "copy", "-c:s", "mov_text",
        "-metadata:s:s:0", "language=eng", "-metadata:s:s:0", "handler_name=English",
        "-metadata:s:s:1", "language=fra", "-metadata:s:s:1", "handler_name=Français (Canada)",
        "-disposition:s:0", "0", "-disposition:s:1", "0", "-movflags", "+faststart", temp,
    ]
    # fmt: on
    with subprocess.Popen(command, stdin=subprocess.PIPE) as ffmpeg:
        for i in range((24 if short else 48) * fps):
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
    parser.add_argument("--short", action="store_true", help="Render the original 24-second film")
    mode = parser.add_mutually_exclusive_group()
    mode.add_argument("--frames", type=float, nargs="+", metavar="SECOND")
    mode.add_argument("--preview", action="store_true", help="Make the README WebPs and SVG poster")
    args = parser.parse_args()
    projects = ["arcanum", "cargo-semver-checks"]
    if not args.short or args.preview:
        projects.append("orbits")
    if not args.short and not args.preview:
        projects.append("bevy")
    if any(not (INPUTS / f"{name}.html").exists() for name in projects):
        parser.error("Run prepare.py first.")
    if args.preview and args.portrait:
        parser.error("The README preview is landscape.")
    width = (
        1920 if args.preview else {"draft": 1280, "web": 1920, "hd": 3840, "4k": 3840}[args.size]
    )
    with sync_playwright() as playwright:
        browser = playwright.chromium.launch(
            args=["--disable-gpu", "--font-render-hinting=none", "--force-color-profile=srgb"]
        )
        if args.preview:
            previews(browser, width)
        else:
            frame = stage(browser, width, args.portrait, args.short, preview=False)
            if args.frames:
                for t in args.frames:
                    (BUILD / f"frame-{t:g}.png").write_bytes(frame(t))
            else:
                movie(frame, args.size, args.portrait, args.short)
        browser.close()


if __name__ == "__main__":
    main()
