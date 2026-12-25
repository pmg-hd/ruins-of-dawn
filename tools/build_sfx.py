#!/usr/bin/env python3
"""Builds assets/sfx/*.ogg from the freely licensed recordings listed in tools/sfx.json. Needs ffmpeg and numpy.

Usage: tools/build_sfx.py SOURCES_DIR [--out DIR] [--only PREFIX]

tools/sfx.json:
  "packs":  slug -> {"title", "author", "licence", "url"}; the files of a pack live in SOURCES_DIR/<slug>/
  "sounds": name -> {"layers": [...], "loop": seconds of crossfade (ambience only), "stereo": bool, "tail": fade-out seconds}
            A name is the event in snake case plus the take: step_grass_1. All layers are mixed.
  layer:    {"pack", "file", "from", "to", "at": start in the mix, "gain", "rate": speed and pitch, "low": high-pass Hz, "high": low-pass Hz}
"""
import argparse
import json
import pathlib
import subprocess

import numpy as np

RATE = 48000
ROOT = pathlib.Path(__file__).resolve().parent.parent
# RMS of the loudest 50 ms of a one-shot, and of a whole loop. The mixer sets the final level of each event.
SHOT, LOOP, PEAK = 0.16, 0.06, 0.89


def decode(path, start=0.0, end=None, rate=1.0):
    cmd = ['ffmpeg', '-v', 'error', '-ss', str(start)] + (['-to', str(end)] if end else []) + ['-i', str(path)]
    cmd += ['-af', f'aresample={RATE},asetrate={round(RATE * rate)},aresample={RATE}', '-ac', '2', '-f', 'f32le', '-']
    return np.frombuffer(subprocess.run(cmd, check=True, capture_output=True).stdout, np.float32).reshape(-1, 2).T.astype(np.float64)


def band(x, low, high):
    """Gentle zero-phase band limits. The padding keeps the start of a sound from ringing into its end."""
    n, pad = x.shape[1], RATE // 10
    f = np.fft.rfftfreq(n + 2 * pad, 1 / RATE)
    keep = 1 / (1 + (low / np.maximum(f, 1e-3)) ** 4) / (1 + (f / high) ** 4)
    return np.fft.irfft(np.fft.rfft(np.pad(x, ((0, 0), (pad, pad)))) * keep, n + 2 * pad)[:, pad:pad + n]


def soften(x):
    """Hides the cuts of a layer: 0.5 ms in, 4 ms out."""
    a, b = RATE // 2000, min(RATE // 250, x.shape[1] // 2)
    x[:, :a] *= np.linspace(0, 1, a)
    x[:, -b:] *= np.linspace(1, 0, b)
    return x


def loudest(x, window):
    power = (x ** 2).mean(axis=0)
    n = min(window, len(power))
    return np.sqrt(np.convolve(power, np.ones(n) / n, 'valid').max())


def mix(sources, sound):
    parts = []
    for l in sound['layers']:
        x = decode(sources / l['pack'] / l['file'], l.get('from', 0.0), l.get('to'), l.get('rate', 1.0))
        x = band(x, l.get('low', 40), l.get('high', 18000))
        if not sound.get('loop'):
            x = soften(x)
        x *= l.get('gain', 1.0) / max(np.abs(x).max(), 1e-9)
        parts.append((round(l.get('at', 0.0) * RATE), x))
    out = np.zeros((2, max(at + x.shape[1] for at, x in parts)))
    for at, x in parts:
        out[:, at:at + x.shape[1]] += x
    return out


def finish(x, sound):
    if not sound.get('stereo'):
        x = x.mean(axis=0, keepdims=True)
    cross = round(sound.get('loop', 0) * RATE)
    if cross:
        # The end melts into the beginning with equal power.
        k = np.linspace(0, np.pi / 2, cross)
        head = x[:, :cross] * np.sin(k) + x[:, -cross:] * np.cos(k)
        x = np.concatenate([head, x[:, cross:-cross]], axis=1)
        x *= LOOP / np.sqrt((x ** 2).mean())
    else:
        level = np.abs(x).max(axis=0)
        x = x[:, max(int(np.argmax(level > level.max() * 0.01)) - RATE // 500, 0):].copy()
        fade_in, tail = RATE // 1000, min(round(sound.get('tail', 0.04) * RATE), x.shape[1] // 2)
        x[:, :fade_in] *= np.linspace(0, 1, fade_in)
        x[:, -tail:] *= np.linspace(1, 0, tail) ** 2
        x *= SHOT / loudest(x, RATE // 20)
    return x * min(1.0, PEAK / np.abs(x).max())


def encode(path, x):
    cmd = ['ffmpeg', '-v', 'error', '-y', '-f', 'f32le', '-ar', str(RATE), '-ac', str(len(x)), '-i', '-', '-map_metadata', '-1',
           '-fflags', '+bitexact', '-flags:a', '+bitexact', '-c:a', 'libvorbis', '-q:a', '4', str(path)]
    subprocess.run(cmd, check=True, input=x.T.astype(np.float32).tobytes())


def main():
    a = argparse.ArgumentParser()
    a.add_argument('sources', type=pathlib.Path)
    a.add_argument('--spec', type=pathlib.Path, default=ROOT / 'tools/sfx.json')
    a.add_argument('--out', type=pathlib.Path, default=ROOT / 'assets/sfx')
    a.add_argument('--only', default='')
    a = a.parse_args()
    spec = json.loads(a.spec.read_text())
    a.out.mkdir(parents=True, exist_ok=True)
    total = 0
    for name, sound in sorted(spec['sounds'].items()):
        if name.startswith(a.only):
            x = finish(mix(a.sources, sound), sound)
            encode(a.out / f'{name}.ogg', x)
            total += (size := (a.out / f'{name}.ogg').stat().st_size)
            print(f'{name:22} {x.shape[1] / RATE:6.2f} s  peak {np.abs(x).max():.2f}  {size // 1024} KB')
    print(f'{total // 1024} KB')
    used = sorted({l['pack'] for s in spec['sounds'].values() for l in s['layers']})
    lines = [f'{p["title"]}, {p["author"]}, {p["licence"]}\n  {p["url"]}\n' for p in (spec['packs'][u] for u in used)]
    (a.out / 'CREDITS.txt').write_text('Recorded sound effects, cut and layered by tools/build_sfx.py.\n\n' + '\n'.join(lines))


main()
