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
"""Synthesises the music of the promo video, arranged on the storyboard: no recording, so no licence."""

import numpy as np
from scipy.io import wavfile
from scipy.signal import butter, fftconvolve, sosfilt

from storyboard import BEAT, SCENES, STARTS, TOTAL

RATE = 48000
BAR = 4 * BEAT
# Two bars each, as MIDI notes: the pad's chord and the bass. Bm, G, D, A.
CHORDS = (
    ((59, 62, 66, 69, 73), 35),
    ((55, 62, 66, 71, 74), 31),
    ((57, 62, 66, 69, 74), 38),
    ((57, 61, 64, 69, 71), 33),
)
ARPEGGIO = (0, 2, 4, 1, 3, 2, 4, 3)


def frequency(note):
    """The frequency of a MIDI note."""
    return 440 * 2 ** ((note - 69) / 12)


def low_pass(sound, cutoff):
    """Removes what is above cutoff."""
    return sosfilt(butter(2, cutoff, fs=RATE, output="sos"), sound, axis=0)


def high_pass(sound, cutoff):
    """Removes what is below cutoff."""
    return sosfilt(butter(2, cutoff, "high", fs=RATE, output="sos"), sound, axis=0)


def span(seconds):
    """The time of each sample of a sound this long."""
    return np.arange(int(seconds * RATE)) / RATE


def add(track, start, sound, gain, pan=0.0):
    """Mixes a mono sound into a stereo track; pan goes from -1 to 1."""
    first = int(start * RATE)
    sound = sound[: len(track) - first] * gain
    track[first : first + len(sound), 0] += sound * np.cos((pan + 1) * np.pi / 4)
    track[first : first + len(sound), 1] += sound * np.sin((pan + 1) * np.pi / 4)


def marked(music):
    """The start of the scene with this music, or None."""
    return next((start for scene, start in zip(SCENES, STARTS) if scene.music == music), None)


def compose(path):
    """Writes the music, as long as the storyboard, to path."""
    noise = np.random.default_rng(3)
    length = int(TOTAL * RATE)
    pad, pluck, bass, drums = (np.zeros((length + 4 * RATE, 2)) for _ in range(4))
    closing = STARTS[-1]
    lift, pause = marked("lift"), marked("break")
    lift = closing if lift is None else lift

    for bar in range(int(np.ceil(TOTAL / BAR))):
        start = bar * BAR
        chord, root = CHORDS[bar // 2 % len(CHORDS)]
        if bar % 2 == 0:
            t = span(2 * BAR + 1.2)
            envelope = np.minimum(1, t / 0.9) * np.clip((t[-1] - t) / 1.2, 0, 1)
            for voice, note in enumerate(chord):
                for detune in (-0.06, 0.06):
                    pitch = frequency(note + detune)
                    sound = sum(
                        np.sin(2 * np.pi * pitch * n * t + noise.uniform(0, 6)) / n**1.7 for n in range(1, 7)
                    )
                    add(pad, start, sound * envelope, 0.045, (voice - 2) * 0.3 + detune * 4)
        if start < closing:
            for step, degree in enumerate(ARPEGGIO):
                # Sparser until the drums come in.
                if start < lift and bar % 2 == 0 and step in (1, 6):
                    continue
                t, pitch = span(0.9), frequency(chord[degree] + 12)
                sound = (
                    np.sin(2 * np.pi * pitch * t)
                    + 0.35 * np.sin(4 * np.pi * pitch * t) * np.exp(-9 * t)
                    + 0.12 * np.sin(8 * np.pi * pitch * t) * np.exp(-20 * t)
                )
                sound *= np.exp(-5.5 * t) * np.minimum(1, t / 0.004)
                add(pluck, start + step * BEAT / 2, sound, 0.11 if step % 2 == 0 else 0.08, 0.5 * np.sin(step * 2.1))
        if BAR <= start < closing:
            for beat, beats in ((0, 1.5), (1.5, 1), (2.5, 1.4)):
                t, pitch = span(beats * BEAT), frequency(root)
                sound = sum(gain * np.sin(2 * np.pi * pitch * n * t) for n, gain in ((1, 1), (2, 0.4), (3, 0.12)))
                sound *= np.minimum(1, t / 0.01) * np.clip((t[-1] - t) / 0.08, 0, 1) * np.exp(-1.1 * t)
                add(bass, start + beat * BEAT, sound, 0.24)
        paused = pause is not None and pause <= start < pause + BAR
        if lift <= start < closing and not paused:
            for beat in range(4):
                t = span(0.32)
                kick = np.sin(2 * np.pi * (46 * t + 3.1 * (1 - np.exp(-32 * t)))) * np.exp(-11 * t)
                add(drums, start + beat * BEAT, kick, 0.38)
                t = span(0.07)
                hat = high_pass(noise.normal(size=len(t)), 7500) * np.exp(-70 * t)
                add(drums, start + (beat + 0.5) * BEAT, hat, 0.045, 0.25)
                if beat % 2:
                    t = span(0.2)
                    clap = low_pass(high_pass(noise.normal(size=len(t)), 900), 5500) * np.exp(-24 * t)
                    add(drums, start + beat * BEAT, clap, 0.085, -0.1)
    # A rise into the drums and into the closing card.
    for target in {lift, closing}:
        t = span(1.8)
        rise = low_pass(high_pass(noise.normal(size=len(t)), 600), 4500) * (t / 1.8) ** 3
        add(drums, target - 1.8, rise, 0.07)

    pad = low_pass(pad, 1700)
    delay, echoes = int(0.75 * BEAT * RATE), pluck.copy()
    for n in range(1, 5):
        echoes[delay * n :] += pluck[: -delay * n][:, :: -1 if n % 2 else 1] * 0.38**n
    t = span(2.4)
    room = low_pass(high_pass(noise.normal(size=(len(t), 2)) * np.exp(-2.6 * t)[:, None], 250), 5000)
    room /= np.sqrt((room**2).sum(0))
    dry = pad * 0.5 + echoes * 0.6
    wet = np.stack([fftconvolve(dry[:, side], room[:, side])[: len(dry)] for side in (0, 1)], 1)
    # The pad and the bass give way to each kick.
    t = np.arange(len(pad)) / RATE
    duck = np.where((t > lift) & (t < closing), 1 - 0.3 * np.exp(-9 * (t % BEAT)), 1)[:, None]
    mix = high_pass(((pad + wet * 0.45 + bass) * duck + echoes + drums)[:length], 30)
    t = t[:length]
    mix *= (np.minimum(1, t / 0.5) * np.clip((TOTAL - t) / 2.5, 0, 1) ** 1.3)[:, None]
    mix = np.tanh(mix / np.abs(mix).max() * 1.5)
    wavfile.write(path, RATE, (mix / np.abs(mix).max() * 0.85 * 32767).astype(np.int16))
