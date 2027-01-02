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
"""The takes of the promo video: what the pointer does on the demo's window, scene by scene.

A take is one launch of the demo mode; its scenes follow one another in the recording. In a scene, at(t)
waits until t seconds into it. Widgets are found by their English label, so a renamed label stops the take
with the labels that are there; look a label up only once its page has finished sliding in.
"""

from rig import Rig

TAKES = {}


def take(function):
    """Registers function as the take of its name, which the storyboard's scenes use."""
    TAKES[function.__name__] = function
    return function


@take
def main(session):
    """A first look, one All Cores run from its setup to its verdict, and the retest of its cores."""
    rig = Rig(session, "--machine", "a", "--state", "2")
    rig.pointer(980, 640)
    rig.record()

    rig.scene("home")
    rig.at(1.2)
    rig.move("Start Quick Check", 1.1, dy=4)

    rig.scene("tests")
    _, first = rig.find("All Cores")
    _, last = rig.find("Processor and Memory")
    rig.at(0.3)
    rig.move((560, first + 8), 0.6)
    rig.at(1.0)
    rig.move((590, last + 8), 1.7)
    rig.at(2.9)
    rig.move((520, first + 8), 1.0)
    rig.at(4.5)
    rig.click()

    rig.scene("setup")
    rig.at(0.9)
    rig.move("For 1 hour", 0.8)
    rig.at(2.2)
    rig.move("Automatic (AVX2)", 0.7)
    rig.at(3.3)
    rig.move("Stop Above a Temperature", 0.7, dx=300)
    rig.at(4.6)
    rig.move("Start", 0.8)
    rig.speed(60)
    rig.at(5.7)
    rig.click()

    rig.scene("live")
    # Not "Temperature": machine A has none per core, and the map answers with a toast.
    rig.at(1.8)
    rig.move("Self-Tests", 0.7)
    rig.click()
    rig.at(4.2)
    rig.move("Load", 0.5)
    rig.click()
    rig.at(6.6)
    rig.move("Clock", 0.6)
    rig.click()

    rig.scene("error")
    rig.at(0.3)
    rig.move((690, 420), 0.7)
    rig.at(1.2)
    rig.action("demo-simulate", "<'wrong-result'>")
    rig.at(4.2)
    rig.action("demo-simulate", "<'crash'>")
    rig.end_scene()

    # The rest of the hour, off camera.
    rig.speed(600)
    rig.wait_for("Retest Affected Cores…")

    rig.scene("verdict")
    rig.at(3.0)
    rig.scroll(640, 1500)
    rig.at(5.2)
    rig.move((300, 520), 0.8)
    rig.at(6.1)
    rig.move((760, 500), 1.6)
    rig.end_scene()
    rig.scroll(0, 300)
    rig.pause(0.8)

    rig.scene("retest")
    rig.at(0.5)
    rig.move("Retest Affected Cores…", 0.8)
    rig.at(1.5)
    rig.click()
    rig.at(2.5)
    rig.scroll(900, 1000)
    rig.stop()


@take
def cooling(session):
    """The result of the Cooling test."""
    rig = Rig(session, "--machine", "a", "--state", "18")
    rig.wait_for("What Holds This Processor Back")
    rig.pointer(1000, 300)
    rig.record()
    rig.scene("cooling")
    rig.at(1.0)
    rig.scroll(200, 1300)
    rig.at(1.6)
    rig.move((240, 330), 1.2)
    rig.stop()


@take
def sequence(session):
    """The user's sequence, opened from the Test view."""
    rig = Rig(session, "--machine", "a", "--state", "2")
    rig.scroll(600, 200)
    rig.pause(0.8)
    rig.pointer(1000, 300)
    rig.record()
    rig.scene("sequence")
    _, row = rig.find("Curve Tuning")
    rig.at(0.5)
    rig.move((500, row + 5), 0.9)
    rig.at(1.7)
    rig.click()
    rig.at(2.9)
    rig.move(rig.find_button_right_of("Repeat"), 0.8)
    rig.at(4.0)
    rig.click()
    rig.at(4.5)
    rig.click()
    rig.stop()


@take
def views(session):
    """The Sensors, Hardware and History views."""
    rig = Rig(session, "--machine", "a", "--state", "2")
    rig.pointer(700, 300)
    rig.record()
    rig.scene("sensors")
    rig.at(0.1)
    rig.move("Sensors", 0.5)
    rig.click()
    rig.at(3.0)
    rig.scroll(960, 1800)
    rig.at(3.1)
    rig.move((620, 360), 0.9)
    rig.scene("hardware")
    rig.at(0.1)
    rig.move("Hardware", 0.5)
    rig.click()
    rig.at(2.1)
    rig.scroll(560, 1400)
    rig.at(2.2)
    rig.move((1010, 420), 0.8)
    rig.scene("history")
    rig.at(0.1)
    rig.move("History", 0.5)
    rig.click()
    rig.at(1.8)
    rig.move("Core by Core", 0.9, dy=8)
    rig.at(3.1)
    rig.click()
    rig.stop()


@take
def dark(session):
    """A run on the workstation with 128 logical CPUs, in the dark style."""
    rig = Rig(session, "--machine", "d", "--state", "7", style="dark")
    rig.wait_for("Package 0")
    rig.speed(60)
    rig.pointer(1000, 640)
    rig.record()
    rig.scene("dark")
    rig.at(1.6)
    rig.scroll(420, 2600)
    rig.stop()
