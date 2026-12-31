"""Bake the three local Z-axis wheel assemblies with Blender 5.2.

From the repository root, run
    blender --background --factory-startup --python-exit-code 1 --python tools/build_wheels.py

Each triangle uses three 10-byte corners, in the order consumed by
src/world/level/gears.rs. No scene file or external art is required.
"""
import bmesh
import struct
from math import pi, tau, sin, cos
from mathutils import Matrix
from pathlib import Path

OUT = Path(__file__).resolve().parents[1] / "assets" / "kit"
OAK, IRON, COPPER, PATINA = range(4)


def part(mat, geometry, radius=0.0):
    b = bmesh.new()
    geometry(b)
    if radius:
        bmesh.ops.bevel(b, geom=list(b.edges), offset=radius, segments=2, affect='EDGES')
    bmesh.ops.recalc_face_normals(b, faces=list(b.faces))
    bmesh.ops.triangulate(b, faces=list(b.faces))
    b.normal_update()
    for f in b.faces:
        for v in f.verts:
            data.extend(struct.pack("<3h3bB", *(round(c * 20000) for c in v.co),
                                    *(round(n * 127) for n in f.normal), mat))
    b.free()


def block(mat, x, z, dims, theta, bevel):
    def box(b):
        r = Matrix.Rotation(theta, 4, 'Z')
        m = r @ Matrix.Translation((x, 0, z)) @ Matrix.Diagonal((*dims, 1))
        bmesh.ops.create_cube(b, size=1, matrix=m)
    part(mat, box, bevel)


def ring(mat, profile, count=40, x=0, y=0):
    def lathe(b):
        rows = []
        for r, z in profile:
            rows.append([b.verts.new((x+r*cos(tau*i/count), y+r*sin(tau*i/count), z))
                         for i in range(count)])
        for p, q in zip(rows, rows[1:]+rows[:1]):
            for i in range(count):
                b.faces.new((p[i-1], p[i], q[i], q[i-1]))
    part(mat, lathe)


for kind in ("valve", "mill", "fan"):
    data = bytearray()
    small = kind == "valve"
    n = 6 if small else 10
    w = 0.093 if small else 0.132
    ring(PATINA if small else OAK,
         [(.82,-w+.026),(.85,-w),(.96,-w),(1,-w+.035),(1,w-.035),(.96,w),(.85,w),(.82,w-.026)])
    ring(IRON, [(.99,-.04),(1.012,-.032),(1.012,.032),(.99,.04)])
    ring(IRON, [(.048,-.30),(.135,-.30),(.153,-.27),(.153,.27),(.135,.30),(.048,.30)], 20)
    for s in [-1, 1]:
        ring(COPPER, [(.11,s*.107),(.263,s*.107),(.263,s*.14),(.22,s*.178),(.11,s*.178)], 24)
        ring(IRON, [(.868,s*w),(.88,s*(w+.014)),(.93,s*(w+.014)),(.94,s*w)])
    for i in range(n):
        a = i*tau/n
        block(PATINA if small else OAK,.49,0,(.74,.083 if small else .096,.146),a,.016)
        block(COPPER,.802,0,(.10,.138,.176),a,.009)
        if kind == "mill":
            block(OAK,.99,0,(.165,.081,.52),a,.012)
        if kind == "fan":
            block(PATINA,.56,0,(.47,.23,.102),a,.022)
        for s in [-1, 1]:
            ring(COPPER,[(.006,s*w),(.036,s*(w+.013)),(.026,s*(w+.042)),(.006,s*(w+.042))],
                 6,.90*cos(a),.90*sin(a))
    path = OUT / (kind + ".wheel")
    path.write_bytes(data)
    print(kind, len(data)//30, "triangles")
