#!/usr/bin/env python3
"""Icons of the game from art/icon_kaia.png, a portrait on a transparent background: windows/icon.ico and the launcher picture of Android.
Needs pillow, numpy and scipy. `build_icon.py preview.png` also shows every size next to each other."""
import sys
from math import cos, pi, sin
from pathlib import Path

import numpy as np
from PIL import Image, ImageChops, ImageDraw, ImageEnhance, ImageFilter
from scipy import ndimage

ROOT = Path(__file__).resolve().parent.parent
RES = ROOT / "android/app/src/main/res/mipmap-xxxhdpi/ic_launcher_foreground.png"
INK = (52, 24, 58)
CREAM = (255, 246, 222)
GOLD = [(255, 243, 196), (246, 200, 92), (206, 132, 52)]
SKY = [(52, 62, 168), (142, 92, 190), (240, 132, 160)]
N = 1024


def gradient(stops, size):
    t = np.linspace(0, len(stops) - 1, size)
    rows = np.stack([np.interp(t, range(len(stops)), [s[k] for s in stops]) for k in range(3)], 1)
    return Image.fromarray(np.repeat(rows[:, None], size, 1).round().astype("uint8"), "RGB").convert("RGBA")


def grown(mask, r):
    """The mask with a round border of `r` pixels, softly cut."""
    away = ndimage.distance_transform_edt(np.asarray(mask) < 128)
    return Image.fromarray((np.clip(r + 0.5 - away, 0, 1) * 255).astype("uint8"))


def flat(color, mask):
    im = Image.new("RGBA", mask.size, color + (255,))
    im.putalpha(mask)
    return im


def drawn(cut, ink, halo):
    """Contour of a cartoon around the figure: ink, and a pale one outside of it. It skips single hairs and fills the gaps between locks."""
    away = ndimage.distance_transform_edt
    hair, gap = N // 200, N // 26
    solid = np.asarray(cut.getchannel("A")) > 127
    solid = np.pad(away(away(solid) <= hair) <= hair, 2 * gap)
    solid = (away(away(~solid) <= gap) > gap)[2 * gap:-2 * gap, 2 * gap:-2 * gap]
    # No scraps of sky between her locks.
    sky, _ = ndimage.label(~solid)
    solid |= np.bincount(sky.ravel())[sky] < N * N // 40
    solid = Image.fromarray(solid.astype("uint8") * 255)
    im = flat(CREAM, grown(solid, ink + halo)) if halo else Image.new("RGBA", cut.size)
    im.alpha_composite(flat(INK, grown(solid, ink)))
    im.alpha_composite(cut)
    return im


def figure(box, size):
    """Kaia in a square of the portrait, a little richer than in the game, whose light is soft for a picture this small."""
    x0, y0, side = box
    im = Image.open(ROOT / "art/icon_kaia.png").convert("RGBA").crop((x0, y0, x0 + side, y0 + side)).resize((size, size), Image.LANCZOS)
    rich = im.convert("RGB").point([round(255 * (v / 255) ** 1.05) for v in range(256)] * 3)
    rich = ImageEnhance.Color(rich).enhance(.95)
    rich.putalpha(im.getchannel("A"))
    return rich


def tile(box, ink):
    """Rounded picture with the rising sun of the logo behind her."""
    im = gradient(SKY, N)
    glow = Image.new("RGBA", (N, N))
    d = ImageDraw.Draw(glow)
    c, r = (N * 0.5, N * 0.56), N * 0.40
    for k in range(32):
        a, w = 2 * pi * k / 32, 0.045
        d.polygon([c, (c[0] + 2 * N * cos(a - w), c[1] + 2 * N * sin(a - w)), (c[0] + 2 * N * cos(a + w), c[1] + 2 * N * sin(a + w))], fill=(255, 190, 200, 60))
    d.ellipse((c[0] - r, c[1] - r, c[0] + r, c[1] + r), fill=(255, 158, 150, 255))
    im.alpha_composite(glow)
    im.alpha_composite(drawn(figure(box, N), ink, ink * 0.6))
    shape = Image.new("L", (N, N))
    ImageDraw.Draw(shape).rounded_rectangle((8, 8, N - 9, N - 9), 210, fill=255)
    inside = lambda px: Image.fromarray((np.clip(ndimage.distance_transform_edt(np.asarray(shape) > 128) - px, 0, 1) * 255).astype("uint8"))
    out = flat(INK, inside(0))
    gold = gradient(GOLD, N)
    gold.putalpha(inside(ink * 0.9))
    out.alpha_composite(gold)
    out.alpha_composite(flat(INK, inside(ink * 2.4)))
    im.putalpha(ImageChops.multiply(im.getchannel("A"), inside(ink * 3.0)))
    out.alpha_composite(im)
    return out


def diamond(ink):
    """The star of the logo, full enough for sixteen pixels."""
    mid, reach = N / 2, N / 2 - ink - 4
    tips = []
    for k in range(4):
        a, b = pi / 2 * k - pi / 2, pi / 2 * k
        p, q = [(mid + reach * cos(x), mid + reach * sin(x)) for x in (a, b)]
        m = (mid + reach * 0.30 * (cos(a) + cos(b)), mid + reach * 0.30 * (sin(a) + sin(b)))
        tips += [tuple((1 - t) ** 2 * p[i] + 2 * t * (1 - t) * m[i] + t * t * q[i] for i in (0, 1)) for t in np.linspace(0, 1, 24)]
    shape = Image.new("L", (N, N))
    ImageDraw.Draw(shape).polygon(tips, fill=255)
    im = flat(INK, grown(shape, ink))
    # Four facets: light from the upper left.
    face = Image.new("RGBA", (N, N))
    d = ImageDraw.Draw(face)
    c = (mid, mid)
    for corner, color in [((0, 0), (255, 247, 210)), ((N, 0), (250, 208, 104)), ((0, N), (242, 184, 80)), ((N, N), (204, 126, 48))]:
        d.rectangle((min(c[0], corner[0]), min(c[1], corner[1]), max(c[0], corner[0]), max(c[1], corner[1])), fill=color + (255,))
    face.putalpha(shape)
    im.alpha_composite(face)
    core = reach * 0.30
    d = ImageDraw.Draw(im)
    for r, color in [(core + ink * 0.55, INK), (core, (86, 226, 232))]:
        d.polygon([(mid, mid - r), (mid + r, mid), (mid, mid + r), (mid - r, mid)], fill=color + (255,))
    d.polygon([(mid, mid - core), (mid, mid), (mid - core, mid)], fill=(214, 255, 252, 255))
    return im


def main():
    wide, close = (212, 62, 1170), (325, 255, 880)
    pictures = {256: tile(wide, 15), 128: tile(wide, 18), 64: tile(close, 24), 48: tile(close, 28), 32: diamond(56), 24: diamond(62), 16: diamond(66)}
    icons = []
    for n, im in pictures.items():
        im = im.resize((n, n), Image.LANCZOS)
        icons.append(im.filter(ImageFilter.UnsharpMask(0.6, 60, 0)) if n <= 64 else im)
    icons[0].save(ROOT / "windows/icon.ico", sizes=[i.size for i in icons], append_images=icons[1:])

    # Launchers cut any shape out of the middle 72 of 108 dp and may slide the picture a little: she goes on below it.
    art = drawn(figure((95, -30, 1290), N), 13, 9).resize((400, 400), Image.LANCZOS)
    canvas = Image.new("RGBA", (432, 432))
    canvas.paste(art, (16, 32))
    canvas.save(RES, optimize=True)

    if len(sys.argv) > 1:
        sheet = Image.new("RGB", (1180, 600), (236, 238, 242))
        ImageDraw.Draw(sheet).rectangle((0, 300, 1180, 600), fill=(32, 34, 40))
        for y in (20, 320):
            x = 16
            for i in icons:
                sheet.paste(i, (x, y), i)
                x += i.width + 14
            back = gradient([(96, 109, 196), (220, 158, 184), (247, 173, 164)], 432)
            back.alpha_composite(canvas)
            shape = Image.new("L", (288, 288))
            ImageDraw.Draw(shape).ellipse((0, 0, 287, 287), fill=255)
            sheet.paste(back.crop((72, 72, 360, 360)).resize((200, 200), Image.LANCZOS), (sheet.width - 236, y), shape.resize((200, 200)))
        big = [i.resize((128, 128), Image.NEAREST) for i in icons[3:]]
        for k, i in enumerate(big[:4]):
            sheet.paste(i, (300 + k * 140, 150), i)
        sheet.save(sys.argv[1])


main()
