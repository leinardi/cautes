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
"""Renders the scenes of the storyboard: the window on a blue ground, its caption, camera and cursor."""

import bisect
import json
import math
import os
import subprocess
from functools import cache
from multiprocessing import Pool
from pathlib import Path

import cairo
import gi
import numpy as np
from scipy.ndimage import gaussian_filter

import storyboard as story
from storyboard import SCALE, SCENES, STARTS, WINDOW_HEIGHT, WINDOW_WIDTH

gi.require_version("Pango", "1.0")
gi.require_version("PangoCairo", "1.0")
from gi.repository import Pango, PangoCairo  # noqa: E402

WIDTH, HEIGHT, FPS = 2560, 1440, 60
CROSSFADE = 0.4
# The window in the frame.
VIEW_WIDTH = 1760
VIEW_SCALE = VIEW_WIDTH / WINDOW_WIDTH
VIEW_HEIGHT = round(WINDOW_HEIGHT * VIEW_SCALE)
VIEW_X, VIEW_Y = (WIDTH - VIEW_WIDTH) // 2, 258
# The ground, from top to bottom, and the glow on it: blue, green, red. The blues of the brand.
TOP, BOTTOM, GLOW = (134, 66, 23), (59, 26, 9), (62, 34, 14)
BUTTON_TEXT = (0.06, 0.2, 0.42)
CURSOR = ((0, 16), (3.7, 12.6), (6.1, 18.2), (8.7, 17.1), (6.3, 11.6), (11.3, 11.3))
COLOR = ["-colorspace", "bt709", "-color_primaries", "bt709", "-color_trc", "bt709"]


class RenderError(Exception):
    """What keeps a scene from being rendered. Not SystemExit: a pool waits for ever for a worker it ends."""


def ease(t):
    """0 to 1, smoothly, for t from 0 to 1."""
    t = min(1, max(0, t))
    return t**3 * (t * (6 * t - 15) + 10)


def surface(pixels):
    """A cairo surface on an array of BGR0 pixels."""
    height, width, _ = pixels.shape
    return cairo.ImageSurface.create_for_data(pixels, cairo.FORMAT_RGB24, width, height, width * 4)


def rounded(context, x, y, width, height, radius):
    """Adds a rounded rectangle to the path."""
    context.new_sub_path()
    context.arc(x + width - radius, y + radius, radius, -math.pi / 2, 0)
    context.arc(x + width - radius, y + height - radius, radius, 0, math.pi / 2)
    context.arc(x + radius, y + height - radius, radius, math.pi / 2, math.pi)
    context.arc(x + radius, y + radius, radius, math.pi, 1.5 * math.pi)
    context.close_path()


@cache
def ground(shadow):
    """The blue ground, with the window's shadow or without."""
    y, x = np.mgrid[0:HEIGHT, 0:WIDTH].astype(np.float32)
    down = (y / HEIGHT)[..., None]
    image = np.array(TOP, np.float32) * (1 - down) + np.array(BOTTOM, np.float32) * down
    glow = np.exp(-(((x - WIDTH / 2) / 1100) ** 2 + ((y - HEIGHT * 0.42) / 700) ** 2))[..., None]
    image += glow * np.array(GLOW, np.float32)
    if shadow:
        mask = np.zeros((HEIGHT, WIDTH), np.float32)
        mask[VIEW_Y + 18 : VIEW_Y + VIEW_HEIGHT + 18, VIEW_X : VIEW_X + VIEW_WIDTH] = 1
        image *= 1 - gaussian_filter(mask, 32)[..., None] * 0.5
    # A little noise, or the gradient shows its steps.
    image += np.random.default_rng(1).uniform(-0.7, 0.7, (HEIGHT, WIDTH, 1)).astype(np.float32)
    pixels = np.zeros((HEIGHT, WIDTH, 4), np.uint8)
    pixels[..., :3] = np.clip(image, 0, 255).astype(np.uint8)
    return pixels


def draw_text(context, text, size, y, alpha, weight=400, x=WIDTH / 2, color=(1, 1, 1)):
    """Draws a line of text centred on x, and refuses one wider than the frame."""
    if alpha <= 0:
        return
    layout = PangoCairo.create_layout(context)
    font = Pango.FontDescription("Adwaita Sans")
    font.set_weight(Pango.Weight(weight))
    font.set_absolute_size(size * Pango.SCALE)
    layout.set_font_description(font)
    layout.set_text(text, -1)
    width, _ = layout.get_pixel_size()
    if width > WIDTH * 0.9:
        raise RenderError(f"storyboard: too long for the frame: {text!r}")
    context.move_to(x - width / 2, y)
    context.set_source_rgba(*color, alpha)
    PangoCairo.show_layout(context, layout)


class Footage:
    """The recording of a scene, read frame by frame."""

    def __init__(self, work, scene, skip=0.0):
        video = work / f"{scene.take}.mkv"
        notes = video.with_suffix(".json")
        if not video.exists() or not notes.exists():
            raise RenderError(f"{video} is missing: record the take {scene.take!r}")
        notes = json.loads(notes.read_text())
        recorded = notes["scenes"].get(scene.name)
        if recorded is None or recorded["seconds"] < scene.seconds:
            raise RenderError(f"the recording does not hold {scene.seconds} s of {scene.name}: record {scene.take!r}")
        self.camera = scene.camera
        self.start = recorded["start"]
        self.path, self.clicks = notes["path"], notes["clicks"]
        self.times = [point[0] for point in self.path]
        self.pixels = None
        self.decoder = subprocess.Popen(
            [
                "ffmpeg", "-v", "error", "-ss", str(self.start + skip), "-i", str(video),
                "-vf", f"fps={FPS}", "-f", "rawvideo", "-pix_fmt", "bgr0", "-",
            ],
            stdout=subprocess.PIPE, stderr=subprocess.DEVNULL,
        )

    def advance(self):
        """Reads the next frame; the last one stays when there is none."""
        shape = (WINDOW_HEIGHT * SCALE, WINDOW_WIDTH * SCALE, 4)
        data = self.decoder.stdout.read(math.prod(shape))
        if len(data) == math.prod(shape):
            self.pixels = np.frombuffer(bytearray(data), np.uint8).reshape(shape)

    def close(self):
        """Ends the decoder."""
        self.decoder.stdout.close()
        self.decoder.wait()

    def _view(self, t):
        """The zoom and the centre at t."""
        if t <= self.camera[0][0]:
            return self.camera[0][1:]
        for (start, *before), (end, *after) in zip(self.camera, self.camera[1:]):
            if t <= end:
                step = ease((t - start) / (end - start))
                return [a + (b - a) * step for a, b in zip(before, after)]
        return self.camera[-1][1:]

    def _pointer(self, now):
        i = max(0, bisect.bisect_right(self.times, now) - 1)
        time, x, y = self.path[i]
        if i + 1 < len(self.path) and self.times[i + 1] - time < 0.1:
            next_time, next_x, next_y = self.path[i + 1]
            part = (now - time) / max(1e-6, next_time - time)
            x, y = x + (next_x - x) * part, y + (next_y - y) * part
        return x, y

    def draw(self, context, t, alpha):
        """Draws the window at t with its cursor."""
        zoom, x, y = self._view(t)
        left = min(WINDOW_WIDTH - WINDOW_WIDTH / zoom, max(0, x - WINDOW_WIDTH / zoom / 2))
        top = min(WINDOW_HEIGHT - WINDOW_HEIGHT / zoom, max(0, y - WINDOW_HEIGHT / zoom / 2))
        scale = VIEW_SCALE * zoom
        context.save()
        rounded(context, VIEW_X, VIEW_Y, VIEW_WIDTH, VIEW_HEIGHT, 24)
        context.clip()
        context.push_group()
        context.translate(VIEW_X - left * scale, VIEW_Y - top * scale)
        context.scale(scale / SCALE, scale / SCALE)
        context.set_source_surface(surface(self.pixels), 0, 0)
        context.get_source().set_filter(cairo.FILTER_GOOD)
        context.paint()
        context.scale(SCALE, SCALE)
        now = self.start + t
        for time, click_x, click_y in self.clicks:
            age = (now - time) / 0.45
            if 0 <= age < 1:
                context.arc(click_x, click_y, 4 + 22 * (1 - (1 - age) ** 2), 0, 2 * math.pi)
                context.set_source_rgba(0.21, 0.52, 0.89, 0.45 * (1 - age))
                context.fill()
        context.translate(*self._pointer(now))
        context.scale(1.25, 1.25)
        context.move_to(0, 0)
        for point in CURSOR:
            context.line_to(*point)
        context.close_path()
        context.set_line_join(cairo.LINE_JOIN_ROUND)
        context.set_line_width(2.4)
        context.set_source_rgb(1, 1, 1)
        context.stroke_preserve()
        context.set_source_rgb(0.08, 0.08, 0.1)
        context.fill()
        context.pop_group_to_source()
        context.paint_with_alpha(alpha)
        context.restore()


def draw_caption(context, scene, alpha, shift):
    """The title and the subtitle over the window."""
    if scene.title:
        draw_text(context, scene.title, 76, 58 + shift, alpha, 800)
        draw_text(context, scene.subtitle, 40, 164 + shift, alpha * 0.82)


def draw_label(context, text, alpha):
    """The label in the window's corner."""
    if text and alpha > 0:
        rounded(context, VIEW_X + VIEW_WIDTH - 330, VIEW_Y + VIEW_HEIGHT - 84, 300, 56, 28)
        context.set_source_rgba(0.06, 0.1, 0.2, 0.82 * alpha)
        context.fill()
        draw_text(context, text, 27, VIEW_Y + VIEW_HEIGHT - 74, alpha, 600, VIEW_X + VIEW_WIDTH - 180)


def draw_icon(context, work, y, size, alpha):
    """The application's icon, centred."""
    image = cairo.ImageSurface.create_from_png(str(work / "icon.png"))
    context.save()
    context.translate((WIDTH - size) / 2, y - size / 2)
    context.scale(size / image.get_width(), size / image.get_width())
    context.set_source_surface(image, 0, 0)
    context.paint_with_alpha(alpha)
    context.restore()


def draw_card(context, work, name, t, alpha):
    """The opening card, or the closing one."""

    def appear(start):
        return ease((t - start) / 0.6) * alpha

    if name == "intro":
        # Complete from the first frame on: many sites show that frame as the preview of the video.
        draw_icon(context, work, 540, 330, alpha)
        draw_text(context, story.NAME, 150, 730, alpha, 800)
        draw_text(context, story.TAGLINE, 54, 930, alpha * 0.88)
        return
    draw_icon(context, work, 420, 300, appear(0.1))
    draw_text(context, story.NAME, 140, 590, appear(0.25), 800)
    draw_text(context, story.CLOSING_LINE, 52, 780, appear(0.5) * 0.9)
    rounded(context, WIDTH / 2 - 330, 905, 660, 108, 54)
    context.set_source_rgba(1, 1, 1, appear(0.9))
    context.fill()
    draw_text(context, story.CLOSING_BUTTON, 50, 926, appear(0.9), 800, color=BUTTON_TEXT)
    draw_text(context, story.CLOSING_LINK, 42, 1060, appear(1.2) * 0.88)
    draw_text(context, story.DISCLOSURE, 27, 1340, appear(1.4) * 0.6)


def draw_frame(work, index, t, footage, footage_before):
    """The frame of a scene at t, with the scene before it fading out."""
    scene, before = SCENES[index], SCENES[index - 1] if index else None
    shown = ease(t / CROSSFADE) if before else 1
    window = (shown if scene.take else 0) + (1 - shown if before and before.take else 0)
    if window in (0, 1):
        frame = ground(bool(window)).copy()
    else:
        frame = (ground(False) * (1 - window) + ground(True) * window).astype(np.uint8)
    context = cairo.Context(surface(frame))
    if shown < 1:
        if footage_before:
            footage_before.draw(context, before.seconds + t, 1 if footage else 1 - shown)
        else:
            draw_card(context, work, before.name, before.seconds + t, 1 - shown)
    if footage:
        footage.draw(context, t, shown)
    else:
        draw_card(context, work, scene.name, t, 1)
    if before and t < CROSSFADE:
        draw_caption(context, before, 1 - ease(t / 0.22), -10 * ease(t / 0.22))
    entered = ease((t - 0.18) / 0.45)
    draw_caption(context, scene, entered, 18 * (1 - entered))
    if before and before.label == scene.label:
        draw_label(context, scene.label, 1)
    else:
        draw_label(context, before.label if before else "", 1 - shown)
        draw_label(context, scene.label, shown)
    # To black at the end, but not from black at the start: see the opening card.
    black = ease((t - scene.seconds + 0.7) / 0.7) if scene is SCENES[-1] else 0
    if black > 0:
        context.set_source_rgba(0, 0, 0, black)
        context.paint()
    return frame


def render_scene(work, index, stills=None):
    """Renders a scene into work/scene-NN.mp4, or only its frames at the times of stills as PNGs."""
    scene, before = SCENES[index], SCENES[index - 1] if index else None
    footage = Footage(work, scene) if scene.take else None
    footage_before = Footage(work, before, before.seconds) if before and before.take else None
    frames = round(scene.seconds * FPS)
    wanted = None if stills is None else {min(frames - 1, max(0, round(t * FPS))) for t in stills}
    encoder = None
    if wanted is None:
        encoder = subprocess.Popen(
            [
                "ffmpeg", "-v", "error", "-y", "-f", "rawvideo", "-pix_fmt", "bgr0", "-s", f"{WIDTH}x{HEIGHT}",
                "-r", str(FPS), "-i", "-", "-vf", "scale=out_color_matrix=bt709:out_range=tv",
                "-c:v", "libx264", "-preset", "veryfast", "-crf", "8", "-pix_fmt", "yuv420p", *COLOR,
                str(work / f"scene-{index:02}.mp4"),
            ],
            stdin=subprocess.PIPE,
        )
    for number in range(frames):
        t = number / FPS
        if footage:
            footage.advance()
        if footage_before and t < CROSSFADE:
            footage_before.advance()
        if encoder:
            encoder.stdin.write(draw_frame(work, index, t, footage, footage_before).data)
        elif number in wanted:
            frame = draw_frame(work, index, t, footage, footage_before)
            surface(frame).write_to_png(str(work / "stills" / f"{index:02}-{scene.name}-{t:04.1f}.png"))
    for source in (footage, footage_before):
        if source:
            source.close()
    if encoder:
        encoder.stdin.close()
        if encoder.wait():
            raise RenderError(f"ffmpeg did not encode {scene.name}")


def workers():
    """How many scenes to render at once: each takes a few hundred megabytes and an encoder."""
    return max(1, min(8, (os.cpu_count() or 4) // 4))


def render_stills(work, times):
    """Renders single frames into work/stills: times maps a scene's index to its moments."""
    (work / "stills").mkdir(exist_ok=True)
    for old in (work / "stills").glob("*.png"):
        old.unlink()
    with Pool(workers()) as pool:
        pool.starmap(render_scene, [(work, index, moments) for index, moments in times.items()], chunksize=1)


def render_video(work: Path, out: Path, music: Path):
    """Renders the whole video into out, with the music, without it, at 1080p, and for the web."""
    with Pool(workers()) as pool:
        pool.starmap(render_scene, [(work, index) for index in range(len(SCENES))], chunksize=1)
    listed = work / "scenes.txt"
    listed.write_text("".join(f"file 'scene-{index:02}.mp4'\n" for index in range(len(SCENES))))
    ffmpeg = ["ffmpeg", "-v", "error", "-y"]
    x264 = ["-c:v", "libx264", "-preset", "slow", "-pix_fmt", "yuv420p", "-color_range", "tv", *COLOR]
    end = ["-movflags", "+faststart"]
    full = out / "cautes-promo.mp4"
    for command in (
        [
            *ffmpeg, "-f", "concat", "-safe", "0", "-i", str(listed), "-i", str(music), "-map", "0:v", "-map", "1:a",
            "-af", "loudnorm=I=-16:TP=-1.5:LRA=11,aresample=48000", *x264, "-crf", "17",
            "-c:a", "aac", "-b:a", "256k", *end, str(full),
        ],
        [*ffmpeg, "-i", str(full), "-c", "copy", "-an", *end, str(out / "cautes-promo-no-music.mp4")],
        [
            *ffmpeg, "-i", str(full), "-vf", "scale=1920:-2:flags=lanczos", *x264, "-crf", "21",
            "-c:a", "copy", *end, str(out / "cautes-promo-1080p.mp4"),
        ],
        # For the README and the website: small enough for an attachment on GitHub (promo.py publish).
        [
            *ffmpeg, "-i", str(full), "-vf", "fps=30,scale=1920:-2:flags=lanczos", *x264, "-crf", "25",
            "-c:a", "aac", "-b:a", "128k", *end, str(out / "cautes-promo-web.mp4"),
        ],
        [
            *ffmpeg, "-i", str(full), "-vf", f"fps=1/2,scale=640:-1,tile=5x{math.ceil(story.TOTAL / 10)}:padding=6",
            "-frames:v", "1", str(out / "contact-sheet.png"),
        ],
    ):
        subprocess.run(command, check=True)


def scene_at(seconds):
    """The index of the scene at this time of the video, and the time in it."""
    if not 0 <= seconds < story.TOTAL:
        raise ValueError(seconds)
    index = bisect.bisect_right(STARTS, seconds) - 1
    return index, seconds - STARTS[index]
