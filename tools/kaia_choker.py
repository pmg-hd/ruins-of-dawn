"""Bares Kaia's neck and sews her choker with the compass as something to wear over any outfit.

    python tools/kaia_choker.py --source <folder with the model before this step> --out assets/kaia

The rig of tools/build_kaia.py has the choker sewn into the gear. This takes it out, closes the neck where it was,
and writes wear/choker.fit and wear/choker.png. src/character/choker.rs moves them. Fit the clothes again afterwards:
every pattern names the size of the model it was cut for. With --fit-only it leaves the model as it is.
"""
import argparse
from pathlib import Path
from struct import pack

import numpy as np
from PIL import Image
from scipy.ndimage import gaussian_filter

import kaia_clothes as k
from kaia_clothes import METAL, ROOT, SKIN, TAU, VERTEX, WAX, DressForm, rgb, s, unit

MORPH = np.dtype([('id', '<u4'), ('pos', '<f4', 3), ('nrm', '<f4', 3)])
# Free part of skin.png for the neck: x, y, width, height.
TILE = 340, 400, 330, 120
LINKS = 16          # joints along the strap; the first one is at her throat
WIDTH = 16.         # of the strap
GROUND = .4         # air between the strap and the skin
RING = 1391.        # where the link hangs from the strap
LOOP = 1379.5       # where the compass hangs from the link
CENTRE = 1357.      # of the compass


class File:
    """The character file as tables that can change their size."""
    def __init__(self, path):
        self.data = path.read_bytes()
        self.form = f = DressForm(path)
        self.head = self.data[:f.vertex_table]
        at = f.vertex_table+f.vertices.nbytes+4*sum(t.size for t in f.parts.values())
        at += sum(1+len(name)+8 for name in f.parts)
        self.morphs = {}
        for _ in range(int.from_bytes(self.data[24:28], 'little')):
            name = self.data[at+1:at+1+self.data[at]].decode()
            at += 1+len(name)
            n = int.from_bytes(self.data[at:at+4], 'little')
            self.morphs[name] = np.frombuffer(self.data, MORPH, n, at+4).copy()
            at += 4+n*MORPH.itemsize
        self.rest = self.data[at:]
        self.v, self.parts = f.vertices, dict(f.parts)

    def write(self, path):
        used = np.unique(np.concatenate([t.ravel() for t in self.parts.values()]))
        place = np.full(len(self.v), -1)
        place[used] = np.arange(len(used))
        v = self.v[used]
        head = bytearray(self.head)
        head[12:20] = pack('<2I', len(v), sum(t.size for t in self.parts.values()))
        out = [bytes(head), v.tobytes(), *(place[t].astype('<u4').tobytes() for t in self.parts.values())]
        at = 0
        for name, t in self.parts.items():
            out.append(bytes([len(name)])+name.encode()+pack('<2I', at, t.size))
            at += t.size
        for name, d in self.morphs.items():
            d = d.copy()
            d['id'] = place[d['id']]
            assert (d['id'] < len(v)).all(), name
            out.append(bytes([len(name)])+name.encode()+pack('<I', len(d))+d.tobytes())
        path.write_bytes(b''.join(out)+self.rest)


def dense(v, n):
    w = np.zeros((len(v), n))
    np.add.at(w, (np.arange(len(v))[:, None], v['joints']), v['weights']/65535.)
    return w


def four(w):
    """The four strongest joints of each point."""
    j = np.argsort(-w, axis=1, kind='stable')[:, :4]
    w = np.take_along_axis(w, j, 1)
    return j, w/w.sum(1, keepdims=True)


def under(x, y, z):
    """Shade that always lies under her chin: down to the middle of the throat, and along the jaw. It ends below the ears."""
    turn = np.degrees(abs(np.arctan2(x, z-AXIS)))
    edge = np.interp(turn, [0, 25, 50, 75, 100, 125], [1405, 1407, 1415, 1429, 1446, 1466])
    return s(edge-1.2, edge+1.2, y)*s(132, 112, turn)*s(1480, 1466, y)


def response(x, y, z):
    """Alpha of her neck. Slightly less than that of skin where the shade is painted, so that the sun adds none of its own."""
    return SKIN-10*under(x, y, z)


def colour(x, y, z):
    """Of her neck."""
    # The neck of the head already has a faint shade.
    faint = s(1400, 1422, y)*s(-30, 15, z)*s(1500, 1446, y)
    return rgb(k.FAIR)*(1-faint[..., None]*(.02, .09, .105))*(1-under(x, y, z)[..., None]*(.04, .105, .11))


AXIS = -10.     # z of the middle of her neck
TOP = 1412.     # above this the neck of the head goes on


def seam(a):
    """Height at each angle at which the body of the scan stops: her throat, the side of the neck, the nape."""
    return np.interp(abs((a+np.pi) % TAU-np.pi), np.radians([0, 30, 60, 90, 120, 150, 180]), [1380, 1383, 1388, 1398, 1398, 1391, 1386])


def polar(p):
    return np.arctan2(p[:, 0], p[:, 2]-AXIS), np.hypot(p[:, 0], p[:, 2]-AXIS)


def neck(f):
    """Points and normals of a neck that leaves her body at `seam` and joins the head at `TOP`: rows, angles, 3.

    The scan keeps the lower half of the choker and the head ends inside it, so both are bent in under the new skin."""
    from kaia_patterns import rays
    at = f.v['pos'].astype('f8')*1000
    near = lambda t, x, low: t[(abs(at[t, 0]) < x).all(1) & (at[t, 1] > low).all(1) & (at[t, 1] < 1470).all(1)]
    head, body = near(f.parts['skin'], 60, 1380), near(f.parts['outfit'], 120, 1330)
    n = 40
    a = np.arange(n)*(TAU/n)
    d = np.column_stack([np.sin(a), 0*a+1e-5, np.cos(a)])

    def radius(tri, y):
        r = rays(at, tri, np.column_stack([0*a, y, 0*a+AXIS]), d, far=110.)
        assert not np.isnan(r).any(), y
        r = (r+r[(-np.arange(n)) % n])/2        # both sides alike
        return gaussian_filter(r, .8, mode='wrap')
    step = 4.
    low, high = seam(a), np.full(n, TOP)
    r0, r1, r2, r3 = radius(body, low-step), radius(body, low), radius(head, high), radius(head, high+step)
    start, end = np.column_stack([r1, low]), np.column_stack([r2, high])
    way = np.linalg.norm(end-start, axis=1)[:, None]
    first, last = unit(np.column_stack([r1-r0, 0*a+step])), unit(np.column_stack([r3-r2, 0*a+step]))
    t = np.linspace(0, 1, 8)[:, None, None]
    c1, c2 = start+first*way*.38, end-last*way*.38
    q = (1-t)**3*start+3*t*(1-t)**2*c1+3*t*t*(1-t)*c2+t**3*end
    # Both edges go on a little under the skin they join.
    out = lambda d: np.column_stack([d[:, 1], -d[:, 0]])
    q += .25*out(unit(end-start))
    q = np.concatenate([[start-first*4-out(first)*.6], q, [end+last*4-out(last)*.6]])
    p = np.stack([np.sin(a)*q[..., 0], q[..., 1], np.cos(a)*q[..., 0]+AXIS], -1)
    normal = k.path_normals(p, True)
    normal *= np.sign((normal*(p*(1, 0, 1)-(0, 0, AXIS))).sum())
    # What is left of the old neck moves in, out of sight.
    for name, top, bottom in (('outfit', 1500, 0.), ('skin', TOP-1, 1)):
        ids = np.unique(f.parts[name])
        x = at[ids]
        ang, r = polar(x)
        edge = seam(ang)+1.5 if name == 'outfit' else 1380
        inside = (x[:, 1] > edge) & (x[:, 1] < top) & (r < 60) & (abs(x[:, 0]) < 60)
        ids, x, ang, r = ids[inside], x[inside], ang[inside], r[inside]
        col = np.round(ang/(TAU/n)).astype(int) % n
        skin = np.array([np.interp(y, q[:, c, 1], q[:, c, 0]) for y, c in zip(x[:, 1], col)])
        less = np.minimum(r, skin-1.6)
        x[:, 0], x[:, 2] = np.sin(ang)*less, np.cos(ang)*less+AXIS
        f.v['pos'][ids] = x/1000
        # Nobody sees the triangles that are inside with all their corners.
        gone = np.isin(f.parts[name], ids).all(1)
        f.parts[name] = f.parts[name][~gone]
        print(f'{name}: {(less < r).sum()} of {len(ids)} points moved in, {gone.sum()} triangles left out')
    return p, normal, at, np.concatenate([np.unique(head), np.unique(body)])


def light(f, p, at):
    """Normals around the neck by angle and height."""
    from kaia_patterns import rays
    from scipy.ndimage import map_coordinates
    n, ys = p.shape[1], np.arange(1376., 1456., 4.)
    a = np.arange(n)*(TAU/n)
    tri = np.vstack([f.parts['skin'], f.parts['face']])
    tri = tri[(abs(at[tri, 0]) < 70).all(1) & (at[tri, 1] > 1380).all(1) & (at[tri, 1] < 1500).all(1)]
    d = np.column_stack([np.sin(a), 0*a+1e-5, np.cos(a)])
    r = np.array([rays(at, tri, np.tile((0., y, AXIS), (n, 1)), d, far=80.) if y > TOP else np.full(n, np.nan) for y in ys])
    new = np.hypot(p[..., 0], p[..., 2]-AXIS)
    low = np.array([[np.interp(y, p[:, c, 1], new[:, c]) for c in range(n)] for y in ys])
    r = np.where((ys <= TOP)[:, None], low, r)
    r = np.array([np.interp(ys, ys[~np.isnan(c)], c[~np.isnan(c)]) for c in r.T]).T
    r = gaussian_filter(np.minimum(r, 62), (1.6, 1.7), mode=('nearest', 'wrap'))
    dy, da = np.gradient(r, 4., axis=0), (np.roll(r, -1, 1)-np.roll(r, 1, 1))/(2*TAU/n)

    def normal(q):
        ang, _ = polar(q)
        place = [(q[:, 1]-ys[0])/4., ang/(TAU/n) % n]
        get = lambda g: map_coordinates(np.hstack([g, g[:, :1]]), place, order=1, mode='nearest')
        out, side = np.column_stack([np.sin(ang), 0*ang, np.cos(ang)]), np.column_stack([np.cos(ang), 0*ang, -np.sin(ang)])
        return unit(out-get(dy)[:, None]*(0, 1, 0)-(get(da)/get(r))[:, None]*side)
    return normal


def iron(f):
    """The scan carries the straps of her top in relief where they used to go under the choker."""
    form = f.form
    at = f.v['pos'][form.ids_used].astype('f8')*1000
    x, y, _ = at.T
    share = s(1366, 1374, y)*s(78, 66, abs(x))*s(20, 30, abs(x))*.6
    e = np.vstack([form.tri[:, [0, 1]], form.tri[:, [1, 2]], form.tri[:, [2, 0]]])
    # The same point has several places on the map.
    _, one, all_ = np.unique(np.round(at, 2), axis=0, return_index=True, return_inverse=True)
    all_ = all_.ravel()
    e = all_[np.vstack([e, e[:, ::-1]])]
    q, w = at[one], share[one][:, None]
    count = np.bincount(e[:, 0], minlength=len(q))[:, None]
    for _ in range(14):
        for step in (1., -.9):
            mean = np.column_stack([np.bincount(e[:, 0], q[e[:, 1], c], minlength=len(q)) for c in range(3)])/count
            q = q+(mean-q)*w*step
    q = q[all_]
    moved = share > 0
    print(f'straps: {np.linalg.norm(q-at, axis=1).max():.1f} mm at most')
    normal = k.smooth_normals(q, form.tri)
    ids = form.ids_used[moved]
    f.v['pos'][ids], f.v['nrm'][ids] = q[moved]/1000, np.round(normal[moved]*32767)
    f.v['outline'][ids] = f.v['nrm'][ids]


def bare(f):
    """Takes the choker off the gear and closes the neck."""
    import kaia_sew as w
    from scipy.spatial import cKDTree
    f.v = f.v.copy()
    iron(f)
    at = f.v['pos'].astype('f8')*1000
    gear = f.parts['gear']
    choker = (abs(at[gear, 0]) < 61).all(1) & (at[gear, 1] > 1250).all(1)
    assert choker.sum() == 612, 'the choker is not in the gear any more'
    f.parts['gear'] = gear[~choker]
    p, normal, at, ids = neck(f)
    shape = p.shape[:2]
    # Weights and, at both edges, normals come from the skin around.
    y = at[ids, 1]
    ang, _ = polar(at[ids])
    good = ids[(y < seam(ang)) | (y > TOP)]
    load = w.borrow(p.reshape(-1, 3), at[good], dense(f.v[good], len(f.form.ids))).reshape(*shape, -1)
    load = gaussian_filter(load, (1.2, 1.5, 0), mode=('nearest', 'wrap', 'nearest'))
    load[load < .004] = 0
    # One round neck for the light: the normals of a softer shape, on the new skin and on the neck of the head.
    shade = light(f, p, at)
    near, i = cKDTree(at[good]).query(p.reshape(-1, 3), k=4)
    skin = unit((f.v['nrm'][good][i]/32767./(near+.5)[..., None]).sum(1)).reshape(*shape, 3)
    share = np.zeros(shape[0])
    share[:4] = 1, 1, .6, .2
    normal = shade(p.reshape(-1, 3)).reshape(*shape, 3)
    normal = unit(normal+(skin-normal)*share[:, None, None])
    ids = np.unique(f.parts['skin'])
    ids = ids[(abs(at[ids, 0]) < 60) & (at[ids, 1] < 1450)]
    mix = s(1450, 1432, at[ids, 1])[:, None]
    f.v['nrm'][ids] = np.round(unit(f.v['nrm'][ids]/32767.*(1-mix)+shade(at[ids])*mix)*32767)
    f.v['outline'][ids] = f.v['nrm'][ids]
    # The seam of the map is at the nape.
    rows, n = shape
    roll = np.arange(n//2, n//2+n+1) % n
    p, load, normal = (q[:, roll].reshape(rows*(n+1), -1) for q in (p, load, normal))
    v = np.zeros(len(p), VERTEX)
    v['pos'], v['nrm'] = p/1000, np.round(normal*32767)
    i, j = np.indices((rows, n+1))
    x, y, wide, high = TILE
    v['uv'] = np.column_stack([(x+8+(wide-16)*j.ravel()/n)/1024, (y+8+(high-16)*i.ravel()/(rows-1))/1024])
    v['joints'], part = four(load)
    v['weights'] = np.round(part*65535)
    v['outline'], v['width'] = v['nrm'], round(.5*65535)
    c = (np.arange(rows-1)[:, None]*(n+1)+np.arange(n)).ravel()
    tri = np.column_stack([c, c+1, c+n+1, c+n+1, c+1, c+n+2]).reshape(-1, 3)
    q = p[tri]
    if (np.cross(q[:, 1]-q[:, 0], q[:, 2]-q[:, 0])*normal[tri[:, 0]]).sum() < 0:
        tri = tri[:, ::-1]
    f.parts['skin'] = np.vstack([f.parts['skin'], tri+len(f.v)]).astype('<u4')
    f.v = np.concatenate([f.v, v])
    return p.reshape(rows, n+1, 3)


def paint(f, source, out, p):
    """The neck on its part of skin.png."""
    image = np.asarray(Image.open(source/'skin.png').convert('RGBA')).copy()
    x, y, wide, high = TILE
    u = np.linspace(-8, wide-8, wide)/(wide-16)*(p.shape[1]-1)
    v = np.linspace(-8, high-8, high)/(high-16)*(p.shape[0]-1)
    from scipy.ndimage import map_coordinates
    at = np.meshgrid(v.clip(0, p.shape[0]-1), u.clip(0, p.shape[1]-1), indexing='ij')
    place = [map_coordinates(p[:, :, c], at, order=1) for c in range(3)]
    image[y:y+high, x:x+wide, :3] = colour(*place).round().clip(0, 255)
    image[y:y+high, x:x+wide, 3] = response(*place).round()
    # The same shade on the neck of the head, up to the jaw.
    from kaia_face import bake
    n = len(image)
    place = bake(f.v['uv'], f.v['pos']*1000., f.parts['skin'], n, n)
    seen = ~np.isnan(place[..., 0])
    here = seen.copy()
    here[y:y+high, x:x+wide] = False
    here &= np.where(here, np.nan_to_num(place[..., 1]), 0) > TOP-8
    here &= abs(np.nan_to_num(place[..., 0])) < 70
    px, py, pz = np.moveaxis(np.nan_to_num(place), -1, 0)
    share = under(px, py, pz)*here
    # It goes on over the seams, for the smaller copies of the map.
    from scipy.ndimage import distance_transform_edt
    far, (row, col) = distance_transform_edt(~here, return_indices=True)
    share = np.where((far < 6) & (here | ~seen), share[row, col], 0)
    share[y:y+high, x:x+wide] = 0
    image[..., :3] = np.round(image[..., :3]*(1-share[..., None]*(.04, .105, .11)))
    image[..., 3] = np.round(image[..., 3]-10*share)
    Image.fromarray(image).save(out/'skin.png', compress_level=9)


# Where the straps of her top run over the shoulder beside the neck: x, y and z, in mm. Two of them come from the surface.
STRAP = [(63, 1360, 'front'), (57, 1368, 'front'), (52.5, 1376, 'front'), (51.5, 1384, 'front'), (52, 'top', -2), (51, 'top', -14),
         (48, 'top', -27), (40.5, 1388, 'back'), (27.5, 1384.5, 'back'), (16, 1379.5, 'back'), (8, 1371, 'back'), (1.5, 1359, 'back')]


def mend(source, out, f):
    """Paints skin where the choker was baked into outfit.png and leads both straps past the neck."""
    from kaia_patterns import rays
    from scipy.interpolate import PchipInterpolator
    from scipy.spatial import cKDTree
    form = f.form
    at = f.v['pos'].astype('f8')*1000
    form.pos = at[form.ids_used]/1000
    place, hit = k.unwrap(form, 2048)
    image = Image.open(source/'outfit.png')
    assert image.size == (2048, 2048) and image.mode == 'P'
    palette = np.array(image.getpalette(), float).reshape(-1, 3)
    bands = np.frombuffer(image.info['transparency'], 'u1')
    index = np.asarray(image).copy()
    texel = index[hit]
    x, y, z = place[:, :3].T
    body = f.parts['outfit']
    body = body[(abs(at[body, 0]) < 110).all(1) & (at[body, 1] > 1300).all(1)]

    dark = palette[texel].sum(1) < 560

    def route(side):
        """Of one strap over the surface, from where the old paint is good on the front to where it is on the back."""
        points = []
        for a, b, c in STRAP:
            if c == 'front' and b < 1372:
                old = dark & (abs(y-b) < 1.5) & (z > -14) & (x*side > 36) & (x*side < 82)
                shift = (x[old]*side).mean()-a
                a += shift
            elif c == 'front':
                a += shift*(1384-b)/16
            origin, ahead = ((a*side, b, 0.), (0, 1e-5, 1. if c == 'front' else -1.)) if b != 'top' else ((a*side, 1340., c), (1e-5, 1., 0))
            r = rays(at, body, np.array([origin], float), np.array([ahead], float))[0]
            points.append(np.array(origin)+np.array(ahead)*r)
        along = np.concatenate([[0], np.linalg.norm(np.diff(points, axis=0), axis=1).cumsum()])
        return PchipInterpolator(along, points)(np.linspace(0, along[-1], 90))
    far = np.full(len(x), 99.)
    for side in (1, -1):
        path, here = route(side), x*side > -14
        i = cKDTree(path).query(place[:, :3][here])[1]
        # Distance across the strap only, so that it does not widen where the surface bends away.
        ahead, gap = unit(np.gradient(path, axis=0))[i], place[:, :3][here]-path[i]
        far[here] = np.minimum(far[here], np.linalg.norm(gap-(gap*ahead).sum(1)[:, None]*ahead, axis=1))
    near = (y > 1340) & (abs(x) < 78)
    zone = near & np.where(z > -14, y > 1371, y > 1372.5)

    def use(where, colour, material):
        """The nearest of the colours the image already has."""
        for m in np.unique(material[where]):
            on = np.flatnonzero(where & (material == m))
            rows = np.flatnonzero(bands == m)
            texel[on] = rows[cKDTree(palette[rows]).query(colour[on])[1]]
    half = 8.6
    clean = zone & (dark | (y > 1380) | (far < half+3))
    front = (z > -16)[:, None]
    dye = np.where(front, rgb('5c4d41'), rgb('67653f'))
    dye += (rgb('403630')-dye)*np.maximum(s(half-1.9, half-1.2, far), s(1.6, .8, abs(z+16)))[:, None]
    cover = s(half+.45, half-.45, far)[:, None]
    use(clean, rgb(k.FAIR)*(1-cover)+dye*cover, np.where(cover[:, 0] < .5, SKIN, np.where(front[:, 0], WAX, k.TWILL)))
    index[hit] = texel
    # The fresh paint also covers the gutter around it.
    new = np.zeros(hit.shape, bool)
    new[hit] = zone
    for _ in range(6):
        for axis, step in ((0, 1), (0, -1), (1, -1), (1, 1)):
            grow = ~hit & ~new & np.roll(new, step, axis)
            index[grow] = np.roll(index, step, axis)[grow]
            new |= grow
    fresh = Image.fromarray(index)
    fresh.putpalette(image.getpalette())
    fresh.save(out/'outfit.png', transparency=image.info['transparency'], compress_level=9)


class Jewel:
    """Meshes in mm on joints of their own."""
    def __init__(self):
        self.pieces = []

    def grid(self, p, load, uv, around=False, along=False, outward=None, width=.5):
        """Smooth surface. `around` and `along` close the second and the first axis."""
        rows, cols = p.shape[:2]
        du = np.roll(p, -1, 1)-np.roll(p, 1, 1) if around else np.gradient(p, axis=1)
        dv = np.roll(p, -1, 0)-np.roll(p, 1, 0) if along else np.gradient(p, axis=0)
        n = unit(np.cross(dv, du))
        i, j = np.indices((rows if along else rows-1, cols if around else cols-1))
        q = lambda i, j: ((i % rows)*cols+j % cols).ravel()
        a, b, c, d = q(i, j), q(i, j+1), q(i+1, j), q(i+1, j+1)
        tri = np.column_stack([a, c, b, b, c, d]).reshape(-1, 3)
        if (n*outward).sum() < 0:
            n, tri = -n, tri[:, ::-1]
        self.add(p, n, uv, load, tri, width)

    def add(self, p, n, uv, load, tri, width):
        m = p[..., 0].size
        load = np.broadcast_to(load, (*p.shape[:-1], LINKS+2)).reshape(m, -1)
        self.pieces.append((p.reshape(m, 3), n.reshape(m, 3), np.broadcast_to(uv, (*p.shape[:-1], 2)).reshape(m, 2), load, width, tri))

    def ring(self, centre, radii, r, joint, n=28, sides=8, a=(1, 0, 0), b=(0, 1, 0)):
        """A closed wire around an oval whose axes are `a` and `b`."""
        t = np.arange(n)*(TAU/n)
        a, b = np.array(a, float), np.array(b, float)
        mid = np.array(centre)+radii[0]*np.cos(t)[:, None]*a+radii[1]*np.sin(t)[:, None]*b
        ahead = unit(np.roll(mid, -1, 0)-np.roll(mid, 1, 0))
        side = np.cross(a, b)
        out = unit(np.cross(ahead, side))
        e = np.arange(sides)*(TAU/sides)
        off = np.cos(e)[:, None]*out[:, None]+np.sin(e)[:, None]*side
        v = .78+.15*np.sin(e)
        uv = np.stack(np.broadcast_arrays(np.linspace(.1, .9, n)[:, None], v), -1)
        self.grid(mid[:, None]+off*r, joint, uv, True, True, off, .28)

    def blade(self, centre, tips, joint, thick):
        """A star with sharp edges between its `tips` (angle, length, half width of the waist)."""
        c = np.array(centre, float)
        for turn, long, wide in tips:
            ahead, side = np.array([np.sin(turn), np.cos(turn), 0]), np.array([np.cos(turn), -np.sin(turn), 0])
            for face in (1, -1):
                top = c+(0, 0, face*thick)
                for hand in (1, -1):
                    waist = c+ahead*wide+side*hand*wide
                    p = np.array([top, c+ahead*long, waist])
                    n = unit(np.cross(p[1]-p[0], p[2]-p[0]))
                    tri = np.array([[0, 1, 2]])
                    if n[2]*face < 0:
                        n, tri = -n, tri[:, ::-1]
                    # One side of each ridge takes the light and the other stays dark.
                    bright = .80 if hand*side[0]-side[1]*hand > 0 else .93
                    self.add(p, np.tile(n, (3, 1)), np.array([(.2, bright), (.8, bright+.03), (.5, bright)]), joint, tri, .28)


def jewel(f):
    """The strap around the bare neck and the compass in front of it, all on joints that follow the neck."""
    from kaia_patterns import rays
    at = f.v['pos'].astype('f8')*1000
    skin = f.parts['skin']
    skin = skin[(at[skin, 1] > 1370).all(1) & (at[skin, 1] < 1440).all(1) & (abs(at[skin, 0]) < 70).all(1)]
    n = LINKS*4
    a = np.arange(n)*(TAU/n)
    d = np.column_stack([np.sin(a), 0*a+1e-5, np.cos(a)])

    def girth(y):
        r = rays(at, skin, np.tile((0., y, -10.), (n, 1)), d, far=110.)
        return gaussian_filter(r, 2., mode='wrap')
    # It leans a little: higher at the nape.
    mid = 1402.5-2.*np.cos(a)
    low, middle, high = (np.array([girth(y)[i] for i, y in enumerate(mid+e)]) for e in (-WIDTH/2, 0, WIDTH/2))
    lean = (low-high)/WIDTH
    gap = np.maximum(0, (low+high)/2-middle)
    put = lambda r, y: np.column_stack([np.sin(a)*r, y, np.cos(a)*r-10])
    centre = put(middle+np.minimum(gap, 2)+GROUND, mid)
    up = unit(np.column_stack([-np.sin(a)*lean, np.ones(n), -np.cos(a)*lean]))
    out = unit(np.cross(unit(np.roll(centre, -1, 0)-np.roll(centre, 1, 0)), up))
    out *= np.sign((out*(centre*(1, 0, 1)+(0, 0, 10))).sum())
    j = Jewel()
    # Smooth shares of the three nearest links.
    share = np.zeros((n, LINKS+2))
    place = np.arange(n)/4.
    for link in range(LINKS):
        t = abs((place-link+LINKS/2) % LINKS-LINKS/2)
        share[:, link] = np.where(t < .5, .75-t*t, np.where(t < 1.5, .5*(1.5-t)**2, 0))
    h = WIDTH/2
    edge = np.array([(-h+.6, 0), (-h, .8), (-h+.6, 1.9), (-h+2.6, 2.3), (0, 2.4), (h-2.6, 2.3), (h-.6, 1.9), (h, .8), (h-.6, 0)])
    v = np.array([.04, .07, .11, .17, .30, .43, .49, .53, .56])
    # The seam of the map is at the nape, under the buckle.
    roll = np.arange(n//2, n//2+n+1) % n
    p = centre[roll, None]+up[roll, None]*edge[:, :1]+out[roll, None]*edge[:, 1:]
    uv = np.stack(np.broadcast_arrays(np.linspace(0, 1, n+1)[:, None], v), -1)
    j.grid(p, share[roll, None], uv, outward=np.broadcast_to(out[roll, None], p.shape), width=.45)
    on = lambda i: np.eye(LINKS+2)[i]
    # A flat buckle at the nape.
    b = n//2
    frame = [(-9, -6), (9, -6), (10, -5), (10, 5), (9, 6), (-9, 6), (-10, 5), (-10, -5)]
    side = np.cross(up[b], out[b])
    path = np.array([centre[b]+side*x+up[b]*y*1.7+out[b]*3. for x, y in frame])
    wire(j, path, 1.3, on(LINKS//2))
    # The keeper and the eye that hold the pendant.
    c, u, o = centre[0], up[0], out[0]
    base = c-u*h+o*1.6
    for x in (-2.1, 2.1):
        wire(j, np.array([base+(x, 2.6, .9), base+(x, 0, 1.2), base+(x, -2.4, .3)]), .8, on(0), False)
    eye = np.array([0, RING, base[2]+.2])
    j.ring(eye+(0, 1.4, 0), (3.1, 2.9), .85, on(0), 18, 6)
    # An oval link, edge on.
    link = np.array([0, (RING+LOOP)/2, eye[2]])
    j.ring(link, (2.5, (RING-LOOP)/2+1.9), .8, on(LINKS), 22, 6, a=(0, 0, 1))
    k_ = on(LINKS+1)
    hub = np.array([0, CENTRE, eye[2]])
    j.ring((0, LOOP-1.6, eye[2]), (2.7, 2.7), .8, k_, 18, 6)
    j.ring(hub, (12.4, 12.4), 1.25, k_, 36, 6)
    j.blade(hub, [(0, LOOP-4.-CENTRE, 2.6), (TAU/4, 18.5, 2.6), (TAU/2, 27., 2.6), (-TAU/4, 18.5, 2.6)], k_, 2.1)
    j.blade(hub, [(TAU*(.125+.25*i), 8.2, 1.5) for i in range(4)], k_, 1.3)
    places = [*centre[::4], (0, RING, eye[2]), (0, LOOP, eye[2])]
    return j, np.array(places)


def wire(j, path, r, joint, closed=True, sides=6):
    step = np.roll(path, -1, 0)-np.roll(path, 1, 0) if closed else np.gradient(path, axis=0)
    ahead = unit(step)
    up = unit(np.cross(ahead, np.roll(ahead, 1, 0).sum(0)+(.3, .1, .7)))
    b = np.cross(ahead, up)
    e = np.arange(sides)*(TAU/sides)
    off = np.cos(e)[:, None]*up[:, None]+np.sin(e)[:, None]*b[:, None]
    uv = np.stack(np.broadcast_arrays(np.linspace(.1, .9, len(path))[:, None], .78+.15*np.sin(e)), -1)
    j.grid(path[:, None]+off*r, joint, uv, True, closed, off, .28)


def encode(f, j, places, path):
    bones = len(f.form.ids)
    rows, tris, base = [], [], 0
    for p, n, uv, load, width, tri in j.pieces:
        v = np.empty(len(p), [('p', '<i2', 3), ('n', '<i2', 3), ('uv', '<u2', 2), ('j', 'u1', 4), ('w', 'u1', 4), ('edge', 'u1')])
        v['p'], v['n'], v['uv'] = np.round(p*10), np.round(n*32767), np.round(uv.clip(0, 1)*65535)
        joint, share = four(load)
        v['j'], v['w'], v['edge'] = joint+bones, np.round(share*255), round(width*255)
        rows.append(v)
        tris.append(tri+base)
        base += len(p)
    tris = np.concatenate(tris).astype('<u2')
    parent = f.form.ids['neck']
    data = [pack('<4s7I', b'KAIF', 2, len(np.unique(np.concatenate([t.ravel() for t in f.parts.values()]))), 0, base, tris.size, 0, bones+len(places)),
            pack('<3I', tris.size, len(places), 0), *(pack('<B3f', parent, *at/1000) for at in places),
            np.concatenate(rows).tobytes(), tris.tobytes()]
    path.write_bytes(b''.join(data))
    print(f'{path.name}: {base} vertices, {len(tris)} triangles')


def leather(path):
    """Above, the strap with its seams along 1024 texels; below, polished silver."""
    y, x = np.mgrid[:128, :1024]
    v = (y+.5)/128
    rng = np.random.default_rng(7)
    grain = gaussian_filter(rng.standard_normal((128, 1024)), (1.1, 1.6), mode='wrap')
    wear = gaussian_filter(rng.standard_normal((128, 1024)), (5, 22), mode='wrap')
    c = np.tile(rgb('322c2e'), (128, 1024, 1))
    c *= (1+.10*grain/grain.std()*.5+.05*wear/wear.std())[..., None]
    # The turned edges catch the light, a groove runs inside them and the stitches sit in it.
    face = (v > .09) & (v < .51)
    edge = np.minimum(abs(v-.115), abs(v-.485))
    c += (rgb('6a5f5d')-c)*(s(.03, .0, edge)*.55)[..., None]
    groove = np.minimum(abs(v-.165), abs(v-.435))
    c *= 1-.45*(s(.022, .004, groove)*face)[..., None]
    stitch = (x % 16 < 10) & (groove < .0085)
    c[stitch] = rgb('8d7c6a')
    c[(v > .53) | (v < .06)] *= .8
    silver = v > .6
    t = ((v-.63)/.30).clip(0, 1)
    stops = [(0., '59555c'), (.28, 'a9a5a8'), (.5, 'fbf7ef'), (.68, 'c2bdbd'), (1., '6b666d')]
    ramp = np.stack([np.interp(t, [a for a, _ in stops], [rgb(h)[i] for _, h in stops]) for i in range(3)], -1)
    c = np.where(silver[..., None], ramp, c)
    Image.fromarray(np.dstack([c.round().clip(0, 255), np.where(silver, METAL, WAX)]).astype('u1')).save(path, compress_level=9)


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument('--source', type=Path, default=ROOT)
    parser.add_argument('--out', type=Path, default=ROOT)
    parser.add_argument('--fit-only', action='store_true')
    args = parser.parse_args()
    (args.out/'wear').mkdir(parents=True, exist_ok=True)
    f = File(args.source/'kaia.bin')
    if not args.fit_only:
        shape = bare(f)
        paint(f, args.source, args.out, shape)
        mend(args.source, args.out, f)
        f.write(args.out/'kaia.bin')
        f = File(args.out/'kaia.bin')
    encode(f, *jewel(f), args.out/'wear'/'choker.fit')
    leather(args.out/'wear'/'choker.png')


if __name__ == '__main__':
    main()
