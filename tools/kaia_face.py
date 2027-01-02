"""Draw Kaia's face closer to the head turnaround in art/kaia, on the shipped model.

    python tools/kaia_face.py --source target/before --out assets/kaia

`--source` is a folder with the model and textures as they were before this
step. Her jaw gets finer and her chin longer, the eyes sit a little deeper, and
eyes, lashes, brows, nose and mouth are painted again. Joints, weights, UVs and
the hair stay as they are, and every expression moves along with the new shape.
Work in millimetres, on her front: x to her left, y up.
"""
from pathlib import Path
import argparse

import numba as nb
import numpy as np
from PIL import Image, ImageDraw
from scipy.ndimage import gaussian_filter, map_coordinates

from kaia_clothes import ROOT, DressForm, curve, rgb, s, smooth_normals, unit

HEAD = 'face', 'mouth', 'eye_white', 'iris', 'eyeline', 'eye_light', 'lash', 'brow'
# Half the width of her face from the front at each height: as shipped, and as drawn.
WIDE = (1437, 9), (1444, 27), (1450, 38), (1458, 50), (1466, 58.5), (1475, 66), (1487, 72.5), (1500, 78), (1512, 82), (1528, 86), (1546, 89)
SLIM = (1430, 6), (1439, 25), (1448, 39), (1457, 49.5), (1466, 56.5), (1475, 62), (1487, 67), (1500, 71), (1512, 74), (1530, 79), (1548, 84)
MORPH = np.dtype([('id', '<u4'), ('pos', '<f4', 3), ('nrm', '<f4', 3)])
LAYER = 24      # pixels per millimetre of the sheets the features are drawn on


def shape(p, lift=1.):
    """New place for the points `p` of the head and the neck. `lift` raises the outer end of the lower lids."""
    x, y, z = p.T
    u, side = abs(x), np.where(x < 0, -1., 1.)
    front = s(-10, 40, z)
    q = p.copy()
    # Eyes up, chin down, and a short nose that points a little higher.
    q[:, 1] += 2.5*s(1482, 1508, y)*s(1606, 1562, y)*front
    q[:, 1] -= 7.5*s(1466, 1438, y)*s(1402, 1437, y)*s(-34, 24, z)
    # The lower lid climbs towards the outer corner.
    q[:, 1] += lift*4.5*s(43, 60, u)*s(80, 68, u)*s(1532, 1519, y)*s(1488, 1508, y)*front
    tip = np.exp(-(u/9)**2)*s(1480, 1491, y)*s(1532, 1502, y)*s(82, 102, z)
    q[:, 1] += 2.*tip
    # The cheeks close in. The ears follow them, and stand out less.
    wide = curve(y, *WIDE)
    r = curve(q[:, 1], *SLIM)/wide
    # Behind the jaw this height belongs to the neck, which holds still.
    r = 1-(1-r)*s(1408, 1436, y)*s(1578, 1540, y)*np.maximum(s(1462, 1480, y), s(4, 44, z))
    u2 = np.minimum(u, wide)*(1-(1-r)*s(4, 34, u))+np.maximum(u-wide, 0)*(1-.3*s(1578, 1550, y)*s(1436, 1460, y))
    q[:, 0] = side*u2
    # Less of a flat mask: everything falls back a little from the middle of the face.
    q[:, 2] -= .075*np.maximum(u-7, 0)*front*s(1436, 1462, y)*s(1608, 1560, y)*s(96, 70, u)
    q[:, 2] += 2.6*tip-2.2*np.exp(-(u/20)**2-((y-1467)/9)**2)*s(60, 86, z)
    return q


def calm(p):
    """The corners of her closed mouth, almost level. Expressions start from there."""
    x, y, z = p.T
    u = abs(x)
    d = np.zeros_like(p)
    d[:, 1] = -1.5*s(5, 14, u)*s(30, 17, u)*np.exp(-((y-1468)/7)**2)*s(56, 76, z)
    return d


class Head:
    """The character file, with the expressions that follow the vertex tables."""
    def __init__(self, source):
        self.data = bytearray((source/'kaia.bin').read_bytes())
        self.form = DressForm(source/'kaia.bin')
        self.v = self.form.vertices.copy()
        self.parts = self.form.parts
        at = self.form.vertex_table+self.v.nbytes+4*sum(t.size for t in self.parts.values())
        at += sum(1+len(name)+8 for name in self.parts)
        self.table, self.morphs = at, {}
        for _ in range(int.from_bytes(self.data[24:28], 'little')):
            name = bytes(self.data[at+1:at+1+self.data[at]]).decode()
            at += 1+len(name)
            n = int.from_bytes(self.data[at:at+4], 'little')
            self.morphs[name] = np.frombuffer(self.data, MORPH, n, at+4).copy()
            at += 4+n*MORPH.itemsize
        self.rest = bytes(self.data[at:])

    def file(self):
        data = self.data[:self.table]
        data[self.form.vertex_table:self.form.vertex_table+self.v.nbytes] = self.v.tobytes()
        for name, d in self.morphs.items():
            assert np.isfinite(d['pos']).all() and abs(d['pos']).max() < .05, name
            data += bytes([len(name)])+name.encode()+len(d).to_bytes(4, 'little')+d.tobytes()
        return bytes(data)+self.rest

    def reshape(self):
        v, names = self.v, np.array(list(self.form.ids))
        old = v['pos'].astype('f8')*1000
        ids = np.unique(np.concatenate([self.parts[k] for k in HEAD]))
        skin = np.unique(self.parts['skin'])
        skin = skin[np.isin(names[v['joints'][skin, 0]], ('head', 'neck')) & (old[skin, 1] > 1400)]
        ids = np.concatenate([ids, skin])
        new = old.copy()
        new[ids] = shape(old[ids])+calm(old[ids])
        brow = np.unique(self.parts['brow'])
        new[brow] += (0, 3.2, 1.2)
        # The face and the neck meet under the jaw: turn their normals together.
        tri = np.vstack([self.parts['face'], self.parts['skin']])
        used, inverse = np.unique(tri, return_inverse=True)
        tri = inverse.reshape(-1, 3)
        turn = smooth_normals(new[used], tri)-smooth_normals(old[used], tri)
        moved = np.linalg.norm(turn, axis=1) > 1e-4
        for field in ('nrm', 'outline'):
            v[field][used[moved]] = np.round(unit(v[field][used]/32767.+turn)[moved]*32767)
        v['pos'][ids] = new[ids]/1000
        for name, d in self.morphs.items():
            a = old[d['id']]
            # Lids close on the line where they used to.
            b = a+d['pos']*1000.
            d['pos'] = np.round((shape(b, 1-s(0, 5, np.linalg.norm(b-a, axis=1)))-shape(a))/1000, 7)
        self.old, self.pos = old, v['pos'].astype('f8')*1000
        for name, inner, rise in (('blink', 1521.5, -4.5), ('wink_l', 1522.5, 6.5), ('wink_r', 1522.5, 6.5), ('joy', 1524., 7.5)):
            for side in (-1, 1):
                self.close(name, side, inner, rise)
        return np.linalg.norm(new-old, axis=1).max()

    def close(self, name, side, inner, rise):
        """The closed lids of one eye meet on one arc, from `inner` at the nose to the outer corner. `rise` bends it."""
        p, d = self.pos, self.morphs[name]
        move = np.zeros_like(p)
        move[d['id']] = d['pos']*1000.
        tri = self.parts['face']
        edge = np.sort(np.concatenate([tri[:, [0, 1]], tri[:, [1, 2]], tri[:, [2, 0]]]), 1)
        edge, times = np.unique(edge, axis=0, return_counts=True)
        rim = np.unique(edge[times == 1])
        u = p[:, 0]*side
        rim = rim[(u[rim] > 14) & (u[rim] < 74) & (p[rim, 1] > 1500) & (p[rim, 1] < 1552) & (p[rim, 2] > 40)]
        if abs(move[rim, 1]).max() < 4:
            return          # the other eye winks
        shut = p+move
        ids = np.unique(self.parts['face'])
        ids = ids[(u[ids] > 6) & (shut[ids, 2] > 30)]
        us, ys = shut[rim, 0]*side, shut[rim, 1]
        near = np.exp(-((shut[ids, 0, None]*side-us)/2.5)**2)+1e-9*np.exp(-abs(shut[ids, 0, None]*side-us)/4)
        line = near@ys/near.sum(1)
        left, right = us.min(), us.max()

        def arc(a):
            t = np.clip((a-left)/(right-left), 0, 1)
            return inner+(1526.5-inner)*t+4*t*(1-t)*rise
        q = shut[ids, 0]*side
        gain = np.exp(-((shut[ids, 1]-line)/13)**2)*s(8, 19, q)*s(84, 68, q)
        move[ids, 1] += (arc(q)-line)*gain
        # Her eyes stay behind the lids.
        eye = (p+move)[np.vstack([self.parts[k] for k in ('eye_white', 'iris', 'eye_light')])]
        skin = (p+move)[ids]
        push = np.maximum(top(eye, skin[:, 0], skin[:, 1])+1.2-skin[:, 2], 0)*gain
        move[ids, 2] += push
        moved = [d['id'], ids[(abs((arc(q)-line)*gain) > .02) | (push > .02)]]
        # The strips with the liner and the lashes fold onto that arc, each as far from it as from its own lid.
        under = (p+move)[np.vstack([self.parts[k] for k in ('face', 'eye_white', 'iris', 'eye_light')])]
        under = under[(under[..., 0]*side > 0).all(1) & (under[..., 2] > 30).all(1)]
        uv = self.v['uv'].astype('f8')
        line = np.unique(self.parts['eyeline'])
        line = line[u[line] > 0]
        for part, above in (('eyeline', 1.6), ('lash', 2.2)):
            strip = np.unique(self.parts[part])
            strip = strip[u[strip] > 0]
            for upper, tall in ((True, .8), (False, .45)):
                mine = strip[(uv[strip, 1] < .475) == upper]
                edge = line[abs(uv[line, 1]-(.438 if upper else .482)) < .012]
                edge = edge[np.argsort(u[edge])]
                # The nearest point of the lid, between two of its vertices.
                a, b = (np.column_stack([u[e], p[e, 1]]) for e in (edge[:-1], edge[1:]))
                at = np.column_stack([u[mine], p[mine, 1]])[:, None]
                t = np.clip(((at-a)*(b-a)).sum(-1)/np.maximum(((b-a)**2).sum(-1), 1e-6), 0, 1)
                foot = a+(b-a)*t[..., None]
                foot = foot[np.arange(len(mine)), np.linalg.norm(at-foot, axis=-1).argmin(1)]
                away = at[:, 0]-foot
                x, y = foot[:, 0]+away[:, 0], arc(foot[:, 0])+away[:, 1]*tall-.9
                move[mine] = np.column_stack([x*side, y, top(under, x*side, y)+above])-p[mine]
            moved.append(strip)
        new = np.unique(np.concatenate(moved))
        out = np.zeros(len(new), MORPH)
        out['id'] = new
        out['nrm'][np.searchsorted(new, d['id'])] = d['nrm']
        out['pos'] = np.round(move[new]/1000, 7)
        self.morphs[name] = out

    def bake(self, part, w, h):
        """Where each texel of a part lies on her, and which texels are used."""
        out = np.full((h, w, 3), np.nan)
        spread(self.v['uv'].astype('f8')*(w, h)-.5, self.pos.astype('f8'), self.parts[part].astype('i8'), out)
        return out, ~np.isnan(out[..., 0])


def top(tri, x, y):
    """How far forward the triangles reach at each point, seen from the front. Beside them, the depth of the nearest corner."""
    a, b, c = tri.transpose(1, 0, 2)
    area = (b[:, 0]-a[:, 0])*(c[:, 1]-a[:, 1])-(c[:, 0]-a[:, 0])*(b[:, 1]-a[:, 1])
    area = np.where(abs(area) < 1e-6, np.nan, area)
    x, y = x[:, None], y[:, None]
    i = ((x-a[:, 0])*(c[:, 1]-a[:, 1])-(c[:, 0]-a[:, 0])*(y-a[:, 1]))/area
    j = ((b[:, 0]-a[:, 0])*(y-a[:, 1])-(x-a[:, 0])*(b[:, 1]-a[:, 1]))/area
    z = a[:, 2]+i*(b[:, 2]-a[:, 2])+j*(c[:, 2]-a[:, 2])
    z = np.where((i > -.02) & (j > -.02) & (i+j < 1.02), z, -np.inf).max(1)
    corner = tri.reshape(-1, 3)
    near = corner[np.hypot(x-corner[:, 0], y-corner[:, 1]).argmin(1), 2]
    return np.where(np.isfinite(z), z, near)


@nb.njit(cache=True)
def spread(uv, pos, tri, out):
    h, w = out.shape[:2]
    for a, b, c in tri:
        ax, ay, bx, by, cx, cy = uv[a, 0], uv[a, 1], uv[b, 0], uv[b, 1], uv[c, 0], uv[c, 1]
        area = (bx-ax)*(cy-ay)-(cx-ax)*(by-ay)
        if abs(area) < 1e-9:
            continue
        for y in range(max(0, int(min(ay, by, cy))-1), min(h, int(max(ay, by, cy))+3)):
            for x in range(max(0, int(min(ax, bx, cx))-1), min(w, int(max(ax, bx, cx))+3)):
                i = ((x-ax)*(cy-ay)-(cx-ax)*(y-ay))/area
                j = ((bx-ax)*(y-ay)-(x-ax)*(by-ay))/area
                if i > -.03 and j > -.03 and i+j < 1.03:
                    for k in range(3):
                        out[y, x, k] = pos[a, k]+i*(pos[b, k]-pos[a, k])+j*(pos[c, k]-pos[a, k])


# ---------------------------------------------------------------- drawing

def smooth(points, n=14, closed=False):
    """A curve through the points."""
    p = np.array(points, float)
    p = np.vstack([p[-1:], p, p[:2]]) if closed else np.vstack([2*p[0]-p[1], p, 2*p[-1]-p[-2]])
    t = np.linspace(0, 1, n, endpoint=False)[:, None]
    out = [.5*(2*b+(c-a)*t+(2*a-5*b+4*c-d)*t*t+(3*b-a-3*c+d)*t**3) for a, b, c, d in zip(p, p[1:], p[2:], p[3:])]
    return np.vstack(out+([] if closed else [p[-2:-1]]))


class Sheet:
    """A drawing on the plane of her face, for one side of it: u away from the middle, y up."""
    def __init__(self, u=(-20, 110), y=(1440, 1590), colour='1b1311'):
        self.u, self.y = u, y
        self.size = int((u[1]-u[0])*LAYER), int((y[1]-y[0])*LAYER)
        self.ink = np.zeros(self.size[::-1])
        self.rgb = np.broadcast_to(rgb(colour), (*self.ink.shape, 3)).astype('f4')

    def fill(self, points, colour=None, alpha=1., soft=0.):
        m = Image.new('L', self.size)
        p = np.array(points, float)
        ImageDraw.Draw(m).polygon([tuple(q) for q in np.column_stack([(p[:, 0]-self.u[0])*LAYER, (self.y[1]-p[:, 1])*LAYER])], fill=255)
        a = np.asarray(m, 'f4')/255
        a = gaussian_filter(a, max(1.2, soft*LAYER))*alpha
        if colour is not None:
            mix = a/np.maximum(a+self.ink*(1-a), 1e-4)
            self.rgb = self.rgb+(rgb(colour)-self.rgb)*mix[..., None]
        self.ink = self.ink+(1-self.ink)*a
        return self

    def line(self, points, width, colour=None, alpha=1., soft=0., raw=False):
        """A stroke with its own width at each of the points."""
        p = np.array(points, float) if raw else smooth(points)
        w = np.interp(np.linspace(0, 1, len(p)), np.linspace(0, 1, len(width)), width)/2
        d = np.gradient(p, axis=0)
        n = np.column_stack([-d[:, 1], d[:, 0]])/np.maximum(np.hypot(*d.T), 1e-6)[:, None]
        return self.fill(np.vstack([p+n*w[:, None], (p-n*w[:, None])[::-1]]), colour, alpha, soft)

    def at(self, place):
        """Colour and ink at points of her face."""
        xy = [(self.y[1]-place[..., 1])*LAYER-.5, (abs(place[..., 0])-self.u[0])*LAYER-.5]
        # A texel covers several pixels of the drawing.
        ink = gaussian_filter(self.ink, LAYER/14)
        take = lambda a: map_coordinates(a, xy, order=1, mode='constant')
        col = np.stack([map_coordinates(self.rgb[..., i], xy, order=1, mode='nearest') for i in range(3)], -1)
        return col, take(ink)


def blend(c, colour, alpha):
    return c+(rgb(colour)-c)*np.clip(alpha, 0, 1)[..., None]


def ramp(t, *stops):
    c = np.array([rgb(x) for _, x in stops])
    return np.stack([np.interp(t, [a for a, _ in stops], c[:, i]) for i in range(3)], -1)


def save(path, colour, alpha=None):
    c = np.clip(colour, 0, 255)
    if alpha is not None:
        c = np.dstack([c, np.clip(alpha, 0, 1)*255])
    Image.fromarray(np.round(c).astype('u1')).save(path, optimize=True)


# The upper lid line of her left eye, from the inner corner to the wing and back along the lid.
# It starts thin: seen from the side, this end faces the camera.
LID = [(21.8, 1532.9), (26.2, 1535.4), (31.6, 1540.4), (38, 1545.5), (46, 1545.8), (53, 1543.6), (59.5, 1540.2), (65, 1538.0), (71.5, 1537.9)]
EDGE = [(71.5, 1537.9), (66.5, 1534.9), (62.2, 1531.2), (57.4, 1533.0), (52, 1536.4), (45, 1538.6), (38, 1538.8), (31, 1536.6), (25.5, 1533.0), (21.8, 1532.9)]


def lashes(head, out):
    """Black liner with a wing, and the lashes that stand in front of it."""
    eye = Sheet()
    eye.fill(np.vstack([smooth(LID), smooth(EDGE)]))
    eye.line([(63.8, 1534.5), (61.4, 1528.8), (58.4, 1523.4), (54.4, 1518.6)], [6.4, 4.2, 2.4, .4])
    eye.line([(55, 1518.2), (48.5, 1514.2), (40, 1512.8), (32, 1514.0), (27.5, 1516.8)], [.1, .6, .7, .5, .1], '8a5f50', .6)
    for a, b in (((57.0, 1519.6), (58.8, 1517.8)), ((53.6, 1516.8), (54.8, 1514.9))):
        eye.line([a, b], [.8, .2], '4a302a', .8)
    # The crease follows the lid when it closes.
    eye.line([(17.2, 1542.6), (23, 1546.9), (31, 1549.6), (41, 1550.3), (51, 1548.9), (59, 1545.6)], [.2, .9, 1.0, .8, .5, .1], 'bb7866', .75)
    place, used = head.bake('eyeline', 2048, 512)
    col, ink = eye.at(np.where(used[..., None], place, 0))
    save(out/'eyeline.png', col, ink*used)

    # These stand out from the lid. Seen from the side they must end before the inner corner.
    lash = Sheet()
    lash.fill(np.vstack([smooth([(33, 1538.6), (39, 1542.2), (46, 1543.4), (53, 1542.2), (59.5, 1539.6), (65, 1537.8), (71.5, 1537.9)]),
                         smooth(EDGE[:7]), [(33, 1537.4)]]))
    for root, tip, wide in (((61.0, 1538.6), (66.8, 1542.2), 3.2), ((55.0, 1541.9), (58.8, 1546.6), 3.0)):
        root, tip = np.array(root), np.array(tip)
        bend = (root+tip)/2+np.array((tip-root)[::-1])*(.1, -.1)
        lash.line([root, bend, tip], [wide, wide*.55, .05])
    place, used = head.bake('lash', 2048, 512)
    col, ink = lash.at(np.where(used[..., None], place, 0))
    save(out/'lash.png', col, ink*used)


def brows(head, out):
    """Long, thin and arched, olive brown as the roots of her hair."""
    b = Sheet(colour='735230')
    top = smooth([(14.8, 1555.4), (20.5, 1560.4), (30, 1564.7), (41, 1566.6), (53, 1565.6), (67, 1561.9)])
    low = smooth([(67, 1561.9), (53, 1563.9), (41, 1563.7), (30, 1561.0), (22, 1557.4), (14.8, 1555.4)])
    b.fill(np.vstack([top, low]))
    b.line(top[6:], [.3, .9, .8, .6, .3], '50371f', .7, raw=True)
    place, used = head.bake('brow', 1024, 256)
    col, ink = b.at(np.where(used[..., None], place, 0))
    save(out/'brow.png', col, ink*used)


def eyes(head, out):
    place, used = head.bake('iris', 1024, 512)
    ids = np.unique(head.parts['iris'])
    p = head.pos[ids]
    half = p[p[:, 0] > 0]
    middle = np.array((half[:, 0].min()+half[:, 0].max(), half[:, 1].min()+half[:, 1].max()))/2
    x = (place[..., 0]-np.sign(place[..., 0])*middle[0])
    y = place[..., 1]-middle[1]
    x, y = np.nan_to_num(x, nan=99.), np.nan_to_num(y, nan=99.)
    a, b = 12.6, 15.6
    r = np.hypot(x/a, y/b)
    turn = np.arctan2(x/a, -y/b)
    t = np.clip((y/b+1)/2, 0, 1)
    c = ramp(t, (0, 'd0e985'), (.16, 'b6d96c'), (.34, '86b64c'), (.50, '557f38'), (.64, '355629'), (.80, '233c20'), (1, '1a2a19'))
    # Fine rays and a paler crescent at the bottom.
    rays = sum(np.sin(n*turn+f) for n, f in ((17, .4), (29, 2.1), (41, 4.)))/3
    c = c+(rays*9*s(.35, .6, r)*s(.96, .8, r)*s(.8, .3, t))[..., None]
    c = blend(c, 'e6f7a4', .5*np.exp(-((r-.72)/.11)**2)*s(1.15, .35, abs(turn)))
    pupil = np.hypot(x/4.0, (y-.6)/6.6)
    c = blend(c, '2b5222', .55*s(1.75, 1.0, pupil))
    c = blend(c, '0f1710', s(1.1, .92, pupil))
    c = blend(c, '14201a', s(.86, .95, r)*.92)
    save(out/'iris.png', c, s(1.012, .985, r))

    # One clear light on the upper side and a faint one across from it.
    place, used = head.bake('eye_light', 1024, 512)
    lx = np.nan_to_num(place[..., 0]-np.sign(place[..., 0])*middle[0], nan=99.)
    ly = np.nan_to_num(place[..., 1]-middle[1], nan=99.)
    main = np.hypot((lx+4.6+.25*(ly-5.6))/2.5, (ly-5.6)/3.2)
    small = np.hypot((lx-4.9)/1.25, (ly+7.0)/1.5)
    save(out/'eye_light.png', np.full((512, 1024, 3), 255.), np.maximum(s(1.1, .9, main), .75*s(1.15, .85, small)))

    place, used = head.bake('eye_white', 1024, 512)
    u, h = np.nan_to_num(abs(place[..., 0]), nan=40.), np.nan_to_num(place[..., 1], nan=1520.)
    lid = curve(u, (20, 1533), (25, 1535), (31, 1539), (38, 1541), (45, 1541), (52, 1538.5), (58, 1534.5), (66, 1528))
    c = np.broadcast_to(rgb('fbf8f5'), (*u.shape, 3)).astype(float)
    c = blend(c, 'e6e0e8', s(13, 5, lid-h))
    c = blend(c, 'b7adc4', s(7.5, 3.5, lid-h)*.85)
    save(out/'eye_white.png', c)


def fade(c, hole):
    """Fill `hole` from its surroundings."""
    known, out = (~hole).astype(float), c*(~hole)[..., None]
    total, weight = np.zeros_like(c), np.zeros(hole.shape)
    for k in (6, 14, 30, 60):
        w = gaussian_filter(known, k)
        part = np.stack([gaussian_filter(out[..., i], k) for i in range(3)], -1)
        gain = np.clip(1-weight, 0, 1)*np.clip(w*4, 0, 1)
        total += part/np.maximum(w, 1e-6)[..., None]*gain[..., None]
        weight += gain
    filled = total/np.maximum(weight, 1e-6)[..., None]
    return np.where(hole[..., None], filled, c)


def face(head, source, out):
    c = np.asarray(Image.open(source/'face.png').convert('RGB'), float)
    n = len(c)
    u, v = (np.arange(n)+.5)/n-.5, (np.arange(n)+.5)/n
    u, v = np.meshgrid(abs(u), v)
    spot = lambda a, b, ra, rb: np.hypot((u-a)/ra, (v-b)/rb) < 1
    # Take away the round blush, the nose, the lips and the old crease.
    hole = spot(.174, .642, .115, .062) | spot(0, .668, .034, .034) | spot(0, .758, .066, .026)
    hole |= (abs(u-.13) < .085) & (abs(v-.478) < .038)
    c = fade(c, hole)
    # More depth inside the ears.
    ear = (u > .27) & ((v < .155) | (v > .87))
    c = np.where(ear[..., None], np.clip(c+(c-rgb('fddcc8'))*.7, rgb('d98f7a'), rgb('ffe4d2')), c)
    place, used = head.bake('face', n, n)
    place = np.where(used[..., None], place, 0)
    front = s(30, 60, place[..., 2])
    x, y = abs(place[..., 0]), place[..., 1]
    blush = np.hypot((x-45)/21, (y-1499+.12*(x-45))/9.5)
    c = blend(c, 'fba78f', .25*np.exp(-blush**2*1.3)*front)
    c = blend(c, 'fbb49a', .16*np.exp(-(x/9)**2-((y-1491)/8)**2)*front)
    # Between the lips, along the seam of the mesh. It thins out towards the corners.
    half = .0042*s(.054, .016, u)
    line = s(1.35, .75, abs(v-.7533)/np.maximum(half, 1e-4))*s(.054, .044, u)
    c = blend(c, '7c3f38', .95*line)
    d = Sheet(u=(-30, 80), y=(1440, 1570), colour='c98a78')
    # A little warmth over the inner end of the lid.
    d.fill([(17.5, 1543), (23, 1546.5), (33, 1548.6), (33, 1545), (26, 1540), (20, 1535)], 'e79c88', .36, 1.6)
    # A wider lower lip, and the shade under it.
    d.fill(smooth([(-8.0, 1465.9), (0, 1466.2), (8.0, 1465.9), (5.2, 1462.3), (0, 1461.0), (-5.2, 1462.3)], closed=True), 'ef9f8f', .5, .55)
    d.line([(-5.2, 1457.0), (0, 1456.2), (5.2, 1457.0)], [.2, 1.0, .2], 'cb8674', .6, .15)
    col, ink = d.at(place)
    c += (col-c)*(ink*front)[..., None]
    # The nose is a short line with a touch of shade, on her right side only.
    d = Sheet(u=(-30, 30), y=(1470, 1520), colour='c98a78')
    d.fill([(-.1, 1498.0), (3.1, 1491.6), (.1, 1486.4)], 'd99a83', .6, .3)
    d.line([(.1, 1498.4), (-.1, 1492.4), (.1, 1486.4)], [.3, 1.2, .3], '95604e', .85, .1)
    flipped = place*(-1, 1, 1)
    xy = [(d.y[1]-flipped[..., 1])*LAYER-.5, (flipped[..., 0]-d.u[0])*LAYER-.5]
    # Few texels cover the tip of the nose.
    ink = map_coordinates(gaussian_filter(d.ink, LAYER/5), xy, order=1)*front
    ink = gaussian_filter(ink, (1.5, .7))
    col = np.stack([map_coordinates(d.rgb[..., i], xy, order=1, mode='nearest') for i in range(3)], -1)
    c += (col-c)*ink[..., None]
    save(out/'face.png', c)


def shade(head, source, out):
    """The shadow of the fringe falls on the new shape. The rest of the map follows the UVs."""
    from types import SimpleNamespace
    from build_kaia import fringe_shadow
    was = np.asarray(Image.open(source/'face_map.png').convert('RGB'), float)
    n = len(was)
    place, used = head.bake('face', n, n)
    locks = SimpleNamespace(pos=head.v['pos'].astype('f8'), tri=head.parts['hair'])
    b = fringe_shadow(np.where(used[..., None], place/1000, 0), locks)
    b = gaussian_filter(np.where(used, b, 1.), 2.6)*255
    save(out/'face_map.png', np.dstack([was[..., :2], np.where(used, b, was[..., 2])]))


def build(source, out):
    out.mkdir(parents=True, exist_ok=True)
    head = Head(source)
    far = head.reshape()
    (out/'kaia.bin').write_bytes(head.file())
    for paint in (lashes, brows, eyes):
        paint(head, out)
    face(head, source, out)
    shade(head, source, out)
    print(f'{out}: {far:.1f} mm at most')


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument('--source', type=Path, required=True)
    parser.add_argument('--out', type=Path, default=ROOT)
    a = parser.parse_args()
    build(a.source, a.out)
