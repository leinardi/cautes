#!/usr/bin/env python3
#
# Copyright 2027 Roberto Leinardi.
#
# This program is free software: you can redistribute it and/or modify
# it under the terms of the GNU General Public License as published by
# the Free Software Foundation, either version 3 of the License, or
# (at your option) any later version.
#
# This program is distributed in the hope that it will be useful,
# but WITHOUT ANY WARRANTY; without even the implied warranty of
# MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
# GNU General Public License for more details.
#
# You should have received a copy of the GNU General Public License
# along with this program.  If not, see <https://www.gnu.org/licenses/>.
"""Records and renders the promo video of Cautes from the demo mode (docs/internal/release.md, "Promo video").

  promo.py                       everything: records the takes, renders the video
  promo.py record [TAKE ...]     records all takes, or the ones named
  promo.py render                renders the video from the recorded takes
  promo.py stills [TIME ...]     renders single frames, to look at before a render: two of every scene,
                                 or the ones at these times of the video, in seconds
  promo.py publish               uploads the rendered web version to GitHub as an attachment, and puts its
                                 address into the README and the website's home page (needs gh, logged in)

It needs the Meson build of the development profile (make meson-compile; make promo-video does both).
"""

import argparse
import fcntl
import importlib.util
import json
import os
import re
import shutil
import signal
import subprocess
import sys
from pathlib import Path

REPO = Path(__file__).resolve().parents[2]
ICON = REPO / "data/icons/com.leinardi.Cautes.svg"
MANIFEST = REPO / "build-aux/com.leinardi.Cautes.Devel.json"
SOURCES = Path(__file__).resolve().parent
# Where the published video is shown, and the picture the website shows before it plays.
PAGES = (REPO / "README.md", REPO / "docs/index.md")
POSTER = REPO / "docs/assets/promo-poster.jpg"
# GitHub shows a player in a README for an attachment only, and takes videos of up to 10 MB on a free plan.
ATTACHMENT = re.compile(r"https://github\.com/user-attachments/assets/[0-9a-f-]{36}")
ATTACHMENT_LIMIT = 10_000_000

PROGRAMS = {
    "Xvfb": "xvfb", "cc": "gcc", "dbus-daemon": "dbus-daemon", "ffmpeg": "ffmpeg", "flatpak": "flatpak",
    "gdbus": "libglib2.0-bin", "meson": "meson", "pkg-config": "pkgconf", "rsvg-convert": "librsvg2-bin",
}
MODULES = {
    "Xlib": "python3-xlib", "cairo": "python3-cairo", "gi": "python3-gi",
    "gi._gi_cairo": "python3-gi-cairo", "numpy": "python3-numpy",
    "scipy": "python3-scipy",
}


def installed(module):
    """Whether Python finds the module; looking one up in a package that is missing raises."""
    try:
        return importlib.util.find_spec(module) is not None
    except ImportError:
        return False


def check_tools():
    """Names every missing program and module at once, with its Debian and Ubuntu package."""
    missing = {package for program, package in PROGRAMS.items() if not shutil.which(program)}
    missing |= {package for module, package in MODULES.items() if not installed(module)}
    if missing:
        raise SystemExit(f"promo: not installed: sudo apt install {' '.join(sorted(missing))}")


def prepare(work):
    """Puts the fonts, the icon and the compiled director into work."""
    (work / "fonts").mkdir(parents=True, exist_ok=True)
    version = json.loads(MANIFEST.read_text())["runtime-version"]
    runtime = f"org.gnome.Platform//{version}"
    found = subprocess.run(["flatpak", "info", "--show-location", runtime], capture_output=True, text=True)
    fonts = list(Path(found.stdout.strip()).glob("files/share/fonts/Adwaita/*.ttf")) if found.returncode == 0 else []
    if not fonts:
        raise SystemExit(f"promo: no Adwaita fonts: flatpak install --user flathub {runtime}")
    for font in fonts:
        shutil.copy(font, work / "fonts")
    # Read by fontconfig in the renderer, which draws the captions in GNOME's font.
    (work / "fonts.conf").write_text(
        f'<?xml version="1.0"?><fontconfig><dir>{work}/fonts</dir><cachedir>{work}/fontcache</cachedir></fontconfig>'
    )
    subprocess.run(["rsvg-convert", "-w", "660", str(ICON), "-o", str(work / "icon.png")], check=True)
    flags = subprocess.run(
        ["pkg-config", "--cflags", "--libs", "gtk4"], capture_output=True, text=True, check=True
    ).stdout.split()
    subprocess.run(
        [
            "cc", "-shared", "-fPIC", "-O2", "-Wall", "-Wextra", "-o", str(work / "director.so"),
            str(SOURCES / "director.c"), *flags, "-lm",
        ],
        check=True,
    )


def record(work, build, names):
    """Records the takes of names, or all of them, one after another so that each has the machine."""
    from rig import Session, TakeError
    from storyboard import SCENES
    from takes import TAKES

    used = list(dict.fromkeys(scene.take for scene in SCENES if scene.take))
    for name in names:
        if name not in TAKES:
            raise SystemExit(f"promo: no take {name!r}: {', '.join(TAKES)}")
    for name in names or used:
        print(f"promo: recording {name}", flush=True)
        # Only a take that went well is kept: the one before is gone by then.
        footage = work / f"{name}.mkv"
        footage.with_suffix(".json").unlink(missing_ok=True)
        try:
            TAKES[name](Session(build, work / "fonts", work / "director.so", footage))
        except TakeError as error:
            raise SystemExit(f"promo: {name}: {error}") from error


def github(*arguments):
    """What gh api prints for these arguments."""
    done = subprocess.run(["gh", "api", *arguments], cwd=REPO, capture_output=True, text=True)
    if done.returncode:
        raise SystemExit(f"promo: gh api: {(done.stderr or done.stdout).strip()}")
    return done.stdout.strip()


def publish(video):
    """Uploads the web version and points the README and the website to it."""
    for program in ("ffmpeg", "gh"):
        if not shutil.which(program):
            raise SystemExit(f"promo: {program} is not installed")
    if not video.exists():
        raise SystemExit(f"promo: {video} is missing: run make promo-video PROMO_OPTIONS=render")
    if video.stat().st_size > ATTACHMENT_LIMIT:
        raise SystemExit(f"promo: {video} is over {ATTACHMENT_LIMIT} bytes: raise its -crf in render.py")
    # All that can fail comes before the upload, which cannot be taken back.
    poster = video.parent / "work" / POSTER.name
    # Decodes all of it: the first frame of a file that is cut off is still good.
    ffmpeg = ["ffmpeg", "-v", "error", "-xerror", "-err_detect", "explode", "-y", "-i", str(video)]
    first_frame = ["-frames:v", "1", "-q:v", "3", str(poster)]
    if any(subprocess.run([*ffmpeg, *output]).returncode for output in (["-f", "null", "-"], first_frame)):
        raise SystemExit(f"promo: {video} is not a complete video: run make promo-video PROMO_OPTIONS=render")
    pages = {page: page.read_text() for page in PAGES}
    for page, text in pages.items():
        if len(ATTACHMENT.findall(text)) != 1:
            raise SystemExit(f"promo: {page} does not have exactly one address of an attachment")
    # The request of gh's own --attach, which only puts files into issues and pull requests.
    repository = github("repos/{owner}/{repo}", "--jq", ".id")
    address = github(
        "--method", "POST", "--header", "Content-Type: application/octet-stream", "--input", str(video), "--jq", ".url",
        "https://uploads.github.com/user-attachments/assets"
        f"?name={video.name}&content_type=video/mp4&repository_id={repository}",
    )
    if not ATTACHMENT.fullmatch(address):
        raise SystemExit(f"promo: GitHub did not answer with the address of an attachment: {address!r}")
    for page, text in pages.items():
        page.write_text(ATTACHMENT.sub(address, text))
    shutil.copyfile(poster, POSTER)
    print(f"promo: {address}, now in {' and '.join(str(page.relative_to(REPO)) for page in PAGES)}: commit them")
    print("promo: put the address into the pull request's description too: until it is posted, visitors get a 404")


def main():
    """Parses the command line and runs it."""
    # An ordinary exit, so that what was started is ended too: the recorder would go on for ever.
    # A signal that is ignored stays so: nohup ignores SIGHUP.
    for number in (signal.SIGTERM, signal.SIGHUP):
        if signal.getsignal(number) != signal.SIG_IGN:
            signal.signal(number, lambda number, _: sys.exit(128 + number))

    parser = argparse.ArgumentParser(
        description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter, usage="%(prog)s [options] [command]"
    )
    parser.add_argument("--build", type=Path, default=REPO / "_build", help="the Meson build directory (_build)")
    parser.add_argument("--out", type=Path, default=REPO / "_promo", help="where the videos go (_promo)")
    parser.add_argument("command", nargs="?", default="all", choices=("all", "record", "render", "stills", "publish"))
    parser.add_argument("names", nargs="*", metavar="TAKE or TIME")
    options = parser.parse_args()
    if options.names and options.command not in ("record", "stills"):
        parser.error(f"{options.command} takes no names")

    out, build = options.out.resolve(), options.build.resolve()
    if options.command != "publish":
        check_tools()
    if options.command in ("all", "record") and not (build / "src/cautes").exists():
        raise SystemExit(f"promo: {build} is not built: run make meson-compile")
    work = out / "work"
    work.mkdir(parents=True, exist_ok=True)
    # Held until the process ends: a second run would write over the recordings of the first.
    lock = (work / "lock").open("w")
    try:
        fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
    except BlockingIOError:
        raise SystemExit(f"promo: another run is writing to {out}") from None
    if options.command == "publish":
        publish(out / "cautes-promo-web.mp4")
        return
    prepare(work)
    os.environ["FONTCONFIG_FILE"] = str(work / "fonts.conf")

    if options.command in ("all", "record"):
        record(work, build, options.names)
    if options.command == "stills":
        import render

        times = {}
        for index, scene in enumerate(render.SCENES if not options.names else ()):
            times[index] = [scene.seconds * 0.35, scene.seconds * 0.8]
        for value in options.names:
            try:
                index, t = render.scene_at(float(value))
            except ValueError:
                parser.error(f"{value!r} is not a time of the video, 0 to {render.story.TOTAL} s")
            times.setdefault(index, []).append(t)
        try:
            render.render_stills(work, times)
        except render.RenderError as error:
            raise SystemExit(f"promo: {error}") from error
        print(f"promo: the frames are in {work / 'stills'}")
    if options.command in ("all", "render"):
        import music
        import render

        print("promo: rendering", flush=True)
        music.compose(work / "music.wav")
        try:
            render.render_video(work, out, work / "music.wav")
        except render.RenderError as error:
            raise SystemExit(f"promo: {error}") from error
        print(f"promo: {out / 'cautes-promo.mp4'}, and contact-sheet.png to check it")


if __name__ == "__main__":
    # No bytecode in the source tree, from this process or the renderer's.
    sys.dont_write_bytecode = True
    os.environ["PYTHONDONTWRITEBYTECODE"] = "1"
    main()
