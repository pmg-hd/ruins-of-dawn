#!/usr/bin/env python3
"""Build Kaia from the dressed Meshy sculpt and the two CC0 VRoid sources.

  python tools/build_kaia.py --src DIR [--out assets/kaia]

See art/kaia/README.md for the three source files. The face, fingers and skeleton
come from Vita, the drawn lashes and lids from Sendagaya Shino. The GLB gives
the dressed body. VRM 0 models face -Z with no joint rotations, so turning them
to face +Z takes a sign flip. The runtime reader is src/character/model.rs.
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
        hit = self.surface.cast(self.at(c), self.out(angle))
        if hit is None: return None
        t, joints, weights = hit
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
    pos = (path[:, None] + out * np.asarray(radius).reshape(-1, 1, 1)).reshape(-1, 3)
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

def rotation_z(a):
    return np.array(((np.cos(a), -np.sin(a), 0), (np.sin(a), np.cos(a), 0), (0, 0, 1)))

def skin_parts(body):
    """Keep the animated fingers and the back of the head. Both cuts are under leather."""
    p = body.pos[body.tri]
    x, y = np.abs(p[:, :, 0]), p[:, :, 1]
    head = (y.max(1) >= 1.404) & (x.max(1) < .116)
    hands = x.max(1) > .519
    m = body.keep(head | hands)
    neck = (np.abs(m.pos[:, 0]) < .12) & (m.pos[:, 1] < 1.411)
    m.pos[neck, 0] *= .89
    m.pos[neck, 2] = (m.pos[neck, 2] + .011) * .88 - .011
    return m.finish(.56)

def paint_skin(skin):
    pos, seen = bake(skin, 1024)
    x, y, z = np.moveaxis(pos, -1, 0)
    ax = np.abs(x)
    colour = np.broadcast_to(rgb('#ffdac7'), pos.shape).copy()
    under = smooth(1.400, 1.422, y) * smooth(-.03, .015, z) * smooth(1.50, 1.446, y)
    colour *= 1 - under[..., None] * (.02, .09, .105)
    thumb = (z > .045) & (ax < .625)
    end = np.where(thumb, ax - .545 + (z - .035) * 1.3 - .078, ax - .6315)
    # Back of each fingerless glove. Stitches lie just inside the seam.
    glove = (ax > .48) & (end < 0)
    tone = ramp(y, (1.31, '#302728'), (1.335, '#403536'), (1.36, '#514341'))
    grain = .04 * np.sin(ax * 900) * np.sin(z * 700)
    tone *= (1 + grain - .30 * smooth(-.005, -.001, end))[..., None]
    colour[glove] = tone[glove]
    return bleed(colour, seen), bleed(np.where(glove, 1 / 3, 1.)[..., None], seen)[..., 0]

def details(rig, dressed):
    """Close the cuffs over the gloves and add a raised silver compass at the throat."""
    pieces = []
    for side, sign in (('left', 1), ('right', -1)):
        joint = rig.index[side + 'LowerArm']
        ring = np.linspace(0, 2 * np.pi, 17)
        along = np.array([.507, .512, .531, .538, .541, .543])
        radius = np.array([.025, .032, .032, .029, .019, .011])
        r, a = radius[:, None], ring[None]
        x = np.broadcast_to(along[:, None], (len(along), len(ring)))
        p = np.stack([x * sign, 1.339 + r * .88 * np.cos(a), .014 + r * 1.18 * np.sin(a)], -1)
        uv = strip('dark', np.broadcast_to(a / np.pi, x.shape), (x - .507) / .036)
        i, k = np.meshgrid(np.arange(len(along) - 1), np.arange(len(ring) - 1))
        v = (i * len(ring) + k).ravel()
        tri = fan(zip(v, v + 1, v + 1 + len(ring), v + len(ring)))
        count = x.size
        m = make(p.reshape(-1, 3), uv.reshape(-1, 2), np.tile([joint, 0, 0, 0], (count, 1)),
                 np.tile([1., 0, 0, 0], (count, 1)), tri)
        if sign < 0: m = flipped(m)
        pieces.append(m)

    centre = dressed.pos[dressed.tri].mean(1)
    arm = Limb(Surface(dressed, (centre[:, 0] < -.17) & (centre[:, 1] > 1.25)),
               (-.1, 1.344, -.004), (-.3, 1.344, -.004), along=0)
    pieces.append(wrap(arm, strap_profile(-.247, -.211, .004), 'dark', steps=22, tile=1))
    at, axes, j, w = arm.spot(-.229, 16 * DEG, .005)
    rim = [(-9, 15), (9, 15), (11, 13), (11, -13), (9, -15), (-9, -15), (-11, -13), (-11, 13), (-9, 15)]
    for edge in (rim, [(0, 0), (0, 17)]):
        p = [at + axes @ np.array([x, y, 0.]) * .001 for x, y in edge]
        pieces.append(tube(p, .0018, 'white', np.tile(j, (len(p), 1)), np.tile(w, (len(p), 1)), sides=4))

    # The barrels and their tapered cases turn around the same attachment
    # points. The second pistol stows across the back, leaving her left leg clear.
    def taper(p):
        return p * (1 + p[1] * 2.4, 1, 1 + p[1] * 2.2)
    def holster(name, axes, width, depth):
        at = rig.at(name)
        j, w = [rig.index[name], 0, 0, 0], [1., 0, 0, 0]
        def piece(size, radius, strip, down, out=0., shape=lambda p: p):
            mid = at - axes[:, 1] * down - axes[:, 2] * out
            pieces.append(block(size, radius, strip, mid, axes, j, w, shape))
        piece((width, .192, depth), .009, 'leather', .096, shape=taper)
        piece((width + .012, .022, depth + .01), .004, 'dark', .013)
        piece((.018, .052, .007), .003, 'dark', .034, depth * .6)
        piece((.010, .010, .006), .003, 'white', .048, depth * .6 + .004)
    holster('leftHolster', rotation_z(-76 * DEG), .058, .050)
    # Two leather keepers reach all the way from the belt to the back
    # of the case. The far one hangs lower to support the barrel.
    for distance in (.044, .132):
        case = rig.at('leftHolster') - rotation_z(-76 * DEG)[:, 1] * distance
        belt = np.array([case[0], 1.028, -.052])
        up = belt - case
        axes = frame(np.cross((1, 0, 0), up), up)
        pieces.append(block((.023, np.linalg.norm(up), .016), .004, 'dark', (belt + case) / 2, axes,
                            [rig.index['leftHolster'], 0, 0, 0], [1., 0, 0, 0]))
    a = 6 * DEG
    holster('rightHolster', np.array([[0, 0, 1], [np.sin(a), np.cos(a), 0], [-np.cos(a), np.sin(a), 0]]), .067, .046)

    # Cut the choker as an oval. Direct surface projection would catch the
    # raised straps and flare out at the shoulder.
    a = np.linspace(0, 2 * np.pi, 25)
    h = np.array([1.393, 1.395, 1.412, 1.415, 1.414])[:, None]
    radius = np.array([.042, .048, .041, .039, .032])[:, None]
    y = h + np.zeros_like(a)
    p = np.stack([radius * np.sin(a), y, radius * .93 * np.cos(a) - .010], -1)
    uv = strip('dark', np.broadcast_to(a / np.pi, y.shape), (y - 1.393) / .022)
    v = np.arange(y.size).reshape(y.shape)[:-1, :-1].ravel()
    tri = fan(zip(v, v + 1, v + 1 + len(a), v + len(a)))
    pieces.append(make(p.reshape(-1, 3), uv.reshape(-1, 2), np.tile([rig.index['neck'], 0, 0, 0], (y.size, 1)),
                       np.tile([1., 0, 0, 0], (y.size, 1)), tri))
    def cord(offset, radius):
        p = np.array(offset) + (0., 1.366, .052)
        t = smooth(1.332, 1.400, p[:, 1])
        j = np.tile([rig.index['neck'], rig.index['upperChest'], 0, 0], (len(p), 1))
        w = np.stack([t, 1 - t, t * 0, t * 0], 1)
        pieces.append(tube(p, radius, 'white', j, w))
    cord([(0, .040, -.028), (0, .031, -.015), (0, .010, -.006)], [.0024, .0019, .0013])
    a = np.linspace(0, 2 * np.pi, 17)
    cord(np.stack([.0035 * np.cos(a), .027 + .004 * np.sin(a), -.011 - .002 * np.sin(a)], 1), .0012)
    cord(np.stack([.012 * np.cos(a), .010 * np.sin(a), -.007 * np.sin(a)], 1), .0017)
    for dx, dy in ((.019, 0), (0, .019)):
        cord([(dx * t, dy * t, -.68 * dy * t + .002) for t in (-1, -.27, 0, .27, 1)],
             [.0002, .0021, .0040, .0021, .0002])
    return join(*pieces).finish(.7)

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
    """Peach midtones under the game's warm sun."""
    return (lerp(skin, rgb('#ffe1cb'), .46) * (1.014, .999, .998)).clip(0, 1)

MOUTH = np.array((0.0, 1.4669))     # x, y

def small_mouth(mesh):
    """Two thirds of the modelled width, thinner lips and slightly raised corners. Expressions shrink along with it."""
    x, y = (mesh.pos[:, :2] - MOUTH).T
    near = smooth(1.9, 1.05, np.hypot(x / 0.024, y / 0.0095))
    scale = np.stack([1 - 0.29 * near, 1 - 0.24 * near, np.ones(len(x))], 1)
    mesh.pos[:, :2] = MOUTH + (mesh.pos[:, :2] - MOUTH) * scale[:, :2]
    mesh.pos[:, 1] += 0.0013 * near * np.minimum(np.abs(x) / 0.018, 1.2) ** 2
    # Round off the point at the bottom of the chin, keeping the jaw seam.
    chin = smooth(1.456, 1.433, mesh.pos[:, 1]) * smooth(.045, .074, mesh.pos[:, 2])
    mesh.pos[:, 1] += .0038 * chin * np.exp(-(mesh.pos[:, 0] / .015) ** 2)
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
    c = lerp(c, rgb('#843c40'), (0.97 * line)[..., None])
    spot = lambda cx, cy, rx, ry: np.exp(-(((np.abs(x - 0.5) - cx) / rx) ** 2 + ((y - cy) / ry) ** 2))
    c = lerp(c, rgb('#ff837a'), 0.26 * spot(0.174, 0.642, 0.064, 0.035)[..., None])
    c = lerp(c, rgb('#ffac93'), 0.32 * spot(0.0, 0.672, 0.020, 0.020)[..., None])
    # A short tapered nose line and a point of light on the bridge.
    dash = np.hypot((x - .501 + (y - .673) * .56) / .0042, (y - .673) / .008)
    c = lerp(c, rgb('#a05844'), (.78 * smooth(1.18, .3, dash))[..., None])
    c = lerp(c, rgb('#fff9e5'), .83 * spot(0.0, .660, .0075, .0045)[..., None])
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

def paint_gear(marine=False):
    """Horizontal strips with stitching at the edge. Match the outfit material codes."""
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
    # Rolled edges, double seams and a curved flap across the sleeve.
    case = leather('#37435a', '#121828') if marine else leather('#784f36', '#44281d')
    border = np.minimum(u, 1 - u)
    flap = t - .305 + (u - .5) ** 2 * .27
    case *= (.67 + .33 * smooth(.025, .17, border))[..., None]
    case += (smooth(.054, 0., np.abs(flap + .037)) * .066 - smooth(.024, .003, np.abs(flap)) * .14)[..., None]
    seam = (np.abs(border - .169) < .016) & ((t * 18) % 1 < .56)
    seam |= (np.abs(flap + .04) < .011) & ((u * 9) % 1 < .56)
    if marine:
        # Ribbed polymer case with a reflective welt just below the flap.
        case *= (1 + .06 * np.cos(2 * np.pi * u * 32) * smooth(.03, .12, flap))[..., None]
        case = lerp(case, rgb('#4796bd'), smooth(.025, .014, np.abs(flap - .052))[..., None])
    put('leather', np.where(seam[..., None], rgb('#9bbad1' if marine else '#b28960'), case))
    put('dark', leather('#1c2433', '#101423', '#60728b') if marine else leather('#382c2b', '#211b1c', '#6d5b4c'))
    put('gold', ramp(t, (0, '#9a6424'), (0.25, '#e6b557'), (0.42, '#fff0b8'), (0.55, '#e9b956'), (1, '#a86f2a')))
    put('white', ramp(t, (0, '#665755'), (.3, '#c4b9a8'), (.5, '#fff5d9'), (.65, '#aaa49d'), (1, '#625952')))
    put('navy', ramp(t, (0, '#1a2150'), (0.5, '#27306b'), (1, '#1a2150')))
    put('teal', ramp(t, (0, '#2b8fa8'), (0.5, '#45bfcd'), (1, '#2b8fa8')))
    put('glow', ramp(t, (0, '#dffff8'), (0.5, '#7df5ec'), (1, '#2fd0dc')))
    return out, np.where(row == STRIPS.index('white'), 12 / 255, 85 / 255)

def bake(mesh, size):
    """Model position of every texel, for painting in 3D. Returns (positions, covered)."""
    out, seen = np.zeros((size, size, mesh.pos.shape[1])), np.zeros((size, size), bool)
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

def paint_all(vita, shino, parts, out):
    parts = dict(parts)
    save(out / 'skin.png', *paint_skin(parts['skin']))
    save(out / 'gear.png', *paint_gear(), size=(256, 512))
    save(out / 'face.png', paint_face(vita))
    save(out / 'face_map.png', paint_face_map(parts['face'], parts['hair']))
    save(out / 'eye_white.png', pixels(vita.image('F00_000_EyeWhite_00'))[..., :3] * (0.95, 0.98, 1.07), size=(512, 256))
    save(out / 'mouth.png', pixels(vita.image('F00_000_FaceMouth_00'))[..., :3], size=(256, 256))
    art = [pixels(source.image(name)) for source, name in ((vita, 'F00_000_FaceBrow_00'), (shino, 'F00_000_FaceEyelash_00'), (shino, 'F00_000_FaceEyeline_00'))]
    for name, (colour, alpha) in kaia_hair.paint(*art).items(): save(out / f'{name}.png', colour, alpha)

# ---------------------------------------------------------------- output

# Separate lids, brows and lips. A blink can interrupt the eyes of a smile
# and a vowel can take over the mouth without moving the rest of the face.
MOODS = ('Angry', 'Sorrow', 'Surprised', 'Joy', 'Fun')
MORPHS = {
    'blink': 'EYE_Close', 'wink_l': 'EYE_Joy_L', 'wink_r': 'EYE_Joy_R',
    **{s.lower(): 'EYE_' + s for s in MOODS if s != 'Fun'},
    **{'brow_' + s.lower(): 'BRW_' + s for s in MOODS}, 'brow_thought': 'BRW_Thought',
    **{'mouth_' + s.lower(): 'MTH_' + s for s in (*MOODS, 'A', 'I', 'U', 'E', 'O')},
}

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
        if source == 'BRW_Thought' and 'BRW_Sorrow' in m.morphs:
            # Lift one inner corner while drawing the opposite brow slightly in.
            m.morphs[source] = tuple(np.where(m.pos[:, :1] < 0, a * .67, b * .38)
                                     for a, b in zip(m.morphs['BRW_Sorrow'], m.morphs['BRW_Angry']))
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

# src/character/soft.rs replaces stiffness, damping, limit and carry for each outfit. Joints, weights, gravity and air come from here.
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

def build(src, out):
    # The raider builder also imports our VRM and mesh utilities. Keep the
    # dependencies of the Meshy import local to this build.
    import kaia_outfit
    from types import SimpleNamespace
    vita, shino = Vrm(src / 'Vita.vrm'), Vrm(src / 'Sendagaya_Shino.vrm')
    rig = body_rig(vita)
    add_colliders(rig)
    face = lambda part: vita.mesh('Face.baked', part, rig)
    body = vita.mesh('Body.baked', '_Body_', rig)
    hair = hair_parts(rig, body, face('_Face_'))
    raster = lambda p, t, uv, size: bake(SimpleNamespace(pos=p, tri=t, uv=uv), size)
    p, tri, uv, samples, seen, colour = kaia_outfit.bake_sculpt(src / kaia_outfit.SOURCE, raster)
    q, joints, weights = kaia_outfit.fit(rig, p, tri)
    dressed = make(q, uv, joints, weights, tri).finish(.68)
    # Rejoin the normals across the seams of the new atlas.
    dressed.nrm = dressed.outline.copy()
    # Keep the upper row of teeth. The lower row peeks over the tongue
    # through one corner of the open smile when viewed at three quarters.
    mouth = face('_FaceMouth_')
    u, v = mouth.uv.T
    mouth = mouth.keep(~((u < .38) & (v > .25) & (v < .50))[mouth.tri].all(1))
    parts = [
        ('outfit', dressed),
        ('skin', skin_parts(body)),
        ('face', small_mouth(face('_Face_')).finish(.35)),
        ('mouth', small_mouth(mouth).finish(0)),
        ('eye_white', face('_EyeWhite_').finish(0)),
        ('iris', face('_EyeIris_').finish(0)),
        *hair,
        ('gear', details(rig, dressed)),
        ('eye_light', face('_EyeHighlight_').finish(0)),
        ('eyeline', face('_FaceEyeline_').finish(0)),
        ('lash', face('_FaceEyelash_').finish(0)),
        ('brow', face('_FaceBrow_').finish(0)),
    ]
    out.mkdir(parents=True, exist_ok=True)
    write_model(out / 'kaia.bin', rig, parts)
    kaia_outfit.fabric(samples, seen, colour).save(out / 'outfit.png', optimize=True)
    paint_all(vita, shino, parts, out)

if __name__ == '__main__':
    args = argparse.ArgumentParser(description=__doc__)
    args.add_argument('--src', type=pathlib.Path, required=True)
    args.add_argument('--out', type=pathlib.Path, default=pathlib.Path(__file__).parent.parent / 'assets/kaia')
    args = args.parse_args()
    build(args.src, args.out)
