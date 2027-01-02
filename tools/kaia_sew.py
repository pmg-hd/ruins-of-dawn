"""A small cloth workshop: panels on grids, a drape simulation and a relief bake.

Garments are laid out around the bind pose, draped on Kaia with her arms
lowered and brought back to the bind pose through the same skinning weights.
The game receives a light mesh. The folds of the fine one go into a normal map.
Needs NumPy, SciPy and Numba. Millimetres throughout.
"""
import numpy as np
from numba import njit
from scipy.spatial import cKDTree

from kaia_clothes import SIDE, s, smooth_normals, unit


def turn(axis, angle):
    a, b = [(1, 2), (2, 0), (0, 1)][axis]
    m = np.eye(3)
    m[a, a] = m[b, b] = np.cos(angle)
    m[b, a] = np.sin(angle)
    m[a, b] = -m[b, a]
    return m


def relaxed(form, lower=.95, elbow=.28, apart=.06):
    """Arms down and slightly bent, feet apart: the shape clothes are seen in most."""
    names = list(form.ids)
    pose = np.tile(np.eye(4), (len(names), 1, 1))
    at = lambda n: np.array(form.joints[n]) * 1000

    def about(centre, r):
        m = np.eye(4)
        m[:3, :3] = r
        m[:3, 3] = centre - r @ centre
        return m
    fingers = ('Hand', 'Index', 'Middle', 'Ring', 'Little', 'Thumb')
    for side, name in SIDE:
        shrug = about(at(name+'Shoulder'), turn(2, -side*.10))
        arm = shrug @ about(at(name+'UpperArm'), turn(2, -side*(lower-.10)))
        fore = arm @ about(at(name+'LowerArm'), turn(1, -side*elbow))
        leg = about(at(name+'UpperLeg'), turn(2, side*apart))
        for i, n in enumerate(names):
            if n == name+'Shoulder':
                pose[i] = shrug
            elif n == name+'UpperArm':
                pose[i] = arm
            elif n.startswith(name) and ('LowerArm' in n or any(f in n for f in fingers)):
                pose[i] = fore
            elif n.startswith(name) and any(e in n for e in ('Leg', 'Foot', 'Toes')):
                pose[i] = leg
    return pose


def skin(p, w, pose):
    m = np.tensordot(w, pose, 1)
    return np.einsum('nij,nj->ni', m[:, :3, :3], p) + m[:, :3, 3]


def unskin(p, w, pose):
    m = np.linalg.inv(np.tensordot(w, pose, 1))
    return np.einsum('nij,nj->ni', m[:, :3, :3], p) + m[:, :3, 3]


class Sheet:
    """Quads on a shared list of points. `charts` remembers each grid for the texture."""
    def __init__(self):
        self.p = np.zeros((0, 3))
        self.charts = {}
        self.flipped = set()      # seen from outside, these run clockwise

    def add(self, name, points, weld=None, loop=False, flip=False):
        """`weld`: ids to use instead of new points, -1 where there are none."""
        rows, cols = points.shape[:2]
        ids = np.full((rows, cols), -1) if weld is None else weld.copy()
        new = ids < 0
        ids[new] = len(self.p) + np.arange(new.sum())
        self.p = np.vstack([self.p, points[new]])
        if loop:
            ids = np.column_stack([ids, ids[:, 0]])
        self.charts[name] = ids
        if flip:
            self.flipped.add(name)
        return ids

    def finer(self):
        """Every cell split in four. Old points keep their ids."""
        f = Sheet()
        f.p = self.p
        f.flipped = self.flipped
        middle = {}

        def mid(a, b):
            key = (a, b) if a < b else (b, a)
            if key not in middle:
                middle[key] = len(self.p) + len(middle)
            return middle[key]
        for name, g in self.charts.items():
            r, c = g.shape
            h = np.zeros((2*r-1, 2*c-1), int)
            h[::2, ::2] = g
            for i, j in np.ndindex(r, c-1):
                h[2*i, 2*j+1] = mid(g[i, j], g[i, j+1])
            for i, j in np.ndindex(r-1, c):
                h[2*i+1, 2*j] = mid(g[i, j], g[i+1, j])
            f.charts[name] = h
        pairs = np.array(list(middle))
        edge = (self.p[pairs[:, 0]] + self.p[pairs[:, 1]])/2
        centres = []
        n = len(self.p) + len(pairs)
        for name, g in self.charts.items():
            h = f.charts[name]
            r, c = g.shape
            k = np.arange((r-1)*(c-1)).reshape(r-1, c-1) + n
            h[1::2, 1::2] = k
            n += k.size
            centres.append((self.p[g[:-1, :-1]] + self.p[g[1:, :-1]] + self.p[g[:-1, 1:]] + self.p[g[1:, 1:]]).reshape(-1, 3)/4)
        f.p = np.vstack([self.p, edge, *centres])
        return f

    def quads(self, names=None):
        out = []
        for name, g in self.charts.items():
            if names is None or name in names:
                q = np.stack([g[:-1, :-1], g[:-1, 1:], g[1:, 1:], g[1:, :-1]], -1).reshape(-1, 4)
                out.append(q[:, ::-1] if name in self.flipped else q)
        q = np.vstack(out)
        return q[(q[:, 0] != q[:, 1]) | (q[:, 2] != q[:, 3])]

    def tri(self, names=None):
        q = self.quads(names)
        t = np.vstack([q[:, [0, 1, 2]], q[:, [0, 2, 3]]])
        return t[(t[:, 0] != t[:, 1]) & (t[:, 1] != t[:, 2]) & (t[:, 0] != t[:, 2])]

    def links(self):
        """Neighbours along the threads, across them, and two apart for bending."""
        along, shear, bend = [], [], []
        for g in self.charts.values():
            along += [np.stack([g[:, :-1], g[:, 1:]], -1).reshape(-1, 2), np.stack([g[:-1], g[1:]], -1).reshape(-1, 2)]
            shear += [np.stack([g[:-1, :-1], g[1:, 1:]], -1).reshape(-1, 2), np.stack([g[:-1, 1:], g[1:, :-1]], -1).reshape(-1, 2)]
            bend += [np.stack([g[:, :-2], g[:, 2:]], -1).reshape(-1, 2), np.stack([g[:-2], g[2:]], -1).reshape(-1, 2)]
            if (g[:, 0] == g[:, -1]).all():
                bend.append(np.stack([g[:, -2], g[:, 1]], -1))
        clean = lambda e: (lambda u: u[u[:, 0] != u[:, 1]])(np.unique(np.sort(np.vstack(e), 1), axis=0))
        return clean(along), clean(shear), clean(bend)


@njit(cache=True)
def _solve(p, inv, e, rest, stiff, low):
    for k in range(len(e)):
        a, b = e[k]
        w = inv[a] + inv[b]
        if w == 0.:
            continue
        x, y, z = p[a, 0]-p[b, 0], p[a, 1]-p[b, 1], p[a, 2]-p[b, 2]
        d = (x*x + y*y + z*z)**.5
        if d < 1e-6:
            continue
        # `low`: resists being squeezed less than being pulled, like real cloth.
        c = (d-rest[k]) / d * (stiff if d > rest[k] else low) / w
        p[a, 0] -= x*c*inv[a]
        p[a, 1] -= y*c*inv[a]
        p[a, 2] -= z*c*inv[a]
        p[b, 0] += x*c*inv[b]
        p[b, 1] += y*c*inv[b]
        p[b, 2] += z*c*inv[b]


class Body:
    """What the cloth rests on, as oriented points."""
    def __init__(self, p, n, room):
        self.p, self.n, self.room = p, n, np.broadcast_to(room, len(p)).copy()
        self.tree = cKDTree(p)

    def contact(self, q, deep=26.):
        d, i = self.tree.query(q, k=4, workers=-1)
        w = 1/(d+2)**2
        w /= w.sum(1, keepdims=True)
        n = unit((self.n[i]*w[..., None]).sum(1))
        at = (self.p[i]*w[..., None]).sum(1)
        gap = ((q-at)*n).sum(1)
        need = (self.room[i]*w).sum(1) - gap
        # A point deep inside belongs to the other side of a limb.
        return n, np.where((need > 0) & (gap > -deep), need, 0.)


def drape(sheet, start, rest_p, body, scale=None, steps=260, inv=None, gravity=9., bend=.12, squash=.55,
          pressure=0., settle=40, hold=None, friction=.55, verbose=''):
    """Let `sheet` fall on `body`. `scale(a, b)` gives extra length per thread, `hold(p)` adds limits."""
    p = start.copy()
    inv = np.ones(len(p)) if inv is None else inv
    sets = []
    for e, k, low in zip(sheet.links(), (1., .45, bend), (squash, .2, bend)):
        rest = np.linalg.norm(rest_p[e[:, 0]]-rest_p[e[:, 1]], axis=1)
        if scale is not None:
            rest = rest*scale(e)
        sets.append((e.astype(np.int64), rest, k, low))
    rest_full = {id(r): r.copy() for _, r, *_ in sets}
    # Two apart: as long as the way through the middle, so that flat is the natural shape.
    tri = sheet.tri()
    old = p.copy()
    drag = .965
    grow = [(rest, rest.copy()/(1 if scale is None else scale(e))) for e, rest, *_ in sets]
    for n in range(steps):
        # The extra length comes little by little, so that it gathers instead of falling over.
        for rest, plain in grow:
            if scale is not None and n < steps-settle:
                part = s(0, steps-settle, n)
                rest[:] = plain + (rest_full[id(rest)]-plain)*part
        v = (p-old)*drag
        speed = np.linalg.norm(v, axis=1, keepdims=True)
        v *= np.minimum(1, 5/np.maximum(speed, 1e-9))
        old = p.copy()
        fade = s(steps, steps-settle, n)
        normal = smooth_normals(p, tri) if pressure and n % 4 == 0 else (normal if pressure else 0)
        p = p + (v + (np.array([0, -gravity*.012, 0]) + pressure*.012*normal)*max(.25, fade)) * inv[:, None]
        for _ in range(7):
            for e, rest, k, low in sets:
                _solve(p, inv, e, rest, k, low)
        if hold is not None:
            p = hold(p, n/steps)
        face, need = body.contact(p)
        p = p + face*(need*inv)[:, None]
        # Cloth grips where it lies.
        touch = (need > 0)[:, None]
        slide = p-old
        slide -= face*(slide*face).sum(1)[:, None]
        p = np.where(touch, p - slide*friction, p)
        if n > steps-settle:
            old = p - (p-old)*.6
    if verbose:
        print(f'{verbose}: {len(p)} points, last step {np.linalg.norm(p-old, axis=1).mean():.3f} mm')
    return p


def borrow(p, form_p, weights, k=8, far=9.):
    d, i = cKDTree(form_p).query(p, k=k)
    share = 1/(d**2+far)
    return (weights[i]*(share/share.sum(1, keepdims=True))[..., None]).sum(1)


def average(sheet, v, times=1, amount=.5, fixed=None):
    e = sheet.links()[0]
    e = np.vstack([e, e[:, ::-1]])
    total = np.bincount(e[:, 0], minlength=len(v)).astype('f8')
    flat = v.reshape(len(v), -1).copy()
    for _ in range(times):
        mean = np.column_stack([np.bincount(e[:, 0], flat[e[:, 1], c], minlength=len(v)) for c in range(flat.shape[1])])
        step = (mean/np.maximum(1, total)[:, None] - flat)*amount
        if fixed is not None:
            step[fixed] = 0
        flat += step
    return flat.reshape(v.shape)


# ---------- Relief and colour ----------
def read(grid, r, c, order=1):
    """Values of a grid at fractional rows and columns."""
    from scipy.ndimage import map_coordinates
    grid = np.asarray(grid, 'f8')
    flat = grid.reshape(*grid.shape[:2], -1)
    at = [np.atleast_1d(r), np.atleast_1d(c)]
    out = [map_coordinates(flat[..., i], at, order=order, mode='nearest') if flat[..., i].any() else np.zeros(at[0].shape)
           for i in range(flat.shape[-1])]
    return np.stack(out, -1).reshape(*np.shape(r), *grid.shape[2:])


class Canvas:
    """Colour, material and relief of the cloth, `size` texels square."""
    def __init__(self, size):
        self.size = size
        self.rgb = np.full((size, size, 3), 70., 'f4')
        self.alpha = np.full((size, size), 170, 'u1')
        self.relief = np.zeros((size, size, 3), 'f4')
        self.relief[..., 2] = 1
        self.kind = np.zeros((size, size), 'u1')
        self.used = np.zeros((size, size), bool)
        self.charts = {}

    def place(self, name, box, shape, paint, low, low_n, fine=None, fine_n=None, hollow=None, margin=3, dust=1.):
        """`paint(r, c, mm)` gives colour, material alpha, kind and height in mm at rows and columns."""
        x0, y0, w, h = box
        rows, cols = shape
        m = margin
        v, u = np.mgrid[-m:h+m, -m:w+m].astype('f8')
        r, c = (v+.5)/h*(rows-1), (u+.5)/w*(cols-1)
        ri, ci = r.clip(0, rows-1), c.clip(0, cols-1)
        du = np.gradient(low, axis=1)
        dv = np.gradient(low, axis=0)
        mm = (np.linalg.norm(read(du, ri, ci), axis=-1), np.linalg.norm(read(dv, ri, ci), axis=-1))
        n = unit(read(low_n, ri, ci))
        t, b = read(du, ri, ci), read(dv, ri, ci)
        t = unit(t - n*(t*n).sum(-1, keepdims=True))
        b = unit(b - n*(b*n).sum(-1, keepdims=True))
        full = n if fine is None else unit(read(fine_n, ri*(len(fine)-1)/(rows-1), ci*(fine.shape[1]-1)/(cols-1), 3))
        colour, alpha, kind, height = paint(ri, ci, mm)
        px, py = mm[0]*(cols-1)/w, mm[1]*(rows-1)/h          # mm per texel
        gx, gy = np.gradient(height, axis=1)/np.maximum(px, .05), np.gradient(height, axis=0)/np.maximum(py, .05)
        full = unit(full - t*gx[..., None] - b*gy[..., None])
        out = np.stack([(full*t).sum(-1), (full*b).sum(-1), np.maximum(.05, (full*n).sum(-1))], -1)
        if hollow is not None:
            # Dust and worn edges: dark in the folds, light on the ridges.
            k = read(hollow, ri*(len(hollow)-1)/(rows-1), ci*(hollow.shape[1]-1)/(cols-1), 1)
            colour = colour*(1 + dust*(.10*s(.3, -3.5, k) - .24*s(-.3, 4.5, k)))[..., None]
        sel = np.s_[y0-m:y0+h+m, x0-m:x0+w+m]
        assert not self.used[sel].any() and y0 >= m and x0 >= m and y0+h+m <= self.size and x0+w+m <= self.size, name
        self.used[sel] = True
        self.rgb[sel], self.alpha[sel], self.kind[sel], self.relief[sel] = colour, alpha, kind, unit(out)
        self.charts[name] = (x0/self.size, y0/self.size, w/self.size, h/self.size, rows-1, cols-1)

    def uv(self, name, r, c):
        x, y, w, h, rows, cols = self.charts[name]
        return np.stack([x + w*np.asarray(c)/cols, y + h*np.asarray(r)/rows], -1)

    def save(self, colour, relief):
        from PIL import Image
        from scipy.ndimage import distance_transform_edt
        # Far away, texels mix with their neighbours: cloth goes on beyond its edge.
        y, x = distance_transform_edt(~self.used, return_distances=False, return_indices=True)
        for sheet in (self.rgb, self.alpha, self.relief, self.kind):
            sheet[...] = sheet[y, x]
        image = np.zeros((self.size, self.size, 4), 'u1')
        image[..., :3] = self.rgb.round().clip(0, 255)
        image[..., 3] = self.alpha
        palettes(image, colour)
        r = np.dstack([(self.relief[..., :2]*.5+.5)*255, self.kind]).round().clip(0, 255).astype('u1')
        Image.fromarray(r).save(relief, compress_level=9)


def palettes(image, path):
    """One palette per material, as `kaia_clothes.finish` does."""
    from PIL import Image
    pixels = np.zeros(image.shape[:2], 'u1')
    palette, alpha = [], []
    found, count = np.unique(image[..., 3], return_counts=True)
    share = np.maximum(8, (count/count.sum()*(256-8*len(found))).astype(int))
    share[share.argmax()] -= max(0, share.sum()-256)
    for mat, n in zip(found, share):
        region = image[..., 3] == mat
        q = Image.fromarray(image[region, :3][None]).quantize(colors=int(n), dither=Image.Dither.NONE)
        pixels[region] = np.asarray(q).reshape(-1) + len(alpha)
        palette.extend(q.getpalette()[:n*3])
        palette.extend([0]*((len(alpha)+n)*3 - len(palette)))
        alpha.extend([int(mat)]*n)
    out = Image.fromarray(pixels)
    out.putpalette(palette)
    out.save(path, transparency=bytes(alpha), compress_level=9)


def line(d, along, groove=1., stitch=(5.5,), thread=.55, pucker=.8, seed=0.):
    """Height of a sewn seam at distance `d`, with its stitches and the pull around it."""
    h = -groove*1.3*np.exp(-(d/1.3)**2)
    for at in stitch:
        dash = s(-.25, .35, np.cos(along*(2*np.pi/4.6)))
        h = h + np.exp(-((abs(d)-at)/.8)**2)*(thread*1.5*dash-.55)
    return h + pucker*np.exp(-abs(d)/8)*np.sin(along*.47+seed+1.7*np.sin(along*.11+seed))*s(0, 2, abs(d))


def stitches(d, along, stitch=(5.5,)):
    """Where the thread shows."""
    out = np.zeros(np.shape(d))
    for at in stitch:
        out = np.maximum(out, s(1.1, .5, abs(abs(d)-at))*s(-.2, .3, np.cos(along*(2*np.pi/4.6))))
    return out
