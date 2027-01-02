"""Draw Kaia's face closer to the head turnaround in art/kaia, on the shipped model.

    python tools/kaia_face.py --source target/before --out assets/kaia

`--source` is a folder with the model and textures as they were before this
step. Her jaw gets finer and her chin longer, the eyes sit a little deeper, and
eyes, lashes, brows, nose and mouth are painted again. Her hair gets a new edge
around the ears and at the nape. Joints, weights, UVs and the locks stay as they
are, and every expression moves along with the new shape.
Work in millimetres, on her front: x to her left, y up.
"""
from pathlib import Path
import argparse
import shutil

import numba as nb
import numpy as np
from PIL import Image, ImageDraw
from scipy.ndimage import gaussian_filter, map_coordinates

from kaia_clothes import ROOT, DressForm, curve, rgb, s, smooth_normals, unit

HEAD = 'face', 'mouth', 'eye_white', 'iris', 'eyeline', 'eye_light', 'lash', 'brow'
# Half the width of her face from the front at each height: as shipped, and as drawn.
WIDE = (1437, 9), (1444, 27), (1450, 38), (1458, 50), (1466, 58.5), (1475, 66), (1487, 72.5), (1500, 78), (1512, 82), (1528, 86), (1546, 89)
SLIM = (1432, 7), (1439, 23), (1448, 36), (1457, 45.5), (1466, 52), (1475, 58.5), (1487, 65), (1500, 70.5), (1512, 74), (1530, 79), (1548, 84)
IRIS = 40.0         # the middle of an iris, from the middle of the face
LIGHT = 6.3, 7.0    # the light in it, from there: to her right and up
# The line from her forehead to the tip of her nose, and how much further forward it lies than in the model.
BRIDGE = (1498.7, 0), (1502.5, 2.8), (1506.2, 4.7), (1509.9, 5.8), (1513.7, 6.2), (1521.1, 4.9), (1528.6, 4.1), (1537.9, 5.2), (1547.3, 5.2), (1556.6, 5.4), (1565.9, 4.1), (1592, 0)
# The edge of each upper lid rises towards the nose, and the one below towards the iris.
UPPER = (19.5, 0), (21, .8), (23.3, 3.0), (26, 4.8), (28, 4.6), (30, 3.8), (33.6, 2.0), (39, .5), (45, 0)
LOWER = (19, 0), (25, .9), (30, 1.6), (36, 2.3), (41, 2.4), (46.5, 1.7), (54, .8), (62, 0)
MM = 1.867          # of hers for one on the head sheets
# Mouths on the sheets, in their millimetres from the closed line: half the width, the corners, and the middle of both lips.
MOUTHS = {
    'mouth_joy': (10., 2., 1.3, -8.6), 'mouth_surprised': (8.3, -2.6, 2.2, -10.4), 'mouth_o': (6.6, -2.2, 1.5, -7.4),
    'mouth_a': (8.0, -1.9, 1.7, -9.), 'mouth_angry': (7.4, -.7, .1, .1), 'mouth_sorrow': (7.3, -1., .2, .2), 'mouth_fun': (10., 1.9, -.4, -.4)}
# How far each brow moves at its inner and its outer end.
BROWS = {
    'brow_angry': (-5.1, .5), 'brow_sorrow': (2.9, -4.4), 'brow_surprised': (3.5, 3.4), 'brow_joy': (1.4, .7), 'brow_fun': (1.5, 1.3)}
FLAT = {'brow_angry': 1.9, 'brow_sorrow': 1.0}      # and how much its arch sinks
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
    q[:, 1] -= 5.5*s(1466, 1438, y)*s(1402, 1437, y)*s(-34, 24, z)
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
    q[:, 2] += 1.5*tip-1.2*np.exp(-(u/20)**2-((y-1467)/9)**2)*s(60, 86, z)
    q[:, 2] += 1.7*np.exp(-((u-44)/22)**2-((y-1496)/15)**2)*front
    return q


def refine(p, lid):
    """A second pass over the new shape. `lid` is 1 where a point belongs to the skin around her eyes, and 0 in the eyes."""
    x, y, z = p.T
    u, side = abs(x), np.where(x < 0, -1., 1.)
    q = p.copy()
    front = s(15, 45, z)
    # The eyes turn a little more to the front, so that the far one stays open from the side.
    near = np.clip(u-IRIS, -21, 33)*s(7, 19, u)*s(96, 74, u)
    q[:, 2] += .115*near*s(1484, 1506, y)*s(1576, 1552, y)*front
    # One soft curve from the forehead to the tip of the nose.
    broad = np.interp(y, [1538, 1562], [8.5, 27])
    q[:, 2] += curve(y, *BRIDGE)*np.exp(-(u/broad)**2)*s(40, 62, z)
    # Below her cheeks both sides run down to a small chin.
    q[:, 0] *= 1-(1-curve(y, (1432, .98), (1436, .97), (1440, .96), (1447, .985), (1455, 1)))*s(38, 62, z)*s(1400, 1425, y)
    lid = lid*front
    q[:, 1] += lid*curve(u, *UPPER)*s(1528.5, 1534, y)*s(1566, 1549, y)
    q[:, 1] += lid*curve(u, *LOWER)*s(1486, 1508, y)*s(1527, 1519, y)
    q[:, 0] += lid*side*1.7*np.exp(-((u-22.5)/4)**2)*s(1510, 1518, y)*s(1533, 1527, y)
    return q


def calm(p):
    """The corners of her closed mouth, almost level. Expressions start from there."""
    x, y, z = p.T
    u = abs(x)
    d = np.zeros_like(p)
    d[:, 1] = -1.1*s(5, 14, u)*s(30, 17, u)*np.exp(-((y-1468)/7)**2)*s(56, 76, z)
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
        lid = np.zeros(len(v))
        for part in ('face', 'eyeline', 'lash', 'skin'):
            lid[self.parts[part]] = 1
        new[ids] = refine(shape(old[ids])+calm(old[ids]), lid[ids])
        brow = np.unique(self.parts['brow'])
        new[brow] += (0, 3.2, 1.2)
        # A strip of white shows between each iris and her nose.
        for part in ('iris', 'eye_light'):
            eye = np.unique(self.parts[part])
            new[eye, 0] += .8*np.sign(new[eye, 0])
        # Closed lips leave no gap.
        lips = np.unique(self.parts['face'])
        lips = lips[abs(v['uv'][lips, 1]-.7569) < .0007]
        new[lips, 1] += .55*s(16, 14.9, abs(new[lips, 0]))*(new[lips, 2] > 70)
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
            on = lid[d['id']]
            d['pos'] = np.round((refine(shape(b, 1-s(0, 5, np.linalg.norm(b-a, axis=1))), on)-refine(shape(a), on))/1000, 7)
        # Around the corners of an open mouth her skin folds. No line belongs there.
        ids = np.unique(self.parts['face'])
        u, y, z = abs(new[ids, 0]), new[ids, 1], new[ids, 2]
        v['width'][ids] = np.round(v['width'][ids]*(1-s(8, 12, u)*s(40, 32, u)*s(1444, 1452, y)*s(1492, 1484, y)*s(50, 60, z)))
        self.old, self.pos = old, v['pos'].astype('f8')*1000
        for name, inner, rise in (('blink', 1521.5, -4.5), ('wink_l', 1521.5, 9.5), ('wink_r', 1521.5, 9.5), ('joy', 1522.5, 10.)):
            for side in (-1, 1):
                self.close(name, side, inner, rise)
        self.pose()
        return np.linalg.norm(new-old, axis=1).max()

    def take(self, name):
        """One expression as a move of every vertex."""
        move = np.zeros_like(self.pos)
        move[self.morphs[name]['id']] = self.morphs[name]['pos']*1000.
        return move

    def give(self, name, move):
        d = self.morphs[name]
        new = np.flatnonzero((abs(move) > .015).any(1))
        out = np.zeros(len(new), MORPH)
        out['id'], out['pos'] = new, np.round(move[new]/1000, 7)
        both, here, there = np.intersect1d(new, d['id'], return_indices=True)
        out['nrm'][here] = d['nrm'][there]
        self.morphs[name] = out

    def pose(self):
        """Mouths, brows and lids of the expressions as on the sheets."""
        from scipy.interpolate import RBFInterpolator
        p = self.pos
        on = lambda *parts: np.unique(np.concatenate([self.parts[k].ravel() for k in parts]))
        tri = self.parts['face']
        edge, times = np.unique(np.sort(np.vstack([tri[:, [0, 1]], tri[:, [1, 2]], tri[:, [2, 0]]]), 1), axis=0, return_counts=True)
        rim = np.unique(edge[times == 1])
        rim = rim[(abs(p[rim, 0]) < 15.5) & (abs(p[rim, 1]-1466.7) < 1.) & (p[rim, 2] > 70)]
        upper = self.v['uv'][rim, 1] < .7564
        line, wide = 1466.6, 14.5
        ids = on('face', 'mouth')
        ids = ids[(p[ids, 2] > 38) & (p[ids, 1] < 1500) & (abs(p[ids, 0]) < 70)]
        x, y = p[ids, 0], p[ids, 1]
        tongue = on('mouth')
        tongue = tongue[(self.v['uv'][tongue, 0] > .5) & (self.v['uv'][tongue, 1] < .496)]
        still = np.array([(0, 1486), (9, 1488), (20, 1486), (32, 1480), (42, 1466), (46, 1454)], float)
        chin = np.array([(0, 1430), (0, 1440), (12, 1433), (24, 1440), (-12, 1433), (-24, 1440)], float)
        share = s(40, 66, p[ids, 2])*s(1492, 1482, y)*s(66, 44, abs(x))
        for name, (half, corner, high, low) in MOUTHS.items():
            if high == low:
                # Closed lips only bend.
                move = np.zeros_like(p)
                side = abs(x)/wide
                near = s(38, 15, abs(x))*np.exp(-(np.maximum(abs(y-line)-4, 0)/8)**2)*s(1486, 1478, y)
                move[ids, 0] = x*(half*MM/wide-1)*near
                move[ids, 1] = MM*(low+(corner-low)*np.minimum(side, 1.3)**2)*near
                self.give(name, move*s(40, 66, p[:, 2])[:, None])
                continue
            move = self.take(name)
            was = p[:, :2]+move[:, :2]
            # Round at the corners, where most of the points are.
            t = p[rim, 0]/abs(p[rim, 0]).max()*np.pi/2
            arch = np.where(upper, np.cos(t)**.9, np.cos(t)**.8)
            goal = np.column_stack([np.sin(t)*half*MM, line+MM*(corner+(np.where(upper, high, low)-corner)*arch)])
            # The jaw opens with the lower lip.
            shift = np.zeros_like(chin)
            shift[:, 1] = -MM*.27*(-low-1)*np.array([1, 1, 1, .8, 1, .8])
            # Points that lie together stay together.
            _, one = np.unique(np.round(was[rim], 1), axis=0, return_index=True)
            at = np.vstack([was[rim][one], still, still*(-1, 1), chin])
            by = np.vstack([(goal-was[rim])[one], 0*still, 0*still, shift])
            move[ids, :2] += RBFInterpolator(at, by, kernel='thin_plate_spline', smoothing=.4)(was[ids])*share[:, None]
            # Her tongue lies low, with the dark of the mouth above it and on both sides.
            shown = (p+move)[tongue]
            least, most = shown[:, 1].min(), shown[:, 1].max()
            floor, tip = line+MM*low-3, line+MM*(low+.55*(high-low))
            # A round mound: it falls to the sides, and its middle comes to the lip.
            fall = np.minimum(abs(p[tongue, 0])/14.5, 1)**2
            move[tongue, 0] -= .12*shown[:, 0]
            move[tongue, 1] = floor+(shown[:, 1]-least)*(tip-floor)/(most-least)*(1-.85*fall)-p[tongue, 1]
            move[tongue, 2] += 5*(1-fall)
            self.give(name, move)
        skin = p[self.parts['face']]
        skin = skin[(skin[..., 2] > 20).all(1) & (skin[..., 1] > 1520).all(1)]
        brow = on('brow')
        x, y = p[brow, 0], p[brow, 1]
        out = np.clip((abs(x)-17)/50, -.2, 1.2)
        ground = top(skin, x, y)
        poses = dict(BROWS, brow_thought=None)
        for name, ends in poses.items():
            if ends:
                inner, outer = ends
            else:
                inner, outer = np.where(x < 0, -.9, 1.6), np.where(x < 0, .2, 1.3)
            move = np.zeros_like(p)
            dy = MM*(inner+(outer-inner)*out-FLAT.get(name, 0)*4*np.clip(out*(1-out), 0, 1))
            move[brow, 1] = dy
            move[brow, 2] = top(skin, x, y+dy)-ground
            if not ends:
                # A hint of a smile on one side.
                lips = on('face', 'mouth')
                q = p[lips]
                move[lips, 1] = 2.1*(np.clip(q[:, 0], 0, 20)/14.5)**2*s(30, 18, q[:, 0])*np.exp(-((q[:, 1]-line)/8)**2)*s(60, 76, q[:, 2])
            self.give(name, move)
        # Wide eyes: the irises keep their size and the lower lids stay where they are.
        lids, light = on('face', 'eyeline', 'lash'), on('eye_light')
        move = self.take('surprised')
        move[on('iris', 'eye_light', 'eye_white')] = 0
        low = s(1526, 1534, p[:, 1])
        move[lids] *= low[lids, None]
        self.give('surprised', move)
        # Sad eyes stay open further. Under a low lid the light in them moves down with it.
        for name, open_, down in (('sorrow', .52, 3.), ('angry', 1., 5.)):
            move = self.take(name)
            move[lids] *= np.where(p[lids, 1] > 1526, open_, 1.)[:, None]
            q = p[light]
            middle = np.array([(a*(IRIS-LIGHT[0]*a), 1529.8+LIGHT[1]) for a in (-1, 1)])
            middle = middle[(q[:, 0] > 0).astype(int)]
            move[light, :2] = (middle-q[:, :2])*.2+(0, -down)
            self.give(name, move)
        for name, side in (('wink_l', 1), ('wink_r', -1)):
            move = self.take(name)
            lips = on('face', 'mouth')
            q = p[lips]*(side, 1, 1)
            move[lips, 1] += 2.4*(np.clip(q[:, 0], 0, 20)/14.5)**2*s(30, 18, q[:, 0])*np.exp(-((q[:, 1]-line)/8)**2)*s(60, 76, q[:, 2])
            self.give(name, move)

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
        out = bake(self.v['uv'], self.pos, self.parts[part], w, h)
        return out, ~np.isnan(out[..., 0])


def bake(uv, value, tri, w, h):
    """What three values of the vertices come to at each texel, and nan where nothing is."""
    out = np.full((h, w, 3), np.nan)
    spread(uv.astype('f8')*(w, h)-.5, value.astype('f8'), tri.astype('i8'), out)
    return out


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


# The upper lid line of her left eye, from the inner corner to the tip of the wing and back along the lid.
# It starts thin: seen from the side, this end faces the camera.
LID = [(20.9, 1532.3), (23.3, 1537.2), (26.1, 1540.4), (29.9, 1543.2), (33.6, 1544.7), (39.2, 1546.0), (44.8, 1546.3), (50.4, 1546.1), (56, 1544.7), (61.6, 1542.2), (67.2, 1539.4), (72.0, 1538.1)]
EDGE = [(72.0, 1538.1), (66.6, 1534.6), (63.2, 1530.4), (60.2, 1531.2), (57.4, 1533.2), (52, 1536.6), (45, 1539.0), (38, 1540.0), (32.5, 1539.9), (28, 1538.2), (24.3, 1535.2), (20.9, 1532.3)]


def lashes(head, out):
    """Black liner with a wing, and the lashes that stand in front of it."""
    eye = Sheet(colour='20140f')
    eye.fill(np.vstack([smooth(LID), smooth(EDGE)]))
    eye.line([(65.4, 1536.2), (62.4, 1529.2), (59.2, 1524.0), (55.8, 1519.8)], [6.2, 4.2, 2.4, .5], '33180f')
    eye.fill(np.vstack([smooth(LID), smooth(EDGE)]))
    # Along the lower lid only the outer half has a line.
    eye.line([(56.5, 1520.3), (51, 1516.8), (45, 1515.2), (40, 1514.9)], [.3, .7, .5, .1], 'a5745c', .8)
    for a, b in (((57.6, 1520.6), (59.0, 1518.9)), ((54.0, 1517.9), (55.0, 1516.1))):
        eye.line([a, b], [.9, .3], '7a4a38', .9)
    # The crease follows the lid when it closes.
    eye.line([(48.5, 1549.9), (39.2, 1550.5), (33.6, 1550.0), (28, 1547.9), (22.4, 1543.8), (20.0, 1541.0)], [.1, 1.2, 1.7, 1.6, .9, .1], 'ab7e6b', .85, .12)
    place, used = head.bake('eyeline', 2048, 512)
    col, ink = eye.at(np.where(used[..., None], place, 0))
    save(out/'eyeline.png', col, ink*used)

    # These stand out from the lid. Seen from the side they must end before the inner corner.
    lash = Sheet(colour='20140f')
    lash.fill(np.vstack([smooth([(22.2, 1533.9), (25.6, 1538.2), (29.5, 1541.2), (34, 1543.1), (39, 1544.2), (46, 1544.6), (53, 1543.6), (59.5, 1541.4), (65, 1539.0), (72.0, 1538.1)]),
                         smooth(EDGE)]))
    # The lashes fan out from the upper lid and taper to a point.
    for root, tip in (((62, 1540), (68, 1544.4)), ((56, 1542), (60, 1547.5)), ((50, 1544), (52, 1549))):
        lash.line([root, (root[0]+.36*(tip[0]-root[0]), (tip[1]+root[1])/2), tip], [3.1, 1.6, .12])
    place, used = head.bake('lash', 2048, 512)
    col, ink = lash.at(np.where(used[..., None], place, 0))
    save(out/'lash.png', col, ink*used)


def brows(head, out):
    """Long, thin and arched, olive brown as the roots of her hair."""
    b = Sheet(colour='6a4a30')
    top = smooth([(17.2, 1558.7), (23, 1561.6), (31, 1564.5), (43, 1567.1), (53, 1566.7), (67, 1561.8)])
    low = smooth([(67, 1561.7), (53, 1565.0), (43, 1564.2), (31, 1561.0), (23, 1558.2), (17.2, 1557.0)])
    b.fill(np.vstack([top, low]))
    # A lighter middle that runs out towards the temple, inside a dark contour.
    a, c = top[2:58]+(0, -.9), low[::-1][2:58]+(0, .8)
    thin = np.linspace(0, 1, len(a))[:, None]**2
    b.fill(np.vstack([a+(c-a)*.5*thin, (c+(a-c)*.5*thin)[::-1]]), '8d6843', 1., .3)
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
    a, b = 13.1, 15.9
    r = np.hypot(x/a, y/b)
    # A dark emerald half under the lid and a pale one that catches the light.
    step = -1.6+1.4*(x/a)**2
    upper = ramp(y, (-2, '448361'), (3, '30634e'), (8, '213f3e'), (11.5, '182936'))
    lower = ramp(y, (-14, 'ffe69a'), (-9, 'c6e87b'), (-5, '84c773'), (-1, '57986a'))
    c = lower+(upper-lower)*s(step-1.1, step+1.1, y)[..., None]
    angle = np.arctan2(x/a, -y/b)
    for turn, wide in ((-1.13, .09), (-.62, .15), (.18, .24), (.86, .12), (1.2, .09)):
        c = blend(c, '42865b', .36*s(wide, wide*.35, abs(angle-turn))*s(.3, .5, r)*s(.95, .75, r))
    # Gold reflected at the base of the iris, broken up by radial fibres.
    c = blend(c, 'fff6ae', .64*s(.22, .05, abs(r-.73))*s(1.3, .3, abs(angle))*(.76+.24*np.cos(21*angle)))
    # The pupil is slender above and below.
    pupil = np.hypot(x/3.85, (y-1.5)/6.35)
    c = c+(ramp(y, (-5, '233935'), (3, '121c29'))-c)*s(1.10, .93, pupil)[..., None]
    # A dull second light across from the clear one.
    c = blend(c, '9db587', .34*s(1.25, .5, np.hypot((x-5.6)/1.7, (y-8.4)/2.1)))
    c = c+(ramp(y, (-15, '555222'), (-8, '233b32'), (6, '1b1724'))-c)*s(.84, .93, r)[..., None]
    save(out/'iris.png', c, s(1.012, .985, r))

    # The same key light and smaller reflected glint in both eyes.
    place, used = head.bake('eye_light', 1024, 512)
    lx = np.nan_to_num(place[..., 0]-np.sign(place[..., 0])*middle[0], nan=99.)
    ly = np.nan_to_num(place[..., 1]-middle[1], nan=99.)
    main = np.hypot((lx+LIGHT[0])/2.9, (ly-LIGHT[1])/3.1)
    glint = np.hypot((lx-6.3)/1.25, (ly+5.7)/1.3)
    save(out/'eye_light.png', np.broadcast_to(rgb('fffff5'), (512, 1024, 3)), s(1.12, .9, np.minimum(main, glint)))

    place, used = head.bake('eye_white', 1024, 512)
    u, h = np.nan_to_num(abs(place[..., 0]), nan=40.), np.nan_to_num(place[..., 1], nan=1520.)
    lid = curve(u, (20, 1533), (25, 1536), (31, 1539.5), (38, 1540), (45, 1539), (52, 1536.6), (58, 1533), (66, 1528))
    c = np.broadcast_to(rgb('fbf5f2'), (*u.shape, 3)).astype(float)
    c = blend(c, 'd3c9cc', s(4.6, 3.8, lid-h))
    # It melts into the skin at the nose.
    c = blend(c, 'fbdccb', s(29.4, 25.4, u)*.85)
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
    place, used = head.bake('face', n, n)
    turn = np.nan_to_num(bake(head.v['uv'], head.v['nrm']/32767., head.parts['face'], n, n))
    place = np.where(used[..., None], place, 0)
    front = s(30, 60, place[..., 2])
    x, y = abs(place[..., 0]), place[..., 1]
    blush = np.hypot((x-48)/19, (y-1501-.12*(x-48))/10)
    c = blend(c, 'f47c82', .29*np.exp(-blush**2)*front)
    c = blend(c, 'fbb49a', .08*np.exp(-(x/9)**2-((y-1491)/8)**2)*front)
    # Two dashes on both sides of the seam between the lips, faint where they meet.
    seam = y-curve(x, (0, 1466.2), (8, 1466.7), (12.6, 1467.4), (14.4, 1467.6))
    c = blend(c, 'ca5a61', .46*np.exp(-((seam-1.4)/2.2)**2-(x/12)**4)*front)
    thick = curve(x, (0, .5), (3, .9), (9, 1.05), (12.6, .6), (14.8, .15))
    line = np.where(v < .7564, s(thick+.5, thick-.1, abs(seam)), s(.75, .25, abs(seam)))*s(14.7, 14.2, x)*(front > 0)
    c = c+(ramp(x, (4, '9c6c59'), (13, '7f5644'))-c)*(line*(.3+.62*s(1.8, 3.6, x)))[..., None]
    d = Sheet(u=(-30, 80), y=(1440, 1570), colour='c98a78')
    # A little warmth over the inner end of the lid.
    d.fill([(20, 1543), (25, 1547.5), (34, 1549.5), (34, 1546), (28, 1542), (22, 1537)], 'eba48f', .22, 1.4)
    # The white of the eye runs out into the skin at the nose.
    d.fill([(28, 1534), (25.2, 1531.5), (23.6, 1526), (24.4, 1520), (28, 1515.5)], 'fdeadf', .55, .7)
    # The lower lip, and the short shade under it.
    d.fill(smooth([(-11, 1466.4), (0, 1466.4), (11, 1466.4), (6, 1461.3), (0, 1460), (-6, 1461.3)], closed=True), 'ec8885', .67, .9)
    d.line([(-4.8, 1463.3), (0, 1462.9), (4.8, 1463.3)], [.1, 1.4, .1], 'fff1db', .78, .3)
    d.line([(-5.6, 1456.9), (-2.5, 1456.1), (2.5, 1456.1), (5.6, 1456.9)], [.5, 2.1, 2.1, .5], 'd09c88', .75, .25)
    col, ink = d.at(place)
    c += (col-c)*(ink*front)[..., None]
    # The nose is a short line with a touch of shade, on her right side only.
    d = Sheet(u=(-30, 30), y=(1470, 1520), colour='c98a78')
    d.fill([(-.1, 1498.4), (4.0, 1491.2), (.1, 1486.0)], 'dba48f', .8, .15)
    d.line([(.1, 1498.8), (-.1, 1492.4), (.1, 1486.0)], [.8, 1.7, .9], 'a06f5b', .9, .08)
    flipped = place*(-1, 1, 1)
    xy = [(d.y[1]-flipped[..., 1])*LAYER-.5, (flipped[..., 0]-d.u[0])*LAYER-.5]
    # Few texels cover the tip of the nose.
    ink = map_coordinates(gaussian_filter(d.ink, LAYER/5), xy, order=1)*front
    ink = gaussian_filter(ink, (1.5, .7))
    col = np.stack([map_coordinates(d.rgb[..., i], xy, order=1, mode='nearest') for i in range(3)], -1)
    c += (col-c)*ink[..., None]
    # The ears, drawn from the side: a pale rim, the hollow under it and the shell in the middle.
    ear = used & ((v < .155) | (v > .87))
    fair = rgb('fddcc8')
    c = np.where((ear & (u > .27))[..., None], fair+(c-fair)*.15, c)
    d = Sheet(u=(-20, 50), y=(1475, 1555), colour='dda897')
    hollow = smooth([(3, 1530.5), (9, 1536.5), (18, 1540), (26, 1536), (31, 1527), (32, 1516), (29, 1505.5), (22, 1497.5), (13, 1492.5), (8.5, 1494),
                     (12, 1499.5), (18, 1504.5), (22.5, 1511), (23.5, 1519), (20, 1526.5), (13, 1530), (6, 1528.5)], closed=True)
    shell = smooth([(2, 1521.5), (8, 1523.5), (15, 1520.5), (17.5, 1513), (14, 1505), (8, 1499.5), (4.5, 1502), (8, 1508.5), (7.5, 1514.5), (2.5, 1517)], closed=True)
    d.fill(hollow, 'e2ae9b', 1., .2).fill(shell, 'd99f8b', 1., .2)
    d.line(hollow[:130], [.2, 1.1, 1.2, 1., .2], 'a06a56', .9, .1, raw=True)
    d.line(shell[28:100], [.2, .9, 1., .2], 'a06a56', .8, .1, raw=True)
    side = np.dstack([-place[..., 2], place[..., 1]])
    xy = [(d.y[1]-side[..., 1])*LAYER-.5, (side[..., 0]-d.u[0])*LAYER-.5]
    ink = map_coordinates(gaussian_filter(d.ink, LAYER/6), xy, order=1)*ear*s(.15, .4, turn[..., 0]*np.sign(place[..., 0]))*s(60, 64, x)
    col = np.stack([map_coordinates(d.rgb[..., i], xy, order=1, mode='nearest') for i in range(3)], -1)
    c += (col-c)*ink[..., None]
    # Alpha says how deep her face gets in the shade. Its front stays fair, below the jaw and behind the ears it is as dark as her neck.
    fair = s(-.80, -.50, turn[..., 1])*np.maximum(s(-6, 14, place[..., 2]), .55*(ear & (u > .27)))
    fair = gaussian_filter(np.where(used, fair, 0.), 2.)/np.maximum(gaussian_filter(used.astype(float), 2.), 1e-3)
    save(out/'face.png', c, 1-.65*fair)


def hairline(head, out):
    """Combs the cap of her hair again, close around the ears and down to the nape, the wisps below it and the tail."""
    from types import SimpleNamespace
    import kaia_hair as hair
    form = head.form
    skull = hair.Skull(form.joints['head'], head.v['pos'].astype('f8'), np.vstack([head.parts['skin'], head.parts['face']]))
    new = hair.Builder('hair', SimpleNamespace(names=None))
    hair.cap(new, skull)
    # They keep their joints.
    loose = SimpleNamespace(chain=lambda *_, **__: None, weights=lambda path, *_, **__: (np.zeros((len(path), 1), int), np.ones((len(path), 1))))
    hair.ponytail(new, skull, loose)
    tail = len(new.rows)
    hair.loose_strands(new, skull, loose)
    every = np.unique(head.parts['hair'])
    still = every[head.v['joints'][every, 0] == form.ids['head']]
    cap = still[head.v['uv'][still, 1] > .5]
    # After the side locks follow the tail and the loose strands: a wisp at the nape and a fine one beside the side lock, twice.
    left = every[-sum(len(row[2]) for row in new.rows[1:]):]
    for k, (row, part) in enumerate(zip(new.rows, (cap, *np.split(left, np.cumsum([len(row[2]) for row in new.rows[1:-1]]))))):
        pos, nrm, uv, *_, outline, width = row
        assert len(part) == len(pos) and abs(head.v['uv'][part]-uv).max() < 1e-3, 'her hair has another layout'
        if k >= tail and not np.isin(part, still).all():
            continue        # it swings with the side lock and stays as it is
        head.v['pos'][part] = pos
        head.v['nrm'][part], head.v['outline'][part] = (np.round(unit(a)*32767) for a in (nrm, outline))
        head.v['width'][part] = np.round(np.clip(width, 0, 1)*65535)
    save(out/'hair.png', hair.paint_hair()*255)
    save(out/'hair_map.png', hair.paint_hair_map()*255)
    # The normals of her hair are shorter where it is dark between the locks: half as long where nothing gets in.
    pos, nrm = head.v['pos'].astype('f8'), unit(head.v['nrm'][every]/32767.)
    solid = np.vstack([head.parts[name] for name in ('hair', 'elastic', 'skin', 'face')])
    solid = pos[solid[(pos[solid, 1] > 1.2).any(1) | (abs(pos[solid, 0]) < .3).all(1)]]
    light = np.clip((hair.openness(pos[every], nrm, solid)-.15)/.6, 0, 1)
    # It changes slowly along a lock, or the triangles would show.
    tri = np.searchsorted(every, head.parts['hair'])
    a, b = np.unique(np.sort(np.vstack([tri[:, [0, 1]], tri[:, [1, 2]], tri[:, [2, 0]]]), 1), axis=0).T
    count = np.maximum(np.bincount(np.append(a, b), minlength=len(every)), 1)
    for _ in range(8):
        light = .4*light+.6*np.bincount(np.append(a, b), np.append(light[b], light[a]), len(every))/count
    head.v['nrm'][every] = np.round(nrm*(.5+.5*light)[:, None]*32767)


def mouth(source, out):
    """Warm and flat: a pale tongue in a dark mouth. Her teeth do not show."""
    n = len(np.asarray(Image.open(source/'mouth.png')))
    u, v = np.meshgrid(*[(np.arange(n)+.5)/n]*2)
    # The lower half of the map is the wall, from the back of the mouth to the lips.
    new = ramp(v, (.62, '7a453c'), (.84, '8f5045'), (.98, 'b0685a'))
    tongue = (u > .5) & (v < .5)
    new = np.where(tongue[..., None], ramp(u, (.53, 'c4705f'), (.60, 'ea8f7b'), (.72, 'f29b86')), new)
    save(out/'mouth.png', np.where(((u < .5) & (v < .5))[..., None], rgb('7a453c'), new))


def shade(head, source, out):
    """The shadow of the fringe falls on the new shape. The rest of the map follows the UVs."""
    from types import SimpleNamespace
    from build_kaia import fringe_shadow
    was = np.asarray(Image.open(source/'face_map.png').convert('RGB'), float)
    n = len(was)
    place, used = head.bake('face', n, n)
    locks = SimpleNamespace(pos=head.v['pos'].astype('f8'), tri=head.parts['hair'])
    b = fringe_shadow(np.where(used[..., None], place/1000, 0), locks)
    # Only right beside the locks. It runs together sideways, without bright stripes between the tips, and fades out above the brows.
    height = np.where(used, place[..., 1], 1600.)
    b = np.where(used & (b <= .2), np.maximum(b, np.clip((1582-height)/30, 0, 1)), 1.)
    b = gaussian_filter(b, (2.6, 6.))*255
    save(out/'face_map.png', np.dstack([was[..., :2], np.where(used, b, was[..., 2])]))


def build(source, out):
    out.mkdir(parents=True, exist_ok=True)
    # The choker step starts from these as they were.
    for name in ('skin.png', 'outfit.png'):
        if source.resolve() != out.resolve():
            shutil.copyfile(source/name, out/name)
    head = Head(source)
    far = head.reshape()
    hairline(head, out)
    (out/'kaia.bin').write_bytes(head.file())
    for paint in (lashes, brows, eyes):
        paint(head, out)
    face(head, source, out)
    mouth(source, out)
    shade(head, source, out)
    print(f'{out}: {far:.1f} mm at most')


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument('--source', type=Path, required=True)
    parser.add_argument('--out', type=Path, default=ROOT)
    a = parser.parse_args()
    build(a.source, a.out)
