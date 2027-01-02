"""Finishing of sewn clothes: charts of cloth, pockets, straps, cuffs, fur and small hardware."""
import numpy as np
from scipy.ndimage import gaussian_filter, maximum_filter, minimum_filter

import kaia_clothes as k
import kaia_sew as w
from kaia_clothes import SIDE, TAU, curve, s, smooth_normals, unit

TWILL, WAX, METAL, SKIN = k.TWILL, k.WAX, k.METAL, k.SKIN
CLOTH, NYLON, WOOL, HIDE = 64, 120, 190, 250      # threads the shader weaves, see `fibres` in mesh.wgsl
BOLT = 2048
THREAD = 'a3a179'


class Garment:
    def __init__(self, sheet, p, weights, low):
        """`sheet` and `p` are fine. The first `low` points make the light mesh."""
        self.fine, self.q = sheet, p
        self.low = w.Sheet()
        self.low.p = p[:low]
        self.low.flipped = sheet.flipped
        self.low.charts = {n: g[::2, ::2] for n, g in sheet.charts.items()}
        self.fine_n = smooth_normals(p, sheet.tri())
        # Half a cell of smoothing: the relief keeps what the light mesh cannot follow.
        soft = w.average(sheet, p, 2, .5)
        edge = self.rim(sheet)
        soft[edge] = p[edge]
        self.p = soft[:low]
        self.n = smooth_normals(self.p, self.low.tri())
        self.w = weights[:low]
        flat = w.average(sheet, p, 24, .6)
        self.hollow = ((flat-p)*self.fine_n).sum(1)

    def shell(self):
        return self.q, self.fine_n, self.q[self.rim(self.fine)]

    @staticmethod
    def rim(sheet):
        q = sheet.quads()
        e = np.sort(np.vstack([q[:, [i, (i+1) % 4]] for i in range(4)]), 1)
        e, n = np.unique(e, axis=0, return_counts=True)
        out = np.zeros(len(sheet.p), bool)
        out[e[n == 1]] = True
        return out

    def surf(self, *names, flip=()):
        """Charts side by side, as one surface to lay things on."""
        ids = [self.low.charts[n][:, ::-1] if n in flip else self.low.charts[n] for n in names]
        g = np.hstack([ids[0], *[i[:, 1:] for i in ids[1:]]])
        return Surf(self.p[g], self.n[g], self.w[g])


class Surf:
    def __init__(self, p, n, load):
        self.p, self.n, self.w = p, n, load

    def at(self, r, c):
        r, c = np.broadcast_arrays(np.asarray(r, 'f8'), np.asarray(c, 'f8'))
        load = w.read(self.w, r, c)
        return w.read(self.p, r, c, 1), unit(w.read(self.n, r, c, 1)), load/load.sum(-1, keepdims=True)

    def above(self, other):
        return Surf(np.vstack([self.p, other.p[1:]]), np.vstack([self.n, other.n[1:]]), np.vstack([self.w, other.w[1:]]))


class Finish:
    """Everything sewn on the two garments. Cloth pieces carry relief, hardware uses swatches."""
    def __init__(self, t, coat_, pants, size=BOLT):
        self.t, self.coat, self.pants = t, coat_, pants
        self.canvas = w.Canvas(size)
        self.cloth = []

    def piece(self, p, n, uv, load, tri, width=.55):
        self.cloth.append((p.reshape(-1, 3), n.reshape(-1, 3), uv.reshape(-1, 2), load.reshape(-1, load.shape[-1]),
                           np.broadcast_to(width, p.shape[:-1]).ravel(), tri))

    def grid(self, name, p, n, load, width=.55, loop=False, r=None, c=None, keep_normals=False):
        """A grid in the whole of chart `name`. Faces look along `n`."""
        rows, cols = p.shape[:2]
        i = np.arange(rows*cols).reshape(rows, cols)
        q = np.stack([i[:-1, :-1], i[:-1, 1:], i[1:, 1:], i[1:, :-1]], -1).reshape(-1, 4)
        tri = np.vstack([q[:, [0, 1, 2]], q[:, [0, 2, 3]]])
        flat, face = p.reshape(-1, 3), n.reshape(-1, 3)
        a, b, c_ = flat[tri].transpose(1, 0, 2)
        if (np.cross(b-a, c_-a)*face[tri].sum(1)).sum() < 0:
            tri = tri[:, ::-1]
        # Adjacent charts of one welded garment can share normals across their UV cuts.
        m = n if keep_normals else smooth_normals(flat, tri).reshape(p.shape)
        _, _, _, _, rr, cc = self.canvas.charts[name]
        r = np.linspace(0, rr, rows) if r is None else r
        c = np.linspace(0, cc, cols) if c is None else c
        uv = self.canvas.uv(name, *np.meshgrid(r, c, indexing='ij'))
        self.piece(p, m, uv, load, tri, width)
        return m

    def tile(self, name, box, mm, paint):
        """A flat cut of cloth, `mm` wide and high, used by any number of pieces."""
        h, v = np.linspace(0, mm[0], 5), np.linspace(0, mm[1], 5)
        low = np.stack([*np.meshgrid(h, -v), np.zeros((5, 5))], -1)
        self.canvas.place(name, box, (5, 5), lambda r, c, _: paint(c/4*mm[0], r/4*mm[1], *mm), low,
                          np.broadcast_to((0., 0, 1), low.shape))

    def patch(self, name, surf, rows, cols, lift, puff=1.2, steps=(7, 7), width=.5, arch=0., round_=.35):
        """A piece with turned edges, sewn on `surf`. Rows run from top to bottom."""
        a = lambda n: np.concatenate([[0, .0], np.linspace(.07, .93, n-2), [1., 1.]])
        u, v = a(steps[0]), a(steps[1])
        uu, vv = np.meshgrid(u, v, indexing='ij')
        corner = np.maximum(0, abs(2*uu-1)-.72)*np.maximum(0, abs(2*vv-1)-.72)*round_
        uu, vv = uu+np.sign(.5-uu)*corner, vv+np.sign(.5-vv)*corner
        rr, cc = rows[0]+(rows[1]-rows[0])*uu, cols[0]+(cols[1]-cols[0])*vv
        if arch:
            rr = rr + arch*np.outer(u, 1-abs(2*v-1)**1.5)
        p, n, load = surf.at(rr, cc)
        height = np.outer(np.sin(np.pi*u), np.sin(np.pi*v))**.5*puff + lift
        height[[0, -1]] = height[:, [0, -1]] = -1.
        k_ = lambda e: np.concatenate([[0, .02], np.linspace(.07, .93, e-2), [.98, 1.]])
        self.grid(name, p+n*height[..., None], n, load, width,
                  r=k_(steps[0])*4, c=k_(steps[1])*4)

    def strip(self, name, p, n, load, span, repeat, width=.5, lift=(-1, 2.2, 2.6, 2.6, 2.2, -1), cut=(0, .0, .2, .8, 1., 1.), along=None):
        """A band of `span` mm across along a path. Its tile repeats every `repeat` cells."""
        t = unit(np.gradient(p, axis=0))
        side = unit(np.cross(n, t))
        rows = np.array([p + side*(span*(c-.5)) + n*h for c, h in zip(cut, lift)])
        m = len(p)
        start = 0
        while start < m-1:
            stop = min(m-1, start+repeat)
            sel = slice(start, stop+1)
            part = rows[:, sel]
            self.grid(name, part, np.broadcast_to(n[sel], part.shape), np.broadcast_to(load[sel], (*part.shape[:2], load.shape[1])),
                      width, r=np.array(cut)*4, c=np.linspace(0, 4*(stop-start)/repeat, stop-start+1))
            start = stop

    def fitted(self, name, box, cloth, paint):
        """The whole of a `FittedCloth` in one chart."""
        fit = cloth.fit
        self.canvas.place(name, box, fit.p.shape[:2], paint, fit.p, fit.n)
        tri = fit.faces
        if getattr(cloth, 'gone', None) is not None:
            tri = tri[~cloth.gone[tri].all(1)]
        a, b, c = cloth.p[tri].transpose(1, 0, 2)
        if (np.cross(b-a, c-a)*cloth.n[tri[:, 0]]).sum() < 0:
            tri = tri[:, ::-1]
        self.piece(cloth.p, cloth.n, self.canvas.uv(name, *fit.rc.T), cloth.w, tri)

    def binding(self, name, p, n, load, into, span=10., repeat=10, lift=1.5, under=2.2, width=.5):
        """Folded over an edge. `into` points from the edge into the cloth."""
        into = unit(into - n*(into*n).sum(-1, keepdims=True))
        cut = (1., .93, .5, .04, 0., .04, .4)
        out = (-.7, lift*.8, lift+.3, lift, -.2, -under, -under)
        rows = np.array([p + into*(span*c - (1.2 if 0 <= c < .1 else 0)) + n*h for c, h in zip(cut, out)])
        m = len(p)
        for start in range(0, m-1, repeat):
            stop = min(m-1, start+repeat)
            sel = slice(start, stop+1)
            part = rows[:, sel]
            face = np.stack([n[sel]]*3 + [n[sel]-into[sel], -into[sel], -n[sel]-into[sel], -n[sel]])
            self.grid(name, part, face, np.broadcast_to(load[sel], (*part.shape[:2], load.shape[1])), width,
                      r=np.array((0., .07, .5, .96, 1., 1., 1.))*4, c=np.linspace(0, 4*(stop-start)/repeat, stop-start+1))

    def bind(self, name, cloth, line, closed, step=11., smooth=6, below=None, **style):
        """Binds one edge of a `FittedCloth`, as `Fitted.cut` left it, or its part `below` a height."""
        fit = cloth.fit
        if below is not None:
            keep = np.flatnonzero(fit.at(line)[0][:, 1] < below)
            if len(keep) < len(line):
                if len(keep) < 4:
                    return
                line, closed = line[keep[0]:keep[-1]+1], False
        p = fit.at(line)[0]
        d = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(p, axis=0), axis=1))])
        count = max(4, int(round(d[-1]/step)))
        fine = np.linspace(0, d[-1], count*4+1)
        rc = np.column_stack([np.interp(fine, d, line[:, i]) for i in (0, 1)])
        for _ in range(smooth):
            ends = rc[[0, -1]].copy()
            if closed:
                lap = rc[-1]-rc[0]
                q = np.vstack([rc[-2]-lap, rc, rc[1]+lap])
            else:
                q = np.vstack([rc[0], rc, rc[-1]])
            rc = (q[:-2]+2*q[1:-1]+q[2:])/4
            if not closed:
                rc[[0, -1]] = ends
        p, n, load = fit.at(rc)
        t = np.gradient(p, axis=0)
        if closed:
            t[0] = t[-1] = p[1]-p[-2]
            p[-1], n[-1] = p[0], n[0]
        into = np.cross(n, t)
        # The cloth lies on one side all along.
        keep = slice(None, None, 4)
        self.binding(name, p[keep], n[keep], load[keep], into[keep]*self.side(cloth, p, unit(into)), **style)

    @staticmethod
    def side(cloth, p, into):
        from scipy.spatial import cKDTree
        centre = cloth.p[cloth.fit.faces].mean(1)
        tree = cKDTree(centre)
        return 1 if tree.query(p+into*6)[0].mean() < tree.query(p-into*6)[0].mean() else -1

    def fur(self, path, out, load, length, thick, clumps, seed=1, rings=((-1.6, .7), (-.7, .9), (.1, 1.), (.8, 1.), (1.7, .8))):
        """Overlapping locks along a path, each a leaf that curls and tapers."""
        rng = np.random.default_rng(seed)
        t = unit(np.gradient(path, axis=0))
        at = np.linspace(0, len(path)-1, clumps)
        centre, dirs, along, loads = (np.stack([np.interp(at, np.arange(len(path)), e[:, c]) for c in range(e.shape[1])], 1)
                                      for e in (path, out, t, load))
        dirs, along = unit(dirs), unit(along)
        up = unit(np.cross(along, dirs))
        for angle, size in rings:
            g = angle + rng.uniform(-.22, .22, clumps)
            d = unit(dirs*np.cos(g)[:, None] + up*np.sin(g)[:, None])
            root = centre + along*rng.uniform(-.5, .5, clumps)[:, None]*thick*.5 + d*thick*.15
            far = length*size*rng.uniform(.8, 1.18, clumps)[:, None]
            # Neighbours lean the same way, in waves, and each lock curls over towards its tip.
            lean = .55*np.sin(at*.55+angle*2.1+seed) + rng.uniform(-.2, .2, clumps)
            bend = along*lean[:, None] + np.array([0, -1., 0])*np.cos(g-.3)[:, None].clip(0, 1)
            half = thick*.62*rng.uniform(.9, 1.2, clumps)[:, None]
            rows = []
            for e, wide, high in ((0, .8, .35), (.34, 1.05, .34), (.72, .62, .2), (1, .03, 0)):
                mid = root + d*far*(e-.07*e*e) + bend*far*.5*e*e
                rows.append(np.stack([mid-along*half*wide, mid+d*half*high, mid+along*half*wide], 1))
            p = np.stack(rows, 1)                                   # clumps, rows, across
            lift = np.cross(along, d)
            bulge = np.zeros(p.shape)
            bulge[:, :, 1] = lift[:, None]*half[:, None]*np.array([.5, .6, .38, 0])[None, :, None]
            for sign in (1, -1):
                q = p + bulge*sign
                i = np.arange(12).reshape(4, 3)[:, ::1 if sign > 0 else 2]    # the underside is plain
                c = np.stack([i[:-1, :-1], i[:-1, 1:], i[1:, 1:], i[1:, :-1]], -1).reshape(-1, 4)
                tri = np.vstack([c[:, [0, 1, 2]], c[:, [0, 2, 3]]])[:, ::int(sign)]
                tri = tri[(tri > 8).sum(1) < 2]                              # the tip is a point
                every = (tri[None] + 12*np.arange(clumps)[:, None, None]).reshape(-1, 3)
                flat = q.reshape(-1, 3)
                # Lit like one soft body, with a hint of each tuft.
                round_ = unit((d*.75)[:, None, None] + lift[:, None, None]*sign*.45 + np.zeros(q.shape))
                a, b, c_ = flat[every].transpose(1, 0, 2)
                if (np.cross(b-a, c_-a)*round_.reshape(-1, 3)[every].sum(1)).sum() < 0:
                    every = every[:, ::-1]
                u, v = np.meshgrid([.12, .6, 1.08], [0, 1.4, 2.9, 4])
                # One of the three tones of the tile.
                uv = self.canvas.uv('fur', np.broadcast_to(v, (clumps, 4, 3)), u+1.4*rng.integers(0, 3, clumps)[:, None, None])
                who = np.broadcast_to(loads[:, None, None], (clumps, 4, 3, loads.shape[1]))
                self.piece(q, round_, uv, who, every, np.array([.3, .28, .2, 0.])[None, :, None] if sign > 0 else 0.)


def noise(x, y, seed=0):
    return (np.sin(x*.031+seed)*np.sin(y*.043+seed*2.1) + .6*np.sin(x*.083-y*.061+seed*.7) + .4*np.sin(x*.017+y*.134+seed*1.3))/2


def paint_cloth(base, seams, kind=CLOTH, areas=(), alpha=TWILL, seed=0., thread=THREAD, relief=None, shade=0.):
    """Dye with seams. Each seam: (distance function, position along, options), all in rows and columns.
    `relief` adds its own height, in millimetres, and `shade` darkens the bottom of it."""
    def paint(r, c, mm):
        x, y = c*mm[0].mean(), r*mm[1].mean()
        colour = np.tile(k.rgb(base).astype('f8'), (*r.shape, 1))
        height = np.zeros(r.shape) if relief is None else relief(r, c, mm)
        material, threads = np.full(r.shape, alpha, 'u1'), np.full(r.shape, kind, 'u1')
        for where, code, kind_, alpha_ in areas:
            f = where(r, c, mm)
            colour += (k.rgb(code)-colour)*f[..., None]
            if kind_ is not None:
                threads[f > .5], material[f > .5] = kind_, alpha_
        colour *= (1 + .02*noise(x, y, seed) - shade*s(.15, -1.3, height))[..., None]
        for i, (d, along, o) in enumerate(seams):
            dist = d(r, c, mm)
            path = along(r, c, mm)
            o = {'stitch': (5.5,), 'groove': 1., 'pucker': .8, **o}
            inside = o.pop('inside', None)
            f = 1. if inside is None else inside(r, c, mm)
            height = height + f*w.line(dist, path, o['groove'], o['stitch'], .55, o['pucker'], seed+i*2.3)
            colour *= (1 - f*(.34*s(1.6, .4, abs(dist))*min(1, o['groove']) + .10*s(9, 0, abs(dist))))[..., None]
            shown = f*w.stitches(dist, path, o['stitch'])
            colour += (k.rgb(thread)-colour)*(.45*shown)[..., None]
        return colour, material, threads, height
    return paint


def creases(strokes, around=None):
    """Relief of soft folds: (row, column, length, angle, width, height, bend) in cells, millimetres and degrees from the horizontal.
    `around`: how many columns close the piece."""
    def relief(r, c, mm):
        out = np.zeros(r.shape)
        for row_, col_, size, angle, wide, high, bend in strokes:
            dc = c-col_
            if around:
                dc = (dc+around/2) % around-around/2
            x, y = dc*mm[0], (r-row_)*mm[1]
            a = np.radians(angle)
            u, v = (x*np.cos(a)+y*np.sin(a))/size, -x*np.sin(a)+y*np.cos(a)
            near = abs(u) < 1
            v = v[near]-bend*u[near]**2
            # A ridge that fades towards both ends, with a hollow on its lower side.
            fade = (1-u[near]**2)**2
            wide_ = wide*(.55+.45*fade)
            out[near] += high*fade*(np.exp(-(v/wide_)**2)-.55*np.exp(-((v+1.7*wide_)/wide_)**2))
        return out
    return relief


def stacked(around, size=15., deep=3.4, rows=7, seed=8):
    """Strokes for `creases`: folds that pile up over a cuff at row 0, short arcs that answer each other around the leg.
    `size`: millimetres from one row to the next."""
    rng = np.random.default_rng(seed)
    out = []
    for i in range(rows):
        fade = (1-i/(rows+1))**.8
        for j in range(4):
            out.append((i*size/15+rng.uniform(-.25, .25), (j+.5*(i % 2))*around/4+rng.uniform(-1.2, 1.2), rng.uniform(38, 58)*(.6+.4*fade),
                        rng.uniform(-13, 13), rng.uniform(5.5, 8.5), deep*fade, rng.uniform(4, 11)))
    return out


def bends(knee, crotch, around, deep=1.):
    """Strokes for `creases`: short arcs behind her knee, at row `knee`, and what pulls from the crotch up to the hip."""
    k_ = around/28
    hollow = ((-3.2, 15., 46, 9, -7), (-1.9, 17.5, 52, -7, -6), (-.5, 14.5, 55, 4, 5), (.9, 17., 46, -10, 7), (-4.6, 17., 38, -14, -6),
              (-1.3, 24.5, 34, 24, 4), (.3, 7.5, 32, -24, 4))
    front = ((-1.8, 2.2, 56, 30, 7., 2.6, 5), (-4., 2.8, 64, 42, 8., 2.3, 6), (-.4, 3.8, 44, 15, 6., 2., 3))
    return ([(knee+r, c*k_, size, tilt, 7., 2.9*deep, bend) for r, c, size, tilt, bend in hollow] +
            [(crotch+r, c*k_, size, tilt, wide, high*deep, bend) for r, c, size, tilt, wide, high, bend in front])


def knee(r, c, middle=25., around=28):
    """Less than 1 in the harder cloth over her knee, which goes down her shin. Of a leg cut with `kaia_patterns.Legs`."""
    d = (c-2.+around/2) % around-around/2
    return (abs((r-middle)/6.2)**3.2 + abs(d/6.3)**3.2)**(1/3.2)


def knee_seams(stitch=(3.5,)):
    """Its edge, and the darts that let the cloth bend."""
    along = lambda r, c, mm: r*mm[1].mean()+c*mm[0].mean()
    return [(lambda r, c, mm: (knee(r, c)-1)*80, along, dict(stitch=stitch, groove=.9, pucker=.5)),
            *((lambda r, c, mm, at=at: np.where(knee(r, c) < .86, (r-at)*mm[1], 99.), lambda r, c, mm: c*mm[0].mean(),
               dict(stitch=(), groove=.9, pucker=.3)) for at in (22.6, 25.2, 27.8))]


def boot_laces(t, colour):
    """Laces that cross over the vamp of her boots and follow it as her toes bend."""
    for side, name in SIDE:
        for i in range(7):
            for sign in (1, -1):
                points, weights = [], []
                for q in (-1, 0, 1):
                    p, load = t.cast((side*46 + sign*16*q, 65 + i*15 + q*5, -112), (0, 0, 1), trunk=False)
                    points.append(p+[0, 0, 2.5 + .5*sign])
                    weights.append(load)
                t.cord(points, 2., np.array(weights), colour, TWILL, n=4, width=.25)


def row(at, **o):
    return (lambda r, c, mm: (r-at)*mm[1], lambda r, c, mm: c*mm[0].mean(), o)


def col(at, **o):
    return (lambda r, c, mm: (c-at)*mm[0], lambda r, c, mm: r*mm[1].mean(), o)


def put(f, name, garment, box, paint, thin=(), dust=1.):
    """Cuts a chart. Every second row in the ranges `thin` is left out of the mesh.
    `dust`: how dark the folds are. Little of it on light cloth, where it reads as dirt."""
    low, fine = garment.low.charts[name], garment.fine.charts[name]
    f.canvas.place(name, box, low.shape, paint, garment.p[low], garment.n[low], garment.q[fine], garment.fine_n[fine],
                   garment.hollow[fine], dust=dust)
    # Straight stretches need fewer rows: the relief still has every fold.
    keep = np.ones(len(low), bool)
    for a, b in thin:
        keep[a:b:2] = False
    at = np.flatnonzero(keep)
    low = low[at]
    rows, cols = low.shape
    uv = f.canvas.uv(name, *np.meshgrid(at, np.arange(cols), indexing='ij'))
    i = np.arange(rows*cols).reshape(rows, cols)
    q = np.stack([i[:-1, :-1], i[:-1, 1:], i[1:, 1:], i[1:, :-1]], -1).reshape(-1, 4)
    if name in garment.low.flipped:
        q = q[:, ::-1]
    if getattr(garment, 'gone', None) is not None:
        q = q[~garment.gone[low].ravel()[q].all(1)]
    f.piece(garment.p[low], garment.n[low], uv, garment.w[low], np.vstack([q[:, [0, 1, 2]], q[:, [0, 2, 3]]]))


def rolled(u, start):
    """A closed tube cut open somewhere else. Column 0 becomes column `start`."""
    turn_ = lambda v: np.concatenate([v[:, -1-start:-1], v[:, :-1-start], v[:, -1-start:-start]], 1)
    return Surf(*(turn_(v) for v in (u.p, u.n, u.w)))


def loop_smooth(v, times):
    v = v.copy()
    for _ in range(times):
        q = v[:-1]
        q = (np.roll(q, 1, 0)+np.roll(q, -1, 0)+2*q)/4
        v = np.vstack([q, q[:1]])
    return v


def snap(t, p, n, load):
    a = unit(np.cross(n, (0, 1, 0.1)))
    b = np.cross(n, a)
    ring = np.arange(8)*(TAU/8)
    disc = np.array([[p + n*h + (a*np.cos(g)+b*np.sin(g))*r0 for g in ring] for h, r0 in ((-1.5, 4.6), (1, 4.6), (2, 3.2), (1.6, .01))])
    t.grid(disc, load, 'a79f7c', METAL, outward=np.broadcast_to(n, disc.shape)+(disc-p)*.1, width=.25)


def smooth_normals_like(p, side):
    rows, cols = p.shape[:2]
    i = np.arange(rows*cols).reshape(rows, cols)
    q = np.stack([i[:-1, :-1], i[:-1, 1:], i[1:, 1:], i[1:, :-1]], -1).reshape(-1, 4)
    n = smooth_normals(p.reshape(-1, 3), np.vstack([q[:, [0, 1, 2]], q[:, [0, 2, 3]]])).reshape(p.shape)
    return n if (n*side).sum() > 0 else -n


def turned_cuffs(sheet, p):
    """The last part of the sleeve is pressed and hemmed: round, without folds."""
    p = p.copy()
    for side, name in SIDE:
        g = sheet.charts[name+'Sleeve']
        first, last = 46, len(g)-1
        start = p[g[first]]
        mid, far = start[:-1].mean(0), np.array([side*513., 1339, 13])
        d = start-mid
        angle = np.arctan2(d[:, 1], d[:, 2])
        size = np.hypot(d[:, 1], d[:, 2])
        x0 = np.linalg.norm(far-mid)
        for r in range(first+1, last+1):
            e = (r-first)/(last-first)
            full = curve(e*x0, (0, size.mean()), (x0*.3, 47), (x0*.55, 43), (x0*.8, 41), (x0, 39))
            q = size + (full-size)*s(0, .35, e)
            c = mid + (far-mid)*e
            ring = c + np.column_stack([d[:, 0]*(1-e)**2, np.sin(angle)*q, np.cos(angle)*q])
            p[g[r]] = ring*s(0, .3, e) + p[g[r]]*(1-s(0, .3, e)) if e < .3 else ring
    return p


# ---------- Cuts of cloth for `Finish.tile`: position in mm and the size of the piece ----------
def bordered(base, inset=3.5, thread=THREAD, kind=CLOTH, alpha=TWILL, seed=0, pleat=False, double=True, shown=.45):
    """Turned edges with one or two rows of stitches."""
    def paint(x, y, a, b):
        edge = np.minimum(np.minimum(x, a-x), np.minimum(y, b-y))
        along = np.where(np.minimum(x, a-x) < np.minimum(y, b-y), y, x)
        colour = np.tile(k.rgb(base).astype('f8'), (*x.shape, 1))*(1+.035*noise(x, y, seed))[..., None]
        height = 1.1*s(0, 2.4, edge) + .8*np.exp(-abs(edge-inset)/5)*np.sin(along*.5+seed+np.sin(along*.13))
        show = 0
        for at in (inset, inset+4.) if double else (inset,):
            dash = s(-.2, .3, np.cos(along*(TAU/4.6)))
            height += np.exp(-((edge-at)/.8)**2)*(.8*dash-.55)
            show = np.maximum(show, s(1.1, .5, abs(edge-at))*dash)
        if pleat:
            d = abs(abs(x-a/2)-a*.14)
            height += 1.3*s(a*.14+1, a*.14-1, abs(x-a/2)) - .9*np.exp(-(d/1.3)**2)
            colour *= (1-.3*s(2., .3, d))[..., None]
        colour *= (1-.28*s(2.5, 0, edge))[..., None]
        colour += (k.rgb(thread)-colour)*(shown*show)[..., None]
        return colour, np.full(x.shape, alpha, 'u1'), np.full(x.shape, kind, 'u1'), height
    return paint


def band(base, sewn=True, thread=THREAD, kind=CLOTH, alpha=TWILL, inset=4.):
    """A strip of cloth turned in at both sides."""
    def paint(x, y, a, b):
        edge = np.minimum(y, b-y)
        colour = np.tile(k.rgb(base).astype('f8'), (*x.shape, 1))*(1-.25*s(2.5, 0, edge))[..., None]
        dash = s(-.2, .3, np.cos(x*(TAU/4.6)))*sewn
        show = s(1.1, .5, abs(edge-inset))*dash
        colour += (k.rgb(thread)-colour)*(.45*show)[..., None]
        height = 1.*s(0, 2.4, edge) + np.exp(-((edge-inset)/.8)**2)*(.8*dash-.55*sewn) + .7*np.sin(x*.5+np.sin(x*.13))*np.exp(-abs(edge-inset)/5)
        return colour, np.full(x.shape, alpha, 'u1'), np.full(x.shape, kind, 'u1'), height
    return paint


def zipper(tape, thread, metal='d8dce0'):
    """One side of an open zip: the tape and its teeth along the edge."""
    def paint(x, y, a, b):
        colour, alpha, kind, height = band(tape, thread=thread, kind=NYLON, inset=5.)(x, y, a, b)
        teeth = s(b-4.2, b-3.4, y)*s(-.3, .3, np.cos(x*TAU/3.4))
        colour += (k.rgb(metal)-colour)*teeth[..., None]
        return colour, np.where(teeth > .5, WAX, alpha).astype('u1'), kind, height+.9*teeth
    return paint


def webbing(base='2f322f'):
    def paint(x, y, a, b):
        colour = np.tile(k.rgb(base).astype('f8'), (*x.shape, 1))
        edge = np.minimum(y, b-y)
        ribs = np.sin(y*TAU/3.1)
        colour *= (1+.10*ribs-.25*s(2, 0, edge))[..., None]
        return colour, np.full(x.shape, WAX, 'u1'), np.full(x.shape, NYLON, 'u1'), .22*ribs + .8*s(0, 1.5, edge)
    return paint


def leather(base='4a3326', thread='9a8058'):
    def paint(x, y, a, b):
        edge = np.minimum(y, b-y)
        colour = np.tile(k.rgb(base).astype('f8'), (*x.shape, 1))*(1+.06*noise(x*1.7, y*2.3, 4)-.3*s(2.2, 0, edge))[..., None]
        dash = s(-.2, .3, np.cos(x*(TAU/5.2)))
        colour += (k.rgb(thread)-colour)*(.5*s(1.1, .5, abs(edge-4))*dash)[..., None]
        height = 1.1*s(0, 2.2, edge) + np.exp(-((edge-4)/.8)**2)*(.7*dash-.6) + .18*noise(x*4, y*5, 2)
        return colour, np.full(x.shape, WAX, 'u1'), np.full(x.shape, HIDE, 'u1'), height
    return paint


def guard(base='43433d'):
    """Ribbed pad for the knees."""
    def paint(x, y, a, b):
        edge = np.minimum(np.minimum(x, a-x), np.minimum(y, b-y))
        colour = np.tile(k.rgb(base).astype('f8'), (*x.shape, 1))
        ribs = s(.2, .8, np.sin((y-b/2)*TAU/17)*.5+.5)*s(12, 15, edge)
        colour *= (1-.35*s(3, 0, abs(edge-12)) + .10*ribs)[..., None]
        return colour, np.full(x.shape, WAX, 'u1'), np.full(x.shape, HIDE, 'u1'), 1.5*s(0, 4, edge) + 1.6*ribs - 1.2*np.exp(-((edge-12)/1.6)**2)
    return paint


def ribbed(base, pitch=5.2, stripe=None):
    """Knitted cuffs and waistbands. `stripe`: colour, and from where to where across the band in parts of it."""
    def paint(x, y, a, b):
        wave = np.sin(x*TAU/pitch)
        colour = np.tile(k.rgb(base).astype('f8'), (*x.shape, 1))
        if stripe:
            for code, lo, hi in stripe:
                colour += (k.rgb(code)-colour)*(s(lo-.01, lo+.01, y/b)*s(hi+.01, hi-.01, y/b))[..., None]
        colour *= (1+.16*wave)[..., None]
        return colour, np.full(x.shape, TWILL, 'u1'), np.full(x.shape, WOOL, 'u1'), 1.1*wave
    return paint


# ---------- Parts that several looks share ----------
def hood(f, box, base, size=1., over=None, start=.27, lining=None, **style):
    """Lies open on the shoulders. Returns the path of its edge, the way out from it and the weights there.
    On an open jacket it has a `lining` of its own colour, which goes down to the `neckline`, and starts
    at the angle `start` from the middle of her chest."""
    t = f.t
    bone = t.weight('upperChest')
    n = 47
    a = np.linspace(start, TAU-start, n)
    back = s(.25, -.9, np.cos(a))
    path = np.column_stack([112*np.sin(a), 1389 - 52*np.cos(a) - 26*s(-.5, -1, np.cos(a)) + 4*np.sin(a*3) + 11*np.exp(-((np.cos(a)-.45)/.3)**2),
                            -6 + np.where(np.cos(a) > 0, 103, 128)*np.cos(a)])
    profile = [(.60, 12, .62), (.74, 4, .76), (.92, -6, .92), (1.02, -24, 1.02), (1.03, -45, 1.05), (.96, -68, 1.06),
               (.84, -88, 1.0), (.66, -103, .84), (.45, -112, .6)]
    rows = []
    for i, (dx, dy, dz) in enumerate(profile):
        row_ = path*(dx, 1, dz)
        if lining and i > 3:
            # In front it is no more than a narrow band beside the opening.
            row_ += path*(1.05-dx, 0, 1.05-dz)*s(-.1, .75, np.cos(a))[:, None]
        dy *= size
        fold = np.sin(a*9+i*.9)*2.2 + np.sin(a*5.3-i*1.3)*2.6
        row_[:, 1] += dy*(.16+.95*back) + fold*.5
        row_[:, 2] -= back*(4+6*np.sin(i*.9)) + fold*back
        rows.append(row_)
    p = np.array(rows)
    if over is not None:
        # It lies on the shoulders, not in them.
        body = w.Body(over.q, over.fine_n, 5.)
        room = 9 if lining else 5          # the ends of a zip go under an open hood
        for _ in range(12):
            flat = p.reshape(-1, 3)
            d, i = body.tree.query(flat)
            gap = ((flat-body.p[i])*body.n[i]).sum(1)
            push = np.where((gap < room) & (d < 60), room-gap, 0)
            p = (flat + body.n[i]*(push*.6)[:, None]).reshape(p.shape)
            p[:, 1:-1] += ((p[:, :-2]+p[:, 2:])/2 - p[:, 1:-1])*.25
        path = path + (p[0]-rows[0])
    centre = np.array([0, 1345, -8.])
    normal = unit(p-centre)
    load = np.broadcast_to(bone, (*p.shape[:2], len(bone)))
    if lining:
        low, own = neckline(over, 9)
        d = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(low, axis=0), axis=1))])
        at = np.linspace(d[-1], 0, n)
        low, own = (np.stack([np.interp(at, d, v[:, j]) for j in range(v.shape[1])], 1) for v in (low, own))
        # The strands of the hem come after the bones.
        load = np.pad(load, ((0, 0), (0, 0), (0, own.shape[1]-len(bone))))
        # It rolls over the edge of the yoke and lies on it: the jacket never shows through.
        out = unit((low-(0, 0, -8.))*(1, 0, 1))
        for i, e in enumerate((0, .45)):
            p[i] = low*(1-e)+p[2]*e-out*4*(1-e)+(0, 4+5*e, 0)
            load[i] = own*(1-e)+load[2]*e
        for _ in range(20):
            flat = p[1:3].reshape(-1, 3)
            j = body.tree.query(flat)[1]
            gap = ((flat-body.p[j])*body.n[j]).sum(1)
            p[1:3] += (body.n[j]*np.maximum(0, 9-gap)[:, None]*.5).reshape(2, n, 3)
        style['areas'] = [(lambda r, c, mm: s(1.9, 1.75, r), lining, CLOTH, TWILL)]
    seams = [col(23., stitch=(4., 8.)), col(14., stitch=(3.5,)), col(32., stitch=(3.5,)), 
             # It stops before the ends, where the cloth is gathered.
             (lambda r, c, mm: np.where(abs(c-23) < 17, (r-6.6)*mm[1], 99.), lambda r, c, mm: c*mm[0].mean(), dict(stitch=(3.5, 8.), groove=.7))]
    f.canvas.place('hood', box, p.shape[:2], paint_cloth(base, seams, **{'seed': 9, **style}), p, smooth_normals_like(p, normal))
    f.grid('hood', p, normal, load, .5)
    out = unit((path-(0, 1392, -6))*(1, .0, 1)) + (0, .55, 0)
    whole_ = slice(None) if lining else slice(3, -3)
    return path[whole_], out[whole_], np.tile(bone, (n, 1))[whole_]


def neck(f, tile='rib'):
    """A ribbed roll neck between the hood and her throat."""
    bone = f.t.weight('upperChest')*.5 + f.t.weight('neck')*.5
    a = np.linspace(0, TAU, 25)
    rows = [(1338, 62, 62), (1362, 60, 62), (1384, 57, 60), (1397, 52, 55), (1400, 47, 50), (1392, 43, 45)]
    p = np.array([np.column_stack([rx*np.sin(a), np.full(25, y)-6*np.cos(a), -12+rz*np.cos(a)]) for y, rx, rz in rows])
    out = p-np.array([0, 1360, -12.])
    out[-1] = (0, 1, 0)
    for i in range(0, 24, 8):
        cut = p[:, i:i+9]
        f.grid(tile, cut, out[:, i:i+9], np.broadcast_to(bone, (*cut.shape[:2], len(bone))), .4)


def wristband(f, arm, side, at, tile='rib', forearm=None):
    """Ribbing that leaves the sleeve and closes on the wrist, or on the forearm at the distance `forearm` from her middle."""
    cols = np.linspace(0, arm.p.shape[1]-1, 25)
    end, out, load = arm.at(np.full(25, at), cols)
    axis = np.array([side, 0, 0.])
    centre = end[:-1].mean(0)
    if forearm is None:
        ring = [end-out*3-axis*9, end-out*1.5-axis*2, centre+(end-centre)*.90+axis*9, centre+(end-centre)*.84+axis*30, centre+(end-centre)*.66+axis*31]
    else:
        t = f.t
        skin = t.pos[(abs(t.pos[:, 0]*side-forearm) < 12) & (t.form.arm > .8)]
        middle = np.array([side*forearm, *(skin[:, 1:].min(0)+skin[:, 1:].max(0))/2])
        d = unit((end-centre)*(0, 1, 1))
        grip = middle+d*((skin-middle) @ d.T).max(0)[:, None]
        far = forearm-abs(centre[0])
        ring = [end-out*3-axis*9, end-out*1.2-axis*1, end*.45+(grip+d*6-axis*far)*.55+axis*far*.22, grip+d*4.5-axis*far*.35, grip+d*3.5-axis*2, grip+d*2.5, grip-d*3.]
    n = len(ring)
    f.grid(tile, np.array(ring), np.broadcast_to(out, (n, *out.shape)), np.broadcast_to(load, (n, *load.shape)), .5)


def ring_strap(f, arm, at, span, tile='strap', lift=1.5):
    """A round strap over the folds of a sleeve."""
    p, n, load = arm.at(np.full(25, at), np.linspace(0, arm.p.shape[1]-1, 25))
    mid = p[:-1].mean(0)
    far = np.linalg.norm((p-mid)[:, 1:], axis=1)
    taut = mid + unit((p-mid)*(0, 1, 1))*np.maximum(far, far.mean()+3)[:, None]
    f.strip(tile, loop_smooth(taut, 2)+n*lift, unit(loop_smooth(n, 4)), load, span, 12)


def belt(f, garment, at, span=37, tile='strap', left='leftBody', right='rightBody', columns=35):
    """Around both halves at row `at`. Returns where the buckle goes."""
    l, r = garment.surf(left), garment.surf(right)
    cols = np.linspace(0, columns-1, 29)
    a, b = l.at(np.full(29, at), cols), r.at(np.full(29, at), cols)
    p, n, load = (np.vstack([x, y[-2::-1]]) for x, y in zip(a, b))
    n = loop_smooth(n, 6)
    # Taut over every fold it holds down.
    fold = np.vstack([u.at(np.full(99, at+d), np.linspace(0, columns-1, 99))[0] for u in (l, r) for d in (-1., 0, 1.)])
    about = lambda q: (np.arctan2(q[:, 0], q[:, 2]-10), np.hypot(q[:, 0], q[:, 2]-10))
    (g, _), (around, far) = about(p), about(fold)
    level = loop_smooth(p[:, 1:2], 4)[:, 0]
    reach = np.array([far[abs((around-e+np.pi) % TAU-np.pi) < .13].max() for e in g])[:, None]
    reach = loop_smooth(np.maximum(loop_smooth(reach, 2), reach), 1)
    p = np.column_stack([np.sin(g)*reach[:, 0], level, 10+np.cos(g)*reach[:, 0]])
    f.strip(tile, p+n*.5, unit(n*(1, .25, 1)), load, span, 8, lift=(-1.5, 2.6, 3.2, 3.2, 2.6, -1.5))
    return p[0]+(0, 0, 7), load[0]


def wrap(f, surface, tile, start, span, repeat, lift):
    """Fit each row to its own circumference and weights, including the turned edges.

    The first and last columns of the surface are the same seam. A straight
    extrusion of the bottom edge cuts through the flare of the ribs or hips.
    """
    p, n, load = surface.p, surface.n, surface.w
    cut = np.array([0., 0., .08, .5, .92, 1., 1.])
    levels = start+span*cut[:, None]
    r = np.array([np.interp(y, column, np.arange(len(p))) for y, column in zip(
        np.broadcast_to(levels, (len(cut), p.shape[1])).T, p[..., 1].T)]).T
    c = np.broadcast_to(np.arange(p.shape[1]), r.shape)
    normal = unit(w.read(n, r, c)*(1, .25, 1))
    at = w.read(p, r, c)+normal*np.array(lift)[:, None, None]
    weights = w.read(load, r, c)
    for i in range(0, p.shape[1]-1, repeat):
        sl = slice(i, i+repeat+1)
        f.grid(tile, at[:, sl], normal[:, sl], weights[:, sl], .35, r=cut*4)
    return at, normal, weights


def buckle(t, p, load, metal='8f9088', dark='2b2d2b'):
    t.case(p, (54, 43, 8), load, metal, METAL, bevel=5)
    t.case(p+(0, 0, 4), (41, 30, 7), load, dark, bevel=4)
    t.case(p+(0, 0, 8), (17, 34, 5), load, '9c9d94', METAL, bevel=3)


def drawcord(f, garment, at, strands, colour):
    """A bow in front of the waistband. Its ends hang from `strands`."""
    t = f.t
    for side, name in SIDE:
        p, n, load = garment.surf(name+'Hip').at(at, .75)
        snap(t, p+n*3.4, n, load)
        knot = np.array([[0, 0, 4], [-4, -3, 8], [-7, -6, 9], [4, -4, 10], [13, -9, 9], [15, -17, 7], [6, -14, 9], [-5, -7, 10],
                         [-3, -18, 9], [0, -34, 7], [1, -54, 6], [2, -64+7*side, 6]])
        path = p + knot*(side, 1, 1)
        fine = np.linspace(0, len(path)-1, 34)
        path = np.stack([np.interp(fine, np.arange(len(path)), path[:, i]) for i in range(3)], 1)
        for _ in range(2):
            path[1:-1] = (path[:-2]+2*path[1:-1]+path[2:])/4
        loads = strands.hang(path, np.tile(load, (len(path), 1)))
        t.cord(path, 2.1, loads, colour, TWILL, n=5, width=.3)
        t.case(path[-1]-(0, 4, 0), (5.5, 13, 5.5), loads[-1], 'c9ced4', METAL, bevel=1.5)


def pouch(t, colour, flap, clasp='d8bc7a'):
    """On her left hip. The right one is kept clear for the pistol."""
    p = np.array([139, 994, 52])
    t.case(p, (92, 72, 50), 'hips', colour, angle=.78, bevel=10)
    t.case(p+[16, 13, 17], (90, 33, 13), 'hips', colour, angle=.78, bevel=5)
    t.case(p+[20, -2, 21], (20, 22, 8), 'hips', flap, angle=.78)
    t.case(p+[24, 1, 24], (8, 8, 4), 'hips', clasp, METAL, angle=.78)


def socks(t, colour):
    for side, name in SIDE:
        t.turned((47*side, 0, -34), [(151, 24, 30), (155, 30, 36), (173, 30, 36), (176, 26, 31)], name+'LowerLeg', colour, n=16)


def hug(path, n, lift):
    """Evens out a ring around her, without cutting into what sticks out."""
    soft = loop_smooth(path, 3)
    return soft + n*(np.maximum(0, ((path-soft)*n).sum(1))+lift)[:, None]


def leg_ring(f, tile, side, y, span, lift=2.6, drop=0., repeat=9, width=.5):
    """A strap around her bare thigh."""
    from kaia_patterns import leg_axis
    cx, cz = leg_axis(y)
    path, loads = [], []
    for a in np.linspace(0, TAU, 37):
        d = np.array((np.sin(a), 1e-6, np.cos(a)))
        p, load = f.t.cast((side*cx, y+drop*np.cos(a), cz), d, trunk=False, side=side)
        path.append(p)
        loads.append(load)
    path, loads = np.array(path), np.array(loads)
    n = unit((path-(side*cx, y, cz))*(1, 0, 1))
    path = hug(path, n, 0)
    f.strip(tile, path+n*lift, n, loads, span, repeat, lift=(-5, 1.4, 1.9, 1.9, 1.4, -5), width=width)


def case_straps(f, leg, cut, heights=((797, 27), (744, 20)), tile='strap', crotch=880.):
    """Straps that hold the case on her thigh."""
    for y, span in heights:
        p, n, load = leg.at((y-cut.hem)/(crotch-cut.hem)*(cut.rows-1), np.arange(leg.p.shape[1]*1.))
        f.strip(tile, loop_smooth(p, 1)+n*2.2, n, load, span, 12)


def turn_up(f, tube, at, width, tile, lift=2.5, repeat=9, axis=None, columns=28):
    """The end of a sleeve or leg, folded back on the outside. `at` is the row where it starts, `width` in mm."""
    cols = np.linspace(0, tube.p.shape[1]-1, columns)
    p, n, load = tube.at(np.full(columns, at), cols)
    q = tube.at(np.full(columns, at+(2.5 if at < len(tube.p)/2 else -2.5)), cols)[0]
    up = unit((q-p)[:-1].mean(0)) if axis is None else np.asarray(axis, 'f8')
    mid = p[:-1].mean(0)
    flat = p - mid
    flat -= np.outer(flat @ up, up)
    size = np.linalg.norm(flat, axis=1, keepdims=True)
    # Two layers of cloth are stiff: a rounder tube than the one below.
    far = loop_smooth(size*.5 + size.max()*.5, 3)
    out = unit(flat)
    wave = np.sin(np.linspace(0, TAU*3, columns))[:, None]*.9
    ring = lambda h, d: mid + out*(far+d) + up*h
    rows = [ring(3, -5.), ring(-1.5, -2.5), ring(-2., lift), ring(width*.3, lift+1.6+wave), ring(width*.75, lift+2.6-wave),
            ring(width, lift+2.), ring(width+.8, lift-.4), ring(width-3, lift-5)]
    face = [-out, -out-up, out-up, out, out, out+up*.6, up, up-out*.2]
    v = np.array((0, .03, .07, .3, .75, .94, .99, 1.))*4
    for start in range(0, columns-1, repeat):
        sel = slice(start, min(columns-1, start+repeat)+1)
        part = np.array([r[sel] for r in rows])
        f.grid(tile, part, np.array([np.broadcast_to(e, p.shape)[sel] for e in face]), np.broadcast_to(load[sel], (*part.shape[:2], load.shape[1])), .5,
               r=4-v, c=np.linspace(0, 4*(part.shape[1]-1)/repeat, part.shape[1]))


def neckline(garment, first):
    """The line a collar is sewn to, from her right front around the nape to the left: points and weights.
    `first` is the row of the front panels where it starts.

    The panels end at the shoulder seam, beside her neck. Behind it the collar lies on the yoke in an arc."""
    halves = []
    for name in ('right', 'left'):
        a, b = garment.surf(name+'Front'), garment.surf(name+'Back')
        side, nape = a.p[-1, 0], .3*b.p[-2, -1]+.7*b.p[-3, -1]
        turn = np.radians([18, 36, 54, 72, 90])[:, None]
        arc = np.hstack([side[0]*np.cos(turn), side[1]+(nape[1]-side[1])*np.sin(turn)**2, side[2]+(nape[2]-side[2])*np.sin(turn)])
        # Rounder than an ellipse, as her neck is.
        arc[:, [0, 2]] += (arc[:, [0, 2]]-(0, -8))*.09*np.sin(2*turn)
        load = np.linspace(0, 1, 6)[1:, None]
        halves.append([np.vstack([a.p[first:, 0], arc]), np.vstack([a.w[first:, 0], (1-load)*a.w[-1, 0]+load*b.w[-3, -1]])])
    (p, load), (q, more) = halves
    return np.vstack([p, q[-2::-1]]), np.vstack([load, more[-2::-1]])


def clear_nape(p, room=6.):
    """Takes the edge of a yoke around her neck instead of through it: to call before the normals are worked out."""
    x, y, z = p.T
    out = unit((p-(0, 0, -8.))*(1, 0, 1))
    return p + out*(room*s(-6, -24, z)*s(1380, 1392, y)*s(74, 52, abs(x)))[:, None]


def collar(f, tile, path, load, rise, fall=0., points=12., count=33, lean=.12, repeat=8, over=None):
    """Stands along `path`, leaning in by `lean`: a number, or one in front and one at the nape.
    With `fall` it folds and lies on the garment `over`, longer at its `points`."""
    d = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(path, axis=0), axis=1))])
    at = np.linspace(0, d[-1], count)
    read = lambda v: np.stack([np.interp(at, d, v[:, i]) for i in range(v.shape[1])], 1)
    p, load = read(path), read(load)
    for _ in range(3):
        p[1:-1] = (p[:-2]+2*p[1:-1]+p[2:])/4
    out = unit((p-(0, 0, -14.))*(1, 0, 1))
    up = np.array([0, 1., 0])
    end = abs(np.linspace(-1, 1, count))[:, None]**6
    back = s(20, -35, p[:, 2])[:, None]
    lean = lean if np.isscalar(lean) else lean[0]+(lean[1]-lean[0])*back
    rows = [p-up*(4+5*back)+out*(1.5+3.5*back), p+up*rise*.5-out*rise*lean*.5, p+up*rise-out*rise*lean]
    face = [out, out, out]
    if fall:
        top = rows[-1]
        drop = fall + points*end
        rows += [top+up*2.5+out*3, top+out*6-up*1]
        laid = [top+out*(6+drop*.7*e)-up*drop*.72*e for e in (.5, 1.)]
        body = w.Body(over.q, over.fine_n, 3.)
        for q in laid:
            for _ in range(20):
                i = body.tree.query(q)[1]
                q += body.n[i]*(np.maximum(0, 3.5-((q-body.p[i])*body.n[i]).sum(1))*.6)[:, None]
            q[1:-1] = (q[:-2]+2*q[1:-1]+q[2:])/4
        rows += [*laid, laid[1]-up*2.5-out, laid[0]-up*2.]
        face = [-out, -out, -out+up*.5, up, out+up*.6, out+up*.3, out, -up, -out]
        v = np.array((0, .1, .2, .25, .3, .62, .97, 1., 1.))*4
    else:
        rows += [top_ for top_ in (rows[-1]+up*2-out*1.6, rows[-1]-out*3.2, rows[1]-out*3, rows[0]-out*3)]
        face += [up, -out, -out, -out]
        v = np.array((0, .5, .95, 1., .95, .5, 0))*4
    for start in range(0, count-1, repeat):
        sel = slice(start, min(count-1, start+repeat)+1)
        part = np.array([r[sel] for r in rows])
        f.grid(tile, part, np.array([np.broadcast_to(e, p.shape)[sel] for e in face]),
               np.broadcast_to(load[sel], (*part.shape[:2], load.shape[1])), .5, r=v, c=np.linspace(0, 4*(part.shape[1]-1)/repeat, part.shape[1]))
    return np.array(rows), out


def laces(t, colour, count=4):
    """Crossed over the vamp, which they follow when the toes bend."""
    for side, _ in SIDE:
        for i in range(count):
            for sign in (1, -1):
                points, weights = [], []
                for q in (-1, 0, 1):
                    p, load = t.cast((side*46 + sign*16*q, 65 + i*15 + q*5, -112), (0, 0, 1), trunk=False)
                    points.append(p+[0, 0, 2.5 + .5*sign])
                    weights.append(load)
                t.cord(points, 2., np.array(weights), colour, TWILL, n=4, width=.25)


def waist(t, m, low, high, legs):
    """Her bare waist between two garments. The scan has the folds of its old belt there.

    Trousers hide her from `low` down to `legs`."""
    from kaia_patterns import rays
    h = t.pos[t.form.tri, 1]
    t.covered |= (h.min(1) > legs) & (h.max(1) < low+10) & (t.form.arm[t.form.tri].max(1) < .3)
    ys, angles = np.sort(np.concatenate([np.linspace(low, high, 17), np.arange(1045, 1068, 3.7)])), np.linspace(0, TAU, 49)
    d = np.column_stack([np.sin(angles[:-1]), np.zeros(48)+1e-5, np.cos(angles[:-1])])
    tri = m.tri[m.form.arm[m.tri].max(1) < .3]
    wide = np.linspace(low-36, high+24, 30)
    r = np.array([rays(m.p, tri, np.tile((0., y, 11.), (48, 1)), d, first=False, far=230.) for y in wide])
    # She leans a little. Even sides show better, but never outside the garments.
    r = np.minimum(r, (r+r[:, (-np.arange(48)) % 48])/2)
    around = lambda f: f(np.hstack([r]*3))[:, 48:96]
    r = around(lambda g: maximum_filter(minimum_filter(g, (7, 7), mode='nearest'), (7, 7), mode='nearest'))
    r = around(lambda g: gaussian_filter(g, (2.6, 1.6), mode='nearest'))
    r = np.array([np.interp(ys, wide, c) for c in r.T]).T
    # Finer around the navel.
    a = np.sort(np.concatenate([np.arange(-20, 21)*TAU/48, *(np.array((.018, .036, .056, .08))*e for e in (-1, 1)), np.arange(21, 28)*TAU/48]))
    r = np.array([np.interp(a % TAU, angles, np.append(c, c[0])) for c in r])
    a = (a+np.pi) % TAU - np.pi
    x = np.sin(a)*r
    y = ys[:, None]
    front = s(1.2, .8, abs(a))
    # The midline, the navel, and the furrow of the back.
    r = r - front*(1.5*s(13, 0, abs(x))*s(1030, 1050, y) + 6.*np.exp(-(x/4.)**2-((y-1056)/7.5)**2))
    r = r - 3.*s(20, 0, abs(x))*s(2.2, 2.6, abs(a))
    # Under both hems it makes room.
    r = r - 8*s(high-38, high-20, y) - 6*s(low+26, low+10, y)
    p = np.stack([np.sin(a)*r, np.broadcast_to(y, r.shape), 11+np.cos(a)*r], -1)
    load = w.borrow(p.reshape(-1, 3), m.p, m.form.weights).reshape(*r.shape, -1)
    load = gaussian_filter(load, (1., 1.5, 0), mode=('nearest', 'wrap', 'nearest'))
    load = np.where(load < .004, 0, load)
    load /= load.sum(-1, keepdims=True)
    t.grid(p, load, k.FAIR, SKIN, outward=p*(1, 0, 1), width=.5)


def shoulder(f, m, top, cloth, trim, neck, arm, ease=3.6):
    """Both straps of a sleeveless top, over the ridge that a tube around her body cannot reach.

    They go on from the edges that the rules `neck` and `arm` cut into `top`."""
    from kaia_patterns import rays
    along = np.linspace(-.07, 1.07, 17)
    tri = m.tri[m.form.arm[m.tri].mean(1) < .75]
    rows, half = top.fit.p[:, :, 1].mean(1), top.fit.p.shape[1]//2

    def tube(x, y, front):
        i = int(np.searchsorted(rows, y))
        q = top.fit.p[i-1]+(top.fit.p[i]-top.fit.p[i-1])*(y-rows[i-1])/(rows[i]-rows[i-1])
        q = q[abs((top.fit.angles+np.pi) % TAU-np.pi) < np.pi/2] if front else q[half//2:half*3//2+1]
        i = np.argsort(q[:, 0])
        return np.interp(x, q[i, 0], q[i, 2])
    for side, _ in SIDE:
        d = np.column_stack([0*along+1e-5, np.sin(np.pi*along), np.cos(np.pi*along)])
        reach = lambda x: gaussian_filter(np.array([rays(m.p, tri, np.column_stack([v, 0*v+1344, 0*v-14]), d, far=95.) for v in x]), (1., 1.), mode='nearest')
        a, b = np.full(17, 55.), np.full(17, 85.)
        u = np.linspace(30, 130, 401)
        for _ in range(3):
            high = reach(side*np.array([a, b]))
            for edge, rule, r, first in ((a, neck, high[0], True), (b, arm, high[1], False)):
                y, z = np.minimum(1344+d[:, 1]*r, 1374), -14+d[:, 2]*r
                inside = np.array([top.fit.rules[rule](u, h, e, 0.)*np.ones(401) > 0 for h, e in zip(y, z)])
                edge[:] = u[inside.argmax(1)] if first else u[400-inside[:, ::-1].argmax(1)]
                edge[1:-1] = gaussian_filter(edge, 1.2, mode='nearest')[1:-1]
        x = side*(a+1+(b-a-2)*np.linspace(0, 1, 7)[:, None])
        r = reach(x) + ease
        p = np.stack([x, 1344+d[:, 1]*r, -14+d[:, 2]*r], -1)
        # Both ends lie on the cloth they are sewn to.
        for front, order in ((True, range(8)), (False, range(16, 8, -1))):
            for j in order:
                y = p[:, j, 1].mean()
                if y < 1355:
                    last, gap = j, tube(p[:, j, 0], y, front) + (.8 if front else -.8) - p[:, j, 2]
                p[:, j, 2] += gap*s(6, 0, abs(j-last))
        n = np.cross(np.gradient(p, axis=0), np.gradient(p, axis=1))
        n = unit(n*np.sign((n*d).sum(-1, keepdims=True)))
        load = gaussian_filter(w.borrow(p.reshape(-1, 3), m.p, m.form.weights).reshape(*r.shape, -1), (1., 1., 0), mode='nearest')
        load[load < .004] = 0
        load /= load.sum(-1, keepdims=True)
        for i in (0, 8):
            f.grid(cloth, p[:, i:i+9], n[:, i:i+9], load[:, i:i+9], .4)
        for e, i in ((0, 1), (-1, -2)):
            f.strip(trim, p[e]+unit(p[i]-p[e])*2.5+n[e]*.4, n[e], load[e], 9., 9, lift=(-2.4, .9, 1.3, 1.3, .9, -2.4))


def shoe_top(f, tile, low=97., high=121.):
    """The padded edge of a low shoe."""
    for side, _ in SIDE:
        rows, loads = [], []
        for y in (low, (low+high)/2, high):
            hits = [f.t.cast((47*side, y, -34), (np.sin(a), 1e-5, np.cos(a)), trunk=False, side=side) for a in np.linspace(0, TAU, 33)]
            rows.append(loop_smooth(np.array([p for p, _ in hits]), 2))
            loads.append([load for _, load in hits])
        (a, b, c), (la, lb, lc) = rows, np.array(loads)
        out = unit((b-(47*side, 0, -34))*(1, 0, 1))
        p = np.array([a-out*.6, a+out*2.2+(0, 2, 0), b+out*3.2, c+out*2.4-(0, 2, 0), c+out*.4+(0, 1, 0), c-out*6-(0, 2, 0)])
        load = np.array([la, la, lb, lc, lc, lc])
        for i in range(0, 32, 8):
            part = p[:, i:i+9]
            f.grid(tile, part, np.broadcast_to(out[i:i+9], part.shape), load[:, i:i+9], .45)


def watch(t, strap, face):
    """On her left wrist, where it covers the seam between arm and hand."""
    bone = 'leftLowerArm'
    t.turned((0, 1339, 13), [(500, 15, 23), (502, 20, 28), (532, 20, 28), (534, 15, 23)], bone, strap, WAX, axis=0)
    t.turned((517, 1359, 13), [(-4, 17, 17), (4, 18, 18), (7, 17, 17), (8, 0, 0)], bone, '919699', METAL, n=16)
    t.turned((517, 1367, 13), [(-1, 14, 14), (0, 14, 14), (1, 0, 0)], bone, face, METAL, n=16)
    t.cord([(511, 1368.6, 17), (517, 1368.6, 13), (517, 1368.6, 4)], 1., bone, k.INK, n=4)


def softly(a, b, round_=7.):
    """The smaller of both, without a corner where they meet."""
    return -round_*np.logaddexp(-a/round_, -b/round_)+round_*.15


def whole(fit, lines):
    """Join the pieces of each opening. Start each closed loop at its highest point."""
    around = fit.p.shape[1]-1
    lines, out = [(v.copy(), c) for v, c in lines], []
    while lines:
        line, closed = lines.pop()
        found = True
        while found and not closed:
            found = False
            for i, (other, shut) in enumerate(lines):
                a, b, c, d = (fit.at(v[None])[0][0] for v in (line[0], line[-1], other[0], other[-1]))
                if shut or min(np.linalg.norm(b-c), np.linalg.norm(a-d)) > 9:
                    continue
                first, last = (line, other) if np.linalg.norm(b-c) < np.linalg.norm(a-d) else (other, line)
                last[:, 1] += around*np.round((first[-1, 1]-last[0, 1])/around)
                line = np.vstack([first, last])
                del lines[i]
                found = True
                break
        if closed:
            i = int(fit.at(line)[0][:-1, 1].argmax())
            lap = line[-1]-line[0]
            line = np.vstack([line[i:-1], line[:i+1]+lap])
        out.append((line, closed))
    return out


class FittedCloth:
    """A `Fitted` tube on its way into the mesh."""
    def __init__(self, fit):
        self.fit = fit
        self.p, self.n, self.w = fit.at(fit.rc)

    def shell(self):
        edge = [self.fit.at(line)[0] for lines in self.fit.edges for line, _ in lines]
        import kaia_patterns
        rim = np.vstack([*edge, self.p[kaia_patterns.rim_of(self.fit.faces)]]) if not edge else np.vstack(edge)
        return self.p, self.n, rim

    def where(self, paint):
        """For designs that depend on the place on her body: `paint(x, y, z)` instead of rows and columns."""
        def read(r, c, mm):
            key = (r.shape, float(r.flat[0]), float(c.flat[0]), float(r.flat[-1]))
            if getattr(self, 'key', None) != key:
                self.key, self.place = key, w.read(self.fit.p, r, c)
            return paint(*np.moveaxis(self.place, -1, 0))
        return read


def conceal(t, m, layers, shoes=236., bare=False, seen=None, midriff=None, cut=None):
    """Leaves out what nobody sees: her body under the clothes and clothes under others.

    `layers` from the innermost to the outermost, each with how far from an edge one can look under it.
    A third value hides what hangs just below a hem as well. `seen(x, y, z)` marks skin that always stays.
    `cut`: the `Fitted` whose whole inside goes, folds of the old clothes included.
    `midriff`: heights between which `waist` takes the place of her scanned body.
    Nothing below `shoes` is left out. `bare`: her wrists show, without the flare of the gloves."""
    import kaia_patterns as pat
    form = t.form
    t.pos = np.where((t.pos[:, 1] < 245)[:, None] & (form.pos[:, 1:2]*1000 < 245), t.pos, m.p)
    if bare:
        x, y, z = t.pos.T
        u = abs(x)
        size = np.hypot((y-1339.5)/curve(u, (484, 18), (512, 14)), (z-13)/curve(u, (484, 25), (512, 22)))
        f = 1 + (1/np.maximum(size, 1)-1)*s(484, 500, u)*(form.arm > .5)
        t.pos = np.column_stack([x, 1339.5+(y-1339.5)*f, 13+(z-13)*f])
    t.norm = smooth_normals(t.pos, form.tri)
    t.lo, t.hi = t.pos[form.tri].min(1), t.pos[form.tri].max(1)
    shells = [(g.shell(), margin) for g, *margin in layers]
    under = np.zeros(len(t.pos), bool)
    for (p, n, rim), margin in shells:
        under |= pat.beneath(t.pos, p, n, rim, *margin)
    under &= form.pos[:, 1]*1000 > shoes
    if cut is not None:
        x, y, z = t.pos.T
        inside = np.min([rule(x, y, z, np.arctan2(x, z)) for rule in cut.rules], axis=0)
        under |= (y > cut.low+15) & (y < 1330) & (inside > 14) & (form.arm < np.where(y < 1228, .7, .3))
    if seen is not None:
        under &= ~seen(*t.pos.T)
    t.covered = under[form.tri].all(1)
    if cut is not None:
        # Folds of the armpit that hang below the armhole.
        x, y, _ = np.moveaxis(t.pos[form.tri], -1, 0)
        t.covered |= (inside[form.tri] > 2).all(1) & (abs(x).min(1) > 82) & (y.min(1) > 1175) & (y.max(1) < 1264)
        # What is left behind the edge goes deeper, so that it stays there when she bends her arm.
        x, y, _ = t.pos.T
        t.pos = t.pos - t.norm*(6*s(0, 9, inside)*s(60, 80, abs(x))*s(1175, 1190, y)*s(1320, 1290, y))[:, None]
    if midriff:
        y = t.pos[form.tri, 1]
        t.covered |= (y > midriff[0]+4).all(1) & (y < midriff[1]-2).all(1) & (form.arm[form.tri].max(1) < .3)
    gone = np.ones(len(t.pos), bool)
    gone[form.tri[~t.covered]] = False
    t.pos[gone] = form.pos[gone]*1000
    for i, (g, *_) in enumerate(layers):
        g.gone = np.zeros(len(g.p), bool)
        for (p, n, rim), margin in shells[i+1:]:
            g.gone |= pat.beneath(g.p, p, n, rim, *margin, deep=40., skin=6.)
