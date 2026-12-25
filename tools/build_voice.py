#!/usr/bin/env python3
"""Builds Kaia's voice takes (assets/voice/*.wav) from two CC0 packs. Needs ffmpeg and numpy.

Usage: tools/build_voice.py PACK_DIR EFFORTS.ogg
  PACK_DIR   "Type 3" folder of the RPG Voice Starter Pack by cicifyre
  EFFORTS    "Female Hurt Grunts & Groans" by AuraVoice
Links and licences are in assets/voice/CREDITS.txt.
"""
import pathlib
import subprocess
import sys
import wave

import numpy as np

RATE = 48000
LOUDNESS = 0.16  # RMS of the loudest 100 ms: the ear judges short shouts by it, not by their peak.
PEAK = 0.89

# Take name -> file in the pack.
PACK = {
    'jump_1': 'jump1', 'jump_2': 'jump2', 'jump_3': 'jump3',
    'attack_1': 'attack1', 'attack_2': 'attack2', 'attack_3': 'attack3',
    'hurt_1': 'damaged1', 'hurt_2': 'damaged2', 'hurt_3': 'damaged3',
    'heal_1': 'healed1', 'heal_2': 'healed2', 'heal_3': 'healed3',
}
# Take name -> start and end in seconds inside the efforts recording.
EFFORTS = {
    'effort_1': (3.72, 4.12), 'effort_2': (2.11, 2.70), 'effort_3': (0.45, 1.13),
    'fall_1': (7.35, 8.10), 'fall_2': (11.70, 12.56),
    'death_1': (4.96, 6.12), 'death_2': (9.39, 10.28),
}


def decode(path):
    cmd = ['ffmpeg', '-v', 'error', '-i', str(path), '-ac', '1', '-ar', str(RATE), '-f', 'f32le', '-']
    return np.frombuffer(subprocess.run(cmd, check=True, capture_output=True).stdout, np.float32)


def envelope(x, window):
    return np.sqrt(np.convolve(x * x, np.ones(window) / window, 'same'))


def polish(x):
    """High-pass, trim silence, short fades and even loudness."""
    spectrum = np.fft.rfft(x)
    freq = np.fft.rfftfreq(len(x), 1 / RATE)
    x = np.fft.irfft(spectrum * np.clip((freq - 60) / 60, 0, 1), len(x))
    loud = np.flatnonzero(envelope(x, RATE // 200) > 0.006)
    x = x[max(loud[0] - RATE // 200, 0):loud[-1] + RATE // 50].copy()
    fade_in, fade_out = RATE // 400, RATE // 40
    x[:fade_in] *= np.linspace(0, 1, fade_in)
    x[-fade_out:] *= np.linspace(1, 0, fade_out)
    x *= LOUDNESS / envelope(x, RATE // 10).max()
    return x * min(1.0, PEAK / np.abs(x).max())


def save(path, x):
    with wave.open(str(path), 'wb') as w:
        w.setnchannels(1)
        w.setsampwidth(2)
        w.setframerate(RATE)
        w.writeframes((x * 32767).astype('<i2').tobytes())


def main():
    pack, efforts = pathlib.Path(sys.argv[1]), decode(sys.argv[2])
    out = pathlib.Path(__file__).resolve().parent.parent / 'assets' / 'voice'
    out.mkdir(parents=True, exist_ok=True)
    takes = {name: decode(pack / f'{source}.wav') for name, source in PACK.items()}
    takes |= {name: efforts[int(a * RATE):int(b * RATE)] for name, (a, b) in EFFORTS.items()}
    for name, x in sorted(takes.items()):
        x = polish(x)
        save(out / f'{name}.wav', x)
        print(f'{name:10} {len(x) / RATE:.2f} s  peak {np.abs(x).max():.2f}')


main()
