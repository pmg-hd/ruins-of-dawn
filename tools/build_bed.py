#!/usr/bin/env python3
"""Kaia's bed: frame, bedding, bedside tables, her plush fox and the book she never finishes. Needs only numpy.

    python3 tools/build_bed.py          writes assets/home/bed.bin

The bed stands at the origin with its head at -Z; metres, Y up. The format is that of pieces.bin, see `build_home.py`. The clips of
`bedding()` in build_anims.py lie on exactly this mattress, these pillows and in front of this quilt: TOP, PILLOW and QUILT belong to both.
"""
import struct
from pathlib import Path

import numpy as np

OUT = Path(__file__).resolve().parents[1] / "assets/home/bed.bin"
TAU = 2 * np.pi
# Top of the mattress; middle of a pillow, half its size and its height; where the folded quilt begins and ends, and its thickness.
TOP, PILLOW, QUILT = 0.53, (0.36, -0.775, 0.33, 0.195, 0.10), (0.72, 0.97, 0.058)
HALF, LONG = 0.82, 1.0

WALNUT, NUT, DARK = (0.50, 0.295, 0.18), (0.66, 0.41, 0.25), (0.33, 0.19, 0.125)
BRASS, SUN = (1.0, 0.86, 0.56), (1.0, 0.74, 0.30)
LINEN, CREAM, LIME = (0.965, 0.935, 0.87), (0.99, 0.965, 0.90), (0.95, 0.86, 0.72)
SEA, DEEP, MINT = (0.20, 0.50, 0.52), (0.115, 0.31, 0.39), (0.55, 0.80, 0.74)
CLAY, RUST, ROSE, PLUM = (0.90, 0.52, 0.33), (0.74, 0.28, 0.18), (0.91, 0.60, 0.55), (0.46, 0.26, 0.42)
LEAF, LILAC = (0.36, 0.50, 0.33), (0.56, 0.46, 0.76)
FOX, MILK, NIGHT = (0.90, 0.45, 0.17), (1.0, 0.95, 0.87), (0.10, 0.09, 0.12)


def unit(v):
    return v / np.maximum(np.linalg.norm(v, axis=-1, keepdims=True), 1e-9)


def rot(axis, deg):
    a = np.radians(deg)
    c, s = np.cos(a), np.sin(a)
    return np.array({"x": [[1, 0, 0], [0, c, -s], [0, s, c]], "y": [[c, 0, s], [0, 1, 0], [-s, 0, c]], "z": [[c, -s, 0], [s, c, 0], [0, 0, 1]]}[axis])


def smooth(a, b, x):
    t = np.clip((x - a) / (b - a), 0, 1)
    return t * t * (3 - 2 * t)


def mix(a, b, t):
    return np.asarray(a) + (np.asarray(b) - np.asarray(a)) * np.asarray(t)[..., None]


def spline(pts, n):
    """Catmull-Rom through the points."""
    p = np.asarray(pts, float)
    p = np.vstack([2 * p[0] - p[1], p, 2 * p[-1] - p[-2]])
    t = np.linspace(0, len(p) - 3, n)
    k = np.minimum(t.astype(int), len(p) - 4)
    f = (t - k)[:, None]
    a, b, c, d = p[k], p[k + 1], p[k + 2], p[k + 3]
    return 0.5 * (2 * b + (c - a) * f + (2 * a - 5 * b + 4 * c - d) * f**2 + (3 * b - a - 3 * c + d) * f**3)


class Piece:
    def __init__(self, name):
        self.name, self.parts = name, []

    def add(self, mat, color, pos, tris, normal=None):
        pos, tris = np.asarray(pos, float), np.asarray(tris, int)
        face = np.cross(pos[tris[:, 1]] - pos[tris[:, 0]], pos[tris[:, 2]] - pos[tris[:, 0]])
        keep = np.linalg.norm(face, axis=1) > 1e-10
        tris, face = tris[keep], face[keep]
        if normal is None:
            # Vertices at the same place share their normal, so seams and poles do not show.
            _, same = np.unique(np.round(pos * 2e4).astype(int), axis=0, return_inverse=True)
            same = same.reshape(-1)
            total = np.zeros((same.max() + 1, 3))
            for k in range(3):
                np.add.at(total, same[tris[:, k]], face)
            normal = unit(total)[same]
        color = color(pos, normal) if callable(color) else np.tile(np.asarray(color, float), (len(pos), 1))
        self.parts.append([mat, pos, normal, np.asarray(color, float), tris])
        return self

    def sheet(self, mat, color, f, nu, nv, wrap=False, flip=False, thick=0.0):
        """f(u, v) -> points, with both from 0 to 1. Faces look along dv x du."""
        u, v = np.meshgrid(np.linspace(0, 1, nu + 1), np.linspace(0, 1, nv + 1), indexing="ij")
        p = np.stack(np.broadcast_arrays(*f(u.ravel(), v.ravel())), -1).astype(float)
        if wrap:
            p = p.reshape(nu + 1, nv + 1, 3)
            p[-1] = p[0]
            p = p.reshape(-1, 3)
        i, j = np.meshgrid(np.arange(nu), np.arange(nv), indexing="ij")
        a = (i * (nv + 1) + j).ravel()
        b, c, d = a + 1, a + nv + 2, a + nv + 1
        tris = np.concatenate([np.stack([a, b, c], 1), np.stack([a, c, d], 1)])
        if flip:
            tris = tris[:, ::-1]
        if not thick:
            return self.add(mat, color, p, tris)
        # Cloth is drawn from both sides, with a hem all around.
        flat = np.cross(p[tris[:, 1]] - p[tris[:, 0]], p[tris[:, 2]] - p[tris[:, 0]])
        n = np.zeros_like(p)
        for k in range(3):
            np.add.at(n, tris[:, k], flat)
        n = unit(n)
        g = np.arange(len(p)).reshape(nu + 1, nv + 1)
        ring = np.concatenate([g[0, :], g[1:, -1], g[-1, -2::-1], g[-2:0:-1, 0]])
        m, q = len(p), p - n * thick
        nxt = np.roll(ring, -1)
        k = len(ring)
        side = np.concatenate([np.stack([np.arange(k), np.arange(k) + k, (np.arange(k) + 1) % k + k], 1), np.stack([np.arange(k), (np.arange(k) + 1) % k + k, (np.arange(k) + 1) % k], 1)])
        rim = np.vstack([p[ring], q[ring]])
        e = unit(np.cross(n[ring], p[nxt] - p[np.roll(ring, 1)]))
        if (np.einsum("ij,ij->i", e, p[ring] - p.mean(0))).sum() < 0:
            e, side = -e, side
        face = np.cross(rim[side[:, 1]] - rim[side[:, 0]], rim[side[:, 2]] - rim[side[:, 0]])
        if np.einsum("ij,ij->i", face, e[side[:, 0] % k]).sum() < 0:
            side = side[:, ::-1]
        self.add(mat, color, p, tris, n)
        self.add(mat, color, q, tris[:, ::-1], -n)
        return self.add(mat, color, rim, side, np.vstack([e, e]))

    def box(self, mat, color, at, half, r=0.012, turn=None, n=2, cuts=(1, 1, 1)):
        """With round edges."""
        half = np.asarray(half, float)
        r = min(r, half.min() * 0.999)
        turn = np.eye(3) if turn is None else turn
        pos, nor, tris, count = [], [], [], 0
        for axis in range(3):
            for s in (-1, 1):
                a, b = (axis + 1) % 3, (axis + 2) % 3
                corner = np.tan(np.linspace(0, np.pi / 4, n + 1))[1:]
                line = lambda h, c: np.concatenate([-(h - r) - r * corner[::-1], np.linspace(-(h - r), h - r, c + 1), (h - r) + r * corner])
                la, lb = line(half[a], cuts[a]), line(half[b], cuts[b])
                ga, gb = np.meshgrid(la, lb, indexing="ij")
                q = np.zeros((ga.size, 3))
                q[:, a], q[:, b], q[:, axis] = ga.ravel(), gb.ravel(), s * half[axis]
                core = np.clip(q, -(half - r), half - r)
                d = unit(q - core)
                pos.append(core + d * r)
                nor.append(d)
                i, j = np.meshgrid(np.arange(len(la) - 1), np.arange(len(lb) - 1), indexing="ij")
                o = (i * len(lb) + j).ravel()
                t = np.concatenate([np.stack([o, o + len(lb), o + len(lb) + 1], 1), np.stack([o, o + len(lb) + 1, o + 1], 1)])
                tris.append((t if s > 0 else t[:, ::-1]) + count)
                count += len(q)
        return self.add(mat, color, np.vstack(pos) @ turn.T + at, np.vstack(tris), np.vstack(nor) @ turn.T)

    def lathe(self, mat, color, at, profile, sides=16, turn=None, steps=0, squash=(1, 1)):
        """(radius, height) pairs from below to above."""
        prof = spline(profile, steps) if steps else np.asarray(profile, float)
        prof[:, 0] = np.maximum(prof[:, 0], 0)
        turn = np.eye(3) if turn is None else turn
        m = len(prof) - 1

        def f(u, v):
            r, h = np.interp(v * m, np.arange(m + 1), prof[:, 0]), np.interp(v * m, np.arange(m + 1), prof[:, 1])
            p = np.stack([r * np.cos(TAU * u) * squash[0], h, -r * np.sin(TAU * u) * squash[1]], -1) @ turn.T + at
            return p[:, 0], p[:, 1], p[:, 2]

        return self.sheet(mat, color, f, sides, m, wrap=True, flip=True)

    def tube(self, mat, color, pts, r, sides=8, steps=0, closed=False):
        p = np.asarray(pts, float)
        if steps:
            p = spline(np.vstack([p, p[:1]]) if closed else p, steps)
        elif closed:
            p = np.vstack([p, p[:1]])
        r = np.broadcast_to(np.interp(np.linspace(0, 1, len(p)), np.linspace(0, 1, np.size(r)), np.ravel(r)), len(p))
        d = np.gradient(p, axis=0)
        if closed:
            d[0] = d[-1] = p[1] - p[-2]
        d = unit(d)
        x = np.zeros_like(d)
        up = np.eye(3)[np.abs(d[0]).argmin()]
        for k in range(len(p)):
            up = unit(up - d[k] * (up @ d[k]))
            x[k] = up
        y = np.cross(d, x)
        m = len(p) - 1

        def f(u, v):
            k = np.round(v * m).astype(int)
            q = p[k] + (x[k] * np.cos(TAU * u)[:, None] + y[k] * np.sin(TAU * u)[:, None]) * r[k][:, None]
            return q[:, 0], q[:, 1], q[:, 2]

        self.sheet(mat, color, f, sides, m, wrap=True, flip=True)
        if not closed:
            for k, s in ((0, -1), (m, 1)):
                a = np.arange(sides) * TAU / sides
                ring = p[k] + (x[k] * np.cos(a)[:, None] + y[k] * np.sin(a)[:, None]) * r[k]
                j = np.arange(1, sides - 1)
                t = np.stack([0 * j, j, j + 1], 1)
                self.add(mat, color, ring, t if s > 0 else t[:, ::-1], np.tile(d[k] * s, (sides, 1)))
        return self

    def ball(self, mat, color, at, r, n=10, turn=None, power=1.0):
        """An egg of three radii. A power below 1 makes it boxy."""
        r = np.broadcast_to(np.asarray(r, float), 3)
        turn = np.eye(3) if turn is None else turn
        s = lambda a: np.sign(a) * np.abs(a) ** power

        def f(u, v):
            a, b = TAU * u, np.pi * (v - 0.5)
            p = np.stack([s(np.cos(b)) * s(np.cos(a)) * r[0], s(np.sin(b)) * r[1], -s(np.cos(b)) * s(np.sin(a)) * r[2]], -1) @ turn.T + at
            return p[:, 0], p[:, 1], p[:, 2]

        return self.sheet(mat, color, f, 2 * n, n, wrap=True, flip=True)

    def cutout(self, mat, color, outline, at, turn, thick):
        """A flat shape, star-shaped about its first point."""
        o = np.asarray(outline, float)
        k = len(o)
        ring = lambda z: np.column_stack([o, np.full(k, z)]) @ turn.T + at
        j = np.arange(1, k - 1)
        fan = np.stack([0 * j, j + 1, j], 1)
        z = np.array([0, 0, 1.0]) @ turn.T
        self.add(mat, color, ring(thick), fan, np.tile(z, (k, 1)))
        self.add(mat, color, ring(0), fan[:, ::-1], np.tile(-z, (k, 1)))
        a, b = ring(0), ring(thick)
        for i in range(k):
            n = (i + 1) % k
            self.add(mat, color, [a[i], a[n], b[n], b[i]], [[0, 2, 1], [0, 3, 2]])
        return self


def grain(tone, amount=0.10):
    """Slow bands along the longest way through the piece, and a darker shade in everything turned deep."""
    tone = np.asarray(tone)

    def f(p, n):
        band = np.sin(p[:, 0] * 23 + np.sin(p[:, 1] * 9) * 2 + p[:, 2] * 5) * 0.5 + np.sin(p[:, 1] * 41 + p[:, 0] * 17) * 0.3
        return tone * (1 + amount * band)[:, None]

    return f


# --- The frame ---


def crest(x):
    """Upper edge of the headboard: a wide wave with a round crown in the middle."""
    a = np.abs(x) / 0.86
    return 0.93 + 0.20 * smooth(0.98, 0.30, a) + 0.085 * np.sqrt(np.maximum(1 - (a / 0.34) ** 2, 0)) * (a < 0.34)


def swallow(p, at, turn, size, color=BRASS):
    """The mark of the house."""
    half = [(0, 0.34), (0.07, 0.25), (0.20, 0.27), (0.47, 0.13), (0.72, -0.13), (0.40, -0.01), (0.13, 0.0), (0.085, -0.12), (0.20, -0.55), (0.035, -0.27)]
    mirrored = [(-x, y) for x, y in half[::-1]]
    shape = [(0, 0.05), *half, *mirrored]
    return p.cutout("Gold", color, np.array([*shape, shape[1]]) * size, at, turn, 0.008)


def frame():
    p = Piece("frame")
    z0, z1 = -1.075, 1.075
    post = lambda top: [
        (0.0, 0), (0.030, 0.0), (0.036, 0.012), (0.026, 0.045), (0.030, 0.075), (0.047, 0.115), (0.047, 0.40), (0.041, 0.425), (0.050, 0.44), (0.041, 0.455),
        (0.029, 0.49), (0.034, 0.49 + (top - 0.49) * 0.45), (0.029, top - 0.055), (0.043, top - 0.035), (0.046, top - 0.02), (0.030, top), (0, top),
    ]
    knob = [(0.016, 0), (0.030, 0.006), (0.018, 0.016), (0.030, 0.030), (0.036, 0.046), (0.030, 0.062), (0.014, 0.074), (0.006, 0.086), (0, 0.098)]
    for s in (-1, 1):
        for z, top in ((z0, 1.13), (z1, 0.715)):
            at = np.array([s * 0.905, 0, z])
            p.lathe("Wood", grain(WALNUT), at, post(top), 14)
            p.lathe("Gold", BRASS, at + [0, top, 0], knob, 12)
            for h in (0.44, top - 0.045):
                p.lathe("Gold", BRASS, at + [0, h, 0], [(0.040, -0.008), (0.050, -0.005), (0.052, 0), (0.050, 0.005), (0.040, 0.008)], 14)
        # Rails with a brass line and little carved waves.
        p.box("Wood", grain(WALNUT), (s * 0.895, 0.275, 0), (0.026, 0.095, 1.04), 0.012, cuts=(1, 1, 6))
        p.box("Wood", grain(NUT), (s * 0.902, 0.372, 0), (0.034, 0.012, 1.04), 0.009, cuts=(1, 1, 6))
        wave = np.linspace(-0.98, 0.98, 99)
        p.tube("Gold", BRASS, np.stack([0 * wave + s * 0.9225, 0.275 + 0.030 * np.sin(wave * TAU * 3.57), wave], -1), 0.0055, 5)
        for k in range(-3, 4):
            p.ball("Gold", SUN, (s * 0.922, 0.275, k * 0.28), (0.007, 0.014, 0.014), 4)

    # The headboard: the sun comes up behind the pillows.
    heart = np.array([0.0, 0.66])

    def relief(x, y):
        d = np.hypot(x - heart[0], y - heart[1])
        a = np.arctan2(y - heart[1], x - heart[0])
        edge = np.minimum(crest(x) - y, 0.868 - np.abs(x))
        ray = np.abs(np.cos(a * 11)) ** 0.7 * smooth(0.19, 0.24, d) * smooth(0.055, 0.10, edge)
        return 0.014 * ray + 0.022 * smooth(0.065, 0.045, edge) + 0.004 * smooth(0.0, 0.01, edge), ray, edge

    def board(u, v):
        x = (u * 2 - 1) * 0.868
        y = 0.36 + (crest(x) - 0.36) * v
        return x, y, z0 + 0.012 + relief(x, y)[0]

    def carved(q, n):
        _, ray, edge = relief(q[:, 0], q[:, 1])
        c = mix(WALNUT, NUT, 0.9 * ray)
        c = mix(c, DARK, 0.55 * (1 - ray) * smooth(0.06, 0.09, edge))
        return grain((1, 1, 1))(q, n) * c

    p.sheet("Wood", carved, board, 88, 26, flip=True)
    p.sheet("Wood", grain(WALNUT), lambda u, v: ((u * 2 - 1) * 0.868, 0.36 + (crest((u * 2 - 1) * 0.868) - 0.36) * v, 0 * u + z0 - 0.022), 48, 1)
    for s in (-1, 1):
        p.box("Wood", grain(WALNUT), (s * 0.872, 0.69, z0), (0.014, 0.34, 0.032), 0.010)
    x = np.linspace(-0.875, 0.875, 61)
    p.tube("Wood", grain(NUT), np.stack([x, crest(x) + 0.006, 0 * x + z0 + 0.006], -1), 0.030, 10)
    p.tube("Gold", BRASS, np.stack([x[3:-3], crest(x[3:-3]) - 0.050, 0 * x[3:-3] + z0 + 0.040], -1), 0.0055, 6)
    # Half a sun with a face of brass, two swallows on their way to it.
    arc = np.linspace(0, np.pi, 25)
    for r, t in ((0.185, 0.009), (0.150, 0.006)):
        p.tube("Gold", BRASS, np.stack([r * np.cos(arc), heart[1] + r * np.sin(arc), 0 * arc + z0 + 0.026], -1), t, 6)
    p.ball("Gold", SUN, (0, heart[1], z0 + 0.012), (0.138, 0.138, 0.032), 12)
    for s in (-1, 1):
        swallow(p, np.array([s * 0.56, 0.90, z0 + 0.030]), rot("z", s * 52), 0.105)

    # The footboard is low: a bowed rail on turned bars.
    low = lambda x: 0.655 - 0.055 * np.cos(x / 0.9 * np.pi / 2)
    x = np.linspace(-0.90, 0.90, 33)
    p.tube("Wood", grain(WALNUT), np.stack([x, low(x), 0 * x + z1], -1), 0.027, 10)
    p.box("Wood", grain(WALNUT), (0, 0.275, z1), (0.88, 0.085, 0.020), 0.010, cuts=(6, 1, 1))
    p.box("Wood", grain(NUT), (0, 0.362, z1), (0.88, 0.012, 0.028), 0.009, cuts=(6, 1, 1))
    for k in range(-4, 5):
        x = k * 0.178
        h = low(x) - 0.395
        p.lathe("Wood", grain(NUT), (x, 0.37, z1), [(0.016, 0), (0.019, 0.02), (0.010, 0.04), (0.019, h * 0.52), (0.010, h * 0.97), (0.016, h + 0.01)], 8)
        p.ball("Gold", BRASS, (x, 0.37 + h * 0.52, z1), (0.022, 0.007, 0.022), 4)
    swallow(p, np.array([0, 0.235, z1 + 0.020]), np.eye(3), 0.16)
    return p


# --- The bedding ---


def pillow(p, at, half, color, turn=None, n=18, pipe=None, tuft=0.0):
    """Soft, a little empty at the corners. Flat below when it lies, otherwise round on both sides."""
    turn = np.eye(3) if turn is None else turn
    hx, hy, hz = half

    def face(s):
        def f(u, v):
            a, b = (u * 2 - 1), (v * 2 - 1)
            a, b = np.sin(a * np.pi / 2), np.sin(b * np.pi / 2)
            # Corners stand out, sides are drawn in.
            x = a * hx * (1 - 0.055 * (1 - b**2) * 0) * (1 - 0.05 * (1 - b**4))
            z = b * hz * (1 - 0.07 * (1 - a**4))
            h = np.maximum((1 - a**4) * (1 - b**4), 0) ** 0.5
            crease = 1 - 0.055 * np.sin(a * 7 + b * 3) * np.sin(b * 9 - a * 2) * (1 - h)
            y = s * hy * h * crease - tuft * s * np.exp(-((a * hx) ** 2 + (b * hz) ** 2) / 0.0016)
            q = np.stack([x, y, z], -1) @ turn.T + at
            return q[:, 0], q[:, 1], q[:, 2]

        return f

    p.sheet("Cloth", color, face(1), n + 4, n)
    p.sheet("Cloth", color, face(-1 if turn is not None and hy > 0 else 0), n // 2, n // 2, flip=True)
    if pipe is not None:
        t = np.linspace(-1, 1, 11)[:-1]
        one = np.ones_like(t)
        a, b = np.concatenate([t, one, -t, -one]), np.concatenate([-one, t, one, -t])
        a, b = np.sin(a * np.pi / 2), np.sin(b * np.pi / 2)
        q = np.stack([a * hx * (1 - 0.05 * (1 - b**4)), 0 * a, b * hz * (1 - 0.07 * (1 - a**4))], -1)
        p.tube("Cloth", pipe, q @ turn.T + at, 0.0055, 5, closed=True)
    return p


def bedding():
    p = Piece("bedding")
    p.box("Cloth", LINEN, (0, 0.441, 0), (HALF, 0.082, LONG), 0.045, n=3, cuts=(4, 1, 5))
    for y in (0.385, 0.505):
        k = 0.962
        c = [(s * (HALF - 0.0), y, t * (LONG - 0.06)) for s, t in ((-1, -1), (-1, 1))] + [(s * (HALF - 0.06), y, LONG) for s in (-1, 1)]
        c += [(HALF, y, LONG - 0.06), (HALF, y, -LONG + 0.06), (HALF - 0.06, y, -LONG), (-HALF + 0.06, y, -LONG)]
        p.tube("Cloth", mix(SEA, CREAM, k * 0.35), c, 0.006, 5, closed=True)

    # The coverlet: over the mattress, down both sides in soft folds, turned back below the pillows.
    a, b = -0.43, 0.985
    drop = 0.245
    wide = HALF + 0.012
    run = np.cumsum([0, drop, 0.045, 2 * wide - 0.06, 0.045, drop])

    def over(u, v, lift=0.0, out=0.0):
        z = a + (b - a) * v
        s = u * run[-1]
        side = np.where(u < 0.5, -1, 1)
        t = np.minimum(s, run[-1] - s)
        x, y = np.zeros_like(u), np.zeros_like(u)
        hang = t < run[1]
        bend = (t >= run[1]) & (t < run[2])
        flat = t >= run[2]
        down = np.where(hang, (run[1] - t) / drop, 0)
        fold = 0.013 * np.sin(z * 21 + side * 1.3 + 1.2 * np.sin(z * 5)) + 0.007 * np.sin(z * 47 + side)
        x = np.where(hang, wide + out + 0.008 + (fold + 0.014) * smooth(0, 1, down), x)
        y = np.where(hang, TOP - 0.030 - down * drop, y)
        g = np.clip((t - run[1]) / 0.045, 0, 1) * np.pi / 2
        x = np.where(bend, wide + out + 0.008 - 0.030 * (1 - np.cos(g)), x)
        y = np.where(bend, TOP - 0.030 + 0.030 * np.sin(g) + lift, y)
        x = np.where(flat, wide + out + 0.008 - 0.030 - (t - run[2]), x)
        y = np.where(flat, TOP + lift, y)
        y = np.where(flat, y + 0.0022 * np.sin(z * 13 + x * 9) * np.sin(x * 17 - z * 4) * smooth(0.0, 0.1, t - run[2]), y)
        return side * x, y, z

    def tone(q, n):
        x, y, z = q.T
        c = np.tile(np.asarray(SEA), (len(q), 1))
        # A woven lattice with a flower in every field, and two borders along the hem.
        g = np.minimum(np.abs((x + z) * 3.2 % 1 - 0.5), np.abs((x - z) * 3.2 % 1 - 0.5))
        c = mix(c, MINT, 0.33 * smooth(0.10, 0.02, g))
        hem = TOP - 0.03 - drop - y
        c = mix(c, CREAM, 0.92 * ((hem > -0.032) & (hem < -0.008)))
        c = mix(c, SUN, 0.85 * ((hem > -0.058) & (hem < -0.044)))
        return c

    p.sheet("Cloth", tone, over, 62, 40)

    def back(u, v):
        x, y, _ = over(u, v, 0.0, 0.006)
        z = a - 0.005 + 0.19 * v
        roll = np.sin(np.pi * np.minimum(v * 5, 0.5))
        lift = 0.016 * roll * (1 - 0.35 * v)
        t = np.minimum(u, 1 - u) * run[-1]
        flat = smooth(run[1], run[2], t)
        return x + np.sign(x) * lift * (1 - flat), y + lift * flat, z

    hem = lambda q, n: mix(CREAM, SUN, 0.8 * (np.abs(q[:, 2] - (a + 0.155)) < 0.012))
    p.sheet("Cloth", hem, back, 62, 11)

    # Two to lie on, two behind them against the board, and a cushion with a sun.
    x, z, hx, hz, h = PILLOW
    for s in (-1, 1):
        weave = lambda q, n, s=s: mix(CREAM, MINT, 0.5 * (np.abs(np.abs(q[:, 0] - s * x) - hx * 0.80) < 0.010))
        pillow(p, np.array([s * x, TOP + 0.002, z]), (hx * 1.02, h, hz * 1.04), weave, pipe=MINT)
        pillow(p, np.array([s * 0.40, TOP + 0.165, -0.985]), (0.345, 0.050, 0.185), lambda q, n: mix(MINT, SEA, 0.35 + 0.25 * np.sin(q[:, 0] * 60)), rot("x", 74), 12, pipe=CREAM)
    return p


def quilt():
    """Folded twice at the foot, its ends over the edge. Every patch is a find from another trip."""
    p = Piece("quilt")
    z0, z1, thick = QUILT
    zc, half = (z0 + z1) / 2, (z1 - z0) / 2
    wide = HALF + 0.022
    drop = 0.20
    layer = thick / 3
    tones = [RUST, SUN, SEA, CREAM, PLUM, CLAY, MINT, DEEP, ROSE]

    def sweep(k):
        r = layer / 2
        # A flat loop: round at both ends.
        a = np.linspace(0, 1, 23)
        arc = np.linspace(-np.pi / 2, np.pi / 2, 6)
        inset = (0.0, 0.006, 0.002)[k]
        h = half - inset
        ring = np.array([(h - r + r * np.cos(t), r * np.sin(t)) for t in arc] + [(0.06 * s, r) for s in (1, -1)] + [(-h + r - r * np.cos(t), -r * np.sin(t)) for t in arc] + [(0, -r)])

        def f(u, v):
            i = np.round(u * len(ring)).astype(int) % len(ring)
            s = v * (2 * wide + 2 * drop) - wide - drop
            w = np.abs(s)
            side = np.sign(s)
            o = layer * (k + 0.5) + ring[i, 1] * np.sqrt(np.clip((wide + drop - w) / 0.03, 0, 1)) + 0.001
            bend = np.clip((w - wide + 0.04) / 0.05, 0, 1) * np.pi / 2
            x = np.where(w < wide - 0.04, w, wide - 0.04 + 0.032 * np.sin(bend))
            y = np.where(w < wide - 0.04, 0, -0.032 * (1 - np.cos(bend)))
            fall = np.maximum(w - wide - 0.01, 0) * (1 - 0.06 * k)
            x = x + np.sin(bend) * o + 0.02 * fall
            y = TOP + 0.006 + y + np.cos(bend) * o - fall
            puff = 0.003 * np.abs(np.sin(w * np.pi / 0.085)) * (k == 2) * (ring[i, 1] > 0)
            return side * x + 0 * a[0], y + puff * np.cos(bend), zc + ring[i, 0] * (1 + 0.02 * np.sin(s * 5 + k))

        def patch(q, n):
            i = np.floor((q[:, 0] + 2) / 0.17).astype(int)
            far = np.abs(q[:, 0]) > wide - 0.01
            i = np.where(far, i + np.floor((TOP - q[:, 1]) / 0.11).astype(int), i)
            j = np.floor((q[:, 2] - zc) / 0.125 + 0.5).astype(int)
            pick = (i * 5 + j * 3 + 2 * k) % len(tones)
            c = np.asarray(tones)[pick]
            seam = np.abs((q[:, 0] + 2) / 0.17 % 1 - 0.5) > 0.44
            return mix(c, CREAM, 0.5 * (seam & ~far)) * (1 if k == 2 else 0.9)

        p.sheet("Cloth", patch, f, len(ring), 46, wrap=True, flip=False)

    for k in range(3):
        sweep(k)
    return p


def throw():
    """Knitted, over the rail at the foot, with a fringe."""
    p = Piece("throw")
    z1 = 1.075
    low = lambda x: 0.655 - 0.055 * np.cos(x / 0.9 * np.pi / 2)
    x0, x1 = 0.16, 0.66
    front, back = 0.30, 0.19
    turn = 0.032 * np.pi

    def f(u, v):
        x = x0 + (x1 - x0) * u + 0.018 * np.sin(v * 4 + 1) * (u - 0.3)
        s = v * (front + turn + back)
        top = low(x)
        wave = np.sin(u * 19 + 0.7) * 0.5 + np.sin(u * 31) * 0.3
        a = np.clip((s - back) / 0.032, 0, np.pi)
        down = np.where(s < back, back - s, np.maximum(s - back - turn, 0))
        y = top + 0.033 * np.sin(a) - down
        z = z1 - 0.033 * np.cos(a) + np.where(s < back, -1, 1) * wave * 0.022 * smooth(0, 0.2, down)
        # It must not go through the bars.
        z = np.where(s < back, np.minimum(z, z1 - 0.030), np.maximum(z, z1 + 0.030))
        return x, y, z

    def knit(q, n):
        band = (q[:, 1] * 15 % 1) < 0.22
        return mix(SUN, CREAM, 0.75 * band) * (0.94 + 0.06 * np.sin(q[:, 0] * 260))[:, None]

    p.sheet("Cloth", knit, f, 34, 26, thick=0.007, flip=True)
    for u in np.linspace(0.01, 0.99, 19):
        x, y, z = (float(c[0]) for c in f(np.array([u]), np.array([1.0])))
        p.tube("Cloth", SUN, [(x, y + 0.006, z - 0.003), (x + 0.003, y - 0.025, z), (x - 0.002, y - 0.055, z - 0.002)], (0.006, 0.004, 0.006), 4)
    return p


# --- Beside it ---


def lamp(p, at):
    at = np.asarray(at, float)
    p.lathe("Trim", lambda q, n: mix(SEA, MINT, 0.5 + 0.5 * np.sin((q[:, 1] - at[1]) * 85)), at, [(0, 0), (0.052, 0), (0.056, 0.010), (0.040, 0.022), (0.058, 0.055), (0.066, 0.085), (0.052, 0.125), (0.022, 0.155), (0.016, 0.175), (0, 0.175)], 16, steps=22)
    p.tube("Gold", BRASS, [at + [0, 0.17, 0], at + [0, 0.27, 0]], 0.006, 6)
    for h, r in ((0.014, 0.055), (0.158, 0.022)):
        p.lathe("Gold", BRASS, at + [0, h, 0], [(r - 0.01, -0.006), (r + 0.003, -0.004), (r + 0.004, 0.004), (r - 0.01, 0.006)], 16)
    pleats = 22

    def shade(s):
        def f(u, v):
            r = 0.115 - 0.050 * v + 0.0045 * np.cos(u * TAU * pleats) * s - (0.003 if s < 0 else 0)
            return at[0] + r * np.cos(TAU * u), at[1] + 0.195 + 0.150 * v, at[2] - r * np.sin(TAU * u)

        return f

    warm = lambda q, n: mix(CREAM, SUN, 0.28 * smooth(0.34, 0.2, q[:, 1] - at[1]))
    p.sheet("Cloth", warm, shade(1), pleats * 2, 2, wrap=True, flip=True)
    p.sheet("Cloth", (1, 0.90, 0.66), shade(-1), pleats, 1, wrap=True)
    for h, r in ((0.195, 0.117), (0.345, 0.067)):
        a = np.linspace(0, TAU, 25)[:-1]
        p.tube("Gold", BRASS, at + np.stack([r * np.cos(a), 0 * a + h, r * np.sin(a)], -1), 0.004, 5, closed=True)
    return p


def volume(p, at, size, color, yaw=0.0):
    """A closed book, lying."""
    w, h, d = size
    r = rot("y", yaw)
    at = np.asarray(at, float)
    for y in (0.0025, h - 0.0025):
        p.box("Cloth", color, at + [0, y, 0], (w / 2, 0.0025, d / 2), 0.002, r, 1)
    p.box("Cloth", color, at + r @ [-w / 2 + 0.002, h / 2, 0], (0.003, h / 2, d / 2), 0.002, r, 1)
    p.box("Cloth", CREAM, at + r @ [0.002, h / 2, 0], (w / 2 - 0.005, h / 2 - 0.004, d / 2 - 0.005), 0.001, r, 1)
    return p


def table(p, x, z):
    at = np.array([x, 0, z])
    h = 0.525
    for sx in (-1, 1):
        for sz in (-1, 1):
            p.lathe("Wood", grain(WALNUT), at + [sx * 0.160, 0, sz * 0.130], [(0, 0), (0.014, 0), (0.018, 0.012), (0.011, 0.035), (0.016, 0.14), (0.023, 0.23), (0.014, 0.265), (0.024, 0.285), (0.024, 0.46)], 10)
    p.box("Wood", grain(NUT), at + [0, 0.390, 0], (0.172, 0.078, 0.142), 0.008)
    p.box("Wood", grain(WALNUT), at + [0, 0.390, 0.146], (0.138, 0.052, 0.008), 0.006)
    p.box("Wood", grain(WALNUT), at + [0, 0.150, 0], (0.158, 0.010, 0.128), 0.006)
    p.box("Wood", grain(WALNUT), at + [0, h - 0.016, 0], (0.205, 0.016, 0.172), 0.013, n=3, cuts=(2, 1, 2))
    p.box("Gold", BRASS, at + [0, h - 0.040, 0], (0.180, 0.005, 0.150), 0.004, n=1)
    p.ball("Gold", BRASS, at + [0, 0.390, 0.166], (0.014, 0.014, 0.012), 6)
    return at + [0, h, 0]


TABLES = 1.17, -0.90


def near():
    """To her left: the lamp, the tea, what she means to read."""
    p = Piece("near")
    top = table(p, TABLES[0], TABLES[1])
    lamp(p, top + [0.055, 0, -0.065])
    y = volume(p, top + [-0.095, 0, 0.055], (0.15, 0.030, 0.21), DEEP, 12) and 0.030
    volume(p, top + [-0.090, y, 0.055], (0.135, 0.024, 0.19), RUST, 24)
    c = top + [0.105, 0, 0.095]
    p.lathe("Trim", CREAM, c, [(0, 0.002), (0.030, 0.002), (0.052, 0.010), (0.054, 0.013), (0.030, 0.008), (0, 0.008)], 16)
    glaze = lambda q, n: mix(CREAM, SEA, 0.85 * (np.abs(q[:, 1] - c[1] - 0.046) < 0.006))
    p.lathe("Trim", glaze, c, [(0, 0.008), (0.020, 0.008), (0.030, 0.022), (0.034, 0.046), (0.036, 0.060), (0.033, 0.060), (0.030, 0.046)], 14)
    p.lathe("Trim", (0.55, 0.27, 0.10), c, [(0.0315, 0.050), (0, 0.050)], 14)
    a = np.linspace(-1.9, 1.9, 9)
    p.tube("Trim", CREAM, c + np.stack([0.031 + 0.018 * np.cos(a), 0.035 + 0.016 * np.sin(a), 0 * a], -1), 0.004, 5)
    return p


def far():
    """On the other side: lavender, a shell and a picture of the harbour."""
    p = Piece("far")
    top = table(p, -TABLES[0], TABLES[1])
    lamp(p, top + [-0.055, 0, -0.065])
    c = top + [0.10, 0, 0.060]
    p.lathe("Trim", lambda q, n: mix(CLAY, CREAM, 0.8 * (np.abs(q[:, 1] - c[1] - 0.055) < 0.008)), c, [(0, 0), (0.026, 0), (0.038, 0.025), (0.040, 0.050), (0.024, 0.085), (0.020, 0.100), (0.026, 0.110), (0.021, 0.108), (0.016, 0.095)], 14)
    for k in range(9):
        a = k * 2.4
        lean = 0.030 + 0.050 * (k % 3) / 2
        tip = c + [lean * np.cos(a), 0.235 + 0.035 * (k % 2), lean * np.sin(a)]
        foot = c + [0.006 * np.cos(a), 0.085, 0.006 * np.sin(a)]
        mid = (tip + foot) / 2 + [0, 0.02, 0]
        p.tube("Cloth", LEAF, [foot, mid, tip], 0.0026, 4)
        d = unit(tip - mid)
        for j in range(4):
            p.ball("Cloth", mix(LILAC, ROSE, 0.12 * j), tip + d * (0.014 * j - 0.012), 0.0095 - 0.0012 * j, 3)
    # The picture leans on its own foot.
    at, r = top + [-0.075, 0.066, 0.090], rot("y", 14) @ rot("x", -14)
    p.box("Gold", BRASS, at, (0.055, 0.068, 0.006), 0.005, r, 1)
    p.sheet(
        "Cloth",
        lambda q, n: mix(mix(SEA, LIME, smooth(-0.01, 0.0, q[:, 1] - at[1])), SUN, np.hypot(q[:, 0] - at[0] - 0.012, q[:, 1] - at[1] - 0.022) < 0.012),
        lambda u, v: tuple((np.stack([(u - 0.5) * 0.090, (v - 0.5) * 0.116, 0 * u + 0.0068], -1) @ r.T + at).T),
        14,
        18,
        flip=True,
    )
    s = top + [-0.135, 0.016, 0.135]
    p.ball("Trim", lambda q, n: mix(ROSE, MILK, 0.5 + 0.5 * np.sin(np.arctan2(q[:, 2] - s[2] - 0.02, q[:, 0] - s[0]) * 14)), s, (0.030, 0.016, 0.026), 8)
    return p


# --- What she takes into her hands ---


def fox():
    """Sits on the origin and looks along +Z. 25 cm with its ears."""
    p = Piece("fox")
    coat = lambda q, n: mix(FOX, MILK, smooth(0.25, 0.75, n[:, 2] - 1.2 * np.abs(q[:, 0]) / 0.07) * (q[:, 1] < 0.125))
    p.lathe("Cloth", coat, (0, 0, 0), [(0, 0.0), (0.045, 0.002), (0.066, 0.022), (0.069, 0.048), (0.058, 0.085), (0.042, 0.118), (0.028, 0.135), (0, 0.140)], 18, steps=20, squash=(1, 0.88))
    face = lambda q, n: mix(FOX, MILK, smooth(0.35, 0.75, np.abs(q[:, 0]) / 0.06 * 0.9 + (0.168 - q[:, 1]) * 13) * (q[:, 2] > 0.005))
    p.ball("Cloth", face, (0, 0.168, 0.008), (0.063, 0.050, 0.052), 11)
    p.ball("Cloth", MILK, (0, 0.157, 0.058), (0.020, 0.015, 0.024), 7)
    p.ball("Trim", NIGHT, (0, 0.163, 0.081), (0.0075, 0.006, 0.006), 5)
    for s in (-1, 1):
        p.ball("Trim", NIGHT, (s * 0.028, 0.178, 0.051), (0.0065, 0.008, 0.005), 5)
        r = rot("z", -s * 22) @ rot("x", -6)
        at = np.array([s * 0.037, 0.198, 0.0])
        p.lathe("Cloth", lambda q, n, at=at: mix(FOX, NIGHT, smooth(0.030, 0.048, q[:, 1] - at[1])), at, [(0.029, -0.010), (0.025, 0.014), (0.014, 0.040), (0, 0.060)], 12, r, 10, (1, 0.5))
        p.cutout("Cloth", MILK, [(0, 0.006), (-0.013, 0.0), (0.013, 0.0), (0, 0.036), (-0.013, 0.0)], at + r @ [0, 0, 0.0115], r @ rot("x", -18), 0.002)
        # Arms, feet with dark socks.
        p.tube("Cloth", lambda q, n: mix(FOX, NIGHT, smooth(0.062, 0.048, q[:, 1])), [(s * 0.046, 0.108, 0.010), (s * 0.062, 0.078, 0.034), (s * 0.050, 0.050, 0.056)], (0.006, 0.016, 0.017, 0.016, 0.007), 9, 11)
        p.ball("Cloth", lambda q, n: mix(FOX, NIGHT, smooth(0.072, 0.086, q[:, 2])), (s * 0.044, 0.018, 0.066), (0.021, 0.019, 0.034), 7)
    tail = spline([(0.030, 0.022, -0.045), (0.085, 0.030, -0.066), (0.120, 0.070, -0.040), (0.112, 0.120, -0.018)], 13)
    p.tube("Cloth", lambda q, n: mix(FOX, MILK, smooth(0.088, 0.096, q[:, 1]) * (q[:, 0] > 0.07)), tail, (0.014, 0.026, 0.034, 0.030, 0.004), 11)
    a = np.linspace(0, TAU, 19)[:-1]
    p.tube("Cloth", SEA, np.stack([0.037 * np.cos(a), 0.128 + 0.004 * np.sin(2 * a), 0.034 * np.sin(a)], -1), 0.0105, 7, closed=True)
    p.sheet("Cloth", lambda q, n: mix(SEA, CREAM, 0.9 * (np.abs(q[:, 1] - 0.083) < 0.005)), lambda u, v: (0.016 + 0.022 * (u - 0.5) + 0.006 * v, 0.126 - 0.052 * v, 0.046 + 0.021 * np.sin(v * 1.9) + 0.004 * np.cos(u * 3)), 3, 6, thick=0.003, flip=True)
    return p


PAGE = 0.112, 0.168




def leaf_height(x, pages):
    """How a block of pages lies open: it rises from the fold and falls to the edge."""
    u = np.clip(x / PAGE[0], 0, 1)
    return pages * (np.sin(np.minimum(u * 3.4, 1) * np.pi / 2) ** 1.0 * (1 - 0.45 * u**1.6))


def lines(q, side, seed):
    """Writing, and on one page a little drawing of a bird over the sea."""
    w, d = PAGE
    u, v = np.abs(q[:, 0]) / w, q[:, 2] / d + 0.5
    row = v * 15
    words = np.sin(np.floor(row) * 5.3 + seed + u * 37) > -0.72
    ink = (row % 1 > 0.35) & (row % 1 < 0.75) & (u > 0.14) & (u < 0.88) & (v > 0.09) & (v < 0.91) & words
    if seed == 2:
        box = (v > 0.10) & (v < 0.45)
        ink = np.where(box, (u > 0.16) & (u < 0.86) & (v > 0.34), ink)
        return mix(mix(CREAM, (0.42, 0.33, 0.30), 0.62 * (ink & ~box)), SEA, 0.8 * (ink & box))
    return mix(CREAM, (0.42, 0.33, 0.30), 0.62 * ink)


# Height of the hinge over the sheet. Shut, the left half lies on the right one, turned by half a circle about it.
HINGE = 0.0195


def half(name, s):
    """One half of the open book: the fold along Z, the head of the page at -Z."""
    p = Piece(name)
    w, d = PAGE
    p.box("Cloth", PLUM, (s * (w + 0.006) / 2, 0.0022, 0), ((w + 0.006) / 2, 0.0022, d / 2 + 0.004), 0.002, None, 1)
    pages = 0.0135
    f = lambda u, v: (s * w * u, 0.0045 + leaf_height(w * u, pages), (v - 0.5) * d)
    p.sheet("Cloth", lambda q, n: lines(q, s, 1 if s < 0 else 2), f, 26, 52, flip=s < 0)
    edge = lambda q, n: mix(CREAM, LIME, 0.5 + 0.5 * np.sin(q[:, 1] * 3000))
    for z in (-1, 1):
        p.sheet("Cloth", edge, lambda u, v, z=z: (s * w * u, 0.0045 + leaf_height(w * u, pages) * v, 0 * u + z * d / 2), 12, 1, flip=(s * z > 0))
    p.sheet("Cloth", edge, lambda u, v: (0 * u + s * w, 0.0045 + leaf_height(np.full_like(u, w), pages) * v, (u - 0.5) * d), 1, 1, flip=s > 0)
    if s > 0:
        p.sheet("Cloth", RUST, lambda u, v: (0.020 + 0.007 * u, 0.018 - 0.014 * v**2, d / 2 - 0.02 + 0.055 * v), 1, 5, thick=0.0012, flip=True)
    else:
        # On the outside of the cover.
        swallow(p, np.array([-w / 2, 0.0006, 0.0]), rot("z", 180) @ rot("x", -90), 0.055)
    return p


def spine():
    """The back of the book, flat below the fold while it is open."""
    p = Piece("spine")
    return p.box("Cloth", PLUM, (0, 0, 0), (HINGE, 0.0012, PAGE[1] / 2 + 0.004), 0.001, None, 1)


def leaf():
    """One page on its way over, hinged at the fold; it lies to the right and is turned about Z by the house."""
    p = Piece("leaf")
    w, d = PAGE
    return p.sheet("Cloth", lambda q, n: lines(q, 1, 3), lambda u, v: (w * u, 0.012 * np.sin(u * np.pi) * (1 - 0.3 * u) + 0.0005, (v - 0.5) * d * 0.995), 16, 40, thick=0.0006)


# --- Light and shade ---


def shade(pieces):
    """Ambient occlusion per vertex against everything that stands still, by marching through cells of 15 mm."""
    cell = 0.015
    cloud = []
    for part in (q for piece in pieces for q in piece.parts):
        pos, tris = part[1], part[4]
        a, b, c = (pos[tris[:, k]] for k in range(3))
        m = np.ceil(np.maximum(np.linalg.norm(b - a, axis=1), np.linalg.norm(c - a, axis=1)) / cell).astype(int) + 1
        for n in np.unique(m):
            u, v = np.meshgrid(np.linspace(0, 1, n + 1), np.linspace(0, 1, n + 1))
            k = u + v <= 1.0001
            u, v, sel = u[k], v[k], m == n
            cloud.append((a[sel, None] + (b - a)[sel, None] * u[:, None] + (c - a)[sel, None] * v[:, None]).reshape(-1, 3))
    cloud = np.vstack(cloud)
    lo = cloud.min(0) - 0.5
    size = np.ceil((cloud.max(0) + 0.5 - lo) / cell).astype(int) + 1
    grid = np.zeros(size, bool)
    grid[tuple(((cloud - lo) / cell).astype(int).T)] = True
    # The floor is there as well.
    grid[:, : max(int((0 - lo[1]) / cell), 0) + 1, :] = True
    k = np.arange(40) + 0.5
    up = 1 - 2 * k / 40
    turn = k * np.pi * (3 - 5**0.5)
    ring = np.sqrt(1 - up**2)
    dirs = np.stack([ring * np.cos(turn), up, ring * np.sin(turn)], -1)
    for part in (q for piece in pieces for q in piece.parts):
        pos, nor = part[1], part[2]
        light, total = np.zeros(len(pos)), np.zeros(len(pos))
        for d in dirs:
            c = nor @ d
            hit = np.zeros(len(pos))
            for s in (0.030, 0.045, 0.065, 0.09, 0.12, 0.16, 0.21, 0.28, 0.36):
                at = np.clip(((pos + nor * 0.014 + d * s - lo) / cell).astype(int), 0, size - 1)
                hit = np.maximum(hit, grid[tuple(at.T)] * (1 - 0.85 * (s / 0.36) ** 0.7))
            w = np.maximum(c, 0)
            light += w * (1 - hit)
            total += w
        part[3] = part[3] * (0.40 + 0.60 * np.minimum(light / np.maximum(total, 1e-6) * 1.08, 1) ** 0.9)[:, None]


def pack(piece):
    out = []
    for mat in sorted({q[0] for q in piece.parts}):
        rows, idx, count = [], [], 0
        for m, pos, nor, color, tris in piece.parts:
            if m != mat:
                continue
            row = np.zeros(len(pos), dtype=[("p", "<i2", 3), ("s", "<i2"), ("n", "i1", 3), ("t", "i1"), ("c", "u1", 4)])
            row["p"] = np.round(pos * 4096)
            row["n"] = np.round(nor * 127)
            row["c"][:, :3] = np.round(np.clip(color, 0, 1) * 255)
            # Equal vertices are stored once.
            row, back = np.unique(row, return_inverse=True)
            t = back.reshape(-1)[tris]
            t = t[(t[:, 0] != t[:, 1]) & (t[:, 1] != t[:, 2]) & (t[:, 0] != t[:, 2])]
            rows.append(row)
            idx.append(t + count)
            count += len(row)
        rows, idx = np.concatenate(rows), np.vstack(idx)
        assert count < 65536
        head = piece.name.encode().ljust(24, b"\0") + mat.encode().ljust(8, b"\0") + struct.pack("<II", count, idx.size)
        out.append(head + rows.tobytes() + idx.astype("<u2").tobytes())
        print(f"{piece.name:8} {mat:6} {count:6} vertices {len(idx):6} triangles")
    return out


def main():
    still = [frame(), bedding(), quilt(), throw(), near(), far()]
    shade(still)
    hand = [fox(), half("verso", -1), half("recto", 1), spine(), leaf()]
    for p in hand:
        shade([p])
    out = [b for p in still + hand for b in pack(p)]
    OUT.write_bytes(b"RDH1" + struct.pack("<I", len(out)) + b"".join(out))
    print(OUT.stat().st_size, "bytes")


if __name__ == "__main__":
    main()
