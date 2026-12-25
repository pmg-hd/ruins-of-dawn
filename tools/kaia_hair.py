"""Kaia's hair and eyes: golden twin tails down to the knees, fringe, side locks, ribbons and blue irises.

Everything is generated with numpy; no source model is involved. Typical use from build_kaia.py:

    hair = kaia_hair.build(head, skin_pos, skin_tri)     # geometry, joints and springs
    for joint in hair.joints: rig.add(joint.name, joint.parent, joint.pos)
    for part in hair.parts:   joints are names in `part.bones`, so map them to rig indices with `part.joint_ids(rig.index)`
    images = kaia_hair.paint(brow, lash, eyeline)        # {file stem: (rgb 0..1, alpha 0..1 or None)}

Metres, Y up, facing +Z, her left is +X. Joints have no rest rotation.

How it is made: a cap of strands combed from a centre parting to two tie points, plus locks. A lock is a closed crescent tube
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

    def weights(self, points, name, fade=0.02):
        """(joints, weights) for points running along a chain: two neighbours each, changing over smoothly at every joint."""
        first, cuts, at = self.lines[name]
        seg = np.diff(at, axis=0)
        rel = points[:, None] - at[None, :-1]
        k = np.clip((rel * seg).sum(-1) / (seg ** 2).sum(-1), 0, 1)
        gap = np.linalg.norm(rel - k[..., None] * seg, axis=-1)
        i = gap.argmin(1)
        s = cuts[i] + k[np.arange(len(points)), i] * (cuts[i + 1] - cuts[i])
        # The strand does not turn back, so neither may the weights.
        s = np.maximum.accumulate(s)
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

LONG, SHORT, CLUMPS = 6, 4, 30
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

TIE = (117, 27)     # azimuth and elevation of the left tie

# Border of the left half of the cap: parting from the forehead to the nape, then the hairline back to the forehead, where it
# stays high enough to hide under the roots of the fringe.
CAP_BORDER = ((0, 47), (0, 58), (0, 70), (0, 90), (180, 70), (180, 48), (180, 25), (180, 0), (180, -25), (180, -46), (163, -49), (146, -45),
              (130, -30), (121, -12), (116, 4), (103, 15), (90, 20), (79, 15), (70, 5), (61, 15), (51, 25), (41, 35), (28, 43), (14, 47), (0, 47))
PARTING_END = 9     # index of the nape in CAP_BORDER

def hairline():
    """The border as directions, and how far along it (0..1) each of them is."""
    fine = unit(curve(np.array([direction(*p) for p in CAP_BORDER]), 900))
    return fine, arc(fine) / arc(fine)[-1]

def parting(elevation, back):
    """Sideways wander of the parting, in metres: a soft zigzag that starts behind the fringe."""
    along = np.where(back, 180 - elevation, elevation)
    wave = np.arcsin(np.sin(np.radians(along * 9))) * 2 / np.pi
    return 0.0050 * wave * smooth(65, 85, along) * smooth(225, 205, along)

def cap(out, skull):
    """Hair combed over the skull, from the parting and the hairline to each tie."""
    fine, length = hairline()
    split = length[np.linalg.norm(fine - direction(*CAP_BORDER[PARTING_END]), axis=1).argmin()]
    edges, per = clump_edges(), 3
    u = np.concatenate([np.linspace(a, b, per, endpoint=False) for a, b in zip(edges, edges[1:])] + [[1.0]])
    hump = np.array(([-0.6, 0.45, 0.45] * CLUMPS) + [-0.6])
    v = np.linspace(0, 1, 10) ** 1.3
    start = np.stack([np.interp(u, length, fine[:, k]) for k in range(3)], 1)
    middle = (u <= split) | (u >= 1)
    start[middle, 0] = 0
    start = unit(start)
    on_part = smooth(split + 0.02, split - 0.02, u) * smooth(0, 0.01, u)
    elevation = np.degrees(np.arcsin(start[:, 1]))
    wander = parting(elevation, start[:, 2] < 0) * middle
    for sign in (1, -1):
        # Work on the left side; the parting is shared, so it wanders the other way on the mirrored one.
        begin = start.copy()
        begin[:, 0] += sign * wander / 0.12
        begin = unit(begin)
        grid, sphere, lift = cap_side(skull, begin, v, hump, on_part)
        rows, cols = lift.shape
        i, k = np.meshgrid(np.arange(rows - 1), np.arange(cols - 1), indexing='ij')
        a = (i * cols + k).ravel()
        tri = np.concatenate([np.stack([a, a + cols, a + cols + 1], 1), np.stack([a, a + cols + 1, a + 1], 1)])
        flat, round_ = grid.reshape(-1, 3), sphere.reshape(-1, 3)
        nrm = face_normals(flat, tri)
        if (nrm * round_).sum() < 0: tri, nrm = tri[:, ::-1], -nrm
        # First and last column are the same strand.
        nrm = nrm.reshape(rows, cols, 3)
        nrm[:, 0] = nrm[:, -1] = unit(nrm[:, 0] + nrm[:, -1])
        calm = lerp(0.95, 0.5, smooth(0, 0.25, v))[:, None] * on_part + 0.5 * (1 - on_part)
        nrm = unit(lerp(nrm, sphere, calm[..., None])).reshape(-1, 3)
        x0, y0, x1, y1 = CAP_CELL
        uv = np.stack(np.broadcast_arrays(lerp(x0, x1, u)[None], lerp(y0, y1, v)[:, None]), -1).reshape(-1, 2)
        flip = np.array((sign, 1, 1))
        rigid = np.zeros((len(flat), 1), int), np.ones((len(flat), 1))
        out.add(flat * flip, nrm * flip, uv, *rigid, tri[:, ::sign], round_ * flip, 0.7 * smooth(0.0, 0.2, np.repeat(v, cols)))

def cap_side(skull, start, v, hump, on_part):
    """Rows of points from `start` (directions on the border) to a small ring around the left tie."""
    tie = direction(*TIE)
    end = unit(tie + unit(start - tie * (start @ tie)[:, None]) * 0.13)
    # Shortest way over the sphere, sagging a little under its own weight.
    angle = np.arccos(np.clip((start * end).sum(1), -1, 1))[None, :, None]
    k = v[:, None, None]
    dirs = (np.sin((1 - k) * angle) * start + np.sin(k * angle) * end) / np.sin(angle)
    dirs[..., 1] -= 0.05 * np.sin(np.pi * v)[:, None] * smooth(0.2, 1.0, angle[..., 0] / 1.6)
    dirs = unit(dirs)
    # The parting is a shallow groove; along the hairline every strand leaves the skin at its own spot.
    skin = -0.0035 + 0.0170 * smooth(0, 0.22, v)[:, None]
    groove = 0.0085 + 0.0075 * smooth(0, 0.20, v)[:, None]
    rise = smooth(0, 0.18, v)[:, None]
    lift = lerp(skin, groove, on_part[None]) + 0.010 * smooth(0.62, 1.0, v)[:, None]
    lift = lift + 0.0026 * hump[None] * lerp(lerp(1.3, 1, rise), rise, on_part[None]) * smooth(0.92, 0.55, v)[:, None]
    grid = skull.centre + dirs * (skull.radius(dirs.reshape(-1, 3)).reshape(dirs.shape[:2]) + lift)[..., None]
    return grid, dirs, lift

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
    ('fringeR', 0.0150, ((-6, 73, .004), (-14, 52, .011), (-17, 37, .013), (-17, 25, .012))),
    # Over layer: five large shapes.
    ('fringeC', 0.0190, ((4, 76, .006), (11, 58, .019), (14, 40, .025), (11, 20, .024), (5, 3, .019), (-1, -10, .015), (-5.5, -18, .012))),
    ('fringeR', 0.0200, ((-5, 75, .006), (-18, 57, .019), (-26, 39, .025), (-29, 20, .024), (-27, 4, .020), (-20, -8, .015))),
    ('fringeL', 0.0200, ((9, 74, .006), (25, 55, .019), (33, 37, .025), (35, 18, .024), (32, 3, .020), (24, -8, .015))),
    ('fringeL', 0.0195, ((15, 70, .006), (39, 51, .019), (50, 32, .025), (55, 12, .025), (56, -7, .021), (52, -24, .015))),
    ('fringeR', 0.0195, ((-13, 70, .006), (-38, 51, .019), (-50, 32, .025), (-56, 12, .025), (-57, -8, .021), (-52, -27, .015))),
    # Accents.
    ('fringeC', 0.0085, ((-1, 76, .006), (-5, 58, .019), (-9, 38, .026), (-13, 18, .025), (-14, 0, .020), (-11, -11, .016))),
    ('fringeL', 0.0065, ((12, 72, .006), (32, 53, .020), (42, 34, .028), (45, 16, .028), (44, 1, .024), (39, -8, .019))),
)

def fringe(out, skull, bones):
    for name, az in (('fringeC', 1), ('fringeL', 34), ('fringeR', -33)):
        line = np.array([skull.at(az * k, e, 0.02) for k, e in ((0.85, 48), (1, 30), (1, 12), (0.92, -3))])
        bones.chain(name, curve(line, 24), 2, **FRINGE_SPRING)
    for i, (chain, half, stops) in enumerate(FRINGE):
        path = curve([skull.at(*s) for s in stops], 12 if i < HIDDEN else 18)
        t = np.linspace(0, 1, len(path))
        away = unit(path - skull.centre)
        width = half * profile(t, (0, 0.55), (0.3, 1.0), (0.48, 0.98), (0.68, 0.66), (0.85, 0.30), (1, 0.0))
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
        main = path((18, 62, .007), (48, 42, .020), (62, 20, .021), p(.108, -.02, .046), p(.099, -.085, .055), p(.086, -.14, .066), p(.083, -.205, .073))
        bones.chain(name, main[5:], 4, **SIDE_SPRING)
        locks = (
            (main, 0.0150, 0),
            (path((24, 58, .006), (60, 38, .015), (74, 18, .015), p(.111, -.018, .024), p(.106, -.070, .030), p(.099, -.110, .040), p(.104, -.155, .050)), 0.0140, 1),
            (path((16, 60, .008), (45, 41, .022), (57, 20, .023), p(.100, -.025, .062), p(.092, -.065, .067), p(.087, -.098, .069), p(.090, -.125, .073)), 0.0085, 2),
        )
        for k, (line, half, cell) in enumerate(locks):
            t = np.linspace(0, 1, len(line))
            away = unit((line - c) * (1, 0.35, 1))
            width = half * profile(t, (0, 0.65), (0.25, 1.05), (0.45, 0.95), (0.7, 0.58), (0.86, 0.28), (1, 0.0))
            thick = 0.0065 * profile(t, (0, 0.6), (0.4, 1), (0.8, 0.8), (1, 0.05))
            ink = profile(t, (0, 0.2), (0.3, 0.75), (0.8, 0.65), (1, 0.3))
            sweep(out, line, away, width, thick, short_cell(cell + (sign < 0)), bones.weights(line, name), 7, (away, 0.4), ink)

# ---------------------------------------------------------------- shape: twin tails

# Tuned so that a limb caught in a tail does not part its chains; less damping looks livelier but tears them.
TAIL_SPRING = dict(stiffness=(40, 30), damping=12, gravity=20, radius=(0.034, 0.026), air=1.2, limit=0.24, carry=0.74)
TAIL_JOINTS = 10

# Axis of the left tail from the tie, relative to it: over the shoulder, in at the waist, out at the thigh, in below the knee.
TAIL_AXIS = ((0, 0, 0), (.030, .030, -.014), (.072, .028, -.034), (.112, -.032, -.052), (.132, -.150, -.070), (.124, -.310, -.100),
             (.110, -.480, -.150), (.132, -.660, -.212), (.174, -.840, -.236), (.200, -1.000, -.222), (.184, -1.140, -.194), (.146, -1.240, -.176))
# Radius of the whole tail along it: full right after the tie.
TAIL_RADIUS = ((0, .012), (.04, .026), (.09, .045), (.18, .066), (.30, .069), (.48, .056), (.62, .056), (.78, .046), (.90, .030), (1, .014))

# (angle around the axis, distance from it, half width, end, bend). Angle 0 is out from the body, 90 is forward.
TAIL_LOCKS = (
    (0, .00, .034, .74, 0.0),        # core
    # Main locks: broad, they carry the length and end in a few large curved points.
    (4, .56, .037, 1.00, 1.0), (76, .56, .036, .90, -1.0), (150, .54, .034, .80, 1.1), (222, .54, .034, .95, -1.0), (292, .56, .036, .84, 1.1),
    # Short layers on top: every one ends at its own height and breaks the outline.
    (40, .88, .028, .66, 1.3), (115, .84, .024, .54, -1.2), (255, .86, .027, .73, -1.3), (330, .90, .027, .57, 1.2),
    # One loose strand on the outer edge.
    (14, 1.04, .0125, .80, -1.7),
)

def tail_frame(axis):
    """Directions out of the body and forward, perpendicular to the axis at every point."""
    ahead = unit(np.gradient(axis, axis=0))
    front = np.array((0.25, 0, 1.0))
    front = unit(front - (ahead @ front)[:, None] * ahead)
    return np.cross(front, ahead) * -1, front

def tails(out, skull, bones):
    """Two long tails, each a bundle of overlapping locks around three spring chains."""
    root = skull.at(*TIE, 0.020)
    rng = np.random.default_rng(12)
    for sign, name in ((1, 'tailL'), (-1, 'tailR')):
        flip = np.array((sign, 1, 1))
        axis = curve(root + np.array(TAIL_AXIS), 160)
        s = np.linspace(0, 1, len(axis))
        radius = profile(s, *TAIL_RADIUS)
        side, front = tail_frame(axis)
        def around(angle, share):
            a = np.radians(angle)
            return side * np.cos(a)[:, None] + front * np.sin(a)[:, None], share * radius
        # Chains at 0, 120 and 240 degrees, inside the volume. They start past the crest: the arch at the tie follows the head.
        # They stay apart down to the tip, where the locks fan out.
        for k in range(3):
            way, reach = around(np.full(len(s), 120.0 * k), 0.5)
            line = axis + way * np.maximum(reach, 0.026)[:, None]
            falls = unit(np.gradient(line, axis=0))[:, 1] < -0.35
            bones.chain(f'{name}{k}', line[falls.argmax():] * flip, TAIL_JOINTS, 1.12, k > 0, **TAIL_SPRING)
        for k, (angle, share, half, end, bend) in enumerate(TAIL_LOCKS):
            angle += rng.uniform(-6, 6)
            end = min(1.0, end + rng.uniform(-0.03, 0.03))
            q = s / end
            # Locks wind slowly around the axis and leave it at the tip.
            way, reach = around(angle + 30 * s + 16 * np.sin(5 * s + k), share)
            lift = reach * (1 + 0.8 * smooth(0.62, 1.05, q) * (share > 0)) + 0.010 * abs(bend) * smooth(0.6, 1, q)
            across = np.cross(way, unit(np.gradient(axis, axis=0)))
            # A long S that grows towards the end and flicks the point sideways.
            wave = 0.046 * bend * np.sin(2 * np.pi * (1.15 * q + 0.05)) * smooth(0.15, 0.9, q)
            line = axis + way * lift[:, None] + across * wave[:, None]
            t = np.linspace(0, 1, 16 if k == 0 else 30 if end > 0.75 else 24)
            # Shorter steps over the arch at the tie, where it bends most, and along the pointed end.
            pace = profile(t, (0, 0.35), (0.3, 0.4), (0.6, 1.6), (0.8, 1.5), (1, 0.6))
            at = end * np.cumsum(np.append(0, (pace[1:] + pace[:-1]) / 2))
            at *= end / at[-1]
            t = at / end
            pick = lambda a: np.stack([np.interp(at, s, a[:, q]) for q in range(3)], 1)
            path, away = pick(line) * flip, unit(pick(way)) * flip
            width = half * profile(t, (0, 0.38), (0.08, 0.75), (0.2, 1.05), (0.45, 1.12), (0.66, 1.05), (0.82, 0.74), (0.93, 0.34), (1, 0.0))
            thick = width * profile(t, (0, 0.7), (0.3, 0.5), (0.8, 0.5), (1, 0.6))
            if k == 0: away = np.broadcast_to(np.array((sign, 0, 0.3)), path.shape)
            low = int((angle % 360) // 120)
            share_next = smooth(0.15, 0.85, (angle % 360) / 120 - low)
            first, second = (bones.weights(path, f'{name}{q % 3}') for q in (low, low + 1))
            ink = profile(t, (0, 0.5), (0.2, 1), (0.7, 0.85), (1, 0.25))
            sides = 7 if 0 < share < 0.8 else 6
            sweep(out, path, away, width, thick, long_cell(k), mix(first, second, share_next), sides, (unit(pick(way)) * flip, 0.35), ink)

# ---------------------------------------------------------------- shape: loose strands and ribbons

def loose_strands(out, skull, bones):
    """Smooth short locks behind the ears and a fine strand along each side lock."""
    c = skull.centre
    for sign, side in ((1, 'sideL'), (-1, 'sideR')):
        f = np.array((sign, 1, 1))
        for half, sides, points in (
            (0.0052, 7, [skull.at(sign * 134, -16, .004), skull.at(sign * 133, -32, .009), c + f * (.066, -.088, -.060), c + f * (.058, -.118, -.050), c + f * (.061, -.143, -.040)]),
            (0.0024, 3, [skull.at(sign * 58, 34, .018), skull.at(sign * 66, 10, .028), c + f * (.116, -.050, .052), c + f * (.112, -.100, .072), c + f * (.121, -.135, .080)]),
        ):
            path = curve(points, 14)
            t = np.linspace(0, 1, len(path))
            away = unit((path - c) * (1, 0.3, 1))
            width = half * profile(t, (0, 0.8), (0.35, 1), (0.7, 0.6), (1, 0.0))
            rigid = np.zeros((len(path), 1), int), np.ones((len(path), 1))
            sweep(out, path, away, width, width * 0.6, short_cell(1), rigid if sides == 7 else bones.weights(path, side), sides, (away, 0.5), 0.4)

RIBBON_SPRING = dict(stiffness=(80, 50), damping=14, gravity=22, radius=0.012, air=6, limit=0.6)
SILK, KNOT = (0.02, 0.02, 0.98, 0.98), (0.04, 0.4, 0.12, 0.6)

def ribbons(out, skull, bones):
    """Turquoise bow with golden borders around each tie, with two loose ends."""
    tie = skull.at(*TIE, 0.030)
    axis = unit(np.array((0.86, 0.30, -0.40)))      # the tail leaves this way
    up = unit(np.array((0, 1.0, 0)) - axis * axis[1])
    front = np.cross(up, axis) * -1
    if front[2] < 0: front = -front
    for sign, name in ((1, 'ribbonL'), (-1, 'ribbonR')):
        flip = np.array((sign, 1, 1))
        head = lambda n: (np.zeros((n, 1), int), np.ones((n, 1)))
        place = lambda x, y, z: (tie + front * x + up * y + axis * z)
        # Band around the stem.
        a = np.linspace(0, 2 * np.pi, 15)
        ring = np.stack([place(0.0245 * np.cos(q), 0.0245 * np.sin(q), 0.0) for q in a])
        away = unit(ring - tie)
        sweep(out, ring * flip, away * flip, np.full(15, 0.0115), np.full(15, 0.0035), SILK, head(15), 6, None, 0.8, closed_tip=False)
        # The bow sits on the front of the tie, turned outwards.
        knot = place(0.030, 0.004, 0.000)
        look = unit(front * 0.95 + axis * 0.30 + up * 0.1)
        right = unit(np.cross(up, look))
        lay = lambda x, y, z: knot + right * x + up * y + look * z
        for way, tilt in ((1, 0.35), (-1, 0.30)):
            t = np.linspace(0, 1, 13)
            q = t * 2 * np.pi
            reach = 0.050 * (1 - np.cos(q)) / 2
            open_ = 0.017 * np.sin(q) * (0.5 + 0.5 * (1 - np.cos(q)) / 2)
            loop = np.stack([lay(way * r, r * tilt * 1.1 + o * 0.35, 0.004 + o) for r, o in zip(reach, open_)])
            centre = lay(way * 0.028, 0.012, 0.004)
            width = lerp(0.007, 0.0165, np.sin(np.pi * t) ** 0.8)
            tangent = unit(np.gradient(loop, axis=0))
            normal = np.cross(tangent, up)
            normal *= np.sign((normal * (loop - centre)).sum(1, keepdims=True) + 1e-9)
            sweep(out, loop * flip, normal * flip, width, np.full(13, 0.0016), SILK, head(13), 6, None, 0.8, closed_tip=False)
        # Loose ends.
        for k, (x, turn) in enumerate(((0.012, 1), (-0.010, -1))):
            drop = [lay(0, 0, 0.002), lay(x, -0.030, 0.012), lay(x * 1.8, -0.075, 0.014), lay(x * 2.3 + 0.004 * turn, -0.125, 0.010), lay(x * 3.0, -0.172, 0.016)]
            path = curve(drop, 12)
            t = np.linspace(0, 1, 12)
            chain = bones.chain(f'{name}{k}', path * flip, 3, **RIBBON_SPRING)
            normal = np.broadcast_to(look + right * 0.35 * turn, path.shape)
            width = profile(t, (0, 0.006), (0.3, 0.0100), (0.8, 0.0135), (1, 0.0145))
            sweep(out, path * flip, normal * flip, width, np.full(12, 0.0014), SILK, bones.weights(path * flip, chain), 6, None, 0.8, closed_tip=False, cut=0.9 * turn)
        # Golden knot.
        q = np.linspace(-1, 1, 7)
        bead = np.stack([lay(0, 0.013 * z, 0.006) for z in q])
        round_ = np.sqrt(np.clip(1.05 - q ** 2, 0, 1))
        sweep(out, bead * flip, np.broadcast_to(look * flip, bead.shape), 0.0105 * round_, 0.0075 * round_, KNOT, head(7), 6, None, 0.8, closed_tip=False)

# ---------------------------------------------------------------- entry point

def build(head, skin_pos, skin_tri):
    """Hair for a head joint at `head`. The skin (face and body in one list) gives the shape of the skull."""
    skull, bones = Skull(head, skin_pos, skin_tri), Bones()
    hair, ribbon = Builder('hair', bones), Builder('ribbon', bones)
    cap(hair, skull)
    fringe(hair, skull, bones)
    side_locks(hair, skull, bones)
    tails(hair, skull, bones)
    loose_strands(hair, skull, bones)
    ribbons(ribbon, skull, bones)
    return Hair([hair.part(), ribbon.part()], bones.joints, bones.chains)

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

ROOT, GOLD, LIGHT, TIP = '#f6cf8c', '#ffe4aa', '#fff0c8', '#fffae8'
SHADE, LINE = '#f2c988', '#c99a58'

def strokes(u, v, rng, count, width, soft, span=(0.25, 0.9)):
    """Coverage of tapered strands that run along v. Each starts and ends somewhere, with a crisp border of `soft`."""
    out = np.zeros_like(u)
    for _ in range(count):
        x, w = rng.random(), width * rng.uniform(0.5, 1.3)
        size = rng.uniform(*span)
        a = rng.uniform(-0.25, 1.05 - size * 0.6)
        t = (v - a) / size
        body = np.clip(1 - np.abs(2 * t - 1) ** 2.2, 0, 1)
        path = x + 0.02 * np.sin(v * rng.uniform(2, 5) + rng.uniform(0, 6))
        out = np.maximum(out, smooth(soft, -soft, np.abs(u - path) - w * body) * (body > 0))
    return out

def paint_lock(w, h, seed, long, depth=1.0):
    """One lock: v from the root to the tip. `depth` scales the dark borders."""
    rng = np.random.default_rng(seed)
    u, v = pixel_grid(w, h)
    soft = 1.1 / w
    c = ramp(v, (0, ROOT), (0.08, GOLD), (0.40, GOLD), (0.66, LIGHT), (0.92, TIP)) if long else \
        ramp(v, (0, ROOT), (0.25, GOLD), (0.65, LIGHT), (1, TIP))
    # Few broad strands on the long locks: fine parallel lines turn to noise in the distance.
    broad, shades, lines, glints = (3, 2, 2, 2) if long else (5, 4, 4, 4)
    wide = 1.5 if long else 1.0
    c = lerp(c, rgb(LIGHT), (0.60 * strokes(u, v, rng, broad, 0.075 * wide, soft * 2, (0.5, 1.1)))[..., None])
    c = lerp(c, rgb(SHADE), (0.50 * strokes(u, v, rng, shades, 0.040 * wide, soft * wide, (0.45, 1.0)))[..., None])
    c = lerp(c, rgb(LINE), (0.55 * strokes(u, v, rng, lines, 0.0095, soft, (0.30, 0.6)))[..., None])
    c = lerp(c, rgb('#fff8e2'), (0.75 * strokes(u, v, rng, glints, 0.0110 * wide, soft, (0.25, 0.6)))[..., None])
    # Dark borders separate a lock from the ones below it.
    edge = np.minimum(u, 1 - u) + 0.02 * np.sin(v * 23 + seed) * np.sin(v * 7)
    c = lerp(c, rgb(SHADE), (0.60 * depth * smooth(0.13, 0.07, edge) * lerp(1, 0.55, v))[..., None])
    c = lerp(c, rgb(LINE), (0.45 * depth * smooth(0.05, 0.025, edge) * lerp(1, 0.6, v))[..., None])
    root = smooth(0.08, 0.0, v)
    return lerp(c, c * rgb('#eecb98'), (0.55 * root)[..., None])

def paint_cap(w, h):
    """Strands from the border (v = 0) to the tie (v = 1), one painted lock per clump."""
    u, v = pixel_grid(w, h)
    edges = clump_edges()
    out = np.zeros((h, w, 3))
    for k, (a, b) in enumerate(zip(edges, edges[1:])):
        x0, x1 = (int(round(q * w)) for q in (a, b))
        out[:, x0:x1] = paint_lock(x1 - x0, h, 100 + k, False, 0.65)
    tone = ramp(v, (0, '#f3cc88'), (0.05, '#fee0a2'), (0.45, '#ffecbc'), (0.8, '#fde0a4'), (1, '#efc582'))
    base = ramp(v, (0, ROOT), (0.25, GOLD), (0.65, LIGHT), (1, TIP))
    # The temples lie in the shade of the locks before them.
    fine, length = hairline()
    height, ahead = (np.interp(u, length, fine[:, k]) for k in (1, 2))
    temple = smooth(0.62, 0.35, height) * smooth(-0.25, 0.05, ahead) * smooth(0.75, 0.35, v)
    return lerp(out / base * tone, out / base * tone * rgb('#e2b183'), temple[..., None]).clip(0, 1)

def ring_lock(w, h, seed, strands):
    """How far the ring of light reaches down each strand of a lock, 0..1: pointed, at irregular heights."""
    rng = np.random.default_rng(seed)
    u = (np.arange(w) + 0.5) / w
    edges = np.concatenate([[0], np.cumsum(rng.uniform(0.5, 1.5, strands))])
    k = np.searchsorted(edges / edges[-1], u) - 1
    inside = (u * edges[-1] - edges[k]) / np.diff(edges)[k]
    reach = rng.uniform(0.35, 1.0, strands)[k] * (1 - np.abs(2 * inside - 1) ** 1.6)
    return np.broadcast_to(reach[None, :, None], (h, w, 3))

def ring_cap(w, h):
    x = np.round(clump_edges() * w).astype(int)
    return np.concatenate([ring_lock(b - a, h, 200 + k, 3) for k, (a, b) in enumerate(zip(x, x[1:]))], 1)

def paint_hair_map(size=512):
    return atlas(size, np.zeros(3), lambda i: lambda w, h: ring_lock(w, h, 60 + i, 5), lambda i: lambda w, h: ring_lock(w, h, 80 + i, 5), ring_cap)

def paint_hair(size=2048):
    return atlas(size, rgb(GOLD), lambda i: lambda w, h: paint_lock(w, h, 10 + i, True), lambda i: lambda w, h: paint_lock(w, h, 40 + i, False), paint_cap)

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

def paint_ribbon(size=256):
    """u runs across the ribbon: golden borders on turquoise silk. Half transparent texels are metal."""
    u, v = pixel_grid(size, size)
    sheen = 0.5 + 0.5 * np.cos((u - 0.42) * 7)
    c = lerp(rgb('#1597ae'), rgb('#48d6d9'), (smooth(0.1, 0.95, sheen))[..., None])
    edge = np.minimum(u, 1 - u)
    c = lerp(c, rgb('#0f7f9c'), (0.7 * smooth(0.20, 0.17, edge))[..., None])
    gold = ramp(edge / 0.17, (0, '#c98a35'), (0.45, '#ffe49a'), (1, '#dda545'))
    metal = edge < 0.17
    return np.where(metal[..., None], gold, c), 1 - 0.5 * metal

# ---------------------------------------------------------------- eyes

# Layout shared by every VRoid face: two irises on a 2:1 sheet.
EYE_RADIUS = np.array((0.1148, 0.258))

def eye_space(w, h):
    """Coordinates where each iris is the unit circle, x right and y down."""
    x, y = pixel_grid(w, h)
    return ((x + 0.0005) % 0.5 - 0.25) / EYE_RADIUS[0], (y - 0.5) / EYE_RADIUS[1]

def paint_iris(w=1024, h=512):
    """Sapphire under the lid, sky blue at the bottom, round pupil. Returns colour and alpha."""
    x, y = eye_space(w, h)
    r, turn = np.hypot(x, y), np.arctan2(y, x)
    c = ramp((y + 1) / 2, (0.0, '#10318f'), (0.30, '#1b50c8'), (0.52, '#2f7fee'), (0.76, '#5cb2ff'), (1.0, '#a5dcff'))
    rng = np.random.default_rng(3)
    rays = np.zeros_like(r)
    for _ in range(46):
        a, wide, long = rng.uniform(-np.pi, np.pi), rng.uniform(0.012, 0.035), rng.uniform(0.62, 0.92)
        off = np.abs((turn - a + np.pi) % (2 * np.pi) - np.pi)
        rays = np.maximum(rays, smooth(wide, wide * 0.4, off * lerp(1.6, 0.8, r)) * smooth(0.36, 0.5, r) * smooth(long, long - 0.12, r))
    c = lerp(c, c * 0.72 + rgb('#0c2f9a') * 0.12, (0.55 * rays * smooth(0.9, -0.4, y))[..., None])
    c = lerp(c, rgb('#d8f1ff'), (0.38 * rays * smooth(0.0, 0.8, y))[..., None])
    glow = np.exp(-((x / 0.58) ** 2 + ((y - 0.62) / 0.27) ** 2))
    c = lerp(c, rgb('#c4e8ff'), (0.70 * glow)[..., None])
    c = lerp(c, rgb('#0a1f63'), (0.96 * smooth(0.415, 0.375, np.hypot(x, y)))[..., None])
    halo = np.exp(-((r - 0.45) / 0.035) ** 2) * smooth(-0.2, 0.6, y)
    c = lerp(c, rgb('#8fd0ff'), (0.55 * halo)[..., None])
    c = lerp(c, rgb('#0d2470'), (0.94 * smooth(0.84, 0.95, r))[..., None])
    c = lerp(c, rgb('#0b1f66'), (0.62 * smooth(-0.30, -0.80, y))[..., None])
    return c, smooth(1.02, 0.985, r)

def paint_eye_light(w=1024, h=512):
    """White reflections: a large one under the lid and two small ones opposite."""
    x, y = eye_space(w, h)
    def dot(cx, cy, rx, ry, tilt=0.0):
        p, q = x - cx, y - cy
        p, q = p * np.cos(tilt) + q * np.sin(tilt), q * np.cos(tilt) - p * np.sin(tilt)
        return smooth(1.06, 0.92, np.hypot(p / rx, q / ry))
    a = np.maximum.reduce([dot(-0.36, -0.44, 0.27, 0.21, -0.35), dot(0.40, 0.46, 0.13, 0.11), dot(0.18, 0.66, 0.06, 0.05)])
    return np.ones((h, w, 3)), a

def tint_line(art, dark, light, gamma=1.3):
    """Greyscale line art (RGBA 0..1) to final colours, keeping its alpha."""
    return lerp(rgb(dark), rgb(light), art[..., :1] ** gamma), art[..., 3]

def paint_brow(art):
    """Golden brown, thinned from below."""
    alpha = np.minimum(art[..., 3], np.roll(art[..., 3], -9, 0))
    return np.broadcast_to(rgb('#a5713f'), art[..., :3].shape), alpha

def paint(brow, lash, eyeline):
    """All textures as {file stem: (colour, alpha or None)}. The arguments are the line art of the face, RGBA in 0..1."""
    return {
        'hair': (paint_hair(), None),
        'hair_map': (paint_hair_map(), None),
        'ribbon': paint_ribbon(),
        'iris': paint_iris(),
        'eye_light': paint_eye_light(),
        'brow': paint_brow(brow),
        'lash': tint_line(lash, '#2a1613', '#6b4230'),
        'eyeline': tint_line(eyeline, '#2a1613', '#8a5a44'),
    }
