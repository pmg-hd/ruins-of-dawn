#!/usr/bin/env python3
"""Paints the textures of the port city: plaster, roof tiles, and the sheet with its windows and doors (assets/town). Everything is original.

  build_town.py [--out assets/town]

The sheet has four columns and two rows; `Pane` in src/world/level/town.rs names them.
"""
import argparse, pathlib
import numpy as np
from PIL import Image, ImageDraw, ImageFilter

W, H, S = 256, 384, 3  # one pane, and how much larger it is painted

def noise(n, scale, seed, stretch=(1, 1)):
    """Smooth noise in -1..1 that repeats."""
    rng = np.random.default_rng(seed)
    f = np.fft.fft2(rng.standard_normal((n, n)))
    k = np.hypot(np.fft.fftfreq(n)[:, None] * stretch[0], np.fft.fftfreq(n)[None] * stretch[1]) * n
    a = np.real(np.fft.ifft2(f * np.exp(-(k / scale) ** 2)))
    return a / np.abs(a).max()

def save(path, rgb):
    Image.fromarray((np.clip(rgb, 0, 1) * 255).astype('uint8')).save(path, quality=90)

def plaster(out):
    n = 512
    broad, brush, grain = noise(n, 4, 1), noise(n, 22, 2, (0.4, 1.6)), noise(n, 120, 3)
    v = 0.93 + 0.05 * broad + 0.03 * brush + 0.012 * grain
    rgb = np.dstack([v, v * (0.985 + 0.01 * broad), v * (0.965 + 0.02 * broad)])
    # Where it has come off the bricks show: few and small, so that the repeat is not noticed.
    bare = np.clip((noise(n, 5, 9) - 0.74) * 16, 0, 1)
    y, x = np.mgrid[0:n, 0:n]
    row = y // 16
    joint = ((y % 16) < 2) | (((x + (row % 2) * 16) % 32) < 2)
    brick = np.where(joint[..., None], (0.74, 0.66, 0.6), np.array((0.72, 0.44, 0.36)) * (1 + 0.12 * noise(n, 40, 5))[..., None])
    edge = np.clip((noise(n, 5, 9) - 0.70) * 16, 0, 1) - bare
    save(out / 'plaster.jpg', (rgb * (1 - 0.14 * edge)[..., None]) * (1 - bare[..., None]) + brick * bare[..., None])

def tiles(out):
    """Rows of round tiles; the eave is at the bottom."""
    n, cols, rows = 512, 12, 8
    y, x = np.mgrid[0:n, 0:n] / n
    r, c = np.floor(y * rows).astype(int), np.floor(x * cols).astype(int)
    u, v = (x * cols) % 1, (y * rows) % 1
    tone = np.random.default_rng(4).random((rows, cols))[r, c]
    bulge = np.sin(np.pi * u) ** 0.6
    light = 0.62 + 0.42 * bulge + 0.06 * (0.5 - u)
    light *= 1 - 0.42 * np.clip((0.16 - v) / 0.16, 0, 1) + 0.12 * np.clip((v - 0.86) / 0.14, 0, 1)
    base = np.array((0.86, 0.47, 0.33)) * (1 - tone[..., None]) + np.array((0.96, 0.62, 0.42)) * tone[..., None]
    save(out / 'tiles.jpg', base * light[..., None] * (1 + 0.05 * noise(n, 30, 6))[..., None])

STONE, EDGE, GLASS, WARM = (238, 226, 206), (176, 158, 150), (52, 74, 112), (255, 206, 120)
GREEN, BLUE, WOOD = (66, 122, 104), (72, 112, 164), (142, 92, 62)

def shade(c, k):
    return tuple(int(min(255, v * k)) for v in c)

class Pane:
    def __init__(self):
        self.img, self.mask, self.lit = Image.new('RGB', (W * S, H * S), STONE), Image.new('L', (W * S, H * S)), Image.new('RGB', (W * S, H * S))
        self.d, self.m, self.l = (ImageDraw.Draw(i) for i in (self.img, self.mask, self.lit))

    def box(self, x0, y0, x1, y1, c, glow=None):
        r = [x0 * S, y0 * S, x1 * S, y1 * S]
        self.d.rectangle(r, fill=c), self.m.rectangle(r, fill=255), self.l.rectangle(r, fill=glow or 0)

    def arch(self, x0, top, x1, y1, c, glow=None, point=1.0):
        """Opening with an arched head; `point` above 1 makes it gothic."""
        cx, r = (x0 + x1) / 2, (x1 - x0) / 2
        t = np.linspace(0, np.pi, 41)
        head = [(cx - np.cos(a) * r, top + r * point - np.sin(a) ** (1 / point) * r * point) for a in t]
        p = [(x * S, y * S) for x, y in [(x0, y1), *head, (x1, y1)]]
        self.d.polygon(p, fill=c), self.m.polygon(p, fill=255), self.l.polygon(p, fill=glow or 0)

    def glass(self, x0, y0, x1, y1, lit, bars=(2, 3)):
        self.box(x0, y0, x1, y1, WARM if lit else GLASS, (230, 150, 66) if lit else None)
        if not lit:  # the sky in the panes
            self.d.polygon([(x * S, y * S) for x, y in ((x0, y0), (x1, y0), (x0, y0 + (y1 - y0) * 0.7))], fill=(92, 126, 168))
        for k in range(1, bars[0]):
            x = x0 + (x1 - x0) * k / bars[0]
            self.box(x - 3, y0, x + 3, y1, (246, 240, 226))
        for k in range(1, bars[1]):
            y = y0 + (y1 - y0) * k / bars[1]
            self.box(x0, y - 3, x1, y + 3, (246, 240, 226))

    def shutter(self, x0, y0, x1, y1, c):
        self.box(x0, y0, x1, y1, shade(c, 0.78))
        self.box(x0 + 5, y0 + 5, x1 - 5, y1 - 5, c)
        for y in range(int(y0) + 14, int(y1) - 12, 11):
            self.box(x0 + 11, y, x1 - 11, y + 4, shade(c, 0.72))
            self.box(x0 + 11, y + 4, x1 - 11, y + 7, shade(c, 1.18))

    def frame(self, x0, y0, x1, y1):
        """Stone surround with a sill and a small cornice."""
        self.box(x0 - 14, y0 - 14, x1 + 14, y1 + 6, EDGE)
        self.box(x0 - 11, y0 - 11, x1 + 11, y1 + 6, STONE)
        self.box(x0 - 24, y0 - 24, x1 + 24, y0 - 11, shade(STONE, 1.05)), self.box(x0 - 24, y0 - 11, x1 + 24, y0 - 7, EDGE)
        self.box(x0 - 24, y1 + 4, x1 + 24, y1 + 18, shade(STONE, 1.05)), self.box(x0 - 24, y1 + 18, x1 + 24, y1 + 23, EDGE)

def window(colour, lit, closed=False, flowers=False):
    p = Pane()
    x0, y0, x1, y1 = 82, 70, 174, 288
    p.frame(x0, y0, x1, y1)
    p.box(x0, y0, x1, y1, shade(EDGE, 0.6))
    if closed:
        p.shutter(x0, y0, 128, y1, colour), p.shutter(128, y0, x1, y1, colour)
    else:
        p.glass(x0 + 6, y0 + 6, x1 - 6, y1 - 4, lit)
        p.shutter(14, y0 - 2, x0 - 6, y1 + 2, colour), p.shutter(x1 + 6, y0 - 2, 242, y1 + 2, colour)
    if flowers:
        rng = np.random.default_rng(3)
        p.box(66, 282, 190, 312, WOOD), p.box(66, 282, 190, 288, shade(WOOD, 1.25))
        for k in range(120):
            x, y, r = 62 + rng.random() * 132, 262 + rng.random() * 44, 4 + rng.random() * 6
            c = [(74, 140, 78), (98, 168, 88), (232, 84, 110), (250, 150, 170), (255, 226, 236)][min(int(rng.random() * 6), 4)]
            e = [(x - r) * S, (y - r) * S, (x + r) * S, (y + r) * S]
            p.d.ellipse(e, fill=c), p.m.ellipse(e, fill=255), p.l.ellipse(e, fill=0)
    return p

def gothic(lit):
    p = Pane()
    p.arch(44, 26, 212, 330, EDGE, point=1.25), p.arch(48, 31, 208, 330, STONE, point=1.25)
    p.box(32, 326, 224, 342, shade(STONE, 1.05)), p.box(32, 342, 224, 348, EDGE)
    c, g = (WARM, (230, 150, 66)) if lit else (GLASS, None)
    for x in (66, 134):
        p.arch(x, 128, x + 56, 326, shade(EDGE, 0.7), point=1.3), p.arch(x + 4, 134, x + 52, 326, c, g, 1.3)
        p.box(x + 26, 150, x + 30, 326, (246, 240, 226))
        for y in (200, 262): p.box(x + 4, y, x + 52, y + 4, (246, 240, 226))
    e = [102 * S, 66 * S, 154 * S, 118 * S]
    p.d.ellipse(e, fill=shade(EDGE, 0.7))
    e = [107 * S, 71 * S, 149 * S, 113 * S]
    p.d.ellipse(e, fill=c), p.l.ellipse(e, fill=g or 0)
    return p

def door():
    p = Pane()
    p.arch(36, 40, 220, 384, EDGE), p.arch(41, 45, 215, 384, STONE), p.arch(62, 68, 194, 384, shade(WOOD, 0.55))
    p.arch(67, 74, 189, 384, WOOD)
    for x in range(82, 189, 15): p.d.rectangle([x * S, 140 * S, (x + 2) * S, 384 * S], fill=shade(WOOD, 0.7))
    p.d.rectangle([126 * S, 74 * S, 130 * S, 384 * S], fill=shade(WOOD, 0.5))
    for y in (190, 316): p.d.rectangle([67 * S, y * S, 189 * S, (y + 9) * S], fill=(74, 70, 86))
    for x in (114, 142):
        p.d.ellipse([(x - 6) * S, 250 * S, (x + 6) * S, 262 * S], fill=(236, 190, 96))
    return p

def shop():
    p = Pane()
    p.arch(12, 60, 244, 384, EDGE), p.arch(17, 65, 239, 384, STONE), p.arch(36, 86, 220, 384, shade(EDGE, 0.55))
    p.arch(42, 92, 214, 300, WARM, (214, 132, 58))
    for x in (84, 128, 172): p.box(x - 3, 96, x + 3, 300, WOOD)
    p.box(42, 196, 214, 202, WOOD), p.box(42, 296, 214, 384, shade(WOOD, 0.9))
    for x in (46, 131): p.box(x, 306, x + 79, 376, shade(WOOD, 1.12)), p.box(x + 8, 314, x + 71, 368, WOOD)
    return p

def sheet(out):
    panes = [window(GREEN, True), window(GREEN, False, closed=True), window(BLUE, False), window(GREEN, False, flowers=True), gothic(True), gothic(False), door(), shop()]
    rgba, glow = Image.new('RGBA', (W * 4, H * 2)), Image.new('RGB', (W * 4, H * 2))
    for k, p in enumerate(panes):
        at, size = (k % 4 * W, k // 4 * H), (W, H)
        c = np.asarray(p.img.resize(size, Image.LANCZOS), float)
        c = c * (1 + 0.035 * np.tile(noise(256, 9, 11), (2, 1))[:H, :W, None] - 0.10 * (np.arange(H) / H)[:, None, None])
        a = np.asarray(p.mask.resize(size, Image.LANCZOS))
        rgba.paste(Image.fromarray(np.dstack([np.clip(c, 0, 255).astype('uint8'), a])), at)
        glow.paste(p.lit.resize(size, Image.LANCZOS).filter(ImageFilter.GaussianBlur(1.5)), at)
    rgba.save(out / 'panes.png', optimize=True), glow.save(out / 'panes_glow.png', optimize=True)

if __name__ == '__main__':
    a = argparse.ArgumentParser(description=__doc__)
    a.add_argument('--out', type=pathlib.Path, default=pathlib.Path(__file__).parent.parent / 'assets/town')
    out = a.parse_args().out
    out.mkdir(parents=True, exist_ok=True)
    plaster(out), tiles(out), sheet(out)
    (out / 'CREDITS.txt').write_text('Original textures of this project, painted by tools/build_town.py. Licence: same as the project.\n')
