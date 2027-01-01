"""Render the film from offline Arcanum drawings. Run prepare.py first."""

import argparse
import subprocess
from base64 import b64decode
from io import BytesIO
from itertools import pairwise
from pathlib import Path

from prepare import BUILD, ROOT

SRC = Path(__file__).resolve().parent / "src"
SIZES = {"draft": 640, "web": 1024, "hd": 1920, "4k": 3840}


def frames(times, width, portrait=False, preview=False):
    """Keep one WebDriver session for each cut of the film. Stream frames on demand."""
    command = [
        "cargo", "run", "--quiet", "--locked", "--release", "--example", "film-frames",
        "--", "--width", str(width), "--build", BUILD,
    ]
    if portrait:
        command.append("--portrait")
    if preview:
        command.append("--preview")
    with subprocess.Popen(command, cwd=ROOT, stdin=subprocess.PIPE, stdout=subprocess.PIPE) as renderer:
        try:
            for t in times:
                renderer.stdin.write(f"{t}\n".encode())
                renderer.stdin.flush()
                image = renderer.stdout.readline()
                if not image:
                    raise SystemExit(f"Frame renderer stopped at {t:g}s")
                yield b64decode(image.strip(), validate=True)
        finally:
            renderer.stdin.close()
    if renderer.returncode:
        raise SystemExit("Frame renderer failed")


def previews(width):
    """Make the README loop, both tour stills and the framed poster."""
    from PIL import Image

    def picture(data):
        image = Image.open(BytesIO(data)).convert("RGB")
        return image.resize((1024, 576), Image.Resampling.LANCZOS)

    # The preview uses a fixed camera for the eight-second call scene.
    fps = 24
    shots = [16 + i / fps for i in range(8 * fps)] + [42.68]
    pictures = [picture(data) for data in frames(shots, width, preview=True)]
    poster = pictures.pop()
    pictures[0].save(BUILD / "arcanum-tour-still.webp", quality=98, method=6)
    times = [round(i * 1000 / fps) for i in range(len(pictures) + 1)]
    # Coarser WebP frame differences leave a dim trail where the star was,
    # especially visible when the loop returns to its first frame.
    pictures[0].save(
        BUILD / "arcanum-tour.webp",
        save_all=True,
        append_images=pictures[1:],
        duration=[b - a for a, b in pairwise(times)],
        loop=0,
        quality=98,
        method=5,
        minimize_size=True,
    )
    poster.save(BUILD / "orrery-poster.webp", quality=94, method=6)

    # The phone shot follows the star instead of using the README's fixed camera.
    portrait, = frames([18], width, portrait=True)
    still = Image.open(BytesIO(portrait)).convert("RGB")
    still.resize((576, 1024), Image.Resampling.LANCZOS).save(
        BUILD / "arcanum-tour-portrait-still.webp", quality=98, method=6
    )


def movie(width, size, portrait):
    # Supersample the lettering and the fine lines together. Send lossless
    # frames straight to the encoder without writing a directory of stills.
    side = SIZES[size]
    w, h = side, side * 9 // 16
    if portrait:
        w, h = h, w
    draft = size == "draft"
    fps = 24 if draft else 60
    quality = {"draft": 25, "web": 25, "hd": 16, "4k": 16}[size]
    film = "arcanum-tour"
    name = film + ("-portrait" if portrait else "")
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
        "-vcodec", "png", "-i", "pipe:0", "-i", SRC / "tour.m4a",
        "-i", SRC.parent / f"{film}.en.vtt", "-i", SRC.parent / f"{film}.fr-CA.vtt",
        "-map", "0:v", "-map", "1:a", "-map", "2:s", "-map", "3:s",
        "-map_metadata", "-1", "-metadata", "title=Arcanum · A Rust workspace tour", "-filter_threads", "2",
        "-vf", filters,
        "-c:v", "libx264", "-crf", str(quality), "-preset", "veryfast" if draft else "fast",
        "-c:a", "copy", "-c:s", "mov_text",
        "-metadata:s:s:0", "language=eng", "-metadata:s:s:0", "handler_name=English",
        "-metadata:s:s:1", "language=fra", "-metadata:s:s:1", "handler_name=Français (Canada)",
        "-disposition:s:0", "0", "-disposition:s:1", "0", "-movflags", "+faststart", temp,
    ]
    # fmt: on
    with subprocess.Popen(command, stdin=subprocess.PIPE) as ffmpeg:
        times = (i / fps for i in range(48 * fps))
        for i, data in enumerate(frames(times, width, portrait)):
            ffmpeg.stdin.write(data)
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
    mode.add_argument("--preview", action="store_true", help="Make the tour stills, README loop and poster")
    args = parser.parse_args()
    if args.preview and args.portrait:
        parser.error("--preview already makes stills in both orientations.")
    width = (
        1920 if args.preview else {"draft": 1280, "web": 1920, "hd": 3840, "4k": 3840}[args.size]
    )
    if args.preview:
        previews(width)
    elif args.frames:
        for t, data in zip(args.frames, frames(args.frames, width, args.portrait), strict=True):
            (BUILD / f"frame-{t:g}.png").write_bytes(data)
    else:
        movie(width, args.size, args.portrait)


if __name__ == "__main__":
    main()
