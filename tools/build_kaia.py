#!/usr/bin/env python3
"""Builds Kaia (assets/kaia) out of two CC0 VRoid models.

  build_kaia.py --src DIR [--out assets/kaia]     DIR holds Vita.vrm and Sendagaya_Shino.vrm

Vita gives the face, body and boots; Sendagaya Shino only the drawn lashes and lid lines. Hair and irises come from kaia_hair.py.
VRM 0 models face -Z and have no joint rotations, so the rig is a list of joint positions and turning it to +Z is a sign flip.
The runtime side is src/character/model.rs.
"""
import argparse, io, json, pathlib, struct
from dataclasses import dataclass, field
import numpy as np
from PIL import Image, ImageFilter
import kaia_hair

FORMAT_VERSION = 4

# ---------------------------------------------------------------- source files

# Joints outside the humanoid skeleton that the rig keeps.
SOFT = {'J_Sec_L_Bust1': 'leftBust', 'J_Sec_L_Bust2': 'leftBustEnd', 'J_Sec_R_Bust1': 'rightBust', 'J_Sec_R_Bust2': 'rightBustEnd'}

class Vrm:
    COMPONENT = {5120: 'i1', 5121: 'u1', 5122: '<i2', 5123: '<u2', 5125: '<u4', 5126: '<f4'}
    WIDTH = {'SCALAR': 1, 'VEC2': 2, 'VEC3': 3, 'VEC4': 4, 'MAT4': 16}

    def __init__(self, path):
        data = pathlib.Path(path).read_bytes()
        size, = struct.unpack_from('<I', data, 12)
        self.json = json.loads(data[20:20 + size])
        self.blob = memoryview(data)[28 + size:]
        self.nodes = self.json['nodes']
        self.parent = {c: i for i, n in enumerate(self.nodes) for c in n.get('children', [])}
        self.world = [self._world(i) for i in range(len(self.nodes))]
        self.names = [n['name'] for n in self.nodes]
        for h in self.json['extensions']['VRM']['humanoid']['humanBones']: self.names[h['node']] = h['bone']
        self.names = [SOFT.get(n, n) for n in self.names]

    def _world(self, i):
        p = np.zeros(3)
        while i is not None:
            p += self.nodes[i].get('translation', (0, 0, 0))
            i = self.parent.get(i)
        return p * (-1, 1, -1)

    def accessor(self, i):
        a = self.json['accessors'][i]
        view = self.json['bufferViews'][a['bufferView']]
        n = self.WIDTH[a['type']]
        start = view.get('byteOffset', 0) + a.get('byteOffset', 0)
        return np.frombuffer(self.blob, self.COMPONENT[a['componentType']], a['count'] * n, start).reshape(-1, n).astype(np.float64)

    def image(self, name):
        for im in self.json['images']:
            if im['name'] == name:
                view = self.json['bufferViews'][im['bufferView']]
                start = view.get('byteOffset', 0)
                return Image.open(io.BytesIO(self.blob[start:start + view['byteLength']])).convert('RGBA')
        raise KeyError(name)

    def rig_joint(self, node, rig):
        """Joints the rig does not have lend their weight to the closest ancestor it has."""
        while node is not None:
            if self.names[node] in rig.index: return rig.index[self.names[node]]
            node = self.parent.get(node)
        return 0

    def mesh(self, mesh, material, rig):
        """All primitives of `mesh` whose material name contains `material`, with joints remapped to `rig`."""
        m = next(m for m in self.json['meshes'] if m['name'] == mesh)
        prims = [p for p in m['primitives'] if material in self.json['materials'][p['material']]['name']]
        a = prims[0]['attributes']
        skin = next(self.json['skins'][n['skin']] for n in self.nodes if 'mesh' in n and self.json['meshes'][n['mesh']] is m)
        lut = np.array([self.rig_joint(j, rig) for j in skin['joints']])
        flip = np.array((-1, 1, -1))
        out = Mesh(self.accessor(a['POSITION']) * flip, self.accessor(a['NORMAL']) * flip, self.accessor(a['TEXCOORD_0']),
                   lut[self.accessor(a['JOINTS_0']).astype(int)], self.accessor(a['WEIGHTS_0']),
                   np.concatenate([self.accessor(p['indices']).astype(int).reshape(-1, 3) for p in prims]))
        for name, t in zip(m['primitives'][0].get('extras', {}).get('targetNames', []), prims[0].get('targets', [])):
            out.morphs[name.split('Fcl_')[-1]] = (self.accessor(t['POSITION']) * flip, self.accessor(t['NORMAL']) * flip)
        return out.compact()

# ---------------------------------------------------------------- rig and mesh

class Rig:
    def __init__(self):
        self.names, self.parent, self.pos, self.index = [], [], [], {}
        self.chains, self.colliders = [], []

    def add(self, name, parent, pos):
        self.index[name] = len(self.names)
        self.names.append(name)
        self.parent.append(self.index[parent] if parent else -1)
        self.pos.append(np.array(pos, float))
        return name

    def at(self, name):
        return self.pos[self.index[name]]

@dataclass
class Chain:
    """Spring strand; see `Chain` in src/character/model.rs for the units."""
    joints: list
    tip: np.ndarray
    stiffness: float
    damping: float
    gravity: float
    radius: float
    air: float
    limit: float
    carry: float = 0.74
    sewn: bool = False

@dataclass
class Mesh:
    pos: np.ndarray
    nrm: np.ndarray
    uv: np.ndarray
    joints: np.ndarray
    weights: np.ndarray
    tri: np.ndarray
    morphs: dict = field(default_factory=dict)
    width: np.ndarray = None    # outline width 0..1
    outline: np.ndarray = None  # smoothed normals

    def compact(self):
        """Drops the vertices no triangle uses."""
        used, tri = np.unique(self.tri, return_inverse=True)
        pick = lambda a: None if a is None else a[used]
        return Mesh(self.pos[used], self.nrm[used], self.uv[used], self.joints[used], self.weights[used], tri.reshape(-1, 3),
                    {k: (p[used], n[used]) for k, (p, n) in self.morphs.items()}, pick(self.width), pick(self.outline))

    def keep(self, faces):
        self.tri = self.tri[faces]
        return self.compact()

    def finish(self, width):
        """Outline normals averaged over coincident vertices, so hard edges and UV seams do not split the hull."""
        self.width = np.broadcast_to(np.asarray(width, float), len(self.pos)).copy()
        a, b, c = (self.pos[self.tri[:, k]] for k in range(3))
        _, group = np.unique(np.round(self.pos, 5), axis=0, return_inverse=True)
        group = group.ravel()
        total = np.zeros((group.max() + 1, 3))
        for p, q, r, k in ((a, b, c, 0), (b, c, a, 1), (c, a, b, 2)):
            u, v = unit(q - p), unit(r - p)
            angle = np.arccos(np.clip((u * v).sum(1), -1, 1))[:, None]
            np.add.at(total, group[self.tri[:, k]], unit(np.cross(u, v)) * angle)
        smooth = total[group]
        flat = np.linalg.norm(smooth, axis=1) < 1e-6
        smooth[flat] = self.nrm[flat]
        self.outline = unit(smooth)
        return self

def lerp(a, b, t):
    return a + (b - a) * t

def unit(v):
    return v / np.maximum(np.linalg.norm(v, axis=-1, keepdims=True), 1e-9)

# ---------------------------------------------------------------- gear geometry

class Surface:
    """Casts rays against part of the body, to fit gear on it and borrow its skin weights."""

    def __init__(self, mesh, faces):
        tri = mesh.tri[faces]
        self.a, self.b, self.c = (mesh.pos[tri[:, k]] for k in range(3))
        self.joints, self.weights = mesh.joints[tri], mesh.weights[tri]

    def cast(self, origin, direction, reach=0.3):
        """Farthest hit: (distance, joints, weights)."""
        e1, e2 = self.b - self.a, self.c - self.a
        h = np.cross(direction, e2)
        det = (e1 * h).sum(1)
        inv = 1 / np.where(np.abs(det) < 1e-12, np.inf, det)
        s = origin - self.a
        u = (s * h).sum(1) * inv
        q = np.cross(s, e1)
        v = (q @ direction) * inv
        t = (e2 * q).sum(1) * inv
        ok = (u >= -1e-4) & (v >= -1e-4) & (u + v <= 1 + 1e-4) & (t > 0) & (t < reach)
        if not ok.any(): return None
        i = np.nonzero(ok)[0][np.argmax(t[ok])]
        bary = np.array((1 - u[i] - v[i], u[i], v[i])).clip(0)
        return t[i], *blend_weights(self.joints[i].ravel(), (self.weights[i] * bary[:, None]).ravel())

def blend_weights(joints, weights):
    """Strongest four influences."""
    total = np.bincount(joints, weights, minlength=4)
    top = np.argsort(-total)[:4]
    return top, total[top] / total[top].sum()

# Horizontal bands of the gear texture; each tiles along u.
STRIPS = ('strap', 'leather', 'dark', 'gold', 'white', 'navy', 'teal', 'glow')

def strip(name, u, v):
    row = STRIPS.index(name)
    return np.stack([np.asarray(u, float), (row + 0.06 + 0.88 * np.clip(v, 0, 1)) / len(STRIPS)], -1)

def make(pos, uv, joints, weights, tri, nrm=None):
    pos, tri = np.asarray(pos, float), np.asarray(tri, int)
    if nrm is None:
        n = np.cross(pos[tri[:, 1]] - pos[tri[:, 0]], pos[tri[:, 2]] - pos[tri[:, 0]])
        nrm = np.zeros_like(pos)
        for k in range(3): np.add.at(nrm, tri[:, k], n)
    weights = np.asarray(weights, float)
    return Mesh(pos, unit(nrm), np.asarray(uv, float), np.asarray(joints, int), weights / weights.sum(-1, keepdims=True), tri)

def join(*meshes):
    base, tris = 0, []
    for m in meshes:
        tris.append(m.tri + base)
        base += len(m.pos)
    cat = lambda f: np.concatenate([getattr(m, f) for m in meshes])
    return Mesh(cat('pos'), cat('nrm'), cat('uv'), cat('joints'), cat('weights'), np.concatenate(tris))

class Limb:
    """Axis through a body part, along world axis `along`; positions on it are given by that coordinate. Angle 0 is forward (up
    for the arms) and grows towards her left (forward for the arms)."""

    def __init__(self, surface, start, end, along=1, swap=None):
        """`swap` maps joints whose motion the gear should not follow to the ones it follows instead."""
        self.swap = swap or {}
        self.surface, self.start, self.end, self.along = surface, np.array(start, float), np.array(end, float), along
        self.front, self.side = (np.eye(3)[2], np.eye(3)[0]) if along == 1 else (np.eye(3)[1], np.eye(3)[2])

    def at(self, c):
        k = self.along
        return lerp(self.start, self.end, (c - self.start[k]) / (self.end[k] - self.start[k]))

    def out(self, angle):
        return self.front * np.cos(angle) + self.side * np.sin(angle)

    def cast(self, c, angle):
        t, joints, weights = self.surface.cast(self.at(c), self.out(angle))
        return t, *blend_weights(np.array([self.swap.get(int(j), int(j)) for j in joints]), weights)

    def spot(self, c, angle, height=0.0):
        """Point over the skin, its outward frame and skin weights, to attach rigid gear."""
        t, joints, weights = self.cast(c, angle)
        out = self.out(angle)
        return self.at(c) + out * (t + height), frame(out, np.eye(3)[1 if self.along == 1 else 0]), joints, weights

def wrap(limb, profile, texture, tilt=lambda a: 0.0, steps=28, arc=(0, 2 * np.pi), tile=4.0, ease=1):
    """Band around a limb. `profile` lists (position along the axis, height over the skin); every segment is flat shaded across
    and smooth around. `ease` bridges hollows, as a taut strap would."""
    closed = arc[1] - arc[0] > 2 * np.pi - 1e-6
    angles = np.linspace(*arc, steps + 1)
    rings = []
    for c, height in profile:
        hits = [limb.cast(c + tilt(a), a) for a in angles]
        seen = [k for k, h in enumerate(hits) if h]
        hits = [h or hits[min(seen, key=lambda q: abs(q - k))] for k, h in enumerate(hits)]
        reach = taut = np.array([h[0] for h in hits])
        for _ in range(ease): taut = np.maximum(reach, blur(taut, closed))
        points = [limb.at(c + tilt(a)) + limb.out(a) * (r + height) for a, r in zip(angles, taut)]
        rings.append((np.array(points), np.array([h[1] for h in hits]), np.array([h[2] for h in hits])))
    lengths = [np.hypot(*np.subtract(b, a)) for a, b in zip(profile, profile[1:])]
    along = np.concatenate([[0], np.cumsum(lengths)]) / sum(lengths)
    n, u = steps + 1, np.linspace(0, tile, steps + 1)
    quads = fan([(k, k + 1, n + k + 1, n + k) for k in range(steps)])
    parts = []
    for a, b, v0, v1 in zip(rings, rings[1:], along, along[1:]):
        pos, joints, weights = (np.concatenate(pair) for pair in zip(a, b))
        uv = np.concatenate([strip(texture, u, np.full(n, v)) for v in (v0, v1)])
        parts.append(facing_out(make(pos, uv, joints, weights, quads), limb))
    return join(*parts)

def blur(a, closed):
    if closed:
        ring = a[:-1]
        ring = (np.roll(ring, 1) + ring + np.roll(ring, -1)) / 3
        return np.append(ring, ring[0])
    padded = np.concatenate([a[:1], a, a[-1:]])
    return (padded[:-2] + padded[1:-1] + padded[2:]) / 3

def fan(quads):
    return [t for a, b, c, d in quads for t in ((a, b, c), (a, c, d))]

def facing_out(mesh, limb):
    """Flips the band when its winding points at the axis. Caps have no radial side; the hidden one is never seen."""
    axis = unit(limb.end - limb.start)
    rel = mesh.pos - limb.start
    radial = unit(rel - np.outer(rel @ axis, axis))
    return mesh if (mesh.nrm * radial).sum(1).mean() > -0.05 else flipped(mesh)

def flipped(mesh):
    mesh.tri, mesh.nrm = mesh.tri[:, ::-1], -mesh.nrm
    return mesh

def frame(forward, up=(0, 1, 0)):
    """Columns: right, up, forward."""
    f = unit(np.asarray(forward, float))
    r = unit(np.cross(up, f))
    return np.stack([r, np.cross(f, r), f], 1)

def block(size, radius, texture, at, axes, joints, weights, shape=lambda p: p):
    """Rounded box of `size` (right, up, forward). `shape` can bend or taper it before placing."""
    half = np.array(size, float) / 2
    radius = min(radius, half.min() * 0.98)
    pos, nrm, uv, tri = [], [], [], []
    for axis in range(3):
        for sign in (-1, 1):
            u, v = (axis + 1) % 3, (axis + 2) % 3
            cu, cv = ([-half[k], radius - half[k], half[k] - radius, half[k]] for k in (u, v))
            base = len(pos)
            for i in range(4):
                for j in range(4):
                    p = np.zeros(3)
                    p[axis], p[u], p[v] = sign * half[axis], cu[i], cv[j]
                    inner = np.clip(p, radius - half, half - radius)
                    n = unit(p - inner)
                    pos.append(inner + n * radius)
                    nrm.append(n)
                    uv.append(((p[0] / half[0] + 1) / 2, (1 - p[1] / half[1]) / 2))
            for i in range(3):
                for j in range(3):
                    a, b, c, d = base + i * 4 + j, base + i * 4 + 4 + j, base + i * 4 + 5 + j, base + i * 4 + 1 + j
                    tri += fan([(a, b, c, d) if sign > 0 else (a, d, c, b)])
    pos = np.array([shape(p) for p in pos])
    uv = np.array(uv)
    n = len(pos)
    j, w = np.tile(joints, (n, 1)), np.tile(weights, (n, 1))
    return make(at + pos @ axes.T, strip(texture, uv[:, 0], uv[:, 1]), j, w, tri, np.array(nrm) @ axes.T)

def tube(path, radius, texture, joints, weights, sides=5):
    """Round cord along `path`."""
    path = np.asarray(path, float)
    n = len(path)
    ahead = unit(np.gradient(path, axis=0))
    side = unit(np.cross(ahead, (0.13, 1, 0.31)))
    lift = np.cross(side, ahead)
    turn = np.linspace(0, 2 * np.pi, sides, endpoint=False)
    out = (side[:, None] * np.cos(turn)[None, :, None] + lift[:, None] * np.sin(turn)[None, :, None])
    pos = (path[:, None] + out * radius).reshape(-1, 3)
    quads = [(i * sides + k, i * sides + (k + 1) % sides, (i + 1) * sides + (k + 1) % sides, (i + 1) * sides + k)
             for i in range(n - 1) for k in range(sides)]
    uv = strip(texture, np.repeat(np.linspace(0, 6, n), sides), np.tile(np.linspace(0.2, 0.8, sides), n))
    m = make(pos, uv, np.repeat(joints, sides, 0), np.repeat(weights, sides, 0), fan(quads), out.reshape(-1, 3))
    a, b, c = (m.pos[m.tri[:, k]] for k in range(3))
    inside = (np.cross(b - a, c - a) * m.nrm[m.tri[:, 0]]).sum(1).mean() < 0
    if inside: m.tri = m.tri[:, ::-1]
    return m

def travelled(grid_points, axis):
    """Share of the average length covered at each row or column, so textures do not stretch."""
    steps = np.linalg.norm(np.diff(grid_points, axis=axis), axis=-1).mean(1 - axis)
    return np.append(0, np.cumsum(steps)) / steps.sum()

def cloth(outer, thickness, area, joints, weights):
    """Closed sheet from a grid of points (rows down, columns across). `area` is (u0, v0, u1, v1) for the outside; the lining
    uses the same area one half further down the texture."""
    rows, cols = outer.shape[:2]
    down, across = np.gradient(outer, axis=0), np.gradient(outer, axis=1)
    normal = unit(np.cross(down, across))
    inner = outer - normal * thickness
    u, v = np.meshgrid(lerp(area[0], area[2], travelled(outer, 1)), lerp(area[1], area[3], travelled(outer, 0)))
    index = np.arange(rows * cols).reshape(rows, cols)
    quads = [(index[i, j], index[i + 1, j], index[i + 1, j + 1], index[i, j + 1]) for i in range(rows - 1) for j in range(cols - 1)]
    border = np.concatenate([index[:-1, 0], index[-1, :-1], index[:0:-1, -1], index[0, :0:-1]])
    n = rows * cols
    rim = [(a, n + a, n + b, b) for a, b in zip(border, np.roll(border, -1))]
    face = np.array(fan(quads))
    tri = np.concatenate([face, face[:, ::-1] + n])
    pos = np.concatenate([outer.reshape(-1, 3), inner.reshape(-1, 3)])
    uv = np.concatenate([np.stack([u, v], -1).reshape(-1, 2), np.stack([u, v + 0.5], -1).reshape(-1, 2)])
    j, w = np.concatenate([joints, joints]), np.concatenate([weights, weights])
    sheet = make(pos, uv, j, w, tri, np.concatenate([normal.reshape(-1, 3), -normal.reshape(-1, 3)]))
    edge = make(pos, uv, j, w, fan(rim)).compact()
    return join(sheet, edge)

# ---------------------------------------------------------------- outfit

DEG = np.pi / 180

def strap_profile(low, high, height):
    return [(low, 0.0005), (low + 0.002, height), (high - 0.002, height), (high, 0.0005)]

def outfit(rig, body, collar, hair):
    """Leather, metal and cloth over the suit. Returns {material: mesh}."""
    skin_count = len(body.pos)
    body = join(body, collar)
    centre = body.pos[body.tri].mean(1)
    x, y = centre[:, 0], centre[:, 1]
    torso = Limb(Surface(body, (np.abs(x) < 0.17) & (y > 0.8) & (y < 1.36)), (0, 0.9, 0.004), (0, 1.3, 0.012),
                 swap={rig.index[side + 'UpperLeg']: rig.index['hips'] for side in ('left', 'right')})
    legs = {}
    for name, sign in (('left', 1), ('right', -1)):
        hip, knee, foot = (rig.at(name + part) for part in ('UpperLeg', 'LowerLeg', 'Foot'))
        surface = Surface(body, (x * sign > 0) & (y < 0.88))
        legs[name] = (Limb(surface, knee, hip), Limb(surface, foot, knee))
    arms = {name: Limb(Surface(body, x * sign > 0.12), rig.at(name + 'LowerArm'), rig.at(name + 'Hand'), along=0)
            for name, sign in (('left', 1), ('right', -1))}
    gear = belts(rig, torso) + sum((holster(rig, name, *legs[name]) + boot(name, legs[name][1]) for name in legs), [])
    gear += sum((glove(name, arms[name]) for name in arms), []) + grapple(arms['left'])
    jewel, light = pendant(rig, torso)
    mantle, clasp = cape(rig, body, skin_count)
    for metal, gem in (brooch(*clasp), hairpin(rig, hair)):
        jewel += metal
        light += gem
    cloths = [mantle] + [tail(rig, torso, name) for name in ('left', 'right')]
    return {'gear': join(*gear, *jewel), 'cloth': join(*cloths), 'glow': join(*light)}

def belts(rig, torso):
    tilt = lambda a: 0.016 * np.sin(a)
    out = [wrap(torso, strap_profile(0.962, 1.002, 0.009), 'strap', tilt, steps=36, tile=6, ease=8),
           wrap(torso, strap_profile(1.078, 1.146, 0.008), 'leather', steps=36, tile=6, ease=8),
           wrap(torso, strap_profile(1.072, 1.082, 0.010), 'gold', steps=36, ease=8),
           wrap(torso, strap_profile(1.142, 1.152, 0.010), 'gold', steps=36, ease=8)]
    p, axes, j, w = torso.spot(0.982, 0, 0.012)
    out += [block((0.062, 0.05, 0.010), 0.004, 'gold', p, axes, j, w), block((0.036, 0.026, 0.013), 0.003, 'dark', p, axes, j, w)]
    # None at her back left, where the cape hangs.
    for k, (angle, size) in enumerate(((66, (0.066, 0.066, 0.030)), (-128, (0.062, 0.082, 0.034)), (-48, (0.05, 0.056, 0.026)))):
        out += pouch(rig, f'pouch{k}', torso, 0.955 + tilt(angle * DEG), angle * DEG, size)
    p, axes, j, w = torso.spot(1.112, 0, 0.012)
    out.append(block((0.046, 0.066, 0.012), 0.005, 'navy', p, axes, j, w))
    for k in (-1, 0, 1):
        out.append(block((0.060, 0.007, 0.007), 0.002, 'gold', p + axes @ (0, k * 0.018, 0.006), axes, j, w))
    return out

def dangle(rig, name, parent, top, tip, spring):
    """Joint at `top` for a rigid piece that swings from it. Returns the (joints, weights) of its vertices."""
    rig.add(name, parent, top)
    rig.chains.append(Chain([name], tip, **spring))
    return np.array((rig.index[name], 0, 0, 0)), np.array((1.0, 0, 0, 0))

POUCH = dict(stiffness=160, damping=11, gravity=9, radius=0.01, air=0, limit=0.16, carry=0.8)
PENDANT = dict(stiffness=30, damping=7, gravity=9, radius=0.004, air=0.5, limit=0.42, carry=0.72)

def pouch(rig, name, torso, height, angle, size):
    w, h, d = size
    p, axes, _, _ = torso.spot(height, angle, d / 2 + 0.006)
    joints, weights = dangle(rig, name, 'hips', p + axes @ (0, h * 0.5, -d * 0.3), p - axes @ (0, h * 0.5, 0), POUCH)
    narrow = lambda q: q * (1 - 0.12 * (0.5 - q[1] / h), 1, 1 - 0.1 * (q[1] / h + 0.5))
    bag = block(size, 0.009, 'leather', p, axes, joints, weights, narrow)
    flap = block((w * 1.06, h * 0.46, d * 1.12), 0.008, 'strap', p + axes @ (0, h * 0.29, 0.001), axes, joints, weights)
    clasp = block((0.014, 0.018, 0.008), 0.002, 'gold', p + axes @ (0, h * 0.07, d * 0.56), axes, joints, weights)
    return [bag, flap, clasp]

def holster(rig, name, thigh, _shin):
    """Two straps, a holster on the outer thigh and the hanger that joins it to the belt."""
    sign = 1 if name == 'left' else -1
    side = 90 * DEG * sign
    lean = lambda a: 0.008 * np.cos(a - side)
    out = [wrap(thigh, strap_profile(y, y + 0.024, 0.006), 'strap', lean, steps=22, tile=4, ease=3) for y in (0.742, 0.672)]
    # Upright and deep enough for the barrel, which combat draws straight down from the holster joint.
    p, axes, _, _ = thigh.spot(0.72, side * 0.96, 0.029)
    joints, weights = np.array((rig.index[name + 'UpperLeg'], 0, 0, 0)), np.array((1.0, 0, 0, 0))
    taper = lambda q: q * (1 - 0.26 * smooth(0.02, -0.09, q[1]), 1, 1 - 0.18 * smooth(0.02, -0.09, q[1]))
    for size, radius, texture, at in (((0.070, 0.165, 0.056), 0.012, 'leather', (0, 0, 0)), ((0.076, 0.030, 0.062), 0.009, 'strap', (0, 0.066, 0)),
                                      ((0.056, 0.012, 0.050), 0.004, 'gold', (0, -0.078, 0)), ((0.014, 0.014, 0.010), 0.003, 'gold', (0, 0.066, 0.031)),
                                      ((0.026, 0.135, 0.006), 0.002, 'strap', (0, 0.145, -0.022))):
        shape = taper if texture == 'leather' else lambda q: q
        out.append(block(size, radius, texture, p + axes @ at, axes, joints, weights, shape))
    rig.add(name + 'Holster', name + 'UpperLeg', p + axes @ (0, 0.07, 0))
    rig.colliders.append((name + 'UpperLeg', p + axes @ (0, 0.07, 0), p + axes @ (0, -0.07, 0), 0.040))
    p, axes, j, w = thigh.spot(0.684, 12 * DEG * sign, 0.006)
    out.append(block((0.026, 0.030, 0.007), 0.002, 'gold', p, axes, j, w))
    return out

def rotation_z(a):
    return np.array(((np.cos(a), -np.sin(a), 0), (np.sin(a), np.cos(a), 0), (0, 0, 1)))

def boot(name, shin):
    """Knee-high leather shaft with a folded cuff and buckled straps, over the modelled shoe."""
    sign = 1 if name == 'left' else -1
    cuff = lambda a: 0.012 * np.cos(a)
    out = [wrap(shin, [(0.150, 0.004), (0.165, 0.011), (0.30, 0.009), (0.435, 0.010)], 'leather', steps=22, tile=3, ease=2),
           wrap(shin, [(0.398, 0.010), (0.396, 0.017), (0.452, 0.021), (0.460, 0.014), (0.450, 0.003)], 'strap', cuff, steps=22, tile=3, ease=2),
           wrap(shin, strap_profile(0.392, 0.400, 0.019), 'gold', cuff, steps=22, ease=2)]
    for start in (-1, 1):
        rungs = [shin.spot(y, start * side * 13 * DEG, 0.0125) for y, side in zip(np.linspace(0.165, 0.385, 10), (-1, 1) * 5)]
        out.append(tube([r[0] for r in rungs], 0.0024, 'white', [r[2] for r in rungs], [r[3] for r in rungs], sides=4))
    for y in (0.205, 0.300):
        out.append(wrap(shin, strap_profile(y, y + 0.022, 0.015), 'dark', steps=22, tile=3, ease=2))
        p, axes, j, w = shin.spot(y + 0.011, 62 * DEG * sign, 0.017)
        out.append(block((0.024, 0.030, 0.008), 0.003, 'gold', p, axes, j, w))
    return out

def glove(name, arm):
    sign = 1 if name == 'left' else -1
    band = lambda a, b, h: [(sign * q, r) for q, r in strap_profile(a, b, h)]
    out = [wrap(arm, [(sign * 0.532, 0.001), (sign * 0.528, 0.006), (sign * 0.468, 0.012), (sign * 0.462, 0.002)], 'leather', steps=18, tile=2, ease=2),
           wrap(arm, band(0.460, 0.468, 0.014), 'gold', steps=18, ease=2),
           wrap(arm, band(0.506, 0.520, 0.011), 'dark', steps=18, tile=2, ease=2)]
    return out

def grapple(arm):
    """Straps for the launcher that combat draws on the left forearm."""
    return [wrap(arm, strap_profile(x, x + 0.014, 0.005), 'strap', steps=18, tile=2, ease=2) for x in (0.392, 0.436)]

def crystal(at, axes, size, depth, texture, joints, weights, points=4, waist=0.62):
    """Faceted flat gem or star: `points` tips, `waist` is the width of a gem or the inner radius of a star."""
    if points == 4:
        rim = np.array(((0, size, 0), (size * waist, 0, 0), (0, -size, 0), (-size * waist, 0, 0)))
    else:
        turn = np.arange(points * 2) * np.pi / points
        long = np.where(np.arange(points * 2) % 4 == 0, 1.0, 0.68)
        radius = np.where(np.arange(points * 2) % 2 == 0, long, waist) * size
        rim = np.stack([np.sin(turn) * radius, np.cos(turn) * radius, turn * 0], 1)
    n = len(rim)
    corners = np.concatenate([rim, ((0, 0, depth), (0, 0, -depth))])
    tri = np.array([t for k in range(n) for t in ((k, n, (k + 1) % n), (k, (k + 1) % n, n + 1))])
    flat = corners[tri].reshape(-1, 3)
    joints, weights = np.tile(joints, (len(flat), 1)), np.tile(weights, (len(flat), 1))
    uv = strip(texture, np.zeros(len(flat)), np.tile((0.1, 0.9, 0.5), len(tri)))
    m = make(at + flat @ np.asarray(axes).T, uv, joints, weights, np.arange(len(flat)).reshape(-1, 3))
    return m if ((m.pos - at) * m.nrm).sum() > 0 else flipped(m)

def pendant(rig, torso):
    """Gold setting and glowing crystal under the collar, swinging from the cord."""
    # It hangs from the end of the cord and lies along the slope of the top.
    hook, below = torso.spot(1.290, 0, 0.005)[0], torso.spot(1.235, 0, 0.011)[0]
    up = unit(hook - below)
    side = np.array((1.0, 0, 0))
    p, axes = hook - up * 0.029, np.stack([side, up, np.cross(side, up)], 1)
    j, w = dangle(rig, 'pendant', 'upperChest', hook, p - up * 0.030, PENDANT)
    cord = []
    for sign in (-1, 1):
        path, js, ws = [], [], []
        for t in np.linspace(0, 1, 9):
            q, _, a, b = torso.spot(1.29 + 0.065 * t, sign * 48 * DEG * t ** 0.8, 0.003)
            path.append(q), js.append(a), ws.append(b)
        cord.append(tube(path, 0.0017, 'gold', js, ws))
    return cord + [crystal(p, axes, 0.030, 0.008, 'gold', j, w)], [crystal(p, axes, 0.021, 0.014, 'glow', j, w)]

def brooch(at, forward, joints, weights):
    """Star of Dawn that pins the cape."""
    axes = frame(forward)
    at = at + axes[:, 2] * 0.004
    return [crystal(at, axes, 0.026, 0.007, 'gold', joints, weights, points=8, waist=0.42)], [crystal(at, axes, 0.010, 0.012, 'glow', joints, weights)]

def hairpin(rig, hair):
    """Small star over her left temple."""
    head = rig.at('head')
    centre, out = head + (0, 0.115, 0.0), unit(np.array((0.82, 0.10, 0.62)))
    t, _, _ = Surface(hair, slice(None)).cast(centre, out)
    j, w = (rig.index['head'], 0, 0, 0), (1.0, 0, 0, 0)
    axes = frame(out) @ rotation_z(0.25)
    at = centre + out * (t + 0.002)
    return [crystal(at, axes, 0.024, 0.007, 'gold', j, w, points=8, waist=0.42)], [crystal(at, axes, 0.009, 0.011, 'glow', j, w)]

# ---------------------------------------------------------------- cape and coat tails

# Mesh columns between two strands of a cloth.
COLUMNS = 3

def panel(rig, name, anchor, head_rows, top, fall, area, segments, spring):
    """Cloth sheet hanging from `top` (one point per strand). `head_rows` are rows above it that move with the body, given as
    (points, joints, weights); `fall` gives the drop vector of every strand."""
    strips, across = len(top), COLUMNS * (len(top) - 1) + 1
    wide = lambda rows: curve(rows, across)
    top, fall = np.asarray(top, float), np.asarray(fall, float)
    for k in range(strips):
        joints, parent = [], anchor
        for i in range(segments):
            parent = rig.add(f'{name}{k}_{i}', parent, top[k] + fall[k] * i / segments)
            joints.append(parent)
        rig.chains.append(Chain(joints, top[k] + fall[k], **spring, sewn=k > 0))
    points, js, ws = [], [], []
    for row, joints, weights in head_rows:
        points.append(row), js.append(joints), ws.append(weights)
    for r in range(2 * segments + 1):
        t = r / (2 * segments)
        wave = 0.010 * smooth(0, 0.7, t) * np.cos(np.arange(across) * 2 * np.pi / COLUMNS)
        points.append(wide(top) + wide(fall) * t + unit(np.cross(fall.mean(0), top[-1] - top[0])) * wave[:, None])
        for c in range(across):
            owners = {}
            k, part = divmod(c, COLUMNS)
            for strip_index, share in ((k, 1 - part / COLUMNS), (k + 1, part / COLUMNS)):
                if share == 0: continue
                # At a joint both neighbours give the same position; sharing it smooths the shading.
                for i in (min(r // 2, segments - 1), max(0, (r - 1) // 2)):
                    j = rig.index[f'{name}{strip_index}_{i}']
                    owners[j] = owners.get(j, 0) + share
            j, w = blend_weights(np.array(list(owners)), np.array(list(owners.values()), float))
            js.append(j[None]), ws.append(w[None])
    pad = lambda a, value: np.concatenate([np.pad(q, ((0, 0), (0, 4 - q.shape[1])), constant_values=value) for q in a])
    return cloth(np.stack(points), 0.004, area, pad(js, 0), pad(ws, 0))

CAPE = dict(stiffness=30, damping=2.2, gravity=8, radius=0.02, air=1.1, limit=0.5)
TAIL = dict(stiffness=30, damping=2.2, gravity=8, radius=0.02, air=1.0, limit=0.42)

def cape(rig, body, skin_count):
    """Short cape pinned at the left collarbone; it covers the left shoulder and slants across the back."""
    skin = slice(0, skin_count)
    x, y, _ = np.abs(body.pos[skin]).T
    # Without the neck, whose normals would fold the inner edge.
    near = np.nonzero((y > 1.2) & (x < 0.2) & ~((y > 1.385) & (x < 0.06)))[0]
    def over(points, height, lift=False):
        """Moves each point to `height` over the skin around it; with `lift`, only those below it."""
        pos, joints, weights = [], [], []
        for p in points:
            distance = ((body.pos[near] - p) ** 2).sum(1)
            order = np.argsort(distance)
            i, wide = near[order[:4]], order[:14]
            n = unit((body.nrm[near[wide]] * np.exp(-distance[wide] / 0.02 ** 2)[:, None]).sum(0))
            push = height - (p - body.pos[i].mean(0)) @ n
            pos.append(p + n * (max(push, 0) if lift else push))
            j, w = steady(rig, body.joints[i].ravel(), body.weights[i].ravel())
            joints.append(j), weights.append(w)
        return np.stack(pos), np.stack(joints), np.stack(weights)
    lines = np.array([((0.130, 1.350, 0.054), (0.108, 1.346, 0.066), (0.085, 1.346, 0.071), (0.066, 1.358, 0.064), (0.056, 1.374, 0.040)),
                      ((0.142, 1.375, 0.022), (0.115, 1.382, 0.024), (0.096, 1.384, 0.018), (0.084, 1.386, 0.002), (0.072, 1.388, -0.026)),
                      ((0.146, 1.380, -0.015), (0.112, 1.388, -0.020), (0.084, 1.388, -0.032), (0.056, 1.380, -0.052), (0.004, 1.364, -0.070))])
    across = np.stack([curve(line, COLUMNS * 4 + 1) for line in lines])
    rows = np.stack([curve(across[:, c], 6) for c in range(across.shape[1])], 1)
    heights = np.linspace(0.010, 0.017, len(rows))
    # Normals beside the neck converge and would fold the inner edge, so the sheet is relaxed and lifted off the skin in turns.
    rows = np.stack([over(row, height)[0] for row, height in zip(rows, heights)])
    for _ in range(16):
        rows = relaxed(np.stack([over(row, height, True)[0] for row, height in zip(rows, heights)]))
    head = [over(row, height, True) for row, height in zip(rows, heights)]
    top = over(np.array(((0.142, 1.355, -0.045), (0.108, 1.36, -0.06), (0.068, 1.36, -0.07), (0.022, 1.35, -0.08), (-0.032, 1.33, -0.085))), 0.018)[0]
    fall = [(0.045, -0.32, -0.075), (0.040, -0.40, -0.075), (0.02, -0.43, -0.07), (-0.010, -0.38, -0.06), (-0.04, -0.29, -0.05)]
    mantle = panel(rig, 'cape', 'upperChest', head, top, fall, (0.0, 0.0, 0.5, 0.5), 5, CAPE)
    pos, joints, weights = head[0]
    return mantle, (pos[-3], unit(np.array((0.35, 0.35, 1.0))), joints[-3], weights[-3])

def relaxed(grid):
    """Evens out a grid of points; its border only slides along itself."""
    for axis in (0, 1):
        g = np.swapaxes(grid, 0, axis)
        g[1:-1] += 0.25 * (g[:-2] + g[2:] - 2 * g[1:-1])
    return grid

def curve(points, n):
    """Catmull-Rom spline through `points`, sampled `n` times."""
    p = np.asarray(points, float)
    p = np.concatenate([[2 * p[0] - p[1]], p, [2 * p[-1] - p[-2]]])
    t = np.linspace(0, len(p) - 3 - 1e-9, n)
    i, f = t.astype(int), (t % 1)[:, None]
    a, b, c, d = (p[i + k] for k in range(4))
    return b + 0.5 * f * (c - a + f * (2 * a - 5 * b + 4 * c - d + f * (3 * (b - c) + d - a)))

def steady(rig, joints, weights):
    """Hands the upper arm's share to the shoulder, so the mantle does not swing with the arm."""
    swap = {rig.index[side + 'UpperArm']: rig.index[side + 'Shoulder'] for side in ('left', 'right')}
    return blend_weights(np.array([swap.get(j, j) for j in joints]), weights)

def tail(rig, torso, name):
    """Coat tail from the belt to above the knee, open at the front."""
    sign = 1 if name == 'left' else -1
    angles = np.array((100, 136, 176)) * DEG * sign
    if sign < 0: angles = angles[::-1]
    top = [torso.spot(0.965, a, 0.010)[0] for a in angles]
    head = []
    for y in (1.0,):
        spots = [torso.spot(y, a, 0.007) for a in np.interp(np.linspace(0, 2, COLUMNS * 2 + 1), np.arange(3), angles)]
        head.append(tuple(np.stack([q[k] for q in spots]) for k in (0, 2, 3)))
    drop = {100: 0.35, 136: 0.46, 176: 0.41}
    fall = [np.array((np.sin(a) * 0.12, -drop[round(abs(a / DEG))], np.cos(a) * 0.13)) for a in angles]
    u = 0.5 if sign > 0 else 0.75
    return panel(rig, name + 'Tail', 'hips', head, top, fall, (u, 0.0, u + 0.25, 0.5), 4, TAIL)

# ---------------------------------------------------------------- painting

def rgb(code):
    return np.array([int(code[i:i + 2], 16) for i in (1, 3, 5)]) / 255

def smooth(lo, hi, x):
    t = np.clip((x - lo) / (hi - lo), 0, 1)
    return t * t * (3 - 2 * t)

def ramp(t, *stops):
    """Colour gradient; `stops` are (position, '#rrggbb')."""
    xs = [x for x, _ in stops]
    cs = np.array([rgb(c) for _, c in stops])
    return np.stack([np.interp(t, xs, cs[:, k]) for k in range(3)], -1)

def pixels(image):
    return np.asarray(image, float) / 255

def save(path, colour, alpha=None, size=None):
    a = np.ones(colour.shape[:2]) if alpha is None else alpha
    im = Image.fromarray(np.round(np.dstack([colour, a]).clip(0, 1) * 255).astype('u1'), 'RGBA')
    if size: im = im.resize(size, Image.LANCZOS)
    (im.convert('RGB') if alpha is None else im).save(path, optimize=True)

def grid(w, h):
    """Pixel centres in 0..1."""
    return np.meshgrid((np.arange(w) + 0.5) / w, (np.arange(h) + 0.5) / h)

def grow(mask, r):
    """Dilates by `r` pixels."""
    m = mask.astype(float)
    for axis in (0, 1):
        m = np.max([np.roll(m, k, axis) for k in range(-r, r + 1)], 0)
    return m > 0.5

def halve(a):
    return (a[::2, ::2] + a[1::2, ::2] + a[::2, 1::2] + a[1::2, 1::2]) / 4

def inpaint(colour, hole):
    """Fills `hole` with a smooth continuation of its surroundings (pull-push pyramid, then relaxation)."""
    def fill(c, w):
        if min(w.shape) <= 2: return c / np.maximum(w, 1e-6)[..., None]
        coarse = fill(halve(c), halve(w)).repeat(2, 0).repeat(2, 1)
        return c + coarse * (1 - w)[..., None]
    known = (~hole).astype(float)
    out = fill(colour * known[..., None], known)
    out[~hole] = colour[~hole]
    for _ in range(300):
        near = (np.roll(out, 1, 0) + np.roll(out, -1, 0) + np.roll(out, 1, 1) + np.roll(out, -1, 1)) / 4
        out[hole] = near[hole]
    return out

def streaks(x, seed, octaves=(5, 11, 23, 47)):
    """Smooth 1D noise in 0..1 that tiles over x in 0..1."""
    rng = np.random.default_rng(seed)
    total = sum(np.sin(2 * np.pi * (f * x + rng.random())) * rng.uniform(0.5, 1) for f in octaves)
    return 0.5 + total / (2 * len(octaves))

def fair(skin):
    """Lighter and cooler skin: the sun of the game adds the warmth."""
    return (lerp(skin, rgb('#fff1f2'), 0.42) * (1.0, 1.012, 1.10)).clip(0, 1)

MOUTH = np.array((0.0, 1.4669))     # x, y

def small_mouth(mesh):
    """Two thirds of the modelled width, thinner lips and slightly raised corners. Expressions shrink along with it."""
    x, y = (mesh.pos[:, :2] - MOUTH).T
    near = smooth(1.9, 1.05, np.hypot(x / 0.024, y / 0.0095))
    scale = np.stack([1 - 0.35 * near, 1 - 0.30 * near, np.ones(len(x))], 1)
    mesh.pos[:, :2] = MOUTH + (mesh.pos[:, :2] - MOUTH) * scale[:, :2]
    mesh.pos[:, 1] += 0.0013 * near * np.minimum(np.abs(x) / 0.018, 1.2) ** 2
    # The edge of the upper lip covers the gap, or the teeth would shine through the closed mouth.
    mesh.pos[:, 1] -= 0.0007 * (np.abs(mesh.uv[:, 1] - 0.7555) < 0.001) * near * smooth(0.0175, 0.0135, np.abs(x))
    mesh.morphs = {k: (p * scale, n) for k, (p, n) in mesh.morphs.items()}
    return mesh

def paint_face(vita):
    """Vita's skin without her circuit marks and lips; the mouth is a single line. Plus a breath of blush."""
    c = pixels(vita.image('F00_000_Face_00'))[..., :3]
    marks = (c[..., 2] > c[..., 0] - 0.05) | (c[..., 1] > c[..., 0])
    c = inpaint(c, grow(marks, 12))
    x, y = grid(1024, 1024)
    # The painted lid crease is too hard for a close-up.
    crease = (np.abs(np.abs(x - 0.5) - 0.125) < 0.085) & (np.abs(y - 0.485) < 0.032)
    c = lerp(c, inpaint(c, crease), 0.6)
    lips = (np.abs(x - 0.5) < 0.075) & (np.abs(y - 0.754) < 0.030)
    c = fair(inpaint(c, lips))
    # Between the lips, from v = 0.749 under the upper one to 0.757; it thins out towards the corners.
    half = 0.0050 * smooth(0.054, 0.018, np.abs(x - 0.5))
    line = smooth(1.35, 0.75, np.abs(y - 0.7535) / np.maximum(half, 1e-4)) * smooth(0.054, 0.045, np.abs(x - 0.5))
    c = lerp(c, rgb('#9a474f'), (0.92 * line)[..., None])
    spot = lambda cx, cy, rx, ry: np.exp(-(((np.abs(x - 0.5) - cx) / rx) ** 2 + ((y - cy) / ry) ** 2))
    c = lerp(c, rgb('#ff9d94'), 0.17 * spot(0.185, 0.645, 0.062, 0.032)[..., None])
    c = lerp(c, rgb('#ffb7a6'), 0.22 * spot(0.0, 0.672, 0.016, 0.018)[..., None])
    c = lerp(c, rgb('#ef8f92'), 0.20 * spot(0.0, 0.7655, 0.020, 0.0045)[..., None])
    return c

def face_thresholds(pos):
    """Shadow shape of the face for light from her left: how far the light may turn away from the front (0 to 1 is 0 to 180 degrees)
    before each point falls into shadow. Drawn rather than computed: a calm terminator, the nose and the lit triangle of the far cheek."""
    x, y, z = np.moveaxis(pos, -1, 0)
    turn = np.degrees(np.arctan2(x, z - 0.012 + 0.10 * np.abs(y - 1.52)))
    t = 0.5 + turn / 180
    # The far cheek catches the light longer than forehead and jaw.
    t += 0.10 * np.exp(-(((x + 0.045) / 0.03) ** 2 + ((y - 1.497) / 0.022) ** 2)) * smooth(0.0, -0.02, x)
    # The nose shades a wedge beside it that widens as the light turns.
    nose = smooth(1.532, 1.4935, y) * smooth(1.4845, 1.4895, y)
    wedge = 0.17 + 0.27 * np.clip(-x / np.maximum(0.017 * nose, 1e-5), 0, 2)
    t = np.where(x < 0.0, np.minimum(t, wedge), t)
    # Light that passes the nose leaves a triangle under the far eye.
    corners = np.array(((-0.017, 1.5065), (-0.056, 1.5075), (-0.033, 1.4760)))
    outside = np.max([((x - a[0]) * (b[1] - a[1]) - (y - a[1]) * (b[0] - a[0])) / np.hypot(*(b - a))
                      for a, b in zip(corners, np.roll(corners, -1, 0))], 0)
    return np.maximum(t, 0.55 - 26.0 * np.maximum(outside + 0.0045, 0))

def fringe_shadow(pos, hair):
    """Height of the sun (0 to 1 is 0 to 90 degrees) from which the fringe shades each point of the face, for light from the front."""
    locks = hair.pos[hair.tri]
    middle = locks.mean(1)
    locks = locks[(middle[:, 2] > 0.02) & (middle[:, 1] > 1.48) & (np.abs(middle[:, 0]) < 0.085)]
    free, steps, cell = np.zeros(pos.shape[:2]), np.radians(np.arange(0, 75, 1.5)), 0.0006
    for height in steps:
        sun, up = np.array((0, np.sin(height), np.cos(height))), np.array((0, np.cos(height), -np.sin(height)))
        flat = lambda p: np.stack([p[..., 0] / cell + 200, (p @ up) / cell - 1.35 * np.cos(height) / cell + 100], -1)
        front = np.full((700, 400), -np.inf)
        for tri, corners in zip(locks, flat(locks)):
            lo, hi = np.floor(corners.min(0)).astype(int), np.ceil(corners.max(0)).astype(int) + 1
            x, y = np.meshgrid(np.arange(max(lo[0], 0), min(hi[0], 400)), np.arange(max(lo[1], 0), min(hi[1], 700)))
            (ax, ay), (bx, by), (cx, cy) = corners
            area = (bx - ax) * (cy - ay) - (cx - ax) * (by - ay)
            if abs(area) < 1e-9 or x.size == 0: continue
            b = ((x - ax) * (cy - ay) - (cx - ax) * (y - ay)) / area
            c = ((bx - ax) * (y - ay) - (x - ax) * (by - ay)) / area
            hit = (b > -0.02) & (c > -0.02) & (b + c < 1.02)
            near = (tri[0] + b[..., None] * (tri[1] - tri[0]) + c[..., None] * (tri[2] - tri[0])) @ sun
            front[y[hit], x[hit]] = np.maximum(front[y[hit], x[hit]], near[hit])
        x, y = np.moveaxis(flat(pos), -1, 0)
        blocked = front[np.clip(y.astype(int), 0, 699), np.clip(x.astype(int), 0, 399)] > pos @ sun + 0.003
        free += 1.0 - blocked
    # Never shaded, or only by a sun that stands higher than the last step.
    return np.where(free >= len(steps) - 0.5, 1.0, free * np.degrees(steps[1]) / 90)

def paint_face_map(face, hair, size=512):
    """Red and green: `face_thresholds` for light from her left and right. Blue: `fringe_shadow`."""
    pos, seen = bake(face, size)
    left, right = face_thresholds(pos), face_thresholds(pos * (-1, 1, 1))
    c = bleed(np.dstack([left, right, fringe_shadow(pos, hair)]), seen)
    # The shadow of the fringe is baked in steps, which take more smoothing.
    channels = Image.fromarray((c.clip(0, 1) * 255).round().astype('u1')).split()
    return np.dstack([pixels(channel.filter(ImageFilter.GaussianBlur(r))) for channel, r in zip(channels, (1.2, 1.2, 2.6))])

def paint_gear():
    """Horizontal strips: v runs across each strap, stitches along its edges. Half transparent texels are metal."""
    w, h = 512, 1024
    u, v = grid(w, h)
    row = np.minimum((v * len(STRIPS)).astype(int), len(STRIPS) - 1)
    t = np.clip(((v * len(STRIPS)) % 1 - 0.06) / 0.88, 0, 1)
    grain = streaks(u, 5, (3, 7, 13)) * 0.5 + streaks(t * 0.5 + u * 0.13, 8, (9, 17)) * 0.5 - 0.5
    edge = np.minimum(t, 1 - t)
    out = np.zeros((h, w, 3))
    def put(name, colour): out[row == STRIPS.index(name)] = colour[row == STRIPS.index(name)]
    def leather(light, dark, stitch=None):
        c = lerp(rgb(dark), rgb(light), smooth(0.0, 0.22, edge)[..., None]) * (1 + grain * 0.16)[..., None]
        if stitch:
            dash = (np.abs(edge - 0.17) < 0.022) & ((u * 48) % 1 < 0.6)
            c = np.where(dash[..., None], rgb(stitch), c)
        return c
    put('strap', leather('#8a5531', '#5a3220', '#e2b878'))
    put('leather', leather('#744527', '#4c2a1c'))
    put('dark', leather('#3a2a35', '#241a28'))
    put('gold', ramp(t, (0, '#9a6424'), (0.25, '#e6b557'), (0.42, '#fff0b8'), (0.55, '#e9b956'), (1, '#a86f2a')))
    put('white', ramp(t, (0, '#dfe5f3'), (0.5, '#f8fafe'), (1, '#dfe5f3')))
    put('navy', ramp(t, (0, '#1a2150'), (0.5, '#27306b'), (1, '#1a2150')))
    put('teal', ramp(t, (0, '#2b8fa8'), (0.5, '#45bfcd'), (1, '#2b8fa8')))
    put('glow', ramp(t, (0, '#dffff8'), (0.5, '#7df5ec'), (1, '#2fd0dc')))
    return out, 1 - 0.5 * (row == STRIPS.index('gold'))

def braid(edge, width):
    """Gold braid a little inside the border of a cloth panel. `edge` is the distance to the border in metres."""
    return smooth(width * 0.75, width, edge) * smooth(width * 2.1, width * 1.85, edge)

def sunburst(x, y, r):
    """Eight-pointed star of Dawn with a ring; 1 inside."""
    def star(u, v, size): return np.sqrt(np.abs(u / size)) + np.sqrt(np.abs(v / size))
    c = np.sqrt(0.5)
    points = np.minimum(star(x, y, r), star((x + y) * c, (x - y) * c, r * 0.62))
    ring = np.abs(np.hypot(x, y) - r * 0.52) < r * 0.045
    return np.maximum(smooth(1.02, 0.97, points), ring)

def paint_cloth():
    """Upper half: outsides, lower half: linings. Columns: cape, left tail, right tail. Half transparent texels are metal."""
    u, v = grid(1024, 1024)
    outside, v = v < 0.5, (v * 2) % 1
    is_cape = u < 0.5
    x = np.where(is_cape, u * 2, (u * 4) % 1)
    folds = 1 + 0.07 * np.sin(x * np.pi * np.where(is_cape, 9, 5) + 0.6) * smooth(0.15, 0.8, v)
    white = ramp(v, (0, '#eef2fb'), (0.5, '#f7f9fe'), (0.72, '#bfecef'), (1, '#37b4c6'))
    navy = ramp(v, (0, '#222b63'), (0.45, '#26397d'), (0.75, '#2c7fae'), (1, '#43c3cf'))
    c = np.where(is_cape[..., None], white, navy) * folds[..., None]
    # Distances to the border in metres.
    across = np.minimum(x, 1 - x) * np.where(is_cape, 0.24, 0.20)
    down = np.where(is_cape, np.minimum(v, 1 - v) * 0.52, (1 - v) * 0.46)
    gold = np.maximum(braid(np.minimum(across, down), 0.008), sunburst((x - 0.40) * 0.24, (v - 0.70) * 0.52, 0.052) * is_cape)
    c = lerp(c, rgb('#e3b35a'), gold[..., None])
    lining = np.where(is_cape[..., None], ramp(v, (0, '#1f6f92'), (1, '#2fa3b8')), ramp(v, (0, '#8fb0c8'), (1, '#b9d6e4'))) * folds[..., None]
    return np.where(outside[..., None], c, lining), 1 - 0.5 * gold * outside

def paint_suit(vita):
    """Collar and chest straps: navy to turquoise with pale gold piping in place of the neon."""
    p = pixels(vita.image('F00_002_Onepiece_01'))
    _, v = grid(2048, 2048)
    glow = smooth(0.62, 0.95, p[..., 0])
    bright = p[..., :3].max(-1)
    c = lerp(ramp(bright, (0.2, '#1c2454'), (0.4, '#263a7c'), (0.72, '#2d86b4'), (0.95, '#45bfcd')), rgb('#f3dfa6'), glow[..., None])
    return c, p[..., 3]

def bake(mesh, size):
    """Model position of every texel, for painting in 3D. Returns (positions, covered)."""
    out, seen = np.zeros((size, size, 3)), np.zeros((size, size), bool)
    for tri in mesh.tri:
        p = mesh.uv[tri] * size - 0.5
        lo = np.maximum(np.floor(p.min(0)).astype(int), 0)
        hi = np.minimum(np.ceil(p.max(0)).astype(int) + 1, size)
        x, y = np.meshgrid(np.arange(lo[0], hi[0]), np.arange(lo[1], hi[1]))
        (ax, ay), (bx, by), (cx, cy) = p
        area = (bx - ax) * (cy - ay) - (cx - ax) * (by - ay)
        if abs(area) < 1e-9 or x.size == 0: continue
        b = ((x - ax) * (cy - ay) - (cx - ax) * (y - ay)) / area
        c = ((bx - ax) * (y - ay) - (x - ax) * (by - ay)) / area
        a = 1 - b - c
        hit = (a > -0.02) & (b > -0.02) & (c > -0.02)
        q = a[..., None] * mesh.pos[tri[0]] + b[..., None] * mesh.pos[tri[1]] + c[..., None] * mesh.pos[tri[2]]
        out[y[hit], x[hit]], seen[y[hit], x[hit]] = q[hit], True
    return out, seen

def bleed(colour, seen):
    """Extends colours past the UV islands so mipmaps do not pick up the background."""
    for _ in range(6):
        for axis, step in ((0, 1), (0, -1), (1, 1), (1, -1)):
            near = np.roll(seen, step, axis) & ~seen
            colour[near] = np.roll(colour, step, axis)[near]
            seen = seen | near
    return colour

SUIT = ((0.78, '#1c2454'), (1.0, '#232c66'), (1.14, '#27468a'), (1.25, '#2d86b4'), (1.36, '#45bfcd'))
SLEEVE = ((0.2, '#45bfcd'), (0.3, '#2f8fb8'), (0.42, '#263a7c'), (0.55, '#1f2658'))
STOCKING = ((0.3, '#1f2658'), (0.45, '#263a7c'), (0.55, '#2f8fb8'), (0.635, '#45bfcd'))

def paint_body(vita, body):
    """Skin from Vita, everything worn repainted from 3D positions so lines stay straight over the UV seams."""
    size = 2048
    pos, seen = bake(body, size)
    x, y, z = np.moveaxis(pos, -1, 0)
    ax = np.abs(x)
    original = pixels(vita.image('F00_002_Body_00'))[..., :3]
    dressed = original[..., 2] > original[..., 0] - 0.02
    glowing = original[..., 1] > original[..., 0] + 0.02
    small = original[::2, ::2]
    skin = np.asarray(Image.fromarray((inpaint(small, grow((dressed | glowing)[::2, ::2], 6)).clip(0, 1) * 255).astype('u1')).resize((size, size), Image.BICUBIC)) / 255
    c = fair(skin)
    # The chin always shades the neck, with a clear border that follows the jaw.
    border = 1.402 + 0.35 * np.sqrt(ax ** 2 + 0.012 ** 2)
    under = smooth(border - 0.0015, border + 0.0015, y) * smooth(-0.03, 0.0, z) * (ax < 0.08)
    c = lerp(c, c * (0.975, 0.83, 0.82), under[..., None])

    arm, leg = ax > 0.15, y < 0.80
    torso = ~arm & ~leg
    line = lambda d, half: smooth(half + 0.0012, half, np.abs(d))
    def wear(mask, colour): c[mask] = colour[mask]
    def draw(mask, d, half, colour):
        c[:] = lerp(c, rgb(colour), (line(d, half) * mask)[..., None])

    wear(torso & ((y < 1.245) | dressed), ramp(y, *SUIT))
    seam = 0.062 + 0.030 * np.cos((y - 1.02) * 14)
    panels = torso & (y < 1.2)
    c[:] = lerp(c, c * 0.80, (smooth(seam - 0.002, seam + 0.002, ax) * panels)[..., None])
    draw(panels, ax - seam, 0.0016, '#5fd0d8')
    draw(~arm & (y < 0.9) & (y > 0.75), y - 0.812, 0.004, '#e3b35a')

    wear(arm & (ax > 0.205) & (ax < 0.52), ramp(ax, *SLEEVE))
    draw(arm, ax - 0.211, 0.006, '#f4f7fd')
    draw(arm, ax - 0.2185, 0.0018, '#e3b35a')
    draw(arm & (ax > 0.22) & (ax < 0.47), y - 1.339 - 0.010 * np.sin((ax - 0.22) * 18), 0.0013, '#7fe3e6')

    wear(leg & (y < 0.635), ramp(y, *STOCKING))
    draw(leg, y - 0.628, 0.007, '#f4f7fd')
    draw(leg, y - 0.6185, 0.0018, '#e3b35a')

    thumb = (z > 0.045) & (ax < 0.625)
    covered = np.where(thumb, (ax - 0.545) + (z - 0.035) * 1.3 < 0.078, ax < 0.6315)
    grain = 1 + 0.05 * np.sin(ax * 900) * np.sin(z * 700)
    wear(arm & (ax > 0.50) & covered, rgb('#7a4a2b') * grain[..., None])
    rim = np.where(thumb, (ax - 0.545) + (z - 0.035) * 1.3 - 0.078, ax - 0.6315)
    draw(arm & (ax > 0.56), rim + 0.002, 0.002, '#4c2a1c')
    return bleed(c, seen)

def paint_boots(boots):
    """Leather upper, gold welt and a dark rubber sole."""
    pos, seen = bake(boots, 512)
    x, y, z = np.moveaxis(pos, -1, 0)
    c = ramp(y, (0.045, '#54301f'), (0.09, '#7a4a2b'), (0.17, '#6a3f25'))
    c = lerp(c, rgb('#4c2a1c'), (smooth(0.055, 0.075, z) * smooth(0.105, 0.095, y) * 0.8)[..., None])
    c = lerp(c, rgb('#2a2130'), smooth(0.047, 0.045, y)[..., None])
    c = lerp(c, rgb('#e3b35a'), (smooth(0.0045, 0.0032, np.abs(y - 0.049)))[..., None])
    return bleed(c, seen)

def paint_all(vita, shino, parts, out):
    parts = dict(parts)
    save(out / 'skin.png', paint_body(vita, parts['skin']))
    save(out / 'boots.png', paint_boots(parts['boots']))
    save(out / 'suit.png', *paint_suit(vita), size=(1024, 1024))
    save(out / 'gear.png', *paint_gear())
    save(out / 'cloth.png', *paint_cloth())
    save(out / 'face.png', paint_face(vita))
    save(out / 'face_map.png', paint_face_map(parts['face'], parts['hair']))
    save(out / 'eye_white.png', pixels(vita.image('F00_000_EyeWhite_00'))[..., :3] * (0.95, 0.98, 1.07), size=(512, 256))
    save(out / 'mouth.png', pixels(vita.image('F00_000_FaceMouth_00'))[..., :3], size=(256, 256))
    art = [pixels(source.image(name)) for source, name in ((vita, 'F00_000_FaceBrow_00'), (shino, 'F00_000_FaceEyelash_00'), (shino, 'F00_000_FaceEyeline_00'))]
    for name, (colour, alpha) in kaia_hair.paint(*art).items(): save(out / f'{name}.png', colour, alpha)

# ---------------------------------------------------------------- output

MORPHS = {'blink': 'EYE_Close', 'blink_l': 'EYE_Close_L', 'blink_r': 'EYE_Close_R', 'joy': 'ALL_Joy', 'angry': 'ALL_Angry',
          'sorrow': 'ALL_Sorrow', 'surprised': 'ALL_Surprised', 'fun': 'ALL_Fun', 'mouth_a': 'MTH_A', 'mouth_o': 'MTH_O'}

def text(s):
    b = s.encode()
    return struct.pack('<B', len(b)) + b

def snorm(a):
    return np.round(np.clip(a, -1, 1) * 32767).astype('<i2')

def write_model(path, rig, parts):
    base, tris, table = 0, [], []
    for name, m in parts:
        table.append((name, sum(len(t) for t in tris) * 3, len(m.tri) * 3))
        tris.append(m.tri + base)
        base += len(m.pos)
    cat = lambda f: np.concatenate([f(m) for _, m in parts])
    weights = cat(lambda m: m.weights)
    weights /= weights.sum(1, keepdims=True)
    rows = np.zeros(base, np.dtype([('pos', '<f4', 3), ('nrm', '<i2', 3), ('uv', '<f4', 2), ('joints', 'u1', 4), ('weights', '<u2', 4),
                                    ('outline', '<i2', 3), ('width', '<u2')]))
    rows['pos'], rows['nrm'], rows['uv'] = cat(lambda m: m.pos), snorm(unit(cat(lambda m: m.nrm))), cat(lambda m: m.uv)
    rows['joints'], rows['weights'] = cat(lambda m: m.joints), np.round(weights * 65535)
    rows['outline'], rows['width'] = snorm(cat(lambda m: m.outline)), np.round(cat(lambda m: m.width).clip(0, 1) * 65535)

    out = [b'KAIA', struct.pack('<8I', FORMAT_VERSION, len(rig.names), base, sum(len(t) for t in tris) * 3, len(parts), len(MORPHS),
                                len(rig.chains), len(rig.colliders))]
    for n, p, x in zip(rig.names, rig.parent, rig.pos):
        out += [text(n), struct.pack('<h3f', p, *x)]
    out += [rows.tobytes(), np.concatenate(tris).astype('<u4').tobytes()]
    for name, start, count in table:
        out += [text(name), struct.pack('<2I', start, count)]
    for name, source in MORPHS.items():
        out += [text(name), sparse_morph(parts, source)]
    for c in rig.chains:
        ids = [rig.index[j] for j in c.joints]
        out.append(struct.pack(f'<B{len(ids)}B3f7fB', len(ids), *ids, *c.tip, c.stiffness, c.damping, c.gravity, c.radius, c.air, c.limit, c.carry, c.sewn))
    for joint, a, b, radius in rig.colliders:
        out.append(struct.pack('<B7f', rig.index[joint], *a, *b, radius))
    path.write_bytes(b''.join(out))
    print(f'{path}: {base} vertices, {sum(len(t) for t in tris)} triangles, {len(rig.names)} joints')

def sparse_morph(parts, source):
    row = np.dtype([('i', '<u4'), ('pos', '<f4', 3), ('nrm', '<f4', 3)])
    rows, base = [], 0
    for _, m in parts:
        if source in m.morphs:
            p, n = m.morphs[source]
            hit = np.nonzero((np.abs(p) > 1e-6).any(1))[0]
            r = np.zeros(len(hit), row)
            r['i'], r['pos'], r['nrm'] = hit + base, p[hit], n[hit]
            rows.append(r)
        base += len(m.pos)
    rows = np.concatenate(rows)
    return struct.pack('<I', len(rows)) + rows.tobytes()

# ---------------------------------------------------------------- assembly

# Firm and well damped: a few degrees at most, at rest again in a third of a second. Air and breathing do not move them.
BUST = dict(stiffness=480, damping=24, gravity=0.8, radius=0.01, air=0, limit=0.075, carry=0.93)

def body_rig(vita):
    """Humanoid joints, eyes and bust, parents first."""
    rig = Rig()
    wanted = {h['bone'] for h in vita.json['extensions']['VRM']['humanoid']['humanBones']}
    def walk(i, parent):
        name = vita.names[i]
        if name in wanted: parent = rig.add(name, parent, vita.world[i])
        for c in vita.nodes[i].get('children', []): walk(c, parent)
    walk(vita.names.index('hips'), None)
    for name in ('leftBust', 'rightBust'):
        rig.add(name, 'upperChest', vita.world[vita.names.index(name)])
        rig.chains.append(Chain([name], vita.world[vita.names.index(name + 'End')], **BUST))
    return rig

def hair_parts(rig, body, face):
    """Adds the hair's joints and springs to the rig. Returns [(material, mesh)]."""
    skin = join(body, face)
    hair = kaia_hair.build(rig.at('head'), skin.pos, skin.tri)
    for j in hair.joints: rig.add(j.name, j.parent, j.pos)
    for c in hair.chains: rig.chains.append(Chain(c.joints, c.tip, **c.uniform()))
    return [(p.material, Mesh(p.pos, p.nrm, p.uv, p.joint_ids(rig.index), p.weights, p.tri, width=p.width, outline=p.outline)) for p in hair.parts]

def add_colliders(rig):
    at = rig.at
    def capsule(joint, a, b, radius): rig.colliders.append((joint, np.array(a), np.array(b), radius))
    head, chest, hips = at('head'), at('upperChest'), at('hips')
    capsule('head', head + (0, 0.085, 0.02), head + (0, 0.13, -0.005), 0.092)
    capsule('neck', at('neck'), at('neck') + (0, 0.07, 0), 0.05)
    capsule('upperChest', chest + (-0.075, 0.055, -0.005), chest + (0.075, 0.055, -0.005), 0.062)
    capsule('chest', at('chest') + (-0.045, 0.06, 0.015), at('chest') + (0.045, 0.06, 0.015), 0.095)
    capsule('spine', at('spine') + (-0.045, 0.02, 0.01), at('spine') + (0.045, 0.02, 0.01), 0.09)
    capsule('hips', hips + (-0.06, -0.03, -0.01), hips + (0.06, -0.03, -0.01), 0.115)
    for side in ('left', 'right'):
        hip, knee = at(side + 'UpperLeg'), at(side + 'LowerLeg')
        capsule(side + 'UpperLeg', hip, hip + (knee - hip) * 0.85, 0.082)
        shoulder, elbow = at(side + 'UpperArm'), at(side + 'LowerArm')
        capsule(side + 'UpperArm', shoulder, elbow, 0.045)
        capsule(side + 'LowerArm', elbow, at(side + 'Hand'), 0.036)

def collar(tops):
    """Only the high collar and the crossed straps over the chest; tails, arm rings and ribbons go."""
    centre = tops.pos[tops.tri].mean(1)
    return tops.keep((centre[:, 1] > 1.135) & (np.abs(centre[:, 0]) < 0.19))

def build(src, out):
    vita, shino = Vrm(src / 'Vita.vrm'), Vrm(src / 'Sendagaya_Shino.vrm')
    rig = body_rig(vita)
    add_colliders(rig)
    face = lambda part: vita.mesh('Face.baked', part, rig)
    body = vita.mesh('Body.baked', '_Body_', rig)
    neck = collar(vita.mesh('Body.baked', '_Tops_', rig))
    hair = hair_parts(rig, body, face('_Face_'))
    worn = outfit(rig, body, neck, dict(hair)['hair'])
    parts = [
        ('skin', body.finish(0.6)),
        ('face', small_mouth(face('_Face_')).finish(0.3)),
        ('mouth', small_mouth(face('_FaceMouth_')).finish(0)),
        ('eye_white', face('_EyeWhite_').finish(0)),
        ('iris', face('_EyeIris_').finish(0)),
        *hair,
        ('suit', neck.finish(0.8)),
        ('boots', vita.mesh('Body.baked', '_Shoes_', rig).finish(1.0)),
        ('gear', worn['gear'].finish(0.8)),
        ('cloth', worn['cloth'].finish(0.9)),
        ('glow', worn['glow'].finish(0.5)),
        ('eye_light', face('_EyeHighlight_').finish(0)),
        ('eyeline', face('_FaceEyeline_').finish(0)),
        ('lash', face('_FaceEyelash_').finish(0)),
        ('brow', face('_FaceBrow_').finish(0)),
    ]
    out.mkdir(parents=True, exist_ok=True)
    write_model(out / 'kaia.bin', rig, parts)
    paint_all(vita, shino, parts, out)

if __name__ == '__main__':
    args = argparse.ArgumentParser(description=__doc__)
    args.add_argument('--src', type=pathlib.Path, required=True)
    args.add_argument('--out', type=pathlib.Path, default=pathlib.Path(__file__).parent.parent / 'assets/kaia')
    args = args.parse_args()
    build(args.src, args.out)
