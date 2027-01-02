#!/usr/bin/env python3
"""Makes the score visible: pictures and numbers from what the tools in src/music/compose/render.rs write.

  MUSIC_THEME=canopy MUSIC_OUT=dir cargo test --release write_rolls -- --ignored      notes as tables, needs no recordings
  MUSIC_THEME=canopy MUSIC_OUT=dir cargo test --release render_pieces -- --ignored    one WAV per piece and mood
  python3 tools/score_look.py dir [name ...]

Draws `*.roll.tsv` as `*.roll.png` (the piece) and `*.moods.png` (the layers that loop on their own), and `*.wav` as `*.png`
(spectrogram with its loudness). Prints for every WAV how its sound is spread over the spectrum, how often something begins and
how long it is silent, and for every `*.tune.wav` how far the melody stands above its company. Names pick files that contain them.
"""
import glob
import os
import sys
import wave

import numpy as np
from PIL import Image, ImageDraw, ImageFont

INK, FAINT, PAPER = (30, 32, 40), (222, 222, 226), (250, 250, 248)
COLOURS = ["#1b6ca8", "#d1495b", "#3a7d44", "#e09f3e", "#6a4c93", "#00a6a6", "#9c6644", "#c9184a", "#577590", "#7cb518",
           "#f3722c", "#3d348b", "#b56576", "#2a9d8f", "#8d99ae", "#bc6c25"]
BANDS = [(0, 150), (150, 600), (600, 2000), (2000, 5000), (5000, 20000)]


def font(size):
    return ImageFont.load_default(size)


def read_roll(path):
    roll = dict(sections=[], chords=[], layers=[])
    for line in open(path, encoding="utf-8"):
        kind, *f = line.rstrip("\n").split("\t")
        if kind == "piece":
            roll.update(title=f"{f[0]} {f[1]}  {f[2]} beats a minute, {f[3]} in a bar", meter=int(f[3]), bars=int(f[4]))
        elif kind == "section":
            roll["sections"].append((f[0], int(f[1]), int(f[2])))
        elif kind == "chord":
            roll["chords"].append((float(f[0]), float(f[1]), [int(t) for t in f[2].split(",")]))
        elif kind == "layer":
            roll["layers"].append(dict(name=f[0], cycle=int(f[1]), melody=f[2] == "melody", notes=[]))
        elif kind == "note":
            roll["layers"][-1]["notes"].append((float(f[0]), float(f[1]), int(f[2]), float(f[3]), f[4], f[5] == "true"))
    return roll


def draw_roll(roll, layers, beats, marks, chords, path):
    """`layers` are (name, colour, melody, notes); `marks` are (beat, text)."""
    pitched = [n[2] for l in layers for n in l[3] if not n[5]] or [60]
    low, high = min(pitched) - 2, max(pitched) + 2
    drums = [l for l in layers if any(n[5] for n in l[3])]
    left, top, row = 150, 46, 9
    wide = max(6.0, min(26.0, 2600 / max(beats, 1)))
    w, h = int(left + beats * wide + 20), top + (high - low + 1) * row + 14 + 14 * len(drums) + 20
    img = Image.new("RGB", (w, h), PAPER)
    d = ImageDraw.Draw(img)
    y = lambda key: top + (high - key) * row
    for at, length, tones in chords:
        for key in range(low, high + 1):
            if key % 12 in tones:
                d.rectangle([left + at * wide, y(key), left + (at + length) * wide, y(key) + row - 1], fill=(238, 240, 232))
    for key in range(low, high + 1):
        if key % 12 == 0:
            d.line([left, y(key) + row, w - 20, y(key) + row], fill=(170, 170, 176))
            d.text((left - 26, y(key) - 2), f"C{key // 12 - 1}", fill=INK, font=font(11))
    for bar in range(0, int(beats / roll["meter"]) + 1):
        x = left + bar * roll["meter"] * wide
        d.line([x, top, x, h - 20], fill=(200, 200, 205) if bar % 4 == 0 else FAINT)
        if bar % 4 == 0:
            d.text((x + 2, h - 18), str(bar), fill=INK, font=font(10))
    for at, text in marks:
        d.line([left + at * wide, top - 14, left + at * wide, h - 20], fill=(120, 120, 130), width=2)
        d.text((left + at * wide + 4, top - 16), text, fill=INK, font=font(12))
    d.text((8, 6), roll["title"], fill=INK, font=font(15))
    # The melodies last, so that nothing covers them.
    for k, (name, colour, melody, notes) in sorted(enumerate(layers), key=lambda l: l[1][2]):
        d.text((6, top + 14 * k), ("* " if melody else "") + name, fill=colour, font=font(12))
        for at, length, key, vel, _, drum in notes:
            x = left + at * wide
            if drum:
                lane = h - 20 - 14 * (1 + [l[0] for l in drums].index(name))
                size = 2 + 8 * vel
                d.rectangle([x, lane + 10 - size, x + 3, lane + 10], fill=colour)
            else:
                d.rectangle([x, y(key) + (0 if melody else 2), x + max(2, length * wide - 1), y(key) + row - (1 if melody else 3)], fill=colour)
    img.save(path)
    print(path)


def look_at_roll(path):
    roll = read_roll(path)
    stem = path[: -len(".roll.tsv")]
    colour = {l["name"]: COLOURS[i % len(COLOURS)] for i, l in enumerate(roll["layers"])}
    pack = lambda l, shift: (l["name"], colour[l["name"]], l["melody"], [(n[0] + shift, *n[1:]) for n in l["notes"]])
    marks = [(s[1] * roll["meter"], s[0]) for s in roll["sections"]]
    main = [pack(l, 0) for l in roll["layers"] if not l["cycle"]]
    draw_roll(roll, main, roll["bars"] * roll["meter"], marks, roll["chords"], stem + ".roll.png")
    at, loops, marks = 0, [], []
    for l in (l for l in roll["layers"] if l["cycle"]):
        loops.append(pack(l, at))
        marks.append((at, l["name"]))
        at += l["cycle"] * roll["meter"]
    if loops:
        draw_roll(roll, loops, at, marks, [], stem + ".moods.png")


def read_wav(path):
    with wave.open(path) as f:
        rate = f.getframerate()
        x = np.frombuffer(f.readframes(f.getnframes()), dtype=np.int16).reshape(-1, 2).astype(np.float32) / 32768
    return rate, x


def spectrum(x, rate, size=4096, hop=2048):
    x = x.mean(axis=1)
    if len(x) < size:
        x = np.pad(x, (0, size - len(x)))
    frames = np.lib.stride_tricks.sliding_window_view(x, size)[::hop]
    return np.fft.rfftfreq(size, 1 / rate), np.abs(np.fft.rfft(frames * np.hanning(size), axis=1)) ** 2


def decibels(p):
    return 10 * np.log10(np.maximum(p, 1e-12))


def draw_sound(path, rate, x, freq, power):
    """Logarithmic spectrogram from 40 Hz to 16 kHz, loudness below."""
    rows, wide = 420, min(1800, max(600, power.shape[0]))
    edges = np.geomspace(40, 16000, rows + 1)
    columns = np.array_split(np.arange(power.shape[0]), wide) if power.shape[0] >= wide else [[i * power.shape[0] // wide] for i in range(wide)]
    at = np.searchsorted(freq, edges)
    low = np.stack([power[c].mean(axis=0) for c in columns])
    bands = np.stack([low[:, a:max(b, a + 1)].mean(axis=1) for a, b in zip(at[:-1], at[1:])], axis=1)
    level = decibels(bands)
    level = np.clip((level - level.max() + 75) / 75, 0, 1)
    shade = np.stack([np.clip(level * 1.5, 0, 1), np.clip(level * 1.7 - 0.5, 0, 1), np.clip(0.25 + level * 0.9 - 1.2 * np.maximum(level - 0.6, 0), 0, 1)], axis=2)
    img = Image.new("RGB", (wide + 60, rows + 110), PAPER)
    img.paste(Image.fromarray((shade.transpose(1, 0, 2)[::-1] * 255).astype(np.uint8)), (50, 24))
    d = ImageDraw.Draw(img)
    d.text((8, 4), os.path.basename(path), fill=INK, font=font(13))
    for hz in [50, 100, 200, 500, 1000, 2000, 5000, 10000]:
        y = 24 + rows * (1 - np.log(hz / 40) / np.log(400))
        d.text((4, y - 6), f"{hz}", fill=INK, font=font(11))
        d.line([46, y, 50, y], fill=INK)
    secs = len(x) / rate
    for s in range(0, int(secs) + 1, 10 if secs < 130 else 30):
        d.text((50 + s / secs * wide, rows + 92), f"{s} s", fill=INK, font=font(11))
    loud = np.array([decibels(np.mean(c ** 2)) for c in np.array_split(x, wide)])
    for i, v in enumerate(loud):
        d.line([50 + i, rows + 90, 50 + i, rows + 90 - max(0, (v + 60)) * 1.1], fill="#1b6ca8")
    img.save(path[:-4] + ".png")


def look_at_sound(path):
    rate, x = read_wav(path)
    freq, power = spectrum(x, rate)
    if not path.endswith((".tune.wav", ".band.wav")):
        draw_sound(path, rate, x, freq, power)
    total = power.sum() + 1e-12
    share = [decibels(power[:, (freq >= a) & (freq < b)].sum() / total) for a, b in BANDS]
    # Something begins where a band grows by more than 6 dB within 20 ms.
    f, fast = spectrum(x, rate, 1024, 480)
    groups = np.stack([fast[:, (f >= a) & (f < b)].sum(axis=1) for a, b in zip([60, 200, 500, 1200, 3000], [200, 500, 1200, 3000, 9000])], axis=1)
    rise = decibels(groups[2:]) - decibels(groups[:-2])
    strong = (rise > 6) & (decibels(groups[2:]) > decibels(groups).max() - 40)
    begins = strong.any(axis=1)
    onsets = np.sum(begins[1:] & ~begins[:-1]) / (len(x) / rate)
    quiet = np.array([decibels(np.mean(c ** 2)) for c in np.array_split(x, max(1, len(x) // (rate // 10)))]) < -50
    print(f"{os.path.basename(path):<40} " + " ".join(f"{s:6.1f}" for s in share) + f"  {onsets:5.2f}/s  {quiet.mean() * 100:4.0f}%")


def clarity(tune):
    """Level of the melody over its company where the melody has its energy, as the ear weighs it: in thirds of an octave."""
    rate, a = read_wav(tune)
    _, b = read_wav(tune.replace(".tune.", ".band."))
    freq, pa = spectrum(a, rate)
    _, pb = spectrum(b[: len(a)], rate)
    edges = 200 * 2 ** (np.arange(0, 16) / 3)
    third = lambda p: np.stack([p[:, (freq >= lo) & (freq < hi)].sum(axis=1) for lo, hi in zip(edges[:-1], edges[1:])], axis=1)
    pa, pb = third(pa), third(pb[: len(pa)])
    sounds = pa.sum(axis=1) > pa.sum(axis=1).max() * 1e-3
    if not sounds.any():
        return print(f"{os.path.basename(tune)}: no melody at this mood")
    pa, pb = pa[sounds], pb[sounds]
    over = ((decibels(pa) - decibels(pb)) * pa).sum(axis=1) / pa.sum(axis=1)
    print(f"{os.path.basename(tune):<40} sounds {sounds.mean() * 100:3.0f}% of the time, {np.median(over):5.1f} dB over its company, "
          f"{np.percentile(over, 20):5.1f} dB in its worst fifth")


def main():
    folder, names = sys.argv[1], sys.argv[2:]
    files = lambda ending: [p for p in sorted(glob.glob(f"{folder}/*{ending}")) if not names or any(n in os.path.basename(p) for n in names)]
    for path in files(".roll.tsv"):
        look_at_roll(path)
    if files(".wav"):
        print(f"\n{'dB of the whole':<40} " + " ".join(f"{f'<{b}' if b < 20000 else '>5k':>6}" for _, b in BANDS) + "  begins silent")
    for path in files(".wav"):
        look_at_sound(path)
    for path in files(".tune.wav"):
        clarity(path)


if __name__ == "__main__":
    main()
