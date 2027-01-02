"""Kaia's hair and eyes: high ponytail, fringe, side locks and olive irises.

Everything is generated with numpy; no source model is involved. Typical use from build_kaia.py:

    hair = kaia_hair.build(head, skin_pos, skin_tri)     # geometry, joints and springs
    for joint in hair.joints: rig.add(joint.name, joint.parent, joint.pos)
    for part in hair.parts:   joints are names in `part.bones`, so map them to rig indices with `part.joint_ids(rig.index)`
    images = kaia_hair.paint(brow, lash, eyeline)        # {file stem: (rgb 0..1, alpha 0..1 or None)}

Metres, Y up, facing +Z, her left is +X. Joints have no rest rotation.

How it is made: a cap combed up to one elastic and a bundle of swept locks. A lock is a closed crescent tube
swept along a spline. Every lock shows one cell of the texture atlas, where it was painted as a lock: dark edges, a luminous
middle and crisp strands that follow its taper.
"""
from dataclasses import dataclass
import numpy as np

HEAD = 'head'

# ---------------------------------------------------------------- results

@dataclass
class Joint:
    name: str
    parent: str
    pos: np.ndarray

@dataclass
class HairChain:
    """Spring strand. The arrays hold one value per joint; `uniform` gives what a per-strand solver needs."""
    joints: list
    tip: np.ndarray
    stiffness: np.ndarray   # 1/s², pull towards the rest shape
    damping: np.ndarray     # 1/s
    gravity: np.ndarray     # m/s²
    radius: np.ndarray      # m, collision size
    air: float              # 1/s, drag of the wind
    limit: float            # radians per joint
    carry: float = 0.74     # share of the way she travels that the strand follows rigidly
    sewn: bool = False      # held next to the previous chain, so that the tail moves as one mass

    def uniform(self):
        """Parameters of the whole strand, for a solver without per-joint values."""
        mean = lambda a: float(np.mean(a))
        return dict(stiffness=mean(self.stiffness), damping=mean(self.damping), gravity=mean(self.gravity), radius=mean(self.radius),
                    air=self.air, limit=self.limit, carry=self.carry, sewn=self.sewn)

@dataclass
class Part:
    """Mesh of one material. `joints` index into `bones`, a list of joint names."""
    material: str
    pos: np.ndarray
    nrm: np.ndarray
    uv: np.ndarray
    joints: np.ndarray
    weights: np.ndarray
    tri: np.ndarray
    outline: np.ndarray     # smoothed normals of the outline hull
    width: np.ndarray       # outline width 0..1
    bones: list

    def joint_ids(self, index):
        """Joints as rig indices; `index` maps names to them."""
        return np.array([index[b] for b in self.bones])[self.joints]

@dataclass
class Hair:
    parts: list
    joints: list
    chains: list

# ---------------------------------------------------------------- maths

def unit(v):
    return v / np.maximum(np.linalg.norm(v, axis=-1, keepdims=True), 1e-12)

def lerp(a, b, t):
    return a + (b - a) * t

def smooth(lo, hi, x):
    t = np.clip((np.asarray(x, float) - lo) / (hi - lo), 0, 1)
    return t * t * (3 - 2 * t)

def curve(points, n, ease=1.0):
    """`n` points along the Catmull-Rom spline through `points`, evenly spaced (`ease` > 1 packs them near the end)."""
    p = np.asarray(points, float)
    p = np.concatenate([[2 * p[0] - p[1]], p, [2 * p[-1] - p[-2]]])
    t = np.linspace(0, 1, 24, endpoint=False)[:, None]
    fine = [0.5 * (2 * b + (c - a) * t + (2 * a - 5 * b + 4 * c - d) * t ** 2 + (3 * b - a - 3 * c + d) * t ** 3)
            for a, b, c, d in zip(p, p[1:], p[2:], p[3:])]
    fine = np.concatenate(fine + [p[-2:-1]])
    along = arc(fine)
    want = (1 - (1 - np.linspace(0, 1, n)) ** ease) * along[-1]
    return np.stack([np.interp(want, along, fine[:, k]) for k in range(p.shape[1])], 1)

def arc(points):
    """Distance travelled at each point of a polyline."""
    return np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(points, axis=0), axis=1))])

def profile(t, *stops):
    """Smooth interpolation through (position, value) stops."""
    x, y = np.array(stops, float).T
    t = np.asarray(t, float)
    i = np.clip(np.searchsorted(x, t, side='right') - 1, 0, len(x) - 2)
    slope = np.gradient(y, x)
    h = x[i + 1] - x[i]
    k = np.clip((t - x[i]) / h, 0, 1)
    return ((1 + 2 * k) * (1 - k) ** 2 * y[i] + k * (1 - k) ** 2 * h * slope[i]
            + k * k * (3 - 2 * k) * y[i + 1] + k * k * (k - 1) * h * slope[i + 1])

def direction(azimuth, elevation):
    """Unit vector; degrees. Azimuth 0 is the face, 90 her left, 180 the back."""
    a, e = np.radians(azimuth), np.radians(elevation)
    return np.stack([np.cos(e) * np.sin(a), np.sin(e), np.cos(e) * np.cos(a)], -1)

# ---------------------------------------------------------------- skull

class Skull:
    """Smoothed distance from the middle of the head to the skin, in any direction."""
    SAMPLES, BLUR = 1400, 0.14

    def __init__(self, head, pos, tri):
        self.centre = np.asarray(head, float) + (0, 0.095, 0)
        near = np.linalg.norm(pos[tri].mean(1) - self.centre, axis=1) < 0.2
        a, b, c = (pos[tri[near, k]] - self.centre for k in range(3))
        k = np.arange(self.SAMPLES) + 0.5
        y = 1 - 2 * k / self.SAMPLES
        turn = k * np.pi * (1 + 5 ** 0.5)
        dirs = np.stack([np.sqrt(1 - y * y) * np.cos(turn), y, np.sqrt(1 - y * y) * np.sin(turn)], 1)
        reach = np.array([self._first_hit(d, a, b, c) for d in dirs])
        # Rays down the open neck miss or hit the shoulders.
        ok = np.isfinite(reach) & (reach < 0.14)
        self.dirs, self.reach = dirs[ok], reach[ok]

    @staticmethod
    def _first_hit(d, a, b, c):
        """The nearest hit skips the ears."""
        e1, e2 = b - a, c - a
        h = np.cross(d, e2)
        det = (e1 * h).sum(1)
        inv = 1 / np.where(np.abs(det) < 1e-14, np.inf, det)
        u = -(a * h).sum(1) * inv
        q = np.cross(-a, e1)
        v = (q @ d) * inv
        t = (e2 * q).sum(1) * inv
        ok = (u >= -1e-4) & (v >= -1e-4) & (u + v <= 1.0001) & (t > 0.03)
        return t[ok].min() if ok.any() else np.nan

    def radius(self, dirs):
        w = np.exp((np.asarray(dirs) @ self.dirs.T - 1) / self.BLUR ** 2)
        return (w * self.reach).sum(-1) / w.sum(-1)

    def at(self, azimuth, elevation, over=0.0):
        """Point `over` metres above the skin."""
        return self.along(direction(azimuth, elevation), over)

    def along(self, dirs, over=0.0):
        return self.centre + dirs * (self.radius(dirs) + over)[..., None]

# ---------------------------------------------------------------- joints and springs

class Bones:
    """Joints and springs made so far, and skin weights along them."""

    def __init__(self):
        self.joints, self.chains, self.lines = [], [], {}
        self.names = [HEAD]

    def chain(self, name, points, n, spread=1.0, sewn=False, **spring):
        """Strand of `n` joints along the polyline `points`; `spread` > 1 packs joints near the root."""
        length = arc(points)
        cuts = np.linspace(0, 1, n + 1) ** spread * length[-1]
        at = np.stack([np.interp(cuts, length, points[:, k]) for k in range(3)], 1)
        parent, first = HEAD, len(self.names)
        for i in range(n):
            self.joints.append(Joint(f'{name}_{i}', parent, at[i]))
            parent = f'{name}_{i}'
            self.names.append(parent)
        t = np.linspace(0, 1, n)
        ramp = lambda v: np.linspace(*v, n) if isinstance(v, tuple) else np.full(n, float(v))
        self.chains.append(HairChain([j.name for j in self.joints[-n:]], at[n], ramp(spring['stiffness']), ramp(spring['damping']),
                                     ramp(spring['gravity']), ramp(spring['radius']), spring['air'], spring['limit'], spring.get('carry', 0.74), sewn))
        self.lines[name] = (first, cuts, at)
        # A segment that points up falls over when gravity beats its stiffness: the strand would leave its shape by itself.
        mean, step = self.chains[-1].uniform(), np.diff(at, axis=0)
        hold = mean['stiffness'] * (step ** 2).sum(1) - mean['gravity'] * step[:, 1]
        assert (hold > 0).all(), f'{name} cannot hold its rest shape at joint {hold.argmin()}'
        return name

    def weights(self, points, name, fade=0.02, along=None):
        """(joints, weights) for points running along a chain: two neighbours each, changing over smoothly at every joint."""
        first, cuts, at = self.lines[name]
        if along is None:
            seg = np.diff(at, axis=0)
            rel = points[:, None] - at[None, :-1]
            k = np.clip((rel * seg).sum(-1) / (seg ** 2).sum(-1), 0, 1)
            gap = np.linalg.norm(rel - k[..., None] * seg, axis=-1)
            i = gap.argmin(1)
            s = cuts[i] + k[np.arange(len(points)), i] * (cuts[i + 1] - cuts[i])
            # The strand does not turn back, so neither may the weights.
            s = np.maximum.accumulate(s)
        else:
            s = along * cuts[-1]
        n = len(cuts) - 1
        middles = np.concatenate([[-fade], (cuts[:-1] + cuts[1:]) / 2])
        f = np.interp(s, middles, np.arange(n + 1))
        low = np.minimum(f.astype(int), n - 1)
        own = np.where(np.arange(n + 1) == 0, 0, first + np.arange(n + 1) - 1)
        return np.stack([own[low], own[low + 1]], 1), np.stack([1 - (f - low), f - low], 1)

def mix(a, b, share):
    """Blends two (joints, weights) pairs; `share` is how much of `b`."""
    share = np.broadcast_to(np.asarray(share, float), len(a[0]))[:, None]
    return np.concatenate([a[0], b[0]], 1), np.concatenate([a[1] * (1 - share), b[1] * share], 1)

# ---------------------------------------------------------------- meshes

class Builder:
    """Collects the surfaces of one material."""

    def __init__(self, material, bones):
        self.material, self.bones = material, bones
        self.rows, self.tris, self.count = [], [], 0

    def add(self, pos, nrm, uv, joints, weights, tri, outline, width):
        pad = lambda a: np.pad(a, ((0, 0), (0, 4 - a.shape[1])))
        self.rows.append((pos, unit(nrm), uv, pad(joints), pad(weights), unit(outline), np.broadcast_to(width, len(pos))))
        self.tris.append(np.asarray(tri, int) + self.count)
        self.count += len(pos)

    def part(self):
        pos, nrm, uv, joints, weights, outline, width = (np.concatenate(c) for c in zip(*self.rows))
        return Part(self.material, pos, nrm, uv, joints.astype(int), weights / weights.sum(1, keepdims=True), np.concatenate(self.tris),
                    outline, width, self.bones.names)

def face_normals(pos, tri):
    """Area-weighted vertex normals."""
    n = np.cross(pos[tri[:, 1]] - pos[tri[:, 0]], pos[tri[:, 2]] - pos[tri[:, 0]])
    out = np.zeros_like(pos)
    for k in range(3): np.add.at(out, tri[:, k], n)
    return unit(out)

# Cross-section of a lock: across (-1..1), out (0..1) and texture u. The inside mirrors u, so the tube has no seam.
SECTION = {
    7: ((-1, 0, 0), (-0.55, 0.72, 0.2), (0, 1, 0.5), (0.55, 0.72, 0.8), (1, 0, 1), (0.45, -0.32, 0.7), (-0.45, -0.32, 0.3)),
    6: ((-1, 0, 0), (-0.42, 0.88, 0.28), (0.42, 0.88, 0.72), (1, 0, 1), (0.4, -0.3, 0.7), (-0.4, -0.3, 0.3)),
    3: ((-1, 0, 0), (0, 1, 0.5), (1, 0, 1)),
}

def sweep(out, path, outward, half, thick, cell, skin, sides=7, soft=None, line=1.0, closed_tip=True, cut=0.0):
    """Lock along `path`. `outward` is the side that is seen, `half` half the width, `thick` the bulge, all per point.

    `soft` = (normals, amount) bends the shading towards a simpler shape, which keeps highlights in one clean band.
    `cut` slants an open end by that share of its width."""
    n = len(path)
    ahead = unit(np.gradient(path, axis=0))
    up = unit(outward - (outward * ahead).sum(1, keepdims=True) * ahead)
    side = np.cross(up, ahead)
    across, height, u = np.array(SECTION[sides], float).T
    m = len(u)
    rings = n - 1 if closed_tip else n
    pos = path[:rings, None] + side[:rings, None] * (across[:, None] * half[:rings, None, None]) \
        + up[:rings, None] * (height[:, None] * thick[:rings, None, None])
    pos[-1] += np.outer(across * cut * half[-1], ahead[-1])
    v = np.linspace(0, 1, n)
    uv = np.stack([np.broadcast_to(u, (rings, m)), np.broadcast_to(v[:rings, None], (rings, m))], -1).reshape(-1, 2)
    pos = pos.reshape(-1, 3)
    i, k = np.meshgrid(np.arange(rings - 1), np.arange(m), indexing='ij')
    a, b = (i * m + k).ravel(), (i * m + (k + 1) % m).ravel()
    tri = np.concatenate([np.stack([a, b, b + m], 1), np.stack([a, b + m, a + m], 1)])
    owner = np.repeat(np.arange(rings), m)
    if closed_tip:
        pos, uv = np.vstack([pos, path[-1]]), np.vstack([uv, (0.5, v[-1])])
        last = (rings - 1) * m + np.arange(m)
        tri = np.vstack([tri, np.stack([last, np.roll(last, -1), np.full(m, len(pos) - 1)], 1)])
        owner = np.append(owner, n - 1)
    hull = face_normals(pos, tri)
    if (hull * (pos - path[owner])).sum() < 0: tri, hull = tri[:, ::-1], -hull
    nrm = hull
    if soft is not None:
        target, amount = soft
        facing = np.sign((hull * up[owner]).sum(1, keepdims=True) + 0.3)
        nrm = unit(lerp(hull, target[owner] * facing, np.broadcast_to(amount, n)[owner][:, None]))
    x0, y0, x1, y1 = cell
    uv = np.stack([lerp(x0, x1, uv[:, 0]), lerp(y0, y1, uv[:, 1])], 1)
    joints, weights = skin
    out.add(pos, nrm, uv, joints[owner], weights[owner], tri, hull, np.broadcast_to(line, n)[owner])

# ---------------------------------------------------------------- texture atlas

LONG, SHORT, CLUMPS = 6, 4, 23
PAD = 0.004

def long_cell(i):
    """Tail locks: left half of the upper sheet."""
    w = 0.5 / LONG
    return (i % LONG) * w + PAD, 0.002, (i % LONG + 1) * w - PAD, 0.498

def short_cell(i):
    """Fringe and side locks: right half of the upper sheet."""
    w = 0.5 / SHORT
    return 0.5 + (i % SHORT) * w + PAD, 0.002, 0.5 + (i % SHORT + 1) * w - PAD, 0.498

CAP_CELL = (PAD, 0.502, 1 - PAD, 0.998)

def clump_edges():
    """Borders of the strands of the cap, 0..1 around the tie. Shared by the geometry and the painting."""
    w = np.random.default_rng(5).uniform(0.7, 1.35, CLUMPS)
    return np.concatenate([[0], np.cumsum(w)]) / w.sum()

# ---------------------------------------------------------------- shape: cap

TIE = (180, 55)   # one high tie in line with the nape

# From the centre of the forehead to the temple, close around the top and the back of the ear and down to the nape.
CAP_BORDER = ((0, 44), (16, 43), (31, 36), (43, 25), (51, 13), (57, 1), (64, -9), (73, -13), (84, -11),
              (95, -11), (104, -19), (108, -29), (110, -39), (117, -50), (131, -57), (154, -63), (180, -65))

def hairline():
    half = [direction(*p) for p in CAP_BORDER]
    fine = unit(curve(half + [d * (-1, 1, 1) for d in half[-2::-1]], 900))
    return fine, arc(fine) / arc(fine)[-1]

def cap(out, skull):
    """A continuous fan combed from the hairline up to the elastic."""
    fine, length = hairline()
    edges = clump_edges()
    u = np.r_[np.concatenate([np.linspace(a, b, 3, endpoint=False) for a, b in zip(edges, edges[1:])]), 1]
    v = np.linspace(0, 1, 11)
    start = unit(np.stack([np.interp(u, length, fine[:, k]) for k in range(3)], 1))
    tie = direction(*TIE)
    # On the neck every clump ends in a small point.
    nape = smooth(-.42, -.68, start[:, 1])
    tooth = np.ravel([((-.03, -.045)[i % 2], .012, .004) for i in range(CLUMPS)]+[(-.03,)*3])[:len(u)]
    start = unit(start + (start*(start @ tie)[:, None] - tie)*(tooth*nape)[:, None])
    end = unit(tie + unit(start - tie * (start @ tie)[:, None]) * .125)
    angle = np.arccos(np.clip((start * end).sum(1), -1, 1))[None, :, None]
    k = v[:, None, None]
    dirs = unit(np.sin((1 - k) * angle) * start + np.sin(k * angle) * end)
    dirs[..., 1] -= .055 * np.sin(np.pi * v)[:, None]
    dirs = unit(dirs)
    ridge = np.array(([-.65, .45, .45] * CLUMPS) + [-.65])
    rise = smooth(0, .19, v)[:, None]
    lift = -.003 + .018 * rise + .011 * smooth(.70, 1, v)[:, None]
    lift = lift + .003 * ridge[None] * rise * smooth(.95, .63, v)[:, None]
    # These points lie on the skin. Elsewhere the edge goes under it.
    lift = lift + .0045 * nape[None] * (1 - rise)
    rows, cols = lift.shape
    sphere = dirs.reshape(-1, 3)
    pos = skull.centre + sphere * (skull.radius(sphere) + lift.ravel())[:, None]
    i, j = np.meshgrid(np.arange(rows - 1), np.arange(cols - 1), indexing='ij')
    a = (i * cols + j).ravel()
    tri = np.concatenate([np.stack([a, a + cols, a + cols + 1], 1), np.stack([a, a + cols + 1, a + 1], 1)])
    nrm = face_normals(pos, tri)
    if (nrm * sphere).sum() < 0: tri, nrm = tri[:, ::-1], -nrm
    nrm = nrm.reshape(rows, cols, 3)
    nrm[:, 0] = nrm[:, -1] = unit(nrm[:, 0] + nrm[:, -1])
    nrm = unit(lerp(nrm.reshape(-1, 3), sphere, .62))
    x0, y0, x1, y1 = CAP_CELL
    uv = np.stack(np.broadcast_arrays(lerp(x0, x1, u)[None], lerp(y0, y1, v)[:, None]), -1).reshape(-1, 2)
    rigid = np.zeros((len(pos), 1), int), np.ones((len(pos), 1))
    out.add(pos, nrm, uv, *rigid, tri, sphere, np.maximum(.72 * smooth(0, .2, np.repeat(v, cols)), .4 * np.tile(nape, rows)))

# ---------------------------------------------------------------- shape: fringe and side locks

FRINGE_SPRING = dict(stiffness=2400, damping=36, gravity=5, radius=0.008, air=1.5, limit=0.12)
SIDE_SPRING = dict(stiffness=(520, 420), damping=22, gravity=20, radius=0.010, air=1.0, limit=0.3)

HIDDEN = 6      # locks of the under layer, listed first

# (chain, half width, [(azimuth, elevation, height over the skin)...]). Only fine tips cross the brows; both eyes stay free.
FRINGE = (
    # Under layer: closes the gaps.
    ('fringeC', 0.0175, ((3, 73, .005), (5, 52, .012), (3, 32, .014), (-2, 14, .013), (-6, 2, .011))),
    ('fringeL', 0.0185, ((9, 72, .005), (21, 51, .012), (24, 31, .014), (22, 12, .013), (16, -2, .011))),
    ('fringeR', 0.0185, ((-9, 72, .005), (-23, 50, .012), (-29, 30, .014), (-31, 12, .013), (-27, -3, .011))),
    ('fringeL', 0.0165, ((14, 69, .005), (36, 48, .012), (43, 28, .014), (43, 11, .013), (39, -3, .011))),
    ('fringeR', 0.0165, ((-13, 69, .005), (-37, 47, .012), (-44, 27, .014), (-46, 10, .013), (-42, -4, .011))),
    ('fringeR', 0.0190, ((-6, 73, .004), (-14, 52, .011), (-17, 37, .013), (-15, 15, .012), (-15, 1, .010))),
    # Over layer: five large shapes.
    ('fringeC', 0.0220, ((4, 76, .006), (11, 58, .019), (14, 40, .025), (11, 20, .024), (5, 3, .019), (-2, -9, .015), (-7, -16, .012))),
    ('fringeR', 0.0200, ((-5, 75, .006), (-18, 57, .019), (-26, 39, .025), (-29, 20, .024), (-27, 4, .020), (-20, -8, .015))),
    ('fringeL', 0.0200, ((9, 74, .006), (25, 55, .019), (33, 37, .025), (35, 18, .024), (32, 3, .020), (24, -8, .015))),
    ('fringeL', 0.0195, ((15, 70, .006), (39, 51, .019), (50, 32, .025), (55, 12, .025), (56, -7, .021), (52, -24, .015))),
    ('fringeR', 0.0195, ((-13, 70, .006), (-38, 51, .019), (-50, 32, .025), (-56, 12, .025), (-57, -8, .021), (-52, -27, .015))),
    # Accents.
    ('fringeC', 0.0110, ((-1, 76, .006), (-5, 58, .019), (-9, 38, .026), (-13, 18, .025), (-14, 0, .020), (-11, -11, .016))),
    ('fringeL', 0.0065, ((12, 72, .006), (32, 53, .020), (42, 34, .028), (45, 16, .028), (44, 1, .024), (39, -8, .019))),
)

def fringe(out, skull, bones):
    for name, az in (('fringeC', 1), ('fringeL', 34), ('fringeR', -33)):
        line = np.array([skull.at(az * k, e, 0.02) for k, e in ((0.85, 48), (1, 30), (1, 12), (0.92, -3))])
        bones.chain(name, curve(line, 24), 2, **FRINGE_SPRING)
    for i, (chain, half, stops) in enumerate(FRINGE):
        path = curve([skull.at(*s) for s in stops], 10 if i < HIDDEN else 18)
        t = np.linspace(0, 1, len(path))
        away = unit(path - skull.centre)
        width = half * profile(t, (0, 0.55), (0.3, 1.0), (0.48, 0.98), (0.68, 0.87), (0.85, 0.46), (1, 0.0))
        thick = min(0.0075, half * 0.6) * profile(t, (0, 0.6), (0.4, 1), (0.8, 0.8), (1, 0.05))
        line = profile(t, (0, 0.2), (0.3, 0.75), (0.8, 0.65), (1, 0.3))
        sweep(out, path, away, width, thick, short_cell(i), bones.weights(path, chain), 7, (away, 0.45), line)

def side_locks(out, skull, bones):
    """Locks that frame the face down to the collarbone."""
    c = skull.centre
    for sign, name in ((1, 'sideL'), (-1, 'sideR')):
        flip = np.array((sign, 1, 1))
        def path(*stops, n=17):
            """Stops with three small numbers are skull coordinates; the ones relative to the skull centre come as arrays."""
            points = [skull.at(*s) if isinstance(s, tuple) else c + s for s in stops]
            return curve(points, n, 1.15) * flip
        p = lambda *xyz: np.array(xyz)
        main = path((18, 62, .007), (48, 42, .020), (62, 20, .021), p(.108, -.02, .046), p(.099, -.085, .055), p(.086, -.14, .066), p(.088, -.208, .079))
        bones.chain(name, main[5:], 4, **SIDE_SPRING)
        locks = (
            (main, 0.0185, 0),
            (path((24, 58, .006), (60, 38, .015), (74, 18, .015), p(.111, -.018, .024), p(.106, -.070, .030), p(.099, -.110, .040), p(.103, -.175, .066)), 0.0155, 1),
            (path((16, 60, .008), (45, 41, .022), (57, 20, .023), p(.100, -.025, .062), p(.092, -.065, .067), p(.087, -.098, .069), p(.090, -.125, .073)), 0.0085, 2),
        )
        for k, (line, half, cell) in enumerate(locks):
            t = np.linspace(0, 1, len(line))
            away = unit((line - c) * (1, 0.35, 1))
            width = half * profile(t, (0, 0.65), (0.25, 1.05), (0.45, 0.95), (0.7, 0.75), (0.86, 0.46), (1, 0.0))
            thick = 0.0065 * profile(t, (0, 0.6), (0.4, 1), (0.8, 0.8), (1, 0.05))
            ink = profile(t, (0, 0.2), (0.3, 0.75), (0.8, 0.65), (1, 0.3))
            sweep(out, line, away, width, thick, short_cell(cell + (sign < 0)), bones.weights(line, name), 7, (away, 0.4), ink)

# ---------------------------------------------------------------- shape: high ponytail

# The crest stays on the head. Three strands below it share the load and lift each
# other away from the shoulders on a turn. Graduated tips give the ends room to fan.
TAIL_SPRING = dict(stiffness=49, damping=10.8, gravity=18, radius=.041, air=1.06, limit=.30, carry=.902)
TAIL_JOINTS = 10
TAIL_AXIS = ((0, 0, 0), (.004, .033, -.034), (.016, .046, -.068), (.033, .025, -.109),
             (.049, -.054, -.128), (.064, -.177, -.125), (.052, -.302, -.134),
             (.045, -.419, -.152), (.070, -.527, -.157), (.106, -.587, -.138), (.133, -.596, -.124))
TAIL_RADIUS = ((0, .014), (.045, .030), (.11, .055), (.23, .077), (.37, .084), (.52, .080),
               (.68, .083), (.80, .066), (.9, .046), (1, .016))

# Angle around the axis, distance from it, half width, end, S-bend.
TAIL_LOCKS = (
    (0, .0, .050, .88, .2),
    (8, .53, .043, 1.0, .9), (65, .54, .042, .82, -.8), (123, .52, .042, .91, 1.0),
    (184, .51, .042, .94, -.7), (236, .55, .042, .99, -.75), (301, .54, .043, .87, .85),
    (25, .90, .030, .67, 1.1), (109, .91, .027, .73, -1.1), (165, .92, .030, .81, .6),
    (214, .85, .032, .71, -.7), (270, .82, .039, .94, .7), (335, .9, .033, .82, 1.1),
    (2, 1.18, .0115, .89, -1.5), (189, 1.19, .010, .74, -.9), (245, 1.16, .007, .82, -1.2),
)

LEAN = np.radians(13)

def ponytail(out, skull, bones):
    axis = curve(skull.at(*TIE, .021) + np.array(TAIL_AXIS), 180)
    s = np.linspace(0, 1, len(axis))
    radius = profile(s, *TAIL_RADIUS)
    ahead = unit(np.gradient(axis, axis=0))
    # Transport the frame through the curved tip without rolling it over
    # when the tangent nears the horizontal.
    side = np.empty_like(ahead)
    last = np.array([1., 0., 0.])
    for i, tangent in enumerate(ahead):
        last = side[i] = unit(last - (tangent @ last) * tangent)
    back = np.cross(side, ahead)
    curl = np.gradient(ahead, axis=0) / np.linalg.norm(np.gradient(axis, axis=0), axis=1)[:, None]
    def around(angle):
        a = np.radians(angle)
        return side * np.cos(a)[:, None] + back * np.sin(a)[:, None]

    for k in range(3):
        way = around(np.full(len(s), 120.0 * k))
        line = axis + way * np.maximum(radius * .43, .024)[:, None]
        bones.chain(f'pony{k}', line[(s > .17) & (s < .968)], TAIL_JOINTS, 1.05, k > 0, **TAIL_SPRING)

    for k, (angle, share, half, end, bend) in enumerate(TAIL_LOCKS):
        phase = s / end
        way = around(angle + 21 * s + 12 * np.sin(6 * s + k))
        lift = share * radius * (1 + .60 * smooth(.61, 1, phase))
        # On the inside of the arch a lock further out than the curve is tight would fold over itself.
        room = .5 / np.maximum((way * curl).sum(1), 1e-3)
        lift = np.convolve(np.pad(np.minimum(lift, room), 8, 'edge'), np.ones(17) / 17, 'valid')
        across = np.cross(way, ahead)
        wave = .032 * bend * np.sin(2 * np.pi * (1.1 * phase + .08)) * smooth(.18, .8, phase)
        line = axis + way * lift[:, None] + across * wave[:, None]
        line[:, 0] -= .073 * (k in (3, 4, 5, 9, 10, 11, 14, 15)) * smooth(.65, 1, phase)
        # Tighter steps over the arch and around the flick at each end.
        t = np.linspace(0, 1, 29 if end > .8 else 24)
        pace = profile(t, (0, .42), (.27, .55), (.6, 1.5), (.8, 1.45), (1, .65))
        at = np.cumsum(np.append(0, (pace[1:] + pace[:-1]) / 2))
        at *= end / at[-1]
        t = at / end
        pick = lambda a: np.stack([np.interp(at, s, a[:, q]) for q in range(3)], 1)
        path, away = pick(line), unit(pick(way))
        width = half * profile(t, (0, .34), (.07, .66), (.22, 1.02), (.44, 1.12), (.67, 1.02), (.82, .77), (.94, .3), (1, 0))
        thick = width * profile(t, (0, .75), (.27, .53), (.8, .50), (1, .6))
        low = int(angle // 120)
        # Match all three chains by distance along the bundle, including
        # the static arch. Nearest joints would skip a few rows on a curl.
        along = (at - .17) / (.968 - .17)
        first, second = (bones.weights(path, f'pony{q % 3}', along=along) for q in (low, low + 1))
        skin = mix(first, second, smooth(.12, .88, angle / 120 - low))
        ink = profile(t, (0, .4), (.2, .85), (.7, .77), (1, .22))
        # Like tiles, each lock leans over the next one: level with each other they would cut through in jagged lines.
        over = away * np.cos(LEAN) + np.cross(away, unit(np.gradient(path, axis=0))) * np.sin(LEAN)
        sweep(out, path, over, width, thick, long_cell(k), skin, 7 if share < .9 else 6, (away, .4), ink)

def elastic(out, skull):
    """A soft black double band over the roots, fixed to the skull."""
    axis = direction(*TIE)
    up = unit(np.cross((1, 0, 0), axis))
    a = np.linspace(0, 2 * np.pi, 18)
    ring = up * np.sin(a)[:, None] + np.array((1, 0, 0)) * np.cos(a)[:, None]
    rigid = np.zeros((len(a), 1), int), np.ones((len(a), 1))
    for height, r in ((.024, .031), (.036, .033)):
        line = skull.at(*TIE, height) + ring * r
        sweep(out, line, ring, np.full(len(a), .009), np.full(len(a), .007),
              (0, 0, 1, 1), rigid, 6, line=.75, closed_tip=False)

# ---------------------------------------------------------------- shape: loose strands

def loose_strands(out, skull, bones):
    """A wisp at the nape below each ear and a fine strand along each side lock."""
    c = skull.centre
    for sign, side in ((1, 'sideL'), (-1, 'sideR')):
        f = np.array((sign, 1, 1))
        for half, sides, points in (
            (0.0025, 7, [skull.at(sign * 130, -46, -.001), skull.at(sign * 130, -55, .004), c + f * (.058, -.107, -.058), c + f * (.056, -.121, -.058), c + f * (.060, -.134, -.065)]),
            (0.0024, 3, [skull.at(sign * 58, 34, .018), skull.at(sign * 66, 10, .028), c + f * (.116, -.050, .052), c + f * (.112, -.100, .072), c + f * (.121, -.135, .080)]),
        ):
            path = curve(points, 14)
            t = np.linspace(0, 1, len(path))
            away = unit((path - c) * (1, 0.3, 1))
            width = half * profile(t, (0, 0.25 if sides == 7 else 0.8), (0.35, 1), (0.7, 0.6), (1, 0.0))
            rigid = np.zeros((len(path), 1), int), np.ones((len(path), 1))
            sweep(out, path, away, width, width * 0.6, short_cell(1), rigid if sides == 7 else bones.weights(path, side), sides, (away, 0.5), 0.4)

# ---------------------------------------------------------------- entry point

def build(head, skin_pos, skin_tri):
    """Hair for a head joint at `head`. The skin (face and body in one list) gives the shape of the skull."""
    skull, bones = Skull(head, skin_pos, skin_tri), Bones()
    hair, tie = Builder('hair', bones), Builder('elastic', bones)
    cap(hair, skull)
    fringe(hair, skull, bones)
    side_locks(hair, skull, bones)
    ponytail(hair, skull, bones)
    loose_strands(hair, skull, bones)
    elastic(tie, skull)
    return Hair([hair.part(), tie.part()], bones.joints, bones.chains)

# ---------------------------------------------------------------- painting

def rgb(code):
    return np.array([int(code[i:i + 2], 16) for i in (1, 3, 5)]) / 255

def ramp(t, *stops):
    """Colour gradient; `stops` are (position, '#rrggbb')."""
    xs, cs = [x for x, _ in stops], np.array([rgb(c) for _, c in stops])
    return np.stack([np.interp(t, xs, cs[:, k]) for k in range(3)], -1)

def pixel_grid(w, h):
    """Pixel centres in 0..1."""
    return np.meshgrid((np.arange(w) + 0.5) / w, (np.arange(h) + 0.5) / h)

ROOT, GOLD, TIP = '#fad69c', '#ffe3b0', '#fcd8a0'

def paint_lock(w, h, seed, long):
    """The plain colour of one lock, v from the root to the tip. The shader adds shade, strokes and light, see `tone_lock`."""
    rng = np.random.default_rng(seed)
    u, v = pixel_grid(w, h)
    c = ramp(v, (0, ROOT), (.12, GOLD), (.62, GOLD), (1, TIP))
    for _ in range(3 if long else 2):
        x, half, a, size = rng.uniform(.2, .8), rng.uniform(.05, .11), rng.uniform(-.1, .5), rng.uniform(.5, .9)
        body = np.clip(1 - np.abs(2 * (v - a) / size - 1) ** 2, 0, 1)
        c = lerp(c, rgb('#ffecc4'), (.55 * smooth(half * body, half * body * .6, np.abs(u - x)) * (body > 0))[..., None])
    return c

def paint_cap(w, h):
    """Strands from the border (v = 0) to the tie (v = 1)."""
    u, v = pixel_grid(w, h)
    return ramp(v, (0, ROOT), (.10, GOLD), (.8, GOLD), (1, ROOT))

# The map tells the shader how to draw the hair.
# Red: where its light glints; .5 = nowhere, above it in the upper row and below it in the lower one.
# Green: when a spot falls into the shade, from 0 = first to 1 = last. The shade grows out of wedges along the strands.
# Blue: distance to the nearest stroke of the pen.
PEN = .012      # of the width of the sheet, where blue reaches 1

def strands(u, v, rng, count, half, span, flip=.3):
    """0 in the middle of tapered wedges along the lock, 1 outside of them."""
    out = np.ones_like(u)
    for _ in range(count):
        x, w, size = rng.random(), half * rng.uniform(.6, 1.4), rng.uniform(*span)
        a = rng.uniform(-.1, 1.05 - size)
        t = (v - a) / size
        if rng.random() < flip: t = 1 - t
        body = smooth(0, .12, t) * np.clip(1 - t, 0, 1) ** .8
        path = x + .03 * np.sin(v * rng.uniform(2, 4) + rng.uniform(0, 6))
        out = np.minimum(out, np.where(body > .02, np.clip(np.abs(u - path) / np.maximum(w * body, 1e-4), 0, 1) ** 1.7, 1))
    return out

def pen(u, v, wide, rows):
    """Distance to the strokes `rows` = (from u, to u, from v, to v, bend), which run out to points. `wide` = share of the sheet."""
    out = np.ones_like(u)
    for a, b, top, end, bend in rows:
        t = (v - top) / (end - top)
        path = a + (b - a) * t + bend * np.sin(np.pi * np.clip(t, 0, 1))
        taper = 1 - np.clip(np.minimum(t / .25, (1 - t) / .45), 0, 1)
        out = np.minimum(out, np.clip(np.abs(u - path) * wide / PEN + .35 * taper + 9 * np.maximum(taper - .9, 0), 0, 1))
    return out

def tone_lock(w, h, seed, long, sheet):
    rng = np.random.default_rng(seed)
    u, v = pixel_grid(w, h)
    wide = w / sheet
    # The mesh begins a little inside of what is painted.
    wide -= 2 * PAD
    u = (u * w / sheet - PAD) / wide
    # One side of a lock turns away from the light: a broad wedge there, a narrow one on the other side.
    wave = .5 + .5 * np.sin(v * rng.uniform(5, 8) + rng.uniform(0, 6))
    far, near = np.clip((1 - u) / (.10 + .24 * wave), 0, 1) ** 1.6, np.clip(u / (.07 + .10 * (1 - wave)), 0, 1)
    if not long:
        # The fringe and the locks beside the face stay light: their wedges are narrow and run out on the way to the tip.
        out = smooth(rng.uniform(.45, .6), rng.uniform(.75, .95), v)
        far, near = np.clip(1.9 * far + out, 0, 1), np.clip(near + .55 + out, 0, 1)
    green = np.minimum(far, near) * (strands(u, v, rng, 3, .12, (.45, .95)) if long else 1)
    # It rises out of the shade in an arc.
    arc = (.13 if long else .075) * (1 - .8 * (2 * u - 1) ** 2)
    green *= smooth(arc * .5, arc * 1.5, v)
    x = rng.uniform(.22, .78, 3)
    rows = [(x[0], .5 + (x[0] - .5) * .5, rng.uniform(.02, .15), rng.uniform(.5, .75), rng.uniform(-.1, .1)),
            (x[1], .5 + (x[1] - .5) * .6, rng.uniform(.3, .5), rng.uniform(.8, .97), rng.uniform(-.1, .1)),
            (x[2], .5 + (x[2] - .5) * .7, rng.uniform(.05, .6), 0, rng.uniform(-.06, .06))]
    rows[2] = (*rows[2][:3], rows[2][2] + rng.uniform(.2, .35), rows[2][4])
    # The contour of the lock, open at the root.
    contour = np.minimum(np.abs(u), np.abs(1 - u)) * wide / PEN + smooth(.16, .04, v) + .5 * smooth(.9, 1, v)
    blue = np.minimum(pen(u, v, wide, rows[:3 if long else 2]), contour)
    return np.stack([glints(w, h, rng, 8 if long else 7), green, blue], -1)

def glints(w, h, rng, count):
    """Strands of random width, each with a pointed gleam in the upper row, in the lower one or in none."""
    u = (np.arange(w) + .5) / w
    edges = np.concatenate([[0], np.cumsum(rng.uniform(.5, 1.5, count))])
    k = np.searchsorted(edges / edges[-1], u) - 1
    inside = (u * edges[-1] - edges[k]) / np.diff(edges)[k]
    # Neighbours go together, which makes a few broad gleams out of many strands.
    size = np.repeat(rng.choice((-1, -.6, 0, .6, 1), count, p=(.20, .14, .30, .12, .24)), 2)[:count] * rng.uniform(.65, 1, count)
    reach = size[k] * (1 - np.abs(2 * inside - 1) ** 1.6)
    return np.broadcast_to(.5 + .5 * reach, (h, w))

def tone_cap(w, h):
    """One wedge and one stroke per clump. They start at the tie and at the border and run out on the way."""
    u, v = pixel_grid(w, h)
    rng = np.random.default_rng(7)
    edges = clump_edges()
    green, rows = np.ones_like(u), []
    for k, (a, b) in enumerate(zip(edges, edges[1:])):
        size = b - a
        for top in (False, True):
            t = (1 - v if top else v) / (rng.uniform(.25, .55) if top else rng.uniform(.35, .75))
            body = np.clip(1 - t, 0, 1) ** .9
            x, half = (b if k % 2 else a), size * rng.uniform(.30, .55)
            away = np.abs(u - x) if 0 < x < 1 else np.minimum(u, 1 - u)
            green = np.minimum(green, np.clip(away / np.maximum(half * body, 1e-5), 0, 1))
        top = k % 3 != 1
        long = rng.uniform(.45, .85)
        x = rng.uniform(.25, .75) * size + a
        rows.append((a, a, 1.02 - long, 1.10, 0) if top else (a, a, -.12, long, 0))
        if k % 2: rows.append((x, x, -.1, rng.uniform(.2, .5), 0))
    fine, length = hairline()
    height, ahead = (np.interp(u, length, fine[:, k]) for k in (1, 2))
    # The temples lie in the shade of the locks before them. Behind the ears and on the nape it is dark.
    temple = smooth(.50, .15, height) * smooth(-.25, .15, ahead) * smooth(.75, .35, v)
    green = green * (1 - .5 * temple)
    nape = smooth(.10, -.25, height) * smooth(.10, -.15, ahead)
    # Its streaks run up into the light hair, long ones in the first step of the shade and short ones in the second.
    def streaks(count, short, long):
        ends = np.where(np.arange(count) % 2, rng.uniform(*long, count), rng.uniform(*short, count))
        return np.interp(u, np.linspace(0, 1, count), ends)
    first, second = streaks(64, (.16, .34), (.45, .95)), streaks(90, (.05, .12), (.15, .34))
    green = np.minimum(green, lerp(1, .18, nape * smooth(1.04, .94, v / first)))
    green = green * (1 - nape * smooth(1.1, .8, v / second))
    return np.stack([np.concatenate([glints(j - i, h, rng, 5) for i, j in zip(*(lambda q: (q, q[1:]))(np.round(edges * w).astype(int)))], 1), green, pen(u, v, 1., rows)], -1)

def paint_hair_map(size=1024):
    return atlas(size, np.array((.5, 1, 1)), lambda i: lambda w, h: tone_lock(w, h, 60 + i, True, size), lambda i: lambda w, h: tone_lock(w, h, 80 + i, False, size), tone_cap)

def paint_hair(size=1024):
    return atlas(size, rgb(GOLD), lambda i: lambda w, h: paint_lock(w, h, 10 + i, True), lambda i: lambda w, h: paint_lock(w, h, 40 + i, False), paint_cap)

def openness(pos, nrm, solid, cell=.004, reach=.085):
    """How much of its surroundings each point sees, 0..1: little inside the tail, under the tie and behind the ears.

    `solid` = triangles (n, 3, 3) in metres. Rays walk through them as a grid of small cubes."""
    steps = np.ceil(np.linalg.norm(solid - np.roll(solid, 1, 1), axis=-1).max(1) / cell * 1.5).astype(int) + 1
    points = []
    for n in np.unique(steps):
        i, j = np.meshgrid(np.arange(n + 1), np.arange(n + 1))
        i, j = i[i + j <= n] / n, j[i + j <= n] / n
        t = solid[steps == n]
        points.append((t[:, None, 0] * (1 - i - j)[:, None] + t[:, None, 1] * i[:, None] + t[:, None, 2] * j[:, None]).reshape(-1, 3))
    points = np.concatenate(points)
    low = np.minimum(points.min(0), pos.min(0)) - reach - 4 * cell
    full = np.zeros(np.ceil((np.maximum(points.max(0), pos.max(0)) + reach + 4 * cell - low) / cell).astype(int) + 1, bool)
    full[tuple(((points - low) / cell).astype(int).T)] = True
    k = np.arange(160) + .5
    y, a = 1 - 2 * k / len(k), np.pi * (1 + 5 ** .5) * k
    ways = np.stack([np.cos(a) * np.sqrt(1 - y * y), y, np.sin(a) * np.sqrt(1 - y * y)], 1)
    start, far = pos + nrm * 2.2 * cell, np.arange(0, reach, cell * 1.2)
    seen, total = np.zeros(len(pos)), np.zeros(len(pos))
    for way in ways:
        share = np.maximum(nrm @ way, 0)
        at = ((start[:, None] + way * far[:, None] - low) / cell).astype(int)
        hit = full[at[..., 0], at[..., 1], at[..., 2]]
        first = np.where(hit.any(1), far[hit.argmax(1)] / reach, 1)
        seen += share * first ** .7
        total += share
    return seen / total

def atlas(size, ground, long, short, cap):
    """Sheet with the long locks, the short locks (upper half) and the cap (lower half)."""
    out = np.zeros((size, size, 3)) + ground
    half = size // 2
    def put(cell, paint):
        x0, y0, x1, y1 = cell
        # Paint past the border of the cell, so mipmaps stay clean.
        a, b = int((x0 - PAD) * size), int((x1 + PAD) * size)
        top = 0 if y0 < 0.5 else half
        out[top:top + half, a:b] = paint(b - a, half)
    for i in range(LONG): put(long_cell(i), long(i))
    for i in range(SHORT): put(short_cell(i), short(i))
    put(CAP_CELL, cap)
    return out

# ---------------------------------------------------------------- eyes

# Layout shared by every VRoid face: two irises on a 2:1 sheet.
EYE_RADIUS = np.array((0.1148, 0.258))

def eye_space(w, h):
    """Coordinates where each iris is the unit circle, x right and y down."""
    x, y = pixel_grid(w, h)
    return ((x + 0.0005) % 0.5 - 0.25) / EYE_RADIUS[0], (y - 0.5) / EYE_RADIUS[1]

def paint_iris(w=1024, h=512):
    """Dark limbal ring, olive iris, sunlit green at the lower edge."""
    x, y = eye_space(w, h)
    r, turn = np.hypot(x, y), np.arctan2(y, x)
    c = ramp((y + 1) / 2, (0.0, '#192621'), (.28, '#283d27'), (.49, '#49773c'), (.77, '#8dbf52'), (1, '#dfec84'))
    rng = np.random.default_rng(3)
    rays = np.zeros_like(r)
    for _ in range(46):
        a, wide, long = rng.uniform(-np.pi, np.pi), rng.uniform(0.012, 0.035), rng.uniform(0.62, 0.92)
        off = np.abs((turn - a + np.pi) % (2 * np.pi) - np.pi)
        rays = np.maximum(rays, smooth(wide, wide * 0.4, off * lerp(1.6, 0.8, r)) * smooth(0.36, 0.5, r) * smooth(long, long - 0.12, r))
    c = lerp(c, c * .72 + rgb('#364421') * .16, (.68 * rays * smooth(.9, -.4, y))[..., None])
    c = lerp(c, rgb('#e1f5a2'), (.48 * rays * smooth(.0, .8, y))[..., None])
    glow = np.exp(-((x / .56) ** 2 + ((y - .64) / .27) ** 2))
    c = lerp(c, rgb('#edee99'), (.48 * glow)[..., None])
    c = lerp(c, rgb('#151a18'), (.97 * smooth(.375, .342, np.hypot(x, .80 * y)))[..., None])
    halo = np.exp(-((r - .47) / .032) ** 2) * smooth(-.2, .6, y)
    c = lerp(c, rgb('#e6d768'), (.46 * halo)[..., None])
    c = lerp(c, rgb('#20211a'), (.94 * smooth(.84, .95, r))[..., None])
    c = lerp(c, rgb('#161710'), (.63 * smooth(-.24, -.80, y))[..., None])
    return c, smooth(1.02, 0.985, r)

def paint_eye_light(w=1024, h=512):
    """White reflections: a large one under the lid and two small ones opposite."""
    x, y = eye_space(w, h)
    def dot(cx, cy, rx, ry, tilt=0.0):
        p, q = x - cx, y - cy
        p, q = p * np.cos(tilt) + q * np.sin(tilt), q * np.cos(tilt) - p * np.sin(tilt)
        return smooth(1.06, 0.92, np.hypot(p / rx, q / ry))
    a = np.maximum.reduce([dot(-0.37, -0.42, 0.245, 0.20, -0.35), dot(0.40, 0.46, 0.093, 0.093), dot(0.18, 0.66, 0.06, 0.05)])
    return np.ones((h, w, 3)), a

def tint_line(art, dark, light, gamma=1.3):
    """Greyscale line art (RGBA 0..1) to final colours, keeping its alpha."""
    return lerp(rgb(dark), rgb(light), art[..., :1] ** gamma), art[..., 3]

def paint_brow(art):
    """Golden brown, thinned from below."""
    alpha = np.minimum(art[..., 3], np.roll(art[..., 3], -6, 0))
    return np.broadcast_to(rgb('#835032'), art[..., :3].shape), alpha

def eyelashes(art):
    """A clean tapered base against the lid and a few separated outer lashes."""
    u, v = pixel_grid(art.shape[1], art.shape[0])
    x = np.abs(u - .5) * 2
    # The inner edge of this UV strip touches the eye at v = .467.
    edge = profile(x, (0, .47), (.2, .39), (.58, .33), (.72, .27), (.85, .32), (.9, .46))
    root = smooth(edge - .012, edge + .012, v) * smooth(.0, .12, x) * smooth(.90, .82, x)
    root *= smooth(.495, .468, v)
    tips = art[..., 3] * smooth(.46, .81, x)
    ink = ramp(v, (.12, '#2e1911'), (.32, '#321b15'), (.46, '#180e0e'))
    return ink, np.maximum(root, tips)

def paint(brow, lash, eyeline):
    """All textures as {file stem: (colour, alpha or None)}. The arguments are the line art of the face, RGBA in 0..1."""
    return {
        'hair': (paint_hair(), None),
        'hair_map': (paint_hair_map(), None),
        'iris': paint_iris(),
        'eye_light': paint_eye_light(),
        'brow': paint_brow(brow),
        'lash': eyelashes(lash),
        'eyeline': tint_line(eyeline, '#261615', '#623b2b', 1.5),
    }
