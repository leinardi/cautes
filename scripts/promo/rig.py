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
"""Records the demo mode for the promo video.

The demo runs on an Xvfb of its own at twice the scale, with a D-Bus session, a home and settings of its
own, so the host's desktop, theme and data never reach the video and nothing of them is touched. The
pointer is moved with XTEST; its path is saved next to the footage and the render draws the cursor.
"""

import atexit
import json
import math
import os
import shutil
import subprocess
import tempfile
import time
from dataclasses import dataclass
from pathlib import Path

from Xlib import X, display
from Xlib.ext import xtest

from storyboard import BY_NAME, SCALE, WINDOW_HEIGHT, WINDOW_WIDTH

ACTIONS_PATH = "/com/leinardi/Cautes/Devel"
# Recorded after the end of each scene, for the crossfade into the next.
TAIL = 0.5
# ffmpeg needs a moment before the first frame it keeps.
FFMPEG_START = 0.6

BUS_CONFIG = """<busconfig><type>session</type><listen>unix:abstract={name}</listen>
<auth>EXTERNAL</auth><policy context="default"><allow send_destination="*" eavesdrop="true"/>
<allow eavesdrop="true"/><allow own="*"/></policy></busconfig>"""

SETTINGS = """[Settings]
gtk-font-name=Adwaita Sans 11
gtk-enable-animations=true
gtk-xft-antialias=1
gtk-xft-hinting=0
"""

# GNOME's blue instead of the host's accent, and no frame around a window without a window manager.
CSS = """:root {{ --accent-bg-color: #3584e4; --accent-color: {accent}; }}
window.csd, window.solid-csd {{
  margin: 0; padding: 0; border: none; box-shadow: none; border-radius: 0; outline: none;
}}
window.devel headerbar {{ background-image: none; }}
"""


class TakeError(Exception):
    """A take that did not go as written."""


@dataclass(frozen=True)
class Session:
    """Where a take runs and what it is saved as."""

    build: Path  # the Meson build directory
    fonts: Path
    director: Path  # the compiled director.c
    footage: Path  # the take's .mkv


class Rig:
    """One launch of the demo, its pointer and its recording. Positions are in logical pixels."""

    def __init__(self, session, *arguments, style="light"):
        self.session = session
        self.processes = []
        self.origin = None
        self.scene_start = self.scene_end = None
        self.directory = Path(tempfile.mkdtemp(prefix="cautes-promo-"))
        atexit.register(self.close)
        self._start_display()
        self._start_bus()
        self._start_demo(arguments, style)
        self._focus()
        self.pointer(WINDOW_WIDTH - 30, WINDOW_HEIGHT - 20)
        self.action("demo-style", f"<'{style}'>")
        # The demo reads its machine and its history off the main thread, then fills the rows again.
        self.pause(2.5)

    # What the takes use.

    def action(self, name, value=None):
        """Activates an action of the application."""
        self._gdbus(
            "call", "--session", "--dest", self.owner, "--object-path", ACTIONS_PATH,
            "--method", "org.gtk.Actions.Activate", name, f"[{value}]" if value else "@av []", "{}",
        )

    def speed(self, factor):
        """How many times faster than real time the demo's runs go: 1, 10, 60 or 600."""
        self.action("demo-speed", f"<uint32 {factor}>")

    def scroll(self, position, milliseconds):
        """Starts scrolling the page to position, smoothly."""
        self._direct(f"scroll {position} {milliseconds}")

    def find(self, label):
        """The centre of the first widget with this label or tooltip."""
        widgets = self._widgets()
        for _, x, y, width, height, text in widgets:
            if text == label:
                return x + width / 2, y + height / 2
        shown = sorted({widget[5] for widget in widgets if widget[5]})
        raise TakeError(f"no {label!r} in the window, which shows: {shown}")

    def find_button_right_of(self, label):
        """The centre of the last button in the row of this label."""
        _, row = self.find(label)
        buttons = [w for w in self._widgets() if "Button" in w[0] and w[3] < 60 and abs(w[2] + w[4] / 2 - row) < 28]
        if not buttons:
            raise TakeError(f"no button in the row of {label!r}")
        _, x, y, width, height, _ = max(buttons, key=lambda widget: widget[1])
        return x + width / 2, y + height / 2

    def wait_for(self, label, timeout=40):
        """Waits until the window shows this label, then for its page to settle."""
        end = time.monotonic() + timeout
        while not any(widget[5] == label for widget in self._widgets()):
            if time.monotonic() > end:
                raise TakeError(f"{label!r} did not show within {timeout} s")
            time.sleep(0.1)
        self.pause(0.8)

    def pointer(self, x, y):
        """Puts the pointer at a place at once."""
        xtest.fake_input(self.display, X.MotionNotify, x=round(x * SCALE), y=round(y * SCALE))
        self.display.sync()
        self.x, self.y = x, y
        if self.origin:
            self.path.append((round(self._now(), 3), x, y))

    def move(self, target, seconds, dx=0, dy=0):
        """Moves the pointer to a label or a place, as a hand would: eased, on a slight arc."""
        to_x, to_y = self.find(target) if isinstance(target, str) else target
        to_x, to_y = to_x + dx, to_y + dy
        from_x, from_y = self.x, self.y
        arc = min(30, math.hypot(to_x - from_x, to_y - from_y) * 0.06)
        start = time.monotonic()
        while True:
            t = min(1, (time.monotonic() - start) / seconds)
            eased = t**3 * (t * (6 * t - 15) + 10)
            self.pointer(
                from_x + (to_x - from_x) * eased,
                from_y + (to_y - from_y) * eased - math.sin(math.pi * eased) * arc,
            )
            if t == 1:
                return
            time.sleep(1 / 120)

    def click(self):
        """Clicks where the pointer is."""
        xtest.fake_input(self.display, X.ButtonPress, 1)
        self.display.sync()
        time.sleep(0.09)
        xtest.fake_input(self.display, X.ButtonRelease, 1)
        self.display.sync()
        self.clicks.append((round(self._now(), 3), self.x, self.y))

    def pause(self, seconds):
        """Waits, whatever the scene."""
        time.sleep(seconds)

    def record(self):
        """Starts the recording."""
        self.scenes, self.path, self.clicks = {}, [], []
        self.recorder_log = self.directory / "ffmpeg.log"
        with self.recorder_log.open("w") as log:
            self._start_recorder(log)
        time.sleep(FFMPEG_START)
        self.origin = time.monotonic() - FFMPEG_START + 0.1
        self.pointer(self.x, self.y)

    def _start_recorder(self, log):
        self.recorder = self._spawn(
            "ffmpeg", "-v", "error", "-y", "-thread_queue_size", "512",
            "-f", "x11grab", "-framerate", "60", "-draw_mouse", "0",
            "-video_size", f"{WINDOW_WIDTH * SCALE}x{WINDOW_HEIGHT * SCALE}", "-i", self.screen,
            "-c:v", "libx264rgb", "-preset", "ultrafast", "-qp", "0", str(self.session.footage),
            stdin=subprocess.PIPE, stderr=log,
        )

    def scene(self, name):
        """Starts a scene of the storyboard, once the one before has had its length."""
        if name not in BY_NAME:
            raise TakeError(f"no scene {name!r} in the storyboard, which has: {', '.join(BY_NAME)}")
        if self.scene_end:
            self.end_scene()
        self.scene_start = time.monotonic()
        self.scene_end = self.scene_start + BY_NAME[name].seconds + TAIL
        self.scenes[name] = {"start": round(self._now(), 3), "seconds": BY_NAME[name].seconds}

    def at(self, seconds):
        """Waits until this many seconds into the scene."""
        wait = self.scene_start + seconds - time.monotonic()
        if wait < -0.15:
            print(f"  {self.session.footage.stem}: {-wait:.2f} s late at {seconds} s of {list(self.scenes)[-1]}")
        time.sleep(max(0, wait))

    def end_scene(self):
        """Waits for the end of the scene, to do something off camera before the next."""
        late = time.monotonic() - self.scene_end
        if late > TAIL:
            raise TakeError(f"{list(self.scenes)[-1]} overran its length by {late:.1f} s")
        time.sleep(max(0, -late))
        self.scene_end = None

    def stop(self):
        """Ends the last scene and the recording, and saves where its scenes and the pointer are."""
        self.end_scene()
        self.recorder.communicate(b"q")
        if self.recorder.returncode:
            raise TakeError(f"ffmpeg did not record the take:\n{self.recorder_log.read_text()}")
        if self.toasts.exists():
            raise TakeError(f"a toast showed during the take: {self.toasts.read_text().splitlines()}")
        self.session.footage.with_suffix(".json").write_text(
            json.dumps({"scenes": self.scenes, "path": self.path, "clicks": self.clicks})
        )
        self.close()

    def close(self):
        """Ends the programs of the take and removes its files."""
        for process in reversed(self.processes):
            if process.poll() is None:
                process.terminate()
                try:
                    process.wait(5)
                except subprocess.TimeoutExpired:
                    process.kill()
        self.processes.clear()
        shutil.rmtree(self.directory, ignore_errors=True)

    # How it is set up.

    def _start_display(self):
        reader, writer = os.pipe()
        size = f"{WINDOW_WIDTH * SCALE}x{WINDOW_HEIGHT * SCALE}x24"
        self._spawn(
            "Xvfb", "-displayfd", str(writer), "-screen", "0", size, "-nolisten", "tcp", pass_fds=(writer,)
        )
        os.close(writer)
        with os.fdopen(reader) as numbers:
            number = numbers.readline().strip()
        if not number:
            raise TakeError("Xvfb did not start")
        self.screen = f":{number}"
        self.display = display.Display(self.screen)

    def _start_bus(self):
        # An abstract address: a path in a deep temporary directory is too long for a socket.
        name = f"{self.directory.name}-bus"
        config = self.directory / "bus.conf"
        config.write_text(BUS_CONFIG.format(name=name))
        self._spawn("dbus-daemon", f"--config-file={config}", "--nofork")
        self.bus = f"unix:abstract={name}"
        time.sleep(0.5)

    def _start_demo(self, arguments, style):
        home = {}
        for variable, name in {
            "HOME": "home", "XDG_RUNTIME_DIR": "run", "XDG_CONFIG_HOME": "config", "XDG_DATA_HOME": "data",
            "XDG_CACHE_HOME": "cache", "XDG_STATE_HOME": "state",
        }.items():
            (self.directory / name).mkdir(mode=0o700)
            home[variable] = str(self.directory / name)
        (self.directory / "data/fonts").symlink_to(self.session.fonts)
        gtk = self.directory / "config/gtk-4.0"
        gtk.mkdir()
        (gtk / "settings.ini").write_text(SETTINGS)
        (gtk / "gtk.css").write_text(CSS.format(accent="#78aeed" if style == "dark" else "#0461be"))

        self.fifo, self.dump = self.directory / "fifo", self.directory / "dump"
        self.toasts = self.directory / "toasts"
        os.mkfifo(self.fifo)
        self.environment = {
            "PATH": os.environ["PATH"], "LANG": "en_US.UTF-8", **home,
            "DBUS_SESSION_BUS_ADDRESS": self.bus, "DISPLAY": self.screen,
            "GDK_BACKEND": "x11", "GDK_SCALE": str(SCALE), "GSK_RENDERER": "gl", "LIBGL_ALWAYS_SOFTWARE": "1",
            "GTK_A11Y": "none", "ADW_DISABLE_PORTAL": "1", "ADW_DEBUG_ACCENT_COLOR": "blue",
        }
        directed = {
            "LD_PRELOAD": str(self.session.director), "DIRECTOR_FIFO": str(self.fifo),
            "DIRECTOR_OUT": str(self.dump), "DIRECTOR_TOASTS": str(self.toasts),
        }
        log = self.directory / "demo.log"
        with log.open("w") as output:
            demo = self._spawn(
                str(self.session.build / "src/cautes"), "demo", *arguments, stdout=output, stderr=output,
                env={**self.environment, **self._devenv(), "GSETTINGS_BACKEND": "memory", **directed},
            )
        end = time.monotonic() + 20
        while not self._widgets():
            if demo.poll() is not None or time.monotonic() > end:
                raise TakeError(f"the demo did not show its window:\n{log.read_text()}")
        self._direct("nodevel")
        self._direct(f"size {WINDOW_WIDTH} {WINDOW_HEIGHT}")
        time.sleep(0.6)
        self.owner = self._find_owner()

    def _devenv(self):
        """What meson devenv sets for the uninstalled application, except its PATH."""
        printed = subprocess.run(
            ["meson", "devenv", "-C", str(self.session.build), "--dump"], capture_output=True, text=True, check=True
        ).stdout
        variables = {}
        for line in printed.splitlines():
            name, separator, value = line.partition("=")
            if separator and name.isidentifier() and name != "PATH":
                variables[name] = value.strip('"').replace(f":${name}", "").replace(f"${name}", "")
        return variables

    def _find_owner(self):
        """The demo's name on the bus: it takes none of its own, being no single instance."""
        names = self._gdbus(
            "call", "--session", "--dest", "org.freedesktop.DBus", "--object-path", "/org/freedesktop/DBus",
            "--method", "org.freedesktop.DBus.ListNames",
        )
        for name in names.split("'"):
            if name.startswith(":"):
                listed = self._gdbus(
                    "call", "--session", "--dest", name, "--object-path", ACTIONS_PATH,
                    "--method", "org.gtk.Actions.List", check=False,
                )
                if "demo-speed" in listed:
                    return name
        raise TakeError("the demo's actions are not on the bus: is the build a development one?")

    def _focus(self):
        """Gives the window the focus, as no window manager does, or it is drawn as inactive."""
        for window in self.display.screen().root.query_tree().children:
            if window.get_attributes().map_state == X.IsViewable and window.get_geometry().width > 200:
                window.set_input_focus(X.RevertToParent, X.CurrentTime)
        self.display.sync()

    def _spawn(self, *command, env=None, **options):
        options = {
            "stdin": subprocess.DEVNULL, "stdout": subprocess.DEVNULL, "stderr": subprocess.DEVNULL, **options
        }
        process = subprocess.Popen(command, env=env or {"PATH": os.environ["PATH"]}, **options)
        self.processes.append(process)
        return process

    def _gdbus(self, *arguments, check=True):
        result = subprocess.run(["gdbus", *arguments], env=self.environment, capture_output=True, text=True)
        if check and result.returncode:
            raise TakeError(f"gdbus {' '.join(arguments)}: {result.stderr.strip()}")
        return result.stdout

    def _direct(self, command):
        # Opened for both ends, so that it does not wait for a demo that has ended.
        fifo = os.open(self.fifo, os.O_RDWR)
        os.write(fifo, f"{command}\n".encode())
        os.close(fifo)

    def _widgets(self):
        """The mapped widgets: type, x, y, width, height, text."""
        self.dump.unlink(missing_ok=True)
        self._direct("dump")
        for _ in range(60):
            time.sleep(0.02)
            if self.dump.exists():
                lines = [line.split("\t") for line in self.dump.read_text().splitlines()]
                return [(kind, *map(float, place), text) for kind, *place, text in lines]
        return []

    def _now(self):
        return time.monotonic() - self.origin
