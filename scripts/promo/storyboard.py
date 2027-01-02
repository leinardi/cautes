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
"""The storyboard of the promo video: what it says, in which order and for how long.

The captions, the camera and the length of every scene are here and nowhere else. What the pointer does
in a scene is in takes.py. A scene recorded before its length grew has to be recorded again; a changed
caption or camera only needs a render.
"""

from dataclasses import dataclass

# The recorded window, in logical pixels, and the scale it is recorded at.
WINDOW_WIDTH, WINDOW_HEIGHT, SCALE = 1120, 720, 2

# A beat of the music, in seconds: the length of a scene is a multiple of it, so that scenes change on it.
BEAT = 0.6

# A camera position: when (seconds into the scene), the zoom, and the centre in the window's pixels.
Key = tuple[float, float, float, float]
WHOLE = (1, WINDOW_WIDTH / 2, WINDOW_HEIGHT / 2)

TIME_LAPSE = "Time-lapse · 60×"


@dataclass(frozen=True)
class Scene:
    """One scene: a part of a take under a caption, or a card when it has no take."""

    name: str
    take: str | None
    seconds: float
    title: str = ""
    subtitle: str = ""
    camera: tuple[Key, ...] = ((0, *WHOLE),)
    label: str = ""  # shown in the window's corner, for footage that is sped up
    music: str = ""  # "lift": the drums come in; "break": they pause for a bar


NAME = "Cautes"
TAGLINE = "Stress-test your processor and memory"
CLOSING_LINE = "Free and open source, for the Linux desktop"
CLOSING_BUTTON = "Get it on Flathub"
CLOSING_LINK = "github.com/leinardi/cautes"
# The runs are the demo's scripted ones: the video says so.
DISCLOSURE = "Recorded with simulated test runs, sped up."

RUN_VIEW = (1.1, 560, 340)
VERDICT = (1.25, 448, 288)

SCENES = (
    Scene("intro", None, 2.4),
    Scene(
        "home", "main", 6,
        "One click to check your machine",
        "A test of every core and the memory, then a plain answer",
        ((0, *WHOLE), (1.2, *WHOLE), (3.2, 1.2, 560, 260), (5.2, 1.2, 560, 260), (6, *WHOLE)),
    ),
    Scene(
        "tests", "main", 4.8,
        "Six tests, each with a purpose",
        "Find unstable undervolts, faulty memory and weak cooling",
    ),
    Scene(
        "setup", "main", 6,
        "Set each test up your way",
        "Duration, instruction set, CPUs and safety stops",
    ),
    Scene(
        "live", "main", 8.4,
        "Watch every core, live",
        "Clock, load and self-tests of every CPU, next to the temperature",
        ((0, *WHOLE), (1.2, *WHOLE), (3, *RUN_VIEW)),
        TIME_LAPSE, "lift",
    ),
    Scene(
        "error", "main", 7.2,
        "Errors are named by the core they hit",
        "A wrong result, a crash or a hang: you know where to look",
        ((0, *RUN_VIEW), (0.8, *RUN_VIEW), (2.6, 1.5, 410, 270), (4, 1.5, 410, 270), (5.4, 1.1, 560, 390)),
        TIME_LAPSE,
    ),
    Scene(
        "verdict", "main", 8.4,
        "A clear verdict, with the evidence",
        "What failed, where, and how hot it got over time",
        ((0, *VERDICT), (1.7, *VERDICT), (3.2, *WHOLE)),
        music="break",
    ),
    Scene(
        "retest", "main", 4.8,
        "Retest only the cores that failed",
        "Tune, then check again in minutes",
        ((0, *VERDICT), (1.4, *VERDICT), (2.4, *WHOLE)),
    ),
    Scene(
        "cooling", "cooling", 6,
        "Find what holds your processor back",
        "Temperature, power or clock: the Cooling test names the limit",
        ((0, *WHOLE), (1.4, *WHOLE), (3, 1.1, 560, 330)),
    ),
    Scene(
        "sequence", "sequence", 6,
        "Chain tests into sequences",
        "Start them in the evening, read the result in the morning",
    ),
    Scene(
        "sensors", "views", 7.2,
        "Keep an eye on every sensor",
        "Pin the ones that matter and follow them during a test",
    ),
    Scene(
        "hardware", "views", 4.8,
        "Know your hardware",
        "Cores, caches, clocks and memory at a glance",
    ),
    Scene(
        "history", "views", 6,
        "Every run is kept",
        "Open any past result and share it as text or JSON",
    ),
    Scene(
        "dark", "dark", 6,
        "From laptops to 128-thread workstations",
        "At home on GNOME, in light and dark",
        label=TIME_LAPSE,
    ),
    Scene("end", None, 6),
)

BY_NAME = {scene.name: scene for scene in SCENES}
STARTS = [round(sum(scene.seconds for scene in SCENES[:i]), 3) for i in range(len(SCENES))]
TOTAL = round(sum(scene.seconds for scene in SCENES), 3)

for _scene in SCENES:
    if abs(_scene.seconds / BEAT - round(_scene.seconds / BEAT)) > 1e-6:
        raise SystemExit(f"storyboard: {_scene.name} lasts {_scene.seconds} s, not a multiple of {BEAT} s")
