#!/usr/bin/env python3
"""Models the loose pieces of Kaia's house in Blender and bakes their shading into assets/home/pieces.bin.

    python3 -m pip install bpy        # Blender as a module, tested with 5.3
    python3 tools/build_home.py [--preview DIR]

pieces.bin: "RDH1", u32 count, then per piece: 24-byte name, 8-byte name of its `Mat`, u32 vertices, u32 indices, vertices
(i16 position * 4096 x3, i16 spare, i8 normal x3, i8 spare, u8 colour x4) and u16 indices. One object of several materials is stored
as several pieces that share its name. Everything is authored in the space of the game: Y up, +Z ahead, metres."""
import math, pathlib, struct, sys
import bpy
import bmesh
import numpy as np
from mathutils import Matrix, Vector, noise

ROOT = pathlib.Path(__file__).resolve().parent.parent
OUT = ROOT / "assets/home/pieces.bin"
TO_BLENDER = Matrix(((1, 0, 0, 0), (0, 0, -1, 0), (0, 1, 0, 0), (0, 0, 0, 1)))
V = Vector
NUT, BARK, PINE = (0.74, 0.47, 0.29), (0.47, 0.30, 0.21), (0.11, 0.24, 0.23)
SEA, WINE, BLUE, CREAM = (0.19, 0.54, 0.49), (0.66, 0.17, 0.15), (0.15, 0.35, 0.53), (0.98, 0.94, 0.84)
SAFFRON, CORAL, BRASS, INK = (0.98, 0.72, 0.25), (0.93, 0.42, 0.30), (1.0, 0.90, 0.68), (0.09, 0.11, 0.17)
SACK, STRAW, VIOLET = (0.86, 0.70, 0.49), (0.95, 0.79, 0.43), (0.50, 0.34, 0.78)
pieces = {}


class Piece:
    """Faces with a material and a colour each, in the space of the game."""

    def __init__(self, name):
        self.name, self.parts = name, []
        pieces[name] = self

    def add(self, mat, color, bm, smooth=True, cuts=0):
        if cuts:
            bmesh.ops.subdivide_edges(bm, edges=bm.edges[:], cuts=cuts, use_grid_fill=True)
        bmesh.ops.recalc_face_normals(bm, faces=bm.faces[:])
        bm.normal_update()
        self.parts.append((mat, color, bm, smooth))
        return bm

    # ---------- Shapes ----------
    def box(self, mat, color, at, half, rot=None, bevel=0.012, segments=2, cuts=0):
        bm = bmesh.new()
        bmesh.ops.create_cube(bm, size=2)
        bmesh.ops.scale(bm, vec=half, verts=bm.verts[:])
        if cuts:
            long = max(range(3), key=lambda k: half[k])
            edges = [e for e in bm.edges if abs((e.verts[0].co - e.verts[1].co)[long]) > 1e-6]
            bmesh.ops.subdivide_edges(bm, edges=edges, cuts=cuts, use_grid_fill=True)
        sharp = [e for e in bm.edges if len(e.link_faces) == 2 and e.calc_face_angle(0) > 0.5]
        bmesh.ops.bevel(bm, geom=sharp, offset=min(bevel, min(half) * 0.9), segments=segments, profile=0.6, affect="EDGES")
        bm.transform(Matrix.Translation(V(at)) @ (rot or Matrix()).to_4x4())
        return self.add(mat, color, bm)

    def pillow(self, mat, color, at, half, rot=None, puff=0.5, n=10, seams=()):
        """Stuffed cloth: a rounded box that swells in the middle. `seams` are the lines along Z where it is sewn down."""
        bm = bmesh.new()
        bmesh.ops.create_cube(bm, size=2)
        bmesh.ops.subdivide_edges(bm, edges=bm.edges[:], cuts=n, use_grid_fill=True)
        for v in bm.verts:
            x, y, z = v.co
            m = max(abs(x), abs(z))
            edge = (1 - abs(x) ** 6) * (1 - abs(z) ** 6)
            swell = (1 - puff) + puff * max(edge, 0) ** 0.42
            for s in seams:
                swell *= 1 - 0.42 * math.exp(-(((z - s) / 0.055) ** 2))
            wrinkle = 0.05 * noise.noise(V((x * 2.1, z * 4.3, y)))
            r = 1 - 0.07 * (m**4) * (min(abs(x), abs(z)) ** 3)
            v.co = V((x * half[0] * r, y * half[1] * (swell + wrinkle), z * half[2] * r))
        bm.transform(Matrix.Translation(V(at)) @ (rot or Matrix()).to_4x4())
        return self.add(mat, color, bm)

    def tube(self, mat, color, pts, r, sides=10, steps=None, closed=False):
        """Round bar along a smooth curve. `r` is a number or a function of 0..1."""
        pts = [V(p) for p in pts]
        if steps:
            pts = spline(pts, steps, closed)
        rad = r if callable(r) else lambda _: r
        bm, rings, side = bmesh.new(), [], None
        count = len(pts)
        for k, p in enumerate(pts):
            a = pts[(k - 1) % count] if closed or k else pts[0]
            b = pts[(k + 1) % count] if closed or k + 1 < count else pts[-1]
            d = (b - a).normalized()
            side = (side - d * side.dot(d)).normalized() if side else d.orthogonal().normalized()
            up, w = d.cross(side), rad(k / max(count - 1, 1))
            rings.append([bm.verts.new(p + (side * math.cos(t) + up * math.sin(t)) * w) for t in (math.tau * j / sides for j in range(sides))])
        for k in range(count if closed else count - 1):
            a, b = rings[k], rings[(k + 1) % count]
            for j in range(sides):
                bm.faces.new((a[j], a[(j + 1) % sides], b[(j + 1) % sides], b[j]))
        if not closed:
            bm.faces.new(rings[0])
            bm.faces.new(rings[-1])
        return self.add(mat, color, bm)

    def lathe(self, mat, color, at, profile, sides=20, rot=None, steps=None, squash=(1, 1)):
        """Turned on the Y axis from (radius, height) pairs."""
        if steps:
            profile = [(p.x, p.y) for p in spline([V((r, h, 0)) for r, h in profile], steps)]
        bm, rings = bmesh.new(), []
        for r, h in profile:
            n = 1 if r < 1e-4 else sides
            rings.append([bm.verts.new((r * math.cos(t) * squash[0], h, r * math.sin(t) * squash[1])) for t in (math.tau * j / n for j in range(n))])
        for a, b in zip(rings, rings[1:]):
            for j in range(sides):
                q = [a[j % len(a)], a[(j + 1) % len(a)], b[(j + 1) % len(b)], b[j % len(b)]]
                q = list(dict.fromkeys(q))
                if len(q) > 2:
                    bm.faces.new(q)
        bm.transform(Matrix.Translation(V(at)) @ (rot or Matrix()).to_4x4())
        return self.add(mat, color, bm)

    def sheet(self, mat, color, f, cols, rows, thick=0.004):
        """Thin surface from f(u, v), closed so that it has two sides."""
        bm = bmesh.new()
        grid = [[bm.verts.new(f(i / cols, j / rows)) for i in range(cols + 1)] for j in range(rows + 1)]
        for j in range(rows):
            for i in range(cols):
                bm.faces.new((grid[j][i], grid[j][i + 1], grid[j + 1][i + 1], grid[j + 1][i]))
        bmesh.ops.solidify(bm, geom=bm.faces[:], thickness=thick)
        bmesh.ops.remove_doubles(bm, verts=bm.verts[:], dist=1e-5)
        return self.add(mat, color, bm)

    def ball(self, mat, color, at, r, n=12, squash=(1, 1, 1)):
        bm = bmesh.new()
        bmesh.ops.create_uvsphere(bm, u_segments=n, v_segments=max(n * 2 // 3, 5), radius=1)
        bm.transform(Matrix.Translation(V(at)) @ Matrix.Diagonal((r * squash[0], r * squash[1], r * squash[2], 1)))
        return self.add(mat, color, bm)


def spline(pts, steps, closed=False):
    n, out = len(pts), []
    at = (lambda k: pts[k % n]) if closed else (lambda k: pts[min(max(k, 0), n - 1)])
    for k in range(n if closed else n - 1):
        a, b, c, d = at(k - 1), at(k), at(k + 1), at(k + 2)
        for j in range(steps):
            t = j / steps
            out.append(0.5 * (2 * b + (c - a) * t + (2 * a - 5 * b + 4 * c - d) * t * t + (3 * b - a - 3 * c + d) * t**3))
    return out if closed else out + [pts[-1]]


def rx(a):
    return Matrix.Rotation(a, 3, "X")


def ry(a):
    return Matrix.Rotation(a, 3, "Y")


def rz(a):
    return Matrix.Rotation(a, 3, "Z")


def mix(a, b, t):
    t = min(max(t, 0), 1)
    return tuple(x + (y - x) * t for x, y in zip(a, b))


def smooth(a, b, x):
    t = min(max((x - a) / (b - a), 0), 1)
    return t * t * (3 - 2 * t)


# ---------- A chaise longue ----------
# She lies with her hips over the origin. The back rises behind her (-Z) from HINGE, at RECLINE above the level.
SEAT, HINGE, RECLINE = 0.40, -0.16, math.radians(38)


def back(u, lift=0.0):
    """Point of the backrest at `u` metres from its hinge."""
    return V((0, SEAT + math.sin(RECLINE) * u + math.cos(RECLINE) * lift, HINGE - math.cos(RECLINE) * u + math.sin(RECLINE) * lift))


def lounger(name, tone, stripe):
    p = Piece(name)
    for s in (-1, 1):
        x = 0.335 * s
        # Bent side rail: a low curl at the feet, level under the seat and a sweep to the floor behind.
        rail = [(x, 0.27, 1.36), (x, 0.335, 1.22), (x, 0.345, 0.7), (x, 0.345, 0), (x, 0.345, -0.55), (x, 0.30, -0.86), (x, 0.16, -1.06), (x, 0.03, -1.14)]
        p.tube("Wood", NUT, rail, 0.034, 10, 6)
        p.tube("Wood", NUT, [(x, 0.335, 1.06), (x * 1.04, 0.18, 1.13), (x * 1.08, 0.028, 1.17)], lambda t: 0.032 - 0.008 * t, 10, 5)
        # Armrest on two turned posts.
        for z, h in ((0.30, 0.60), (-0.30, 0.61)):
            p.lathe("Wood", BARK, (x * 1.16, 0.34, z), [(0.022, 0), (0.030, 0.05), (0.018, 0.1), (0.026, 0.16), (0.019, h - 0.36)], 10, steps=2)
        arm = [(x * 1.16, 0.60, 0.44), (x * 1.18, 0.625, 0.28), (x * 1.16, 0.625, -0.1), (x * 1.12, 0.60, -0.42)]
        bm = p.tube("Wood", NUT, arm, lambda t: 0.036 - 0.01 * abs(t - 0.5), 10, 6)
        for v in bm.verts:
            v.co.x += (v.co.x - x * 1.16) * 0.55
        q = back(0.88)
        p.tube("Wood", NUT, [(x * 0.9, back(-0.02).y - 0.035, back(-0.02).z), (x * 0.9, back(0.45, -0.045).y, back(0.45, -0.045).z), (x * 0.86, q.y - 0.03, q.z)], 0.026, 10, 5)
        p.lathe("Gold", BRASS, (x * 1.03, 0.345, HINGE), [(0, 0), (0.036, 0.004), (0.036, 0.018), (0.02, 0.03), (0, 0.032)], 12, rz(-math.pi / 2 * s))
        # The strut that holds the back.
        a = back(0.55, -0.05)
        p.tube("Wood", BARK, [(x * 0.8, a.y, a.z), (x * 0.8, 0.345, -0.80)], 0.018, 8)
    for k in range(9):
        p.box("Wood", mix(NUT, BARK, 0.25 * (k % 2)), (0, 0.366, 1.20 - k * 0.155), (0.345, 0.012, 0.052), bevel=0.008)
    for k in range(5):
        q = back(0.1 + k * 0.17, -0.03)
        p.box("Wood", mix(NUT, BARK, 0.25 * (k % 2)), q, (0.31, 0.012, 0.052), rx(RECLINE), bevel=0.008)
    p.tube("Wood", NUT, [(-0.30, back(0.9).y - 0.02, back(0.9).z), (0, back(0.95).y, back(0.95).z), (0.30, back(0.9).y - 0.02, back(0.9).z)], 0.028, 10, 6)
    # Quilted mattress in two pieces, striped like a beach towel.
    def cloth(at, n):
        band = (at[2] * 6.5) % 1.0 if at[1] < SEAT + 0.05 else ((at[1] + 0.0) * 9.0) % 1.0
        return stripe if 0.40 < band < 0.58 else tone
    p.pillow("Cloth", cloth, (0, SEAT - 0.005, 0.57), (0.318, 0.036, 0.74), puff=0.42, n=15, seams=(-0.6, -0.2, 0.2, 0.6))
    q = back(0.46, 0.0)
    p.pillow("Cloth", cloth, q, (0.305, 0.036, 0.47), rx(RECLINE), puff=0.42, n=13, seams=(-0.4, 0.1, 0.55))
    q = back(0.80, 0.07)
    p.pillow("Cloth", CREAM, q, (0.25, 0.062, 0.125), rx(RECLINE), puff=0.75, n=8)
    for s in (-1, 1):
        a, b = back(0.80, 0.07), back(0.93, 0.0)
        p.tube("Cloth", stripe, [(0.19 * s, a.y, a.z - 0.1), (0.19 * s, b.y + 0.02, b.z), (0.19 * s, b.y - 0.06, b.z + 0.01)], 0.009, 6, 4)


def side_table():
    """A small round table with a jug of lemonade, a glass and the novel she never finishes."""
    p = Piece("table")
    p.lathe("Wood", NUT, (0, 0, 0), [(0, 0.44), (0.27, 0.44), (0.285, 0.455), (0.285, 0.472), (0.27, 0.486), (0, 0.486)], 28)
    p.lathe("Gold", BRASS, (0, 0, 0), [(0.287, 0.456), (0.294, 0.463), (0.287, 0.470)], 28)
    for k in range(3):
        a = k * math.tau / 3
        d = V((math.cos(a), 0, math.sin(a)))
        p.tube("Wood", BARK, [d * 0.10 + V((0, 0.44, 0)), d * 0.07 + V((0, 0.26, 0)), d * 0.15 + V((0, 0.1, 0)), d * 0.25 + V((0, 0.016, 0))], lambda t: 0.019 - 0.004 * t, 9, 6)
    p.lathe("Cloth", SEA, (-0.09, 0.487, -0.07), [(0, 0), (0.055, 0), (0.078, 0.035), (0.08, 0.10), (0.055, 0.155), (0.05, 0.185), (0.064, 0.215), (0.058, 0.215), (0.045, 0.185), (0.045, 0.16), (0, 0.155)], 20)
    p.tube("Cloth", SEA, [(-0.145, 0.69, -0.07), (-0.205, 0.67, -0.07), (-0.205, 0.59, -0.07), (-0.165, 0.555, -0.07)], 0.011, 8, 5)
    p.lathe("Trim", (0.99, 0.90, 0.52), (0.11, 0.487, -0.09), [(0, 0), (0.03, 0), (0.036, 0.09), (0.0, 0.092)], 16)
    p.lathe("Cloth", (0.80, 0.93, 0.93), (0.11, 0.487, -0.09), [(0.031, 0), (0.041, 0.125), (0.037, 0.125), (0.034, 0.09)], 16)
    p.lathe("Cloth", SAFFRON, (0.147, 0.61, -0.09), [(0, -0.006), (0.034, -0.006), (0.034, 0.006), (0, 0.006)], 16, rz(math.pi / 2))
    p.tube("Cloth", WINE, [(0.10, 0.50, -0.09), (0.085, 0.645, -0.10)], 0.0045, 6)
    for k, (c, h) in enumerate(((WINE, 0.494), (CREAM, 0.508), (WINE, 0.522))):
        g = 0.006 if k != 1 else 0
        p.box("Cloth", c, (0.03, h, 0.13), (0.085 + g, 0.007, 0.06 + g), ry(0.34), bevel=0.003, segments=1)
    p.box("Gold", BRASS, (0.03, 0.5295, 0.13), (0.03, 0.0012, 0.02), ry(0.34), bevel=0.001, segments=1)


def towel():
    """Rolled up and ready at the foot."""
    p = Piece("towel")
    pts = [(0.012 + 0.0115 * t) for t in np.linspace(0, 5.6, 78)]
    roll = [V((0, math.sin(a) * r, math.cos(a) * r)) for a, r in zip(np.linspace(0, 5.6 * math.tau / 1.4, 78), pts)]
    def f(u, v):
        q = roll[min(int(round(v * 77)), 77)]
        return V(((u - 0.5) * 0.46, q.y + 0.075, q.z))
    p.sheet("Cloth", lambda at: CORAL if abs(abs(at[0]) - 0.15) < 0.026 else CREAM, f, 20, 77, 0.006)


# ---------- The swallow ----------
# Facing +Z. 0.46 m from beak to the tips of the tail: twice life-size, so that she can be followed from afar.
STEEL, GLOSS, RUST, BELLY = (0.07, 0.13, 0.33), (0.13, 0.30, 0.62), (0.79, 0.29, 0.13), (1.0, 0.93, 0.80)


def plumage(at, n):
    x, y, z = at
    up = smooth(-0.35, 0.25, n[1])
    c = mix(BELLY, STEEL, up)
    c = mix(c, GLOSS, 0.55 * up * (0.5 + 0.5 * noise.noise(V((x * 30, y * 20, z * 14)))))
    throat = smooth(0.085, 0.125, z) * (1 - smooth(-0.1, 0.35, n[1]))
    c = mix(c, RUST, throat)
    c = mix(c, RUST, smooth(0.178, 0.196, z) * smooth(0.2, 0.6, n[1]) * 0.9)
    collar = math.exp(-(((z - 0.082) / 0.013) ** 2)) * (1 - smooth(0.1, 0.5, n[1]))
    return mix(c, STEEL, collar)


def swallow_body(p):
    # (z, half width, half height, centre height)
    spine = [(-0.205, 0.004, 0.004, 0.012), (-0.17, 0.019, 0.013, 0.010), (-0.11, 0.036, 0.029, 0.004), (-0.04, 0.050, 0.046, -0.002), (0.03, 0.055, 0.053, 0), (0.09, 0.047, 0.047, 0.010),
             (0.125, 0.041, 0.042, 0.020), (0.16, 0.041, 0.041, 0.024), (0.19, 0.030, 0.030, 0.020), (0.207, 0.015, 0.014, 0.014), (0.212, 0.003, 0.003, 0.013)]
    fine = spline([V(s[:3]) for s in spine], 4)
    mids = spline([V((s[3], 0, 0)) for s in spine], 4)
    bm, rings, n = bmesh.new(), [], 18
    for q, m in zip(fine, mids):
        rings.append([bm.verts.new((math.cos(t) * q.y, m.x + math.sin(t) * q.z, q.x)) for t in (math.tau * j / n for j in range(n))])
    for a, b in zip(rings, rings[1:]):
        for j in range(n):
            bm.faces.new((a[j], a[(j + 1) % n], b[(j + 1) % n], b[j]))
    bm.faces.new(rings[0]), bm.faces.new(rings[-1])
    p.add("Cloth", plumage, bm)
    for s in (-1, 1):
        p.ball("Cloth", INK, (0.033 * s, 0.032, 0.172), 0.0105, 10)
        p.ball("Trim", (1, 1, 1), (0.0405 * s, 0.0365, 0.1765), 0.0032, 6)
    p.lathe("Cloth", INK, (0, 0.012, 0.203), [(0, 0.036), (0.004, 0.022), (0.0095, 0.009), (0.013, 0)], 10, rx(math.pi / 2), squash=(1.25, 0.8))


def feather(p, root, tip, width, bend, color, droop=0.0, thick=0.0022, mat="Cloth"):
    """A long quill. `bend` bows it sideways, level."""
    root, tip = V(root), V(tip)
    d = tip - root
    side = V((0, 1, 0)).cross(d).normalized()

    def f(u, v):
        w = width * (math.sin(math.pi * min(v * 0.86 + 0.10, 1)) ** 0.62) * (1 - 0.35 * v)
        return root + d * v + side * ((u - 0.5) * w + bend * math.sin(math.pi * v) * d.length) + V((0, droop * v * v - 0.006 * abs(u - 0.5) * 2, 0))

    p.sheet(mat, color, f, 3, 9, thick)


def tail(p, spread):
    for s in (-1, 1):
        for k, (reach, out) in enumerate(((0.30, 0.95), (0.145, 0.62), (0.115, 0.36), (0.10, 0.12))):
            tone = lambda at, n, k=k: mix(STEEL, GLOSS, 0.5 * smooth(-0.1, 0.8, n[1])) if k else mix(STEEL, GLOSS, 0.35)
            x = out * spread * reach
            feather(p, (0.008 * s, 0.011 - 0.002 * k, -0.165), (x * s, 0.014, -0.165 - reach), 0.030 if k else 0.020, 0.06 * s * spread, tone)
            if k in (1, 2):
                p.ball("Cloth", BELLY, (x * 0.72 * s, 0.006, -0.165 - reach * 0.72), 0.0065, 7, (1, 0.5, 1.4))


WRIST = 0.165


def wing(side, outer):
    """Left is +X. Hinged at the shoulder; the outer half is hinged at the wrist."""
    p = Piece(f"wing_{'outer' if outer else 'inner'}_{'l' if side > 0 else 'r'}")

    def tone(at, n):
        edge = smooth(-0.3, 0.3, n[1])
        c = mix((0.55, 0.49, 0.47), mix(STEEL, GLOSS, 0.55 + 0.45 * noise.noise(V((at[0] * 40, 0, at[2] * 16)))), edge)
        return c

    s = side
    if outer:
        # A sickle. The tips of nine primaries step along its trailing edge.
        def blade(u, v):
            front = V((s * 0.345 * v, 0.006 * (1 - v) - 0.012 * v * v, 0.030 + 0.030 * math.sin(math.pi * v * 0.8) - 0.215 * v**2.3))
            step = (v * 9) % 1.0
            chord = (0.108 * (1 - v) ** 0.72 + 0.004) * (1 - 0.13 * step * (1 - v * 0.4))
            return front + V((s * 0.045 * u * (1 - v), -0.007 * u + 0.004 * math.sin(math.pi * u), -chord * u))
        quills = lambda at, n: mix(tone(at, n), STEEL, 0.55 * (((at[0] * s + at[2] * 0.35) * 30) % 1.0 > 0.8))
        p.sheet("Cloth", quills, blade, 5, 36, 0.005)
        p.tube("Cloth", tone, [(0, 0.002, 0.016), (0.06 * s, 0.003, 0.036), (0.13 * s, 0.001, 0.040), (0.22 * s, -0.004, 0.014)], lambda t: 0.012 - 0.0095 * t, 8, 5)
    else:
        for k in range(7):
            t = k / 6
            r = V((s * (0.02 + 0.15 * t), -0.001 * k, 0.0))
            feather(p, r, r + V((0.010 * s * t, -0.004, -0.098 - 0.028 * t)), 0.044, 0, tone, droop=-0.004)
        p.tube("Cloth", tone, [(0, 0, 0.030), (0.05 * s, 0.006, 0.040), (0.11 * s, 0.006, 0.034), (WRIST * s, 0, 0.014)], lambda t: 0.017 - 0.005 * t, 8, 5)
        p.sheet("Cloth", tone, lambda u, v: V((s * WRIST * v, 0.008 * math.sin(math.pi * (0.25 + 0.6 * v)) - 0.004 * u, 0.038 - 0.022 * v * v - u * 0.082)), 6, 8, 0.006)


def swallow():
    p = Piece("bird_fly")
    swallow_body(p)
    tail(p, 0.62)
    p = Piece("bird_sit")
    swallow_body(p)
    tail(p, 0.16)
    for s in (-1, 1):
        # Folded: the long primaries cross over the tail.
        def f(u, v, s=s):
            z = 0.085 - 0.30 * v
            w = math.sin(math.pi * min(0.18 + 0.82 * v, 1)) ** 0.7 * (1 - 0.30 * v)
            a = (0.15 + 0.85 * (1 - u)) * 1.25
            r = 0.060 * (1 - smooth(0.35, 1, v)) + 0.018
            return V((s * math.cos(a * 0.9) * r * (0.55 + 0.5 * w), 0.006 + math.sin(a) * r * 0.86 * (0.3 + 0.7 * w), z - 0.02 * u * (1 - v)))
        p.sheet("Cloth", lambda at, n: mix(STEEL, GLOSS, 0.35 + 0.65 * abs(math.sin(at[2] * 120 + at[1] * 60)) * 0.6), f, 7, 16, 0.005)
        p.tube("Cloth", (0.42, 0.27, 0.22), [(0.020 * s, -0.038, 0.0), (0.021 * s, -0.062, 0.006)], 0.0045, 6)
        for k in (-1, 0, 1):
            p.tube("Cloth", (0.42, 0.27, 0.22), [(0.021 * s, -0.061, 0.006), ((0.021 + 0.010 * k * s) * s, -0.066, 0.028)], 0.003, 5)
    for side in (1, -1):
        wing(side, False)
        wing(side, True)


# ---------- The painters ----------
def painter():
    """A practice dummy: a stuffed sack on a spring. Its throwing arm is a piece of its own, hinged at SHOULDER."""
    p = Piece("dummy")
    p.lathe("Wood", BARK, (0, 0, 0), [(0, 0), (0.30, 0), (0.33, 0.03), (0.33, 0.07), (0.29, 0.10), (0.12, 0.12), (0.10, 0.17), (0, 0.17)], 22)
    p.lathe("Gold", BRASS, (0, 0, 0), [(0.332, 0.036), (0.341, 0.05), (0.332, 0.064)], 22)
    coil = [(0.075 * math.cos(a), 0.15 + 0.30 * a / (math.tau * 5), 0.075 * math.sin(a)) for a in np.linspace(0, math.tau * 5, 60)]
    p.tube("Gold", (0.82, 0.84, 0.86), coil, 0.014, 7)
    p.lathe("Wood", NUT, (0, 0.45, 0), [(0, -0.01), (0.13, -0.01), (0.15, 0.02), (0.13, 0.05), (0, 0.05)], 18)

    def splash(at, n, base):
        # Old paint from a hundred practice rounds.
        for k, c in enumerate((SEA, CORAL, SAFFRON, VIOLET)):
            if noise.noise(V(at) * 5.2 + V((k * 7.3, k * 3.1, 0))) > 0.40:
                return c
        return base

    body = [(0.02, 0.48), (0.17, 0.50), (0.215, 0.62), (0.205, 0.80), (0.19, 0.95), (0.225, 1.12), (0.215, 1.24), (0.12, 1.33), (0.07, 1.36), (0.0, 1.365)]
    bm = p.lathe("Cloth", lambda at, n: splash(at, n, mix(SACK, (0.72, 0.55, 0.36), 0.5 + 0.5 * noise.noise(V(at) * 9))), (0, 0, 0), body, 26, steps=4, squash=(1, 0.74))
    for v in bm.verts:
        v.co += v.co.normalized() * 0.012 * noise.noise(v.co * 11)
    # Seam with stitches down the front, a rope belt, and an apron.
    for k in range(9):
        y = 0.62 + k * 0.075
        z = 0.158 + 0.016 * math.sin(y * 9)
        p.tube("Cloth", INK, [(-0.018, y, z), (0.018, y + 0.012, z)], 0.0035, 5)
    def apron(u, v):
        a = (u - 0.5) * 2.1
        y = 1.08 - 0.50 * v
        r = 0.212 + 0.018 * v + 0.010 * math.sin(u * 19) * v
        return V((math.sin(a) * r, y, math.cos(a) * r * 0.80 + 0.006))
    p.sheet("Cloth", lambda at, n: splash(at + V((3, 1, 0)), n, PINE), apron, 20, 12, 0.006)
    belt = [(0.226 * math.cos(a), 0.905 + 0.008 * math.sin(3 * a), 0.172 * math.sin(a)) for a in np.linspace(0, math.tau, 24, False)]
    p.tube("Cloth", STRAW, belt, 0.014, 7, 2, True)
    # Head: button eyes, a stitched grin, a straw hat.
    p.lathe("Cloth", lambda at, n: mix(SACK, CREAM, 0.35), (0, 1.33, 0), [(0.05, 0), (0.115, 0.05), (0.148, 0.14), (0.138, 0.23), (0.08, 0.30), (0, 0.315)], 22, steps=4, squash=(1, 0.94))
    for k in range(7):
        p.tube("Cloth", STRAW, [(0.05 * math.cos(k), 1.345, 0.05 * math.sin(k)), (0.10 * math.cos(k * 0.9), 1.33 - 0.01 * (k % 3), 0.10 * math.sin(k * 0.9))], 0.008, 5)
    for s in (-1, 1):
        p.lathe("Cloth", INK, (0.052 * s, 1.505, 0.128), [(0, 0.012), (0.019, 0.011), (0.022, 0.005), (0.022, 0)], 12, rx(math.pi / 2 - 0.08))
        p.ball("Cloth", CORAL, (0.085 * s, 1.447, 0.106), 0.022, 10, (1, 0.7, 0.35))
    p.tube("Cloth", INK, [(-0.052, 1.452, 0.131), (-0.024, 1.428, 0.143), (0.024, 1.428, 0.143), (0.052, 1.452, 0.131)], 0.005, 6, 5)
    for k in range(-1, 2):
        p.tube("Cloth", INK, [(0.026 * k, 1.442 - 0.004 * (k == 0), 0.1445), (0.026 * k, 1.418 + 0.008 * abs(k), 0.1435)], 0.0035, 5)
    def straw(at, n):
        return mix(STRAW, (0.80, 0.58, 0.28), 0.5 + 0.5 * math.sin(math.hypot(at[0], at[2]) * 190 + math.atan2(at[2], at[0]) * 2))
    bm = p.lathe("Cloth", straw, (0, 1.575, -0.01), [(0.0, 0.150), (0.075, 0.147), (0.108, 0.125), (0.118, 0.045), (0.128, 0.014), (0.20, 0.004), (0.262, 0.010), (0.262, 0.000), (0.20, -0.008), (0.115, 0.0)], 30, rx(-0.14), steps=2)
    for v in bm.verts:
        r = math.hypot(v.co.x, v.co.z)
        v.co.y += 0.014 * math.sin(3 * math.atan2(v.co.z, v.co.x) + 0.8) * smooth(0.14, 0.26, r)
    p.lathe("Cloth", WINE, (0, 1.575, -0.01), [(0.131, 0.014), (0.1235, 0.045), (0.120, 0.050), (0.118, 0.014)], 30, rx(-0.14))
    # The other arm holds a palette.
    p.tube("Cloth", lambda at: CORAL if (at[1] * 11 - at[2] * 9) % 1.0 < 0.45 else CREAM, [(0.195, 1.215, 0), (0.30, 1.09, 0.05), (0.31, 1.00, 0.17)], lambda t: 0.050 - 0.010 * t, 11, 6)
    p.lathe("Cloth", STRAW, (0.31, 0.985, 0.185), [(0.046, -0.02), (0.050, 0), (0.046, 0.02)], 11, rx(1.0))
    bm = p.lathe("Wood", NUT, (0.31, 0.97, 0.26), [(0, 0), (0.15, 0), (0.158, 0.008), (0.15, 0.016), (0, 0.016)], 24, rx(0.5) @ rz(-0.2), squash=(1.15, 0.85))
    for k, c in enumerate((CORAL, SAFFRON, SEA, VIOLET, BLUE)):
        a = 0.5 + k * 0.72
        q = V((0.31, 0.97, 0.26)) + (rx(0.5) @ rz(-0.2)) @ V((0.115 * math.cos(a), 0.018, 0.085 * math.sin(a)))
        p.ball("Trim", c, q, 0.024, 9, (1, 0.5, 1))

    a = Piece("dummy_arm")  # hinged at (-0.2, 1.21, 0), hanging along -Y
    sleeve = lambda at: CORAL if (at[1] * -11) % 1.0 < 0.45 else CREAM
    a.tube("Cloth", sleeve, [(0.03, 0.02, 0), (-0.03, -0.07, 0.0), (-0.045, -0.18, 0.0), (-0.05, -0.29, 0.02)], lambda t: 0.060 - 0.014 * t, 11, 6)
    a.lathe("Cloth", STRAW, (-0.05, -0.30, 0.02), [(0.044, 0.016), (0.050, 0), (0.044, -0.016)], 11)
    a.tube("Wood", NUT, [(-0.05, -0.26, 0.03), (-0.05, -0.52, 0.045)], 0.017, 9)
    a.lathe("Wood", NUT, (-0.05, -0.585, 0.05), [(0, -0.055), (0.052, -0.04), (0.076, 0.0), (0.079, 0.02), (0.07, 0.02), (0.062, 0.0), (0.0, -0.022)], 16, rx(-math.pi / 2))


def splat(name, seed):
    """Flat blot of paint with a raised rim, on the XY plane, facing +Z. White: it takes the colour of the shot."""
    p = Piece(name)
    bm, rings, n = bmesh.new(), [], 40
    def reach(a):
        r = 0.52 + 0.22 * noise.noise(V((math.cos(a) * 1.6, math.sin(a) * 1.6, seed)))
        for k in range(7):
            c = k * 0.9 + seed
            r += (0.34 + 0.16 * math.sin(seed * 3 + k * 2.1)) * max(0, math.cos(a - c)) ** 46
        return r
    for f, h in ((0.0, 0.016), (0.55, 0.018), (0.88, 0.024), (0.97, 0.016), (1.0, 0.0)):
        rings.append([bm.verts.new((math.cos(a) * reach(a) * f, math.sin(a) * reach(a) * f, h)) for a in (math.tau * j / n for j in range(n if f else 1))])
    for a, b in zip(rings, rings[1:]):
        for j in range(n):
            q = list(dict.fromkeys((a[j % len(a)], a[(j + 1) % len(a)], b[(j + 1) % n], b[j])))
            bm.faces.new(q)
    p.add("Cloth", (1, 1, 1), bm)
    for k in range(4):
        a = seed * 2 + k * 1.7
        p.ball("Cloth", (1, 1, 1), (math.cos(a) * 0.92, math.sin(a) * 0.92, 0.004), 0.05 + 0.02 * (k % 2), 9, (1, 1, 0.3))


def paint_ball():
    p = Piece("paint_ball")
    bm = p.ball("Trim", (1, 1, 1), (0, 0, 0), 0.085, 12)
    for v in bm.verts:
        v.co *= 1 + 0.16 * noise.noise(v.co * 19)


# ---------- Cover ----------
def crate():
    """1.5 x 1.05 x 0.7: waist high for her, with pots on top."""
    p = Piece("crate")
    w, h, d = 0.75, 0.49, 0.35
    for s in (-1, 1):
        for k in range(5):
            y = 0.105 + k * 0.196
            tone = mix(NUT, BARK, 0.3 * ((k * 3 + s) % 4) / 3)
            p.box("Wood", tone, (0, y, s * (d - 0.025)), (w - 0.03, 0.092, 0.018), bevel=0.01, cuts=3)
            p.box("Wood", tone, (s * (w - 0.025), y, 0), (0.018, 0.092, d - 0.03), bevel=0.01, cuts=3)
        for t in (-1, 1):
            p.box("Wood", BARK, (s * (w - 0.045), h + 0.01, t * (d - 0.02)), (0.05, h + 0.005, 0.026), bevel=0.012, cuts=4)
            p.box("Wood", BARK, (s * (w - 0.01), h + 0.01, t * (d - 0.06)), (0.026, h + 0.005, 0.05), bevel=0.012, cuts=4)
            for y in (0.16, 0.86):
                p.ball("Gold", BRASS, (s * (w - 0.045), y, t * (d + 0.008)), 0.014, 8, (1, 1, 0.6))
        q = rz(math.atan2(0.62, 1.2) * s)
        p.box("Wood", mix(NUT, BARK, 0.5), (0, h, s * d), (0.66, 0.045, 0.012), q, bevel=0.008, cuts=3)
    for k in range(5):
        p.box("Wood", mix(NUT, BARK, 0.2 * (k % 3)), (0, 1.005, -0.29 + k * 0.145), (w, 0.022, 0.068), bevel=0.01, cuts=3)


def barrel():
    p = Piece("keg")
    staves = 14
    prof = [(0.255, 0), (0.30, 0.16), (0.325, 0.36), (0.33, 0.52), (0.325, 0.68), (0.30, 0.88), (0.255, 1.04)]
    bm = p.lathe("Wood", lambda at, n: mix(NUT, BARK, 0.45 * (int((math.atan2(at[2], at[0]) / math.tau + 0.5) * staves) * 5 % 7) / 6), (0, 0, 0), prof, staves * 3, steps=3)
    for v in bm.verts:
        a = (math.atan2(v.co.z, v.co.x) / math.tau * staves) % 1.0
        k = 1 - 0.035 * math.exp(-((min(a, 1 - a) / 0.10) ** 2))
        v.co.x *= k
        v.co.z *= k
    for y, r in ((0.10, 0.290), (0.27, 0.322), (0.77, 0.322), (0.94, 0.290)):
        p.lathe("Gold", (0.62, 0.66, 0.70), (0, y, 0), [(r, -0.028), (r + 0.010, -0.024), (r + 0.011, 0.024), (r, 0.028)], 30)
    def paint(at, n):
        return CORAL if at[0] + 0.3 * at[2] > 0.02 else SAFFRON
    p.lathe("Wood", BARK, (0, 0.985, 0), [(0, 0), (0.262, 0)], 30)
    p.lathe("Trim", paint, (0, 0.99, 0), [(0, 0.014), (0.16, 0.012), (0.19, 0.0)], 30)
    for k, (a, drop, c) in enumerate(((0.4, 0.34, CORAL), (0.75, 0.20, CORAL), (2.6, 0.42, SAFFRON), (3.0, 0.22, SAFFRON), (4.5, 0.3, SEA))):
        d = V((math.cos(a), 0, math.sin(a)))
        run = [d * 0.24 + V((0, 1.035, 0)), d * 0.275 + V((0, 1.0, 0)), d * 0.318 + V((0, 0.86, 0)), d * (0.336) + V((0, 1.0 - drop, 0))]
        p.tube("Trim", c, run, lambda t: 0.020 + 0.012 * t, 8, 6)


def bale():
    """Straw tied twice: 1.3 x 0.62 x 0.66. Two of them stacked make a wall."""
    p = Piece("bale")
    bm = bmesh.new()
    bmesh.ops.create_cube(bm, size=2)
    bmesh.ops.subdivide_edges(bm, edges=bm.edges[:], cuts=11, use_grid_fill=True)
    for v in bm.verts:
        q = v.co.copy()
        r = sum(abs(t) ** 8 for t in q) ** (-1 / 8)
        q *= r
        q = V((q.x * 0.65, q.y * 0.31, q.z * 0.33))
        pinch = sum(math.exp(-(((abs(q.x) - 0.30) / 0.035) ** 2)) for _ in (0,))
        q.y *= 1 - 0.07 * pinch
        q.z *= 1 - 0.07 * pinch
        q += v.co.normalized() * 0.022 * noise.noise(V((q.x * 7, q.y * 24, q.z * 24)))
        v.co = q + V((0, 0.31, 0))
    def tone(at, n):
        return mix((0.78, 0.55, 0.24), (1.0, 0.86, 0.50), 0.5 + 0.7 * noise.noise(V((at[0] * 5, at[1] * 42, at[2] * 42))))
    p.add("Cloth", tone, bm)
    for s in (-1, 1):
        ring = [(0.30 * s, 0.31 + 0.298 * y, 0.316 * z) for y, z in ((1, -0.8), (1, 0), (1, 0.8), (0.85, 1), (0, 1), (-0.85, 1), (-1, 0.8), (-1, 0), (-1, -0.8), (-0.85, -1), (0, -1), (0.85, -1))]
        p.tube("Cloth", WINE, ring, 0.011, 6, 3, True)
    rng = np.random.default_rng(5)
    for _ in range(46):
        a = V(((rng.random() - 0.5) * 1.2, 0.05 + 0.55 * rng.random(), 0.31 * rng.choice((-1, 1))))
        d = V((rng.normal(0, 0.09), rng.normal(0, 0.05), 0.045 * np.sign(a.z)))
        p.tube("Cloth", (1.0, 0.86, 0.50), [a, a + d], 0.0042, 4)


def easel_wall():
    """A tall screen of framed canvas: 1.7 x 2.3. She leans around its ends."""
    p = Piece("screen")
    for s in (-1, 1):
        p.box("Wood", PINE, (0.80 * s, 1.15, 0), (0.05, 1.15, 0.07), bevel=0.014, cuts=7)
        p.lathe("Gold", BRASS, (0.80 * s, 2.30, 0), [(0.05, 0), (0.062, 0.03), (0.03, 0.06), (0.045, 0.10), (0, 0.14)], 12, steps=2)
        for t in (-1, 1):
            p.tube("Wood", BARK, [(0.80 * s, 0.9, 0.05 * t), (0.80 * s, 0.03, 0.42 * t)], 0.030, 8)
    for y in (0.14, 1.18, 2.18):
        p.box("Wood", PINE, (0, y, 0), (0.80, 0.055, 0.05), bevel=0.012, cuts=4)
    def art(at, n):
        # A half-finished landscape: sea, hills, a sun.
        x, y = at[0], at[1] + 0.05 * noise.noise(V((at[0] * 4, at[1] * 3, 0)))
        if (x + 0.30) ** 2 + (y - 1.82) ** 2 < 0.035:
            return SAFFRON
        if y > 1.45 + 0.16 * math.sin(x * 3.1):
            return mix(CREAM, (0.62, 0.83, 0.87), smooth(1.4, 2.2, y))
        if y > 1.0 + 0.09 * math.sin(x * 5 + 1):
            return SEA
        if y > 0.72:
            return BLUE
        return CREAM if noise.noise(V((x * 5, y * 5, 2))) < 0.35 else CORAL
    for y0, y1 in ((0.17, 1.14), (1.21, 2.14)):
        p.sheet("Cloth", art, lambda u, v, a=y0, b=y1: V(((u - 0.5) * 1.56, a + (b - a) * v, 0.012 * math.sin(u * 7) * math.sin(math.pi * v))), 40, 24, 0.03)


def pots():
    p = Piece("pots")
    for k, (x, z, c, h, tilt) in enumerate(((-0.24, 0.02, CORAL, 0.17, 0), (0.02, -0.06, SEA, 0.21, 0), (0.25, 0.05, SAFFRON, 0.15, 0))):
        p.lathe("Gold", (0.74, 0.78, 0.82), (x, 0, z), [(0, 0), (0.078, 0), (0.088, 0.012), (0.092, h), (0.098, h + 0.008), (0.090, h + 0.012), (0.084, h - 0.02)], 20)
        p.lathe("Trim", c, (x, h - 0.022, z), [(0, 0.004), (0.086, 0)], 20)
        p.tube("Trim", c, [(x + 0.088, h + 0.01, z + 0.02), (x + 0.097, h * 0.6, z + 0.024), (x + 0.094, h * 0.35, z + 0.022)], lambda t: 0.012 + 0.006 * t, 7, 4)
        p.tube("Wood", NUT, [(x - 0.02, h - 0.05, z), (x + 0.06, h + 0.17, z - 0.03)], 0.009, 7)
        p.ball("Cloth", c, (x + 0.068, h + 0.19, z - 0.033), 0.021, 8, (0.8, 1.5, 0.8))


# ---------- Baking and packing ----------
def bake(piece, samples=48):
    """One mesh object per piece, with colour times ambient occlusion per corner of the mesh."""
    bm = bmesh.new()
    mats = []
    tone = bm.loops.layers.float_color.new("tone")
    for mat, color, part, soft in piece.parts:
        if mat not in mats:
            mats.append(mat)
        part.normal_update()
        remap = {}
        for v in part.verts:
            remap[v] = bm.verts.new(v.co)
        for f in part.faces:
            g = bm.faces.new([remap[v] for v in f.verts])
            g.material_index, g.smooth = mats.index(mat), soft
            for loop, v in zip(g.loops, f.verts):
                sharp = v.normal.dot(f.normal) > 0.75
                c = color(v.co, v.normal if sharp else f.normal) if callable(color) and color.__code__.co_argcount - len(color.__defaults__ or ()) > 1 else color(v.co) if callable(color) else color
                loop[tone] = (*c, 1)
        part.free()
    me = bpy.data.meshes.new(piece.name)
    bm.to_mesh(me)
    bm.free()
    for m in mats:
        mat = bpy.data.materials.get(m) or bpy.data.materials.new(m)
        me.materials.append(mat)
    me.transform(TO_BLENDER)
    ob = bpy.data.objects.new(piece.name, me)
    bpy.context.scene.collection.objects.link(ob)
    me.set_sharp_from_angle(angle=math.radians(38))
    ao = me.color_attributes.new("ao", "FLOAT_COLOR", "CORNER")
    me.color_attributes.active_color = ao
    for o in bpy.context.scene.objects:
        o.hide_render = o is not ob
        o.select_set(o is ob)
    bpy.context.view_layer.objects.active = ob
    scene = bpy.context.scene
    scene.cycles.samples = samples
    bpy.ops.object.bake(type="AO", target="VERTEX_COLORS")
    return ob, mats


def pack(ob, mats):
    me = ob.data
    me.calc_loop_triangles()
    tone, ao = me.color_attributes["tone"].data, me.color_attributes["ao"].data
    out = []
    for k, mat in enumerate(mats):
        seen, verts, idx = {}, [], []
        for t in me.loop_triangles:
            if t.material_index != k:
                continue
            for loop in t.loops:
                p = me.vertices[me.loops[loop].vertex_index].co
                n = me.corner_normals[loop].vector
                shade = 0.42 + 0.58 * min(ao[loop].color[0] * 1.06, 1) ** 0.85
                c = [min(max(v * shade, 0), 1) for v in tone[loop].color[:3]]
                # Blender's axes back to those of the game.
                row = (round(p.x * 4096), round(p.z * 4096), round(-p.y * 4096), round(n.x * 127), round(n.z * 127), round(-n.y * 127), *(round(v * 255 / 6) * 6 if v < 1 else 255 for v in c))
                row = (*row[:6], *(min(v, 255) for v in row[6:]))
                if row not in seen:
                    seen[row] = len(verts)
                    verts.append(row)
                idx.append(seen[row])
        assert len(verts) < 65536 and verts, ob.name
        head = struct.pack("<24s8sII", ob.name.encode(), mat.encode(), len(verts), len(idx))
        body = b"".join(struct.pack("<4h4b4B", *v[:3], 0, *v[3:6], 0, *v[6:], 255) for v in verts)
        out.append(head + body + np.array(idx, "<u2").tobytes())
        print(f"{ob.name:16} {mat:6} {len(verts):6} vertices {len(idx) // 3:6} triangles")
    return out


def preview(folder):
    """Plain renders, to judge the shapes without starting the game."""
    scene = bpy.context.scene
    world = bpy.data.worlds.new("w")
    world.use_nodes = True
    world.node_tree.nodes["Background"].inputs[0].default_value = (0.75, 0.85, 1, 1)
    world.node_tree.nodes["Background"].inputs[1].default_value = 0.7
    scene.world = world
    sun = bpy.data.objects.new("sun", bpy.data.lights.new("sun", "SUN"))
    sun.data.energy, sun.rotation_euler = 3.2, (0.7, 0.2, 0.6)
    cam = bpy.data.objects.new("cam", bpy.data.cameras.new("cam"))
    for o in (sun, cam):
        scene.collection.objects.link(o)
    scene.camera, scene.cycles.samples = cam, 24
    scene.render.resolution_x = scene.render.resolution_y = 420
    scene.view_settings.view_transform = "Standard"
    for m in bpy.data.materials:
        m.use_nodes = True
        t = m.node_tree
        a = t.nodes.new("ShaderNodeVertexColor")
        a.layer_name = "tone"
        t.links.new(a.outputs[0], next(n for n in t.nodes if n.type == "BSDF_PRINCIPLED").inputs["Base Color"])
    cam.data.type = "ORTHO"
    obs = [o for o in scene.objects if o.type == "MESH"]
    for ob in obs:
        for o in obs:
            o.hide_render = o is not ob
        pts = [V(c) for c in ob.bound_box]
        mid = sum(pts, V()) / 8
        cam.data.ortho_scale = max((p - mid).length for p in pts) * 2.02
        d = V((0.75, -1, 0.62)).normalized()
        cam.location, cam.rotation_euler = mid + d * 8, d.to_track_quat("Z", "Y").to_euler()
        scene.render.filepath = str(pathlib.Path(folder) / f"{ob.name}.png")
        bpy.ops.render.render(write_still=True)


def main():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    scene = bpy.context.scene
    scene.render.engine, scene.cycles.device = "CYCLES", "CPU"
    lounger("lounger_sea", SEA, CREAM)
    lounger("lounger_blue", BLUE, CREAM)
    lounger("lounger_wine", WINE, SAFFRON)
    side_table(), towel(), swallow(), painter(), splat("splat_a", 1.3), splat("splat_b", 4.1), paint_ball()
    crate(), barrel(), bale(), easel_wall(), pots()
    only = [a for a in sys.argv[1:] if a in pieces]
    out = []
    for p in pieces.values():
        if not only or p.name in only:
            out += pack(*bake(p))
    if not only:
        OUT.parent.mkdir(exist_ok=True)
        OUT.write_bytes(b"RDH1" + struct.pack("<I", len(out)) + b"".join(out))
        print(OUT, OUT.stat().st_size, "bytes")
    if "--preview" in sys.argv:
        folder = pathlib.Path(sys.argv[sys.argv.index("--preview") + 1])
        folder.mkdir(parents=True, exist_ok=True)
        preview(folder)


main()
