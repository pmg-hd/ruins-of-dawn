"""The field vest: a separate garment over a cotton top.

Unlike the other patterns, nothing here is painted to look like a jacket. The
vest is laid out as a grid, pulled taut over the body, and finished with a
lining, piping, collar and pockets. From the belt down Kaia keeps the shorts,
case and boots of the expedition model, with their original texture.
"""
import numpy as np
from PIL import Image

import kaia_clothes as k
from kaia_clothes import SAND, SKIN, TWILL, METAL, curve, s, smooth_normals, unit

SHELL, FACING, LINING, PIPING = '7d8459', '697049', '4b5138', '555c3e'
THREAD, COTTON, TRIM = 'b3b083', 'f3eee2', 'dcd4c4'
HEM, PIT, FOLD = 1113., 1256., 1322.   # bottom edge, lowest point of the armhole, turn over the shoulder
CLEAR = 5.5                            # room for the top, in millimetres
FRONT, UNDER, BACK, LOW, HIGH = 14, 6, 17, 16, 13
TOP_HEM = 1107.


def neckline(x):
    return 1296 + .030 * x**2


def armhole(y):
    return curve(y, (1214, 150), (1236, 122), (1270, 108), (1310, 100), (1335, 95), (1369, 82), (1398, 72))


def relax(form):
    """Iron out the moulded band, side buckles and straps of the halter."""
    p = form.pos * 1000
    _, ids = np.unique(np.round(p, 3), axis=0, return_inverse=True)
    ids = ids.ravel()
    e = np.vstack([form.tri[:, [0, 1]], form.tri[:, [1, 2]], form.tri[:, [2, 0]]])
    links = np.unique(np.vstack([ids[e], ids[e[:, ::-1]]]), axis=0)
    total = np.maximum(1, np.bincount(links[:, 0], minlength=ids.max()+1))[:, None]
    q = np.zeros((ids.max()+1, 3))
    q[ids] = p
    x, y, z = q.T.copy()
    arm = np.zeros(len(q))
    arm[ids] = form.arm
    mask = (1-arm) * np.maximum(s(1104, 1128, y)*s(1238, 1206, y), .5*s(-5, -30, z)*s(1104, 1128, y)*s(1352, 1326, y)*s(112, 92, abs(x)))
    for n in range(50):
        mean = np.zeros_like(q)
        np.add.at(mean, links[:, 0], q[links[:, 1]])
        # Alternate signs so that ridges go and the girth stays.
        q += (mean/total - q) * mask[:, None] * (.62 if n % 2 == 0 else -.56)
    return q[ids]


def under(form):
    """Cotton bridges the hollows a moulded halter follows."""
    p = relax(form)
    q = p.copy()
    x, y, z = p.T
    body = form.arm[form.tri].mean(1) < .5
    tri = form.tri[body]
    xs, ys = np.arange(-140, 141, 4.), np.arange(1092, 1349, 4.)
    depth = np.full((len(ys), len(xs)), np.nan)
    a, b, c = p[tri].transpose(1, 0, 2)
    for i, j in np.ndindex(depth.shape):
        px, py = xs[j], ys[i]
        d = (b[:, 1]-c[:, 1])*(a[:, 0]-c[:, 0]) + (c[:, 0]-b[:, 0])*(a[:, 1]-c[:, 1])
        d = np.where(abs(d) < 1e-9, np.inf, d)
        u = ((b[:, 1]-c[:, 1])*(px-c[:, 0]) + (c[:, 0]-b[:, 0])*(py-c[:, 1])) / d
        v = ((c[:, 1]-a[:, 1])*(px-c[:, 0]) + (a[:, 0]-c[:, 0])*(py-c[:, 1])) / d
        hit = (u >= 0) & (v >= 0) & (u+v <= 1) & np.isfinite(d)
        if hit.any():
            depth[i, j] = (u*a[:, 2] + v*b[:, 2] + (1-u-v)*c[:, 2])[hit].max()
    missing = np.isnan(depth)
    surface = np.where(missing, -60, depth)
    target = surface.copy()
    # Taut from one side to the other, never tighter than the body.
    for row in target:
        hull = []
        for j in range(len(xs)):
            while len(hull) > 1 and ((row[hull[-1]]-row[hull[-2]])*(xs[j]-xs[hull[-2]])
                                     <= (row[j]-row[hull[-2]])*(xs[hull[-1]]-xs[hull[-2]])):
                hull.pop()
            hull.append(j)
        row += .74 * (np.interp(xs, xs[hull], row[hull]) - row)
    # Falls from the fullest point and settles on the waist.
    for i in range(len(ys)-2, -1, -1):
        target[i] = np.maximum(target[i], target[i+1] - 4*.52)
    for _ in range(5):
        e = np.pad(target, 1, mode='edge')
        target = np.maximum((e[1:-1, 1:-1]*2 + e[:-2, 1:-1] + e[2:, 1:-1] + e[1:-1, :-2] + e[1:-1, 2:]) / 6, surface)

    def read(grid):
        fx, fy = ((x-xs[0])/4).clip(0, len(xs)-1.001), ((y-ys[0])/4).clip(0, len(ys)-1.001)
        i, j = fy.astype(int), fx.astype(int)
        fx, fy = fx-j, fy-i
        return ((grid[i, j]*(1-fx) + grid[i, j+1]*fx)*(1-fy) + (grid[i+1, j]*(1-fx) + grid[i+1, j+1]*fx)*fy)

    now, then = read(surface), read(target)
    sunk = now - z
    mask = ((1-form.arm) * s(0, 30, neckline(x)-y+6) * s(1097, 1120, y) * s(136, 112, abs(x))
            * s(64, 40, sunk) * s(-8, 22, z))
    q[:, 2] += (then - .02*np.maximum(0, sunk) - z) * mask
    # The light follows the stretched cloth, not the buckle it covers.
    slope = np.gradient(target, 4.)
    flat = unit(np.column_stack((-read(slope[1]), -read(slope[0]), np.ones(len(p)))))
    normal = smooth_normals(q, form.tri)
    return q, unit(normal + (flat-normal)*s(.3, .9, mask)[:, None])


def dye(attrs, source):
    """Paint the top over the expedition texels in `source`."""
    x, y, z, arm, *_ = attrs.T
    out = source.astype('f8')
    torso = (arm < .5) & (y > 1080) & (y < 1399)
    cloth = torso & (source[:, 3] != SKIN)
    plain = torso & (source[:, 3] == SKIN)
    tone = np.median(out[plain, :3], axis=0)
    # No trace of the halter, its shadow or its buckle.
    clean = s(1088, 1098, y) * torso
    out[:, :3] += (tone - out[:, :3]) * clean[:, None]
    out[cloth & (y > 1090), 3] = SKIN
    low = np.where(z > 0, neckline(x), 1352 + .012*x**2)
    # In the opening of the vest the paint ends under the piping of the sewn front.
    low = np.where((z > 0) & (abs(x) < 58), np.minimum(low, 1331 + .45*np.maximum(abs(x)-36, 0)), low)
    cover = (torso * s(TOP_HEM-.8, TOP_HEM+.8, y) * s(.8, -.8, y-low) * s(.8, -.8, abs(x)-armhole(y)))
    rib = .985 + .015*np.sin(x*1.9)
    colour = k.rgb(COTTON) * rib[:, None]
    edge = np.maximum(s(-8, -7, y-low), s(-8, -7, abs(x)-armhole(y)))
    colour += (k.rgb(TRIM)*1.04 - colour) * edge[:, None] * .6
    out[:, :3] += (colour - out[:, :3]) * cover[:, None]
    out[cover > .5, 3] = TWILL
    return out.round().clip(0, 255).astype('u1')


def probe(t, at, direction):
    """Farthest surface along a ray in any direction. `Tailor.cast` only takes level ones."""
    at, direction = np.asarray(at, 'f8'), np.asarray(direction, 'f8')
    a, b, c = t.pos[t.form.tri].transpose(1, 0, 2)
    e, f = b-a, c-a
    h = np.cross(direction, f)
    det = (e*h).sum(1)
    flat = abs(det) < 1e-6
    det = np.where(flat, 1., det)
    o = at-a
    u = (o*h).sum(1)/det
    q = np.cross(o, e)
    v, d = (q*direction).sum(1)/det, (f*q).sum(1)/det
    for slack in (.01, .1, .4):
        hit = ~flat & (u > -slack) & (v > -slack) & (u+v < 1+slack) & (d > 0) & (d < 260)
        if hit.any():
            return at + direction*d[hit].max()
    raise ValueError(f'nothing at {at} along {direction}')


class Cloth:
    """Left half of the vest, as one welded grid around the armhole."""
    def __init__(self, t):
        self.t = t
        near = abs(t.pos[:, 0]) < 200
        near &= (t.pos[:, 1] > 1060)
        self.skin, self.face = t.pos[near], t.norm[near]
        self.w = t.form.weights[near]
        self.count = 0
        columns = FRONT + UNDER + BACK
        self.low = self.ids(LOW, columns)
        self.front = np.vstack([self.low[-1:, :FRONT], self.ids(HIGH, FRONT)])
        self.back = np.vstack([self.low[-1:, -BACK:], self.ids(HIGH, BACK)])
        # One shoulder seam for both panels.
        self.back[-1, :FRONT] = self.front[-1, ::-1]
        # Welding left some numbers unused.
        grids = (self.low, self.front, self.back)
        used, order = np.unique(np.concatenate([g.ravel() for g in grids]), return_inverse=True)
        cuts = np.cumsum([g.size for g in grids])[:-1]
        self.low, self.front, self.back = (o.reshape(g.shape) for o, g in zip(np.split(order.ravel(), cuts), grids))
        self.count = len(used)
        self.p = np.zeros((self.count, 3))
        self.lay()
        self.link()
        self.settle()

    def ids(self, rows, columns):
        self.count += rows*columns
        return np.arange(self.count-rows*columns, self.count).reshape(rows, columns)

    def lay(self):
        t, p = self.t, self.p
        opening = lambda y: curve(y, (1113, 47), (1200, 54), (1262, 59), (1322, 49), (1350, 44), (1400, 47))
        sleeve = lambda y: curve(y, (1256, 127), (1290, 114), (1322, 108), (1360, 111), (1400, 116))
        for i, y in enumerate(np.linspace(HEM, PIT, LOW)):
            far = probe(t, (0, y, 15), (1, 0, .0001))
            wide = far[0]*.90
            row = [probe(t, (x, y, 15), (0, 0, 1)) for x in np.linspace(opening(y), wide, FRONT)]
            rear = [probe(t, (x, y, 15), (0, 0, -1)) for x in np.linspace(wide, 0, BACK)]
            a, b = [np.arctan2(e[0], e[2]-15) for e in (row[-1], rear[0])]
            side = [probe(t, (0, y, 15), (np.sin(g), 0, np.cos(g))) for g in np.linspace(a, b, UNDER+2)[1:-1]]
            line = np.array(row+side+rear)
            # Cut with room at the hem: it hangs from the bust and the shoulder blades.
            out = line - (0, y, 15)
            hang = s(1235, HEM, y)
            line += unit(out) * (hang * np.where(line[:, 2] > 40, 20, 9))[:, None]
            p[self.low[i]] = line
        for panel, n in ((self.front, FRONT), (self.back, BACK)):
            rear = panel is self.back
            for i in range(1, HIGH+1):
                r = i/HIGH
                for c in range(n):
                    g = c/(n-1)
                    top = 90. if not rear else 90. + 47*s(FRONT-1, n-1, c)
                    rise = (FOLD-PIT) / (FOLD-PIT+75)
                    y = PIT + (FOLD-PIT)*min(1, r/rise)
                    e = max(0, (r-rise)/(1-rise))
                    height = y + 75*e
                    if rear:
                        last = (np.interp(c, (0, FRONT-1, n-1), (sleeve(1400), opening(1400), 0)))
                        x = (1-r)*sleeve(height)*(1-g) + r*last
                        angle = np.radians(180 - e*(180-top))
                    else:
                        x = opening(height) + (sleeve(height)-opening(height))*g
                        angle = np.radians(e*top)
                    if rear and i == HIGH and c < FRONT:
                        continue
                    z = -16 if e else 0
                    p[panel[i, c]] = probe(t, (x, y, z), (0, np.sin(angle), np.cos(angle)))
        # The neckline is highest at the nape, where the collar stands.
        p[self.back[-1, -1]] = probe(t, (0, 1390, -16), (0, 0, -1))

    def link(self):
        quads = []
        for g in (self.low, self.front, self.back):
            quads.append(np.stack([g[:-1, :-1], g[:-1, 1:], g[1:, 1:], g[1:, :-1]], -1).reshape(-1, 4))
        self.quads = np.vstack(quads)
        # Seen from outside the grid runs from the opening to the back, upwards.
        e = np.vstack([self.quads[:, [i, (i+1) % 4]] for i in range(4)])
        e = np.sort(e, 1)
        self.edges, used = np.unique(e, axis=0, return_counts=True)
        rim = self.edges[used == 1]
        centre = np.concatenate([self.low[:, -1], self.back[1:, -1]])
        self.centre = centre
        inner = np.isin(rim, centre).all(1)       # the middle of the back isn't an edge
        rim = rim[~inner]
        self.rim = np.zeros(self.count, bool)
        self.rim[rim] = True
        every = np.vstack([self.edges, self.edges[:, ::-1]])
        every = every[~self.rim[every[:, 0]]]
        self.pairs = np.vstack([every, rim, rim[:, ::-1]])
        self.total = np.maximum(1, np.bincount(self.pairs[:, 0], minlength=self.count))[:, None]
        self.pins = np.array([self.low[0, 0], self.low[0, -1], self.front[-1, 0], self.front[-1, -1], self.back[-1, -1]])

    def mean(self, v):
        r = np.zeros_like(v)
        np.add.at(r, self.pairs[:, 0], v[self.pairs[:, 1]])
        return r / self.total

    def clear(self, p, room):
        d = ((p[:, None] - self.skin[None])**2).sum(-1)
        i = d.argmin(1)
        gap = ((p-self.skin[i]) * self.face[i]).sum(1)
        # In the crease of the armpit the nearest skin can face away from the cloth.
        sound = gap > -12
        return p + self.face[i] * (np.maximum(0, room-gap) * sound)[:, None]

    def mirrored(self, flip):
        """The other half. The scan isn't quite symmetrical: fit it to its own side."""
        p = self.p * flip
        for _ in range(4):
            shift = self.clear(p, CLEAR*.8) - p
            for _ in range(2):
                shift = np.where(np.linalg.norm(shift, axis=1)[:, None] > 0, shift, self.mean(shift))
            p = p + (shift + self.mean(shift)) / 2
        p[self.centre] = self.p[self.centre]
        return p

    def settle(self):
        # Room to move the arm: the cloth stands off the body below the shoulder.
        pit = self.p[self.low[-1, FRONT-2:FRONT+UNDER+2]]
        away = np.sqrt(((self.p[:, None]-pit[None])**2).sum(-1).min(1))
        room = CLEAR + 7*s(62, 8, away)
        p = self.clear(self.p, room)
        for n in range(90):
            pull = self.mean(p) - p
            pull[self.rim] *= .5
            pull[self.pins] = 0
            p = p + pull*.55
            p[self.centre, 0] = 0
            p = self.clear(p, room)
        for _ in range(3):
            pull = self.mean(p) - p
            pull[self.pins] = 0
            p = p + pull*.4
        p[self.centre, 0] = 0
        self.p = p
        self.weights = self.borrow(p)

    def borrow(self, p):
        d = ((p[:, None] - self.skin[None])**2).sum(-1)
        i = np.argsort(d, 1)[:, :6]
        share = 1/(np.take_along_axis(d, i, 1) + 9)
        w = (self.w[i] * (share/share.sum(1, keepdims=True))[:, :, None]).sum(1)
        for _ in range(8):
            w += (self.mean(w) - w)*.5
        # The side hangs from the ribs. Only the shoulder rides with the arm.
        ids = self.t.form.ids
        arms = [i for n, i in ids.items() if n in ('leftUpperArm', 'rightUpperArm', 'leftLowerArm', 'rightLowerArm')]
        loose = w[:, arms] * (.85*s(1345, 1290, p[:, 1]))[:, None]
        w[:, arms] -= loose
        w[:, ids['upperChest']] += loose.sum(1)
        return w / w.sum(1, keepdims=True)


class Panel:
    """A grid of the cloth on one side, read at fractions of its cells."""
    def __init__(self, p, n, w, grid):
        self.v = np.concatenate([p[grid], n[grid], w[grid]], -1)

    def at(self, r, c):
        v = self.v
        r, c = np.broadcast_arrays(np.asarray(r, 'f8'), np.asarray(c, 'f8'))
        i, j = np.minimum(r.astype(int), len(v)-2), np.minimum(c.astype(int), v.shape[1]-2)
        a, b = (r-i)[..., None], (c-j)[..., None]
        m = (v[i, j]*(1-b) + v[i, j+1]*b)*(1-a) + (v[i+1, j]*(1-b) + v[i+1, j+1]*b)*a
        return m[..., :3], unit(m[..., 3:6]), m[..., 6:]


def sheet(t, p, n, w, tri, colour, width=.0, material=TWILL, shade=None):
    """Any mesh, in one swatch."""
    if (colour, material) not in t.swatches:
        t.swatches.append((colour, material))
    i = t.swatches.index((colour, material))
    uv = np.empty((len(p), 2))
    uv[:, 0] = (i+.5)*k.WIDTH/k.SIZE
    uv[:, 1] = (k.SIZE + k.BORDER*(.5 if shade is None else shade))/k.HEIGHT
    t.pieces.append((p, n, uv, w, np.full(len(p), width), tri))


def patch(t, panel, rows, columns, lift, colour, point=0.):
    """A flat piece with turned edges, sewn on the cloth."""
    steps = np.array([0, .0, .06, .25, .5, .75, .94, 1., 1.])
    u, v = np.meshgrid(steps, steps, indexing='ij')
    corner = np.maximum(0, abs(2*u-1)-.8) * np.maximum(0, abs(2*v-1)-.8)
    u = u + np.sign(.5-u)*corner*1.3
    v = v + np.sign(.5-v)*corner*1.3
    r = rows[0] + (rows[1]-rows[0])*u - point*(1-abs(2*v-1))*(1-u)
    c = columns[0] + (columns[1]-columns[0])*v
    p, n, w = panel.at(r, c)
    height = np.full(u.shape, float(lift))
    height[[0, -1]] = -.5
    height[:, [0, -1]] = -.5
    height[2:-2, 2:-2] += .7
    t.grid(p + n*height[..., None], w, colour, TWILL, False, n, width=.45)
    line = np.array([(.1, v) for v in np.linspace(.1, .9, 5)])
    stitch(t, panel, rows[0]+(rows[1]-rows[0])*line[:, 0] - point*(1-abs(2*line[:, 1]-1))*.9,
           columns[0]+(columns[1]-columns[0])*line[:, 1], lift+.9)


def stitch(t, panel, r, c, lift=.5):
    p, n, w = panel.at(r, c)
    t.cord(p + n*lift, .7, w, THREAD, TWILL, n=3, width=0)


def turn(axis, angle):
    """Rotation matrix about one of the axes."""
    a, b = [(1, 2), (2, 0), (0, 1)][axis]
    m = np.eye(3)
    m[a, a] = m[b, b] = np.cos(angle)
    m[b, a] = np.sin(angle)
    m[a, b] = -m[b, a]
    return m


def rehearse(form):
    """Arm positions that pull hardest on the armholes, as matrices per joint."""
    names = list(form.ids)
    moves = [(0., 0., 0.), (-1.22, 0., 0.), (-.8, 0., .1), (.9, 0., .2), (-.15, -1.25, .12), (-.5, -.75, .1), (-.75, .6, 0.)]
    for lift, swing, shrug in moves:
        pose = np.tile(np.eye(4), (len(names), 1, 1))
        for side, name in k.SIDE:
            root, arm = (np.array(form.joints[name + j]) * 1000 for j in ('Shoulder', 'UpperArm'))
            a, b = np.eye(4), np.eye(4)
            a[:3, :3] = turn(2, side*shrug)
            a[:3, 3] = root - a[:3, :3] @ root
            b[:3, :3] = turn(1, side*swing) @ turn(2, side*lift)
            b[:3, 3] = arm - b[:3, :3] @ arm
            pose[form.ids[name+'Shoulder']] = a
            for i, n in enumerate(names):
                if n.startswith(name) and any(e in n for e in ('Arm', 'Hand', 'Index', 'Middle', 'Ring', 'Little', 'Thumb')):
                    pose[i] = a @ b
        yield pose


def tuck(t, p, n, w, quads, rim, gap=2.5, reach=16.):
    """Take in the body where cloth hides it, until no rehearsed pose shows it."""
    ids = np.flatnonzero((t.pos[:, 1] > HEM-16) & (t.pos[:, 1] < 1420) & (abs(t.pos[:, 0]) < 185))
    weld = np.unique(np.round(t.pos[ids], 2), axis=0, return_inverse=True)[1].ravel()
    share = np.bincount(weld).astype('f8')
    # Cells say more than corners about what lies under them.
    cells = np.vstack([p, p[quads].mean(1)])
    faces = unit(np.vstack([n, n[quads].mean(1)]))
    loads = np.vstack([w, w[quads].mean(1)])
    outer = np.concatenate([rim, rim[quads].any(1)])
    weights = t.form.weights[ids]
    bare = (t.form.arm[ids] > .3) & (t.pos[ids, 1] > 1325)     # the cap of the shoulder is in plain view
    poses = list(rehearse(t.form))
    total = np.zeros(len(ids))
    for _ in range(5):
        push = np.zeros((len(ids), 3))
        most = np.zeros(len(ids))
        for pose in poses:
            a, b = np.tensordot(weights, pose, 1), np.tensordot(loads, pose, 1)
            at = (a[:, :3, :3] @ t.pos[ids][:, :, None])[:, :, 0] + a[:, :3, 3]
            cloth = (b[:, :3, :3] @ cells[:, :, None])[:, :, 0] + b[:, :3, 3]
            normal = unit((b[:, :3, :3] @ faces[:, :, None])[:, :, 0])
            d = ((at[:, None]-cloth[None])**2).sum(-1)
            i = d.argmin(1)
            below = ((cloth[i]-at) * normal[i]).sum(1)
            beside = np.sqrt(np.maximum(0, d[np.arange(len(ids)), i] - below**2))
            # Skin beyond the edge belongs to the arm or the neck.
            need = np.where((below < gap) & (below > -24) & (beside < np.where(outer[i], 7., 12.)), gap-below, 0.)
            back = (np.linalg.inv(a[:, :3, :3]) @ normal[i][:, :, None])[:, :, 0]
            need[bare] = 0
            more = need > most
            most[more] = need[more]
            push[more] = -unit(back[more]) * need[more, None]
        # Ease the step, and keep both sides of a texture seam together.
        room = np.clip(reach-total, 0, None)
        size = np.linalg.norm(push, axis=1)
        push *= np.minimum(1, room/np.maximum(size, 1e-9))[:, None]
        for c in range(3):
            push[:, c] = (np.bincount(weld, push[:, c]) / share)[weld]
        total += np.linalg.norm(push, axis=1)
        t.pos[ids] += push
        if not most.any():
            break
    return total


def singlet(t):
    """Front of the cotton top, in one piece over the hollow of the chest."""
    rows, columns = 15, 13
    g = np.linspace(-1, 1, columns)
    p = np.empty((rows, columns, 3))
    for i, r in enumerate(np.linspace(0, 1, rows)):
        for j, x in enumerate(g*64):
            top = min(neckline(x), 1348)
            p[i, j] = probe(t, (x, TOP_HEM + (top-TOP_HEM)*r, 0), (0, 0, 1))
    near = (abs(t.pos[:, 0]) < 90) & (t.pos[:, 1] > 1080) & (t.pos[:, 2] > 0)
    skin, face, load = t.pos[near], t.norm[near], t.form.weights[near]

    def smooth(v, amount):
        m = v.copy()
        m[1:-1, 1:-1] = (v[:-2, 1:-1] + v[2:, 1:-1] + v[1:-1, :-2] + v[1:-1, 2:])/4
        for e in (0, -1):
            m[e, 1:-1] = (v[e, :-2] + v[e, 2:])/2
            m[1:-1, e] = (v[:-2, e] + v[2:, e])/2
        return v + (m-v)*amount
    for _ in range(12):
        p = smooth(p, .6)
        q = p.reshape(-1, 3)
        i = ((q[:, None]-skin[None])**2).sum(-1).argmin(1)
        gap = ((q-skin[i])*face[i]).sum(1)
        p = (q + face[i]*np.maximum(0, 2.2-gap)[:, None]).reshape(p.shape)
    d = ((p.reshape(-1, 3)[:, None]-skin[None])**2).sum(-1)
    i = np.argsort(d, 1)[:, :6]
    share = 1/(np.take_along_axis(d, i, 1) + 9)
    w = (load[i]*(share/share.sum(1, keepdims=True))[:, :, None]).sum(1).reshape(rows, columns, -1)
    for _ in range(10):
        w = smooth(w, .6)
    w /= w.sum(-1, keepdims=True)
    grid = np.arange(rows*columns).reshape(rows, columns)
    quads = np.stack([grid[:-1, :-1], grid[:-1, 1:], grid[1:, 1:], grid[1:, :-1]], -1).reshape(-1, 4)
    flat, weights = p.reshape(-1, 3), w.reshape(rows*columns, -1)
    tri = np.vstack([quads[:, [0, 1, 2]], quads[:, [0, 2, 3]]])
    n = smooth_normals(flat, tri)
    if n[:, 2].sum() < 0:
        n, tri = -n, tri[:, ::-1]
    sheet(t, flat, n, weights, tri, COTTON, 0.)
    normal = n.reshape(p.shape)
    t.cord(p[-1]+normal[-1]*.3, 1.7, w[-1], TRIM, TWILL, n=5, width=.3)
    t.cord(p[0]+normal[0]*.3, 1.7, w[0], TRIM, TWILL, n=5, width=.3)
    rim = np.zeros((rows, columns), bool)
    rim[[0, -1]] = True
    rim[:, [0, -1]] = True
    return flat, n, weights, quads, rim.ravel()


def sew(t):
    top = singlet(t)
    cloth = Cloth(t)
    half = cloth.count
    flip = np.array([-1, 1, 1])
    swap = np.arange(len(t.form.ids))
    for name, i in t.form.ids.items():
        other = name.replace('left', 'right', 1) if name.startswith('left') else name.replace('right', 'left', 1)
        swap[i] = t.form.ids.get(other, i)
    p = np.vstack([cloth.p, cloth.mirrored(flip)])
    w = np.vstack([cloth.weights, cloth.weights[:, swap]])
    q = cloth.quads
    quads = np.vstack([q, q[:, ::-1]+half])
    middle = w[cloth.centre] + w[cloth.centre+half]
    w[cloth.centre] = w[cloth.centre+half] = middle/2
    tri = np.vstack([quads[:, [0, 1, 2]], quads[:, [0, 2, 3]]])
    n = smooth_normals(p, tri)
    if (n[:half] * (cloth.p - (0, 1250, 10))).sum() < 0:
        tri, n = tri[:, ::-1], -n
    light = .5 + .24*s(1150, HEM, p[:, 1])
    sheet(t, p, n, w, tri, SHELL, .55, shade=light)
    inside = p - n*2.4
    # Only the turned-in edge of the lining can be seen.
    rim = p[np.concatenate([cloth.rim, cloth.rim])]
    near = np.sqrt(((p[:, None]-rim[None])**2).sum(-1).min(1)) < 24
    # A raised arm opens the armhole and shows more of it.
    hole = np.concatenate([cloth.low[-1, FRONT-1:FRONT+UNDER+1], cloth.back[1:, 0], cloth.front[1:, -1]])
    hole = p[np.concatenate([hole, hole+half])]
    near |= np.sqrt(((p[:, None]-hole[None])**2).sum(-1).min(1)) < 70
    ids, facing = np.unique(tri[near[tri].any(1)][:, ::-1], return_inverse=True)
    sheet(t, inside[ids], -n[ids], w[ids], facing.reshape(-1, 3), LINING)

    edges = np.concatenate([cloth.rim, cloth.rim])
    tuck(t, *top, gap=2.)
    tuck(t, p, n, w, quads, edges)
    low, front, back = cloth.low, cloth.front, cloth.back
    edge = lambda path, r, colour=PIPING: t.cord(p[path] - n[path]*1.1, r, w[path], colour, TWILL, n=5, width=.5)
    opening = np.concatenate([low[:, 0], front[1:, 0], back[-1, FRONT:]])
    edge(np.concatenate([opening, opening[-2::-1]+half]), 2.3)
    hem = low[0]
    edge(np.concatenate([hem, hem[-2::-1]+half]), 2.6)
    for side in (0, half):
        hole = np.concatenate([low[-1, FRONT-1:FRONT+UNDER+1], back[1:, 0], front[-2:0:-1, -1], low[-1, FRONT-1:FRONT+1]])
        edge(hole+side, 2.4)
        body, upper, rear = (Panel(p, n, w, g+side) for g in (low, front, back))
        # Facing along the opening and a band at the hem, in the same cloth.
        rows = np.arange(LOW, dtype=float)
        stitch(t, body, rows, np.full(LOW, 1.5))
        stitch(t, upper, np.arange(HIGH-1.), np.full(HIGH-1, 1.5))
        across = np.linspace(0, FRONT+UNDER+BACK-1, 37)
        stitch(t, body, np.full(37, .9), across)
        stitch(t, body, np.full(37, 1.2), across)
        # Side panel, shoulder yoke behind.
        stitch(t, body, rows, np.full(LOW, FRONT+1.))
        stitch(t, body, rows, np.full(LOW, FRONT+UNDER+1.))
        stitch(t, rear, np.full(17, 3.6), np.linspace(0, BACK-1, 17))
        # Big pockets sit under the bust. Only a shallow flap above it.
        patch(t, body, (1.7, 6.6), (3.2, 12.6), 2.0, FACING)
        patch(t, body, (5.4, 7.4), (2.9, 12.9), 4.2, SHELL, .55)
        patch(t, upper, (3.8, 5.8), (3.4, 11.4), 2.4, FACING, .5)
        for panel, r, c, lift in ((body, 5.4, 7.9, 6.2), (upper, 3.8, 7.4, 4.2)):
            at, normal, weight = panel.at(r, c)
            a = unit(np.cross(normal, (0, 1, 0)))
            b = np.cross(normal, a)
            ring = np.arange(10)*(k.TAU/10)
            disc = np.array([[at + normal*(lift+h) + (a*np.cos(g)+b*np.sin(g))*r0 for g in ring]
                             for h, r0 in ((-2, 4.), (1, 4.), (1.8, 3.), (2, .01))])
            t.grid(disc, weight, SAND, METAL, outward=np.broadcast_to(disc-at, disc.shape), width=.3)

    # Collar: stands a little at the neck, folds over and lies on the shoulder.
    start = 7
    path = np.concatenate([front[start:, 0], back[-1, FRONT:]])
    inner = np.concatenate([front[start:, 1], back[-2, FRONT:]])
    path, inner = (np.concatenate([e, e[-2::-1]+half]) for e in (path, inner))
    base, up, wt = p[path], n[path], w[path]
    for _ in range(4):
        up[1:-1] = unit(up[:-2] + up[2:] + 2*up[1:-1])
    away = p[inner] - base
    away = unit(away - up*(away*up).sum(1)[:, None])
    for _ in range(4):
        away[1:-1] = unit(away[:-2] + away[2:] + 2*away[1:-1])
    m = len(path)
    end = np.minimum(np.arange(m), np.arange(m)[::-1])
    reach = 1 - .25*s(3, 9, end)
    rows = [(0, .5), (-3, 7), (-1, 11), (5, 12), (14, 9.5), (24, 7), (30, 5.5), (29.5, 4)]
    drape = np.array([base + away*(a*reach)[:, None] + up*h for a, h in rows])
    t.grid(drape, np.broadcast_to(wt, (len(rows), *wt.shape)), FACING, TWILL, False,
           np.broadcast_to(up, drape.shape), width=.5)
    # The lining lies under the cloth on both sides of the fold.
    a, h = np.gradient(np.array(rows, float), axis=0).T[..., None, None]
    under = unit(h*away - a*up)
    t.grid(drape + under*1.6, np.broadcast_to(wt, (len(rows), *wt.shape)), LINING, TWILL, False,
           np.broadcast_to(-up, drape.shape), width=0)
    for e in (0, -1):
        t.cord(drape[2:, e], 1.5, wt[e], PIPING, TWILL, n=5)
    t.cord(drape[-2], 1.6, wt, PIPING, TWILL, n=5)


def atlas(form, swatches, path):
    """Larger than the other sheets, to keep the detail of the boots and belt."""
    size = 2304
    texels, hit = k.unwrap(form, size)
    source = Image.open(k.ROOT / 'outfit.png').convert('RGBA')
    alpha = np.asarray(source.getchannel('A').resize((size, size), Image.Resampling.NEAREST))
    paint = np.dstack([np.asarray(source.convert('RGB').resize((size, size), Image.Resampling.BICUBIC)), alpha])
    area = paint.copy()
    area[hit] = np.vstack([dye(a, b) for a, b in zip(np.array_split(texels, 1), np.array_split(paint[hit], 1))])
    k.finish(area, hit, swatches, path)
