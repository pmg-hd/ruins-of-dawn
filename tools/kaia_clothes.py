"""Sew Kaia's optional clothes on the shipped bind pose.

No source scans or external models required. Needs NumPy, Pillow, SciPy and Numba.
Each look in SEWN has a module that cuts and drapes its own garments. This one fits
the body under them, adds hardware and writes the files.
Run with Python 3 from a checkout (see docs/Kaia-wardrobe.md).
"""
from io import BytesIO
from pathlib import Path
from struct import calcsize, pack, unpack
import argparse

import numpy as np
from PIL import Image

ROOT = Path(__file__).resolve().parents[1] / 'assets' / 'kaia'
VERTEX = np.dtype([('pos', '<f4', 3), ('nrm', '<i2', 3), ('uv', '<f4', 2),
                   ('joints', 'u1', 4), ('weights', '<u2', 4),
                   ('outline', '<i2', 3), ('width', '<u2')])


class DressForm:
    """Read the same tables as src/character/model.rs, up to the morphs."""
    def __init__(self, source=ROOT / 'kaia.bin'):
        file = BytesIO(source.read_bytes())

        def read(code):
            return unpack('<' + code, file.read(calcsize('<' + code)))

        def name():
            return file.read(read('B')[0]).decode()

        magic, v, nj, nv, ni, nt, *_ = read('4s8I')
        assert (magic, v) == (b'KAIA', 4)
        self.joints = {name(): read('h3f')[1:] for _ in range(nj)}
        self.ids = {k: i for i, k in enumerate(self.joints)}
        self.vertex_table = file.tell()
        self.vertices = np.frombuffer(file.read(VERTEX.itemsize * nv), VERTEX)
        indices = np.frombuffer(file.read(ni * 4), '<u4')
        self.parts = {}
        for _ in range(nt):
            key = name()
            start, count = read('2I')
            self.parts[key] = indices[start:start+count].reshape(-1, 3)
        self.ids_used, inverse = np.unique(self.parts['outfit'], return_inverse=True)
        self.tri = inverse.reshape(-1, 3)
        self.base = self.vertices[self.ids_used]
        self.pos = self.base['pos'].astype('f8')
        self.uv = self.base['uv'].astype('f8')
        self.weights = np.zeros((len(self.pos), nj))
        np.add.at(self.weights, (np.arange(len(self.pos))[:, None], self.base['joints']),
                  self.base['weights'].astype('f8') / 65535)
        self.arm = self.weights[:, [self.ids[s + j] for s in ('left', 'right')
                                     for j in ('UpperArm', 'LowerArm', 'Hand')]].sum(1)


# Use millimetres in the pattern. The character file stores metres.
STYLES = ('sport', 'field', 'winter', 'casual', 'dive', 'reef', 'track', 'rain')
SWIM = 'dive', 'reef'
# Looks with patterns of their own, see docs/Kaia-wardrobe.md.
SEWN = {'winter': 'kaia_parka', 'rain': 'kaia_storm', 'casual': 'kaia_denim', 'track': 'kaia_track',
        'sport': 'kaia_trail', 'dive': 'kaia_tide', 'reef': 'kaia_reef', 'field': 'kaia_vest'}
SIDE = ((-1, 'right'), (1, 'left'))
TAU = 2 * np.pi


def s(a, b, x):
    t = np.clip((x - a) / (b - a), 0., 1.)
    return t * t * (3. - 2. * t)


def band(x, lo, hi, edge=1.):
    return s(lo - edge, lo + edge, x) * s(hi + edge, hi - edge, x)


def curve(x, *profile):
    return np.interp(x, *zip(*profile))


def unit(v):
    return v / np.maximum(1e-9, np.linalg.norm(v, axis=-1, keepdims=True))


def smooth_normals(p, tri):
    # An island boundary on the unwrap isn't a hard edge on the garment.
    _, inverse = np.unique(np.round(p, 3), axis=0, return_inverse=True)
    inverse = inverse.ravel()
    a, b, c = p[tri].transpose(1, 0, 2)
    field = np.zeros_like(p)
    n = np.cross(b - a, c - a)
    for i in tri.T:
        np.add.at(field, inverse[i], n)
    return unit(field[inverse])


def alter(form, style):
    p = form.pos * 1000
    q = p.copy()
    x, y, z = p.T
    u = abs(x)
    side = np.sign(x)
    arm = form.arm
    leg = s(958, 870, y)
    boots = style in ('winter', 'rain')
    # Remove the moulded backing of the thigh case and smooth the two small
    # pouches in the scan. The real holsters are on their own moving joints.
    top = s(1090, 978, y) * s(735, 801, y)
    f = s(713, 815, y) * s(928, 873, y)
    q[:, 0] -= side * (8 * s(110, 150, -x) * f + 13 * s(115, 168, u) * top)
    q[:, 2] -= (20 * s(60, 125, z) * band(y, 950, 1016, 35)
                + 12 * s(102, 140, -x) * f * s(58, 93, z))
    # Relax scan ridges by averaging neighbours across UV islands. In
    # particular the boot tops, waistband and old shoulder seams.
    _, ids = np.unique(np.round(p, 3), axis=0, return_inverse=True)
    ids = ids.ravel()
    a = form.tri.ravel()
    b = np.roll(form.tri, 1, axis=1).ravel()
    links = np.unique(np.stack((ids[a], ids[b]), axis=1), axis=0)
    left, right = links.T
    total = np.maximum(1, np.bincount(left, minlength=len(p)))[:, None]
    relaxation = np.maximum.reduce([top * .55, band(y, 1196, 1345, 68) * (.28 if boots else .13),
                                    band(y, 105, 223, 25) * .6])
    for _ in range(4):
        loc = np.empty_like(q)
        loc[ids] = q
        avg = np.zeros_like(q)
        np.add.at(avg, left, loc[right])
        avg = (avg / total)[ids]
        q += (avg - q) * relaxation[:, None] * (.95, .2, .95)

    # Soft footwear tapers under the sock. The arched sole, contact points,
    # toe and heel follow the very same foot weights as before.
    if not boots:
        axis = side * curve(y, (0, 46), (190, 50), (260, 51))
        back = curve(y, (65, -17), (110, -30), (200, -36), (255, -39))
        sx = curve(y, (90, 35), (134, 27), (178, 26), (230, 29), (269, 33))
        sz = curve(y, (90, 51), (134, 37), (178, 32), (230, 34), (269, 39))
        dx, dz = q[:, 0] - axis, q[:, 2] - back
        r = np.hypot(dx / sx, dz / sz)
        t = s(66, 111, y) * s(260, 229, y)
        factor = (1. / np.maximum(.3, r) - 1.) * t * .86
        q[:, 0] += dx * factor
        q[:, 2] += dz * factor
        if style in SWIM:
            q[:, 0] -= (x - 46 * side) * s(122, 66, y) * .115
            q[:, 2] -= s(20, 130, z) * s(122, 66, y) * 8
    if boots:
        # Room for the knee, taper, seams and the bunching at the ankles.
        ankle = 228
        ease = {'winter': 11, 'rain': 8}[style]
        dist = y - ankle
        fold = (np.sin(dist * .236 + z * .042) * s(140, 6, dist) * 3.7
                + np.sin(y * .14 + 1.1 * side + x * .041 + z * .027) * s(118, 0, abs(y-560)) * 2.4
                + np.sin(y * .083 + z * .026 + side * .7) * 1.65)
        ease = (ease + fold + 10 * s(199, 0, dist)) * s(-8, 23, dist) * leg
        origin = side * curve(y, (181, 49), (536, 56), (761, 75), (923, 81))
        centre = curve(y, (126, -31), (409, -45), (520, -25), (570, -5), (834, 6))
        toward = unit(np.stack((q[:, 0] - origin, q[:, 2] - centre), axis=1))
        # Offset smoothly through the flared rim of the boot. Moving along
        # scan normals here would turn the rim back through the shin.
        toward *= np.minimum(1., np.hypot(q[:, 0]-origin, q[:, 2]-centre)[:, None]/32.)
        q[:, 0] += ease * toward[:, 0] * s(0, 23, u)
        q[:, 2] += ease * toward[:, 1]
    else:
        # Keep the sports hems off the skin and soften the edge at the hip.
        d = s(953, 883, y) * band(y, 833 if style == 'sport' else 813, 904, 15)
        d *= 0 if style in SWIM else 4.
        q[:, 0] += d * side * s(91, 143, u)
        q[:, 2] += d * np.sign(z) * s(20, 60, abs(z))

    if boots:
        # Ease at the waist and down the sides, including an actual padded
        # back on the parka. Raise the shoulder yoke with the arm.
        loose = {'winter': 24, 'rain': 17}[style]
        hem = {'winter': 887, 'rain': 952}[style]
        radius = unit(np.stack((x, (y - 1259) * s(1260, 1375, y), z-24), axis=1))
        fold = (np.sin(y * .075 + z * .042 + x * .067) * 2.3
                + np.sin(y * .116 + x * .022) * 1.4) * s(1306, 1099, y)
        ease = (loose + fold + 13 * s(1202, 1091, y) * s(994, 1061, y))
        ease *= 1 - .73 * band(y, 999, 1039, 29)
        ease += (1 - arm) * 10 * s(1258, 1180, y) * s(1072, 1159, y) * s(10, 113, z)
        ease *= s(hem - 18, hem + 7, y) * s(1415, 1369, y) * (1 - arm)
        q += radius * ease[:, None]
        length = 509
        upper = s(250, 160, u)
        cy = 1339 + 8 * upper
        cz = curve(u, (121, -6), (330, -3), (541, 15))
        d = np.stack((np.zeros_like(x), y-cy, z-cz), axis=1)
        r = np.linalg.norm(d, axis=1)
        loft = {'winter': 20, 'rain': 16}[style]
        folds = (2.6 * np.sin((u - length) * .143 + z * .047 + side * .51)
                 + 1.9 * np.sin(u * .086 - y * .088)
                 + 3.8 * np.sin(u * .198 + z * .016) * s(80, 0, length - u))
        gain = loft + folds + 4 * s(101, 0, abs(331 - u))
        gain += .45 * (curve(u, (155, 43), (307, 32), (452, 30), (531, 23)) - r)
        q += unit(d) * (arm * gain * s(length + 5, length - 15, u))[:, None]
    return q


# Same response bands as outfit.png, not transparency.
SKIN, TWILL, WAX, METAL = 255, 170, 85, 12
FAIR = 'ffdac7'  # her skin, like the face
INK = '222635'
MILK = 'f7efdc'
SAND = 'd8bc7a'
PEAT = '393731'
NAVY = '263a5c'
SIZE = 1536
BORDER = 64
HEIGHT = SIZE + BORDER
WIDTH = 48  # one swatch per trim, at most 32


def rgb(code):
    return np.array(tuple(bytes.fromhex(code)), dtype='f4')


def tint(a, b, t):
    """A colour between two others."""
    return ''.join(f'{int(round(c)):02x}' for c in rgb(a)+(rgb(b)-rgb(a))*t)


def unwrap(form, size=SIZE):
    # Store bind-space positions, limb weight and normals on the shipped UVs.
    pos = np.column_stack((form.pos * 1000, form.arm, form.base['nrm'] / 32767))
    texels = np.zeros((size, size, pos.shape[1]), 'f4')
    hit = np.zeros((size, size), bool)
    for tri in form.tri:
        uv = form.uv[tri] * size - .5
        x0, y0 = np.maximum(0, np.floor(uv.min(0)).astype(int))
        x1, y1 = np.minimum(size, np.ceil(uv.max(0)).astype(int) + 1)
        (ax, ay), (bx, by), (cx, cy) = uv
        cross = (bx - ax) * (cy - ay) - (cx - ax) * (by - ay)
        if abs(cross) < .00001:
            continue
        x = np.arange(x0, x1)[None, :]
        y = np.arange(y0, y1)[:, None]
        b = ((x - ax) * (cy - ay) - (cx - ax) * (y - ay)) / cross
        c = ((bx - ax) * (y - ay) - (x - ax) * (by - ay)) / cross
        a = 1 - b - c
        rows, cols = np.where((a >= -.005) & (b >= -.005) & (c >= -.005))
        bary = np.stack([k[rows, cols] for k in (a, b, c)], axis=1)
        texels[y0 + rows, x0 + cols] = bary @ pos[tri]
        hit[y0 + rows, x0 + cols] = True
    return texels[hit], hit


class Dye:
    """The atlas contains seams and panels. Silhouette details are sewn below."""
    def __init__(self, attrs):
        self.rgb = np.tile(rgb(FAIR), (len(attrs), 1))
        self.material = np.full(len(attrs), SKIN, 'u1')

    def paint(self, where, colour, material=TWILL):
        self.rgb[where] = rgb(colour)
        self.material[where] = material

    def seam(self, where, distance, w=1.6, light=.19):
        sel = where & (abs(distance) < w + 3)
        d = distance[sel]
        k = 1. - .41 * s(w + 1., w - .8, abs(d)) + light * s(1.9, .2, abs(d - w - 1.5))
        self.rgb[sel] *= k[:, None]

    def dye(self, style, attrs):
        x, y, z, arm, nx, ny, nz = attrs.T
        u = abs(x)
        arm = arm > .52
        body = ~arm
        front = z > 12
        torso = body & (y > 965)
        cold = style == 'winter'
        rain = style == 'rain'
        gym = style == 'track'
        town = style == 'casual'
        swim = style in SWIM
        runner = style == 'sport'
        closed = rain or cold
        yoke = 1338 - .0011 * x**2 + 11 * s(6, -41, z)
        neck = 1306 + .026 * x**2 + 41*s(60, 0, z)
        armhole = curve(y, (1259, 148), (1280, 132), (1307, 114),
                        (1330, 95), (1369, 79), (1398, 68))
        waist = 1032 + 9 * s(26, -83, z) - 7 * s(59, 6, u)
        self.rgb *= (1 - .08 * s(125, 58, u) * s(1320, 1252, y) * s(1137, 1240, y)
                     - .045 * s(46, -64, z) - .04 * s(65, 7, u) * s(641, 819, y))[:, None]
        # Small colour changes at knees and elbows, independent of the light.
        flush = (.56 * s(86, 0, abs(y - 570)) + .24 * arm * s(59, 3, abs(u - 322)))
        self.rgb -= flush[:, None] * (1., 18., 14.)
        paint, seam = self.paint, self.seam

        if closed:
            edge = 1109 + 9 * s(6, 100, u)
            # Sleeveless underlayer. The back and front openings differ.
            tank = torso & (y > edge) & (y < neck) & (u < armhole) & (y < 1398)
            paint(tank, 'f6f1e6')
            paint(tank & (y < edge + 15), 'd8cfc0')
            paint(tank & (y > neck - 7), 'd8cfc0')
            seam(tank, y-edge-8)
            seam(tank, y-neck+8)
            # What shows of the coat at its openings, under the sewn cloth.
            hem = 889 if cold else 949
            panel = body & (y > hem - 3) & (y < 1398)
            length = 512
            sleeve = arm & (u < length)
            fabric = WAX if rain else TWILL
            shell, dark = ('596446', '3a4434') if cold else ('c63c28', '2e333f')
            paint(panel | sleeve, shell, fabric)
            seam(panel, y - hem - 7)
            seam(panel & ~front, y-yoke+38)
            seam(panel, u - 98 + .001 * (y-1185)**2)
            if rain:
                paint(panel & (y < 1203 - .33*u), 'db5927', WAX)
                paint(panel & (y > yoke-14), dark, WAX)
                paint(sleeve & (y > 1353) & (u < 239 + (y-1357)), dark, WAX)
                paint(sleeve & (z < -15), '982b23', WAX)
                paint(panel & ~front & band(y-yoke, -22, -14).astype(bool), 'ffd29c', WAX)
                seam(panel, y - 1203 + .33*u)
                paint(panel & (abs(y-yoke+14) < 3.3), 'f18f4b', WAX)
                paint(sleeve & (abs(u-421) < 4.6), 'fac295', WAX)
            if cold:
                paint(panel & (y < 912), '454f3a')
                paint(sleeve & (abs(u-336) < 51) & (z < 0), '3f4333')
                seam(sleeve, u-424, 1.4)
                seam(sleeve, u-184, 1.4)
            paint(panel & front & (u < 8), dark, WAX)
            paint(panel & front & (u < 2.4), '99907a', METAL)
            paint(sleeve & (abs(u-336) < 46) & (z < -14), dark, WAX)
            seam(sleeve, u-284)
            seam(sleeve, u-382)
            paint(sleeve & (u > length - 29), dark)
            seam(sleeve, u - length + 29)
            seam(sleeve, u - length + 7)
            seam(sleeve & (y < 1332), z - 10)
            # Trousers, hems drawn in unbent space.
            bottom = y < hem
            base, dark = ('62694e', '34382d') if cold else ('363b48', '232936')
            paint(bottom, base, fabric)
            paint(bottom & (y > waist - 25), dark)
            seam(body, y - hem + 2, 3.)
            seam(bottom, y - waist + 25)
            seam(bottom & front & (y > 912), x+5)
            along = z - curve(y, (143, -26), (412, -46), (577, 2), (761, 2), (930, -3), (1052, 19))
            outer = u > 73 + s(762, 975, y) * 35
            seam(bottom & outer, along)
            # Angled folds where the fabric bunches around the knee and cuff.
            for centre, size in ((305, 24), (275, 19), (245, 29), (612, 14), (524, 12)):
                bias = np.sin(centre + np.sign(x))
                gap = y-centre + (u-56)*bias*.58 + z*.25
                show = bottom & (abs(gap)<size)
                self.rgb[show] *= (1. - .17*s(size, 0, abs(gap[show]))
                                  + .07*s(size*.56, 0, abs(gap[show]-size*.48)))[:, None]
            pad = ((abs(y - 563) / 74)**4 + ((u-61) / 40)**4 < 1) & (z > -5)
            paint(pad, '353941' if rain else '33342d', WAX)
            seam(bottom & (z < -31), y-568)
        # Physical keepers on the case have a mating strap on the trousers.
        if closed:
            leg_band = (x < 0) & (abs(y - (797 - z*.103)) < 14)
            paint(leg_band, '1e2531', WAX)
            seam(leg_band, y - (797 - z*.103) + 9)
        if rain:
            paint((x < 0) & (abs(y - (746 - z*.103)) < 10), '272834', WAX)
        # Ankles, contrast foxing, toe guard, heel and dipped instep.
        if closed:
            paint(y < 231, '493932' if cold else '282a31', WAX)
            paint((y < 231) & (y > 191), 'b6a98e' if cold else '383942', TWILL)
            paint((y < 26) | ((z > 78) & (y < 45)), '25232a', WAX)
            seam(y < 231, y-28)
        elif swim:
            # Neoprene boots: rubber toe, sides and heel, a moulded sole. The shaft is sewn.
            paint(y < 242, '343842', WAX)
            guard = np.maximum(40 + 26*s(40, 78, z) + 44*s(-62, -84, z) - y, 0)
            self.rgb += (rgb('2b4483')-self.rgb)*(s(0, 1.6, guard)*(y < 242))[:, None]
            seam(y < 242, guard-1.5, 1.)
            paint(y < 23, '9fc6e6', WAX)
            paint(y < 19, '20232b', WAX)
        else:
            paint(y < 174, MILK)
            canvas = 'f4ead5' if gym else ('5d6449' if runner else '767959')
            paint(y < 115, canvas)
            paint((y < 117) & (y > 98), '334566' if gym else '53563c')
            paint((y < 72) & (z > 79), MILK, WAX)
            paint(y < 26, MILK, WAX)
            paint((y > 14) & (y < 18), NAVY if gym else PEAT, WAX)
            paint((y < 94) & (y > 34) & (abs(z - .53*y + 65) < 10), NAVY if gym else 'a4ab80')
            seam(y < 120, y-27)
            seam(y < 120, z - 80)
            seam(y < 172, y - 160)
        paint(arm & (u > 498), '202c42' if swim else (FAIR if gym or town else '2c2b2d'),
              SKIN if gym or town else WAX)
        # Fold occlusion and a restrained diagonal weave. Don't put fibres on
        # skin or metal. Keep the albedo independent of the in-game sun.
        cloth = self.material == TWILL
        light = (.988 + .039 * ny - .05 * s(22, 0, u) * (y < 888)
                 - .051 * s(65, 0, abs(y-1009)) * (y > 909)
                 + cloth * (.016 * np.sin((x+y*.77-z*.63)*1.42)
                            + .009 * np.sin((x*.26-y+z*.83)*2.15)))
        colour = self.rgb * light[:, None]
        if style == 'reef':
            # Her thighs go on above in one even tone.
            colour += (rgb(FAIR)-colour)*(s(590, 688, y)*s(1000, 900, y)*body)[:, None]
        return np.column_stack((np.round(colour).clip(0, 255), self.material)).astype('u1')


def path_normals(grid, loop=False):
    along = np.gradient(grid, axis=0)
    across = np.roll(grid, -1, 1) - np.roll(grid, 1, 1) if loop else np.gradient(grid, axis=1)
    return unit(np.cross(across, along))


class Tailor:
    """Swept trim and small hard parts, using only existing skinning joints."""
    def __init__(self, form, style):
        self.form = form
        self.style = style
        if style == 'field':
            import kaia_vest
            self.pos, self.norm = kaia_vest.under(form)
        else:
            self.pos = alter(form, style)
            self.norm = smooth_normals(self.pos, form.tri)
        self.swatches = []
        self.pieces = []
        self.lo = self.pos[form.tri].min(1)
        self.hi = self.pos[form.tri].max(1)
        self.trunk = form.arm[form.tri].mean(1) < .58

    def weight(self, name):
        w = np.zeros(len(self.form.ids))
        w[self.form.ids[name]] = 1.
        return w

    def cast(self, origin, direction, trunk=True, side=0):
        """Fit a trim to the garment. Interpolate its weights on the triangle
        too, so lapels, straps and zip bend with the shirt in any pose."""
        origin = np.asarray(origin)
        direction = np.asarray(direction)
        # Axis-aligned rejection for the thousands of rays on a single jacket.
        keep = (self.lo[:, 1] <= origin[1]) & (self.hi[:, 1] >= origin[1])
        if trunk:
            keep &= self.trunk
        if side:
            # Only the leg on that side.
            keep &= np.where(side > 0, self.lo[:, 0], -self.hi[:, 0]) > -4
        if direction[0] == 0:
            keep &= (self.lo[:, 0] <= origin[0]) & (self.hi[:, 0] >= origin[0])
        tri = self.form.tri[keep]
        a, b, c = self.pos[tri].transpose(1, 0, 2)
        e, f = b-a, c-a
        normal = np.cross(e, f)
        det = normal @ direction
        valid = abs(det) > 1e-6
        denominator = np.where(valid, det, 1.)
        winding = np.cross(direction, origin - a)
        u = (winding*f).sum(1) / denominator
        v = -(winding*e).sum(1) / denominator
        t = (normal * (a-origin)).sum(1) / denominator
        valid &= t > 0
        outside = np.where(valid, np.max([-u, -v, u+v-1], axis=0), np.inf)
        if (outside <= .008).any():
            i = np.where(outside <= .008, t, -1).argmax()
        elif (outside < .15).any():
            # It slipped through between two triangles: the nearest of them.
            i = outside.argmin()
        else:
            raise ValueError(f'no seam at {origin} along {direction}')
        bary = np.array([1-u[i]-v[i], u[i], v[i]]).clip(0, 1)
        w = bary @ self.form.weights[tri[i]]
        return origin + direction*t[i], w / w.sum()

    def grid(self, p, w, colour, material, loop=True, outward=None, width=.6):
        shape = p.shape[:2]
        normal = path_normals(p, loop)
        if (colour, material) not in self.swatches:
            self.swatches.append((colour, material))
        k = self.swatches.index((colour, material))
        i, j = np.indices((shape[0]-1, shape[1] if loop else shape[1]-1))
        a = (i*shape[1]+j).ravel()
        b = (i*shape[1]+(j+1) % shape[1]).ravel()
        c, d = a+shape[1], b+shape[1]
        tri = np.column_stack((a, b, c, c, b, d)).reshape(-1, 3)
        if outward is not None and np.sum(normal * outward) < 0:
            normal = -normal
            tri = tri[:, ::-1]
        # A buckle or dial closes with a whole ring at one point. There is
        # no tangent there, so use the shared normal of the triangle fan.
        tip = np.linalg.norm(normal, axis=2) < 1e-6
        if tip.any():
            normal[tip] = smooth_normals(p.reshape(-1, 3), tri).reshape(p.shape)[tip]
        uv = np.empty((*shape, 2))
        uv[:, :, 0] = ((k+.5)*WIDTH)/SIZE
        uv[:, :, 1] = (SIZE + BORDER*np.linspace(.2, .8, shape[0]))[:, None]/HEIGHT
        if isinstance(w, str):
            w = self.weight(w)
        w = np.broadcast_to(w, (*shape, np.shape(w)[-1]))
        self.pieces.append((p.reshape(-1, 3), normal.reshape(-1, 3), uv.reshape(-1, 2),
                            w.reshape(-1, w.shape[-1]), np.full(p.shape[0]*p.shape[1], width), tri))

    def turned(self, centre, profile, joint, colour, material=TWILL,
               n=20, axis=1, ribs=0, offset=None):
        # profile = distance along axis, local radii on its cross section.
        u = np.arange(n) * (TAU/n)
        h, a, b = np.asarray(profile, dtype=float).T[:, :, None]
        radius = (1. + .018*np.cos(ribs*u)) if ribs else 1.
        x, z = a*np.sin(u)*radius, b*np.cos(u)*radius
        yard = np.stack([x, np.broadcast_to(h, x.shape), z], 2)
        outward = yard.copy()
        outward[:, :, 1] = 0
        if offset is not None:
            yard += offset(h, u)
        axes = {0: [1, 0, 2], 1: [0, 1, 2], 2: [0, 2, 1]}[axis]
        self.grid(yard[:, :, axes] + centre, joint, colour, material, outward=outward[:, :, axes])

    def cord(self, path, r, joint, colour, material=WAX, n=6, width=.4):
        path = np.array(path)
        u = unit(np.gradient(path, axis=0))
        side = np.eye(3)[np.argmin(np.max(abs(u), axis=0))]
        a = unit(np.cross(u, side))
        b = unit(np.cross(a, u))
        v = (TAU/n)*np.arange(n)
        offset = (np.cos(v)[:, None]*a[:, None] + np.sin(v)[:, None]*b[:, None])
        p = path[:, None] + offset*np.broadcast_to(r, len(path))[:, None, None]
        if not isinstance(joint, str) and joint.ndim == 2:
            joint = joint[:, None]
        self.grid(p, joint, colour, material, outward=offset, width=width)

    def case(self, at, size, joint, colour, material=WAX, angle=0., axis=1, bevel=3):
        """A turned-in rounded box, with a closed front for the buckles."""
        x, y, z = np.asarray(size)*.5
        b = min(x*.55, y*.55, z*.8, bevel)
        rings = []
        for depth, inset in ((-z, b), (-z+b, 0), (z-b, 0), (z, b), (z, min(x, y)*.95)):
            w, h = x-inset, y-inset
            r = min(w*.6, h*.6, bevel)
            rings.append([(w-r, h, depth), (w, h-r, depth), (w, r-h, depth), (w-r, -h, depth),
                          (-w+r, -h, depth), (-w, -h+r, depth), (-w, h-r, depth), (-w+r, h, depth)])
        rings.append([(0., 0., z) for _ in range(8)])
        p = np.array(rings)
        p[:, :, 0], p[:, :, 2] = (p[:, :, 0]*np.cos(angle)+p[:, :, 2]*np.sin(angle),
                                  p[:, :, 2]*np.cos(angle)-p[:, :, 0]*np.sin(angle))
        if axis == 2:
            p = p[:, :, [0, 2, 1]]
        self.grid(p+at, joint, colour, material, outward=p, width=.52)


def gauge(t, y, z):
    """A dive computer on the left wrist, on a cuff whose top is at height `y`."""
    bone, at = 'leftLowerArm', 524
    t.turned((at, y, z), [(-5, 15, 15), (1, 17, 17), (5, 17, 17), (7, 15, 15), (7.5, 13, 13)], bone, '23262e', WAX, n=18)
    t.turned((at, y+6, z), [(0, 13.5, 13.5), (.6, 13.5, 13.5), (.9, 0, 0)], bone, '4dbfd0', METAL, n=18)
    t.turned((at, y+4, z), [(-1, 18, 18), (1, 18.6, 18.6), (2.5, 17.5, 17.5)], bone, '8b929c', METAL, n=18)
    for a in np.arange(12)*(TAU/12):
        d = np.array([np.sin(a), 0, np.cos(a)])
        t.cord([(at, y+7.2, z)+d*9, (at, y+7.2, z)+d*12], .5, bone, 'e8f4f6', n=3, width=.1)
    t.cord([(at-5, y+7.4, z+4), (at, y+7.4, z), (at+1, y+7.4, z-8)], .8, bone, 'f4fbfc', n=4, width=.1)


def goggles(t):
    # Dark strap, rubber eyecups and blue glass, worn at the throat.
    t.turned((0, 0, -8), [(1360, 43, 48), (1362, 69, 79), (1390, 61, 66), (1398, 42, 43)],
             'upperChest', '383635', WAX, n=24)
    t.case((0, 1354, 84), (39, 13, 22), 'upperChest', INK, WAX)
    for side, _ in SIDE:
        p = np.array([side*31, 1353, 83])
        t.turned(p, [(-17, 21, 21), (0, 31, 26), (11, 29, 24),
                     (15, 23, 19)], 'upperChest', '343c42', WAX, n=20, axis=2)
        t.turned(p, [(13, 22, 19), (16, 22, 18), (19, 15, 13), (20, 0, 0)],
                 'upperChest', '648da3', METAL, n=16, axis=2)
        t.cord(p+np.array([[-15, 4, 17], [-8, 10, 20], [1, 11, 19]]), 2.2,
               'upperChest', 'bfecf0', METAL, n=4)


def knit_hat(t):
    def offset(h, a):
        # Above the eyebrows at the front, low behind the ears.
        return np.stack([np.broadcast_to(10*s(1670, 1750, h), (len(h), len(a))),
                         (46*s(1690, 1541, h))*np.cos(a),
                         np.broadcast_to(-19 - 32*s(1630, 1740, h), (len(h), len(a)))], axis=2)
    t.turned((0, 0, 0), [(1549, 120, 134), (1584, 133, 156), (1620, 135, 154),
                         (1662, 121, 133), (1700, 94, 105), (1729, 65, 70),
                         (1743, 37, 38), (1746, 12, 12), (1745, 0, 0)],
             'head', '545d41', n=72, ribs=24, offset=offset)
    t.turned((0, 0, 0), [(1549, 101, 111), (1549, 135, 152), (1554, 140, 158),
                         (1585, 142, 165), (1597, 140, 162), (1601, 130, 153)],
             'head', '444d35', n=96, ribs=32, offset=offset)
    # Ribbing runs over the turned edge and closes at the crown.
    for i in range(24):
        a = TAU*i/24
        h = np.array([1588, 1620, 1662, 1700, 1729, 1743])[:, None]
        r = np.array([133, 135, 121, 94, 65, 37])
        d = np.array([156, 154, 133, 105, 70, 38])
        path = np.stack((1.018*r*np.sin(a), h[:, 0], 1.018*d*np.cos(a)), 1)
        path += offset(h, np.array([a]))[:, 0, :]
        t.cord(path, 1.45, 'head', '444d35', TWILL, n=4, width=.06)
    # Tiny stitched brass sunrise on the folded cuff.
    t.case((75, 1598, 116), (49, 25, 9), 'head', '323723', angle=.60)
    t.case((77, 1598, 120), (39, 18, 6), 'head', 'bda16d', angle=.60)
    t.cord([(70, 1595, 128), (79, 1603, 123), (88, 1595, 117)], 1.8, 'head', '52432b', n=4)


def atlas(texels, hit, style, swatches, path):
    area = np.zeros((SIZE, SIZE, 4), 'u1')
    area[hit] = np.vstack([Dye(a).dye(style, a) for a in np.array_split(texels, 10)])
    finish(area, hit, swatches, path)


def finish(area, hit, swatches, path):
    """Bleed the edges, add the swatches and save. Any multiple of the layout works."""
    size = len(area)
    border, width = BORDER*size//SIZE, WIDTH*size//SIZE
    out = np.zeros((size+border, size, 4), 'u1')
    out[:size] = area
    area = out[:size]
    # Bleed only uncovered texels, so UV cuts and mipmaps keep their colour.
    valid = hit.copy()
    for _ in range(5):
        for axis, step in ((0, 1), (0, -1), (1, -1), (1, 1)):
            mask = ~valid & np.roll(valid, step, axis)
            area[mask] = np.roll(area, step, axis)[mask]
            valid |= mask
    area[~valid] = (68, 66, 56, TWILL)
    assert len(swatches) <= SIZE // WIDTH
    for i, (colour, material) in enumerate(swatches):
        # Rolls and piping can run through the shaded edge of their swatch.
        k = np.linspace(-1., 1., border)[:, None, None]
        tile = out[size:, width*i:width*(i+1)]
        tile[:, :, :3] = (rgb(colour) * (1.02 - .32*k**4)).clip(0, 255)
        tile[:, :, 3] = material
    # Preserve all response bands rather than quantising alpha with colour.
    pixels = np.zeros(out.shape[:2], 'u1')
    palette, alpha = [], []
    for mat, count in ((SKIN, 32), (TWILL, 112), (WAX, 96), (METAL, 16)):
        region = out[:, :, 3] == mat
        flat = out[region, :3]
        if not len(flat):
            continue
        image = Image.fromarray(flat[None]).quantize(colors=count, dither=Image.Dither.NONE)
        pixels[region] = np.asarray(image).reshape(-1) + len(alpha)
        palette.extend(image.getpalette()[:count*3])
        palette.extend([0] * ((len(alpha) + count) * 3 - len(palette)))
        alpha.extend([mat] * count)
    image = Image.fromarray(pixels)
    image.putpalette(palette)
    image.save(path, transparency=bytes(alpha), compress_level=9)


def hands(form, out):
    """Match the neckline in tools/build_kaia.paint_skin for both hand maps."""
    import kaia_choker
    vertices, inverse = np.unique(form.parts['skin'], return_inverse=True)
    from types import SimpleNamespace
    v = form.vertices[vertices]
    hand = SimpleNamespace(tri=inverse.reshape(-1, 3), pos=v['pos'], arm=np.zeros(len(v)),
                           base=v, uv=v['uv'])
    data, seen = unwrap(hand, 1024)
    x, y, z = data[:, :3].T
    colour = kaia_choker.colour(x, y, z)
    for name in ('bare', 'glove'):
        rgba = np.zeros((1024, 1024, 4), 'u1')
        rgba[seen, :3] = colour
        rgba[seen, 3] = kaia_choker.response(x, y, z).round()
        if name == 'glove':
            hands = np.zeros_like(seen)
            hands[seen] = abs(x) > 480
            rgba[hands, :3] = rgb('353536') * (.83 + .29*s(1317, 1361, y[abs(x)>480]))[:, None]
            rgba[hands, 3] = WAX
        bleed(rgba, seen)
        Image.fromarray(rgba).save(out / (name + '.png'), compress_level=9)


def diver_gloves(form, out):
    """Her own fingerless gloves in neoprene."""
    vertices, inverse = np.unique(form.parts['skin'], return_inverse=True)
    from types import SimpleNamespace
    v = form.vertices[vertices]
    hand = SimpleNamespace(tri=inverse.reshape(-1, 3), pos=v['pos'], arm=np.zeros(len(v)), base=v, uv=v['uv'])
    data, seen = unwrap(hand, 1024)
    rgba = np.asarray(Image.open(ROOT / 'skin.png').convert('RGBA')).copy()
    texel = rgba[seen]
    on = texel[:, 3] < 128
    x, y, z, _, _, ny, _ = data[on].T
    u = abs(x)
    shade = texel[on, :3].mean(1)
    colour = np.tile(rgb('343842').astype('f8'), (on.sum(), 1))
    # A panel on the back of the hand and the ends of the fingers.
    panel = s(1.12, 1., ((u-573)/17)**4 + ((z-16)/19)**4) * (ny > .2)
    tips = s(611, 613, u)
    line = np.maximum(s(.25, .1, abs(((u-573)/17)**4 + ((z-16)/19)**4-1.15)) * (ny > .2), s(1.6, .9, abs(u-611)))
    colour += (rgb('2f5cab')-colour)*np.maximum(panel, tips)[:, None]
    colour *= (1-.45*line)[:, None]*(1+.8*(shade/shade.mean()-1))[:, None]
    texel[on, :3] = colour.round().clip(0, 255)
    rgba[seen] = texel
    bleed(rgba, seen)
    Image.fromarray(rgba).save(out / 'diver.png', compress_level=9)


def bleed(rgba, seen):
    valid = seen.copy()
    for _ in range(5):
        for axis, step in ((0, 1), (0, -1), (1, -1), (1, 1)):
            mask = ~valid & np.roll(valid, step, axis)
            rgba[mask] = np.roll(rgba, step, axis)[mask]
            valid |= mask
    rgba[~valid] = (84, 63, 57, WAX)


def hidden(t, hat):
    """Runs in the original index stream. Only suppress parts which the
    selected garment replaces. For the hat, find entire locks by connectivity,
    including their root vertices weighted to the head."""
    f = t.form
    base = 0
    runs = []
    v = f.vertices
    for key, tri in f.parts.items():
        mask = np.zeros(len(tri), bool)
        if hat:
            if key == 'hair':
                marked = np.zeros(len(v), bool)
                joints = [i for name, i in f.ids.items() if name.startswith('pony')]
                marked |= np.isin(v['joints'][:, 0], joints)
                while True:
                    old = marked.sum()
                    marked[tri[marked[tri].any(1)]] = True
                    if old == marked.sum():
                        break
                mask = marked[tri].any(1)
            if key == 'elastic':
                mask[:] = True
        elif key == 'gear':
            joint = v['joints'][tri[:, 0], 0]
            mask = joint == f.ids['rightUpperArm']
            if t.style in ('casual', 'track', 'winter', 'rain', *SWIM):
                mask |= np.isin(joint, [f.ids['leftLowerArm'], f.ids['rightLowerArm']])
        elif key == 'outfit' and getattr(t, 'covered', None) is not None:
            mask = t.covered
        edges = np.flatnonzero(np.diff(mask.astype(int), prepend=0, append=0))
        runs.extend((int(base+3*a), int(3*(b-a))) for a, b in edges.reshape(-1, 2))
        base += tri.size
    return runs


def encode(t, path, hat=False, garment=None):
    # KAIF contains changes only. No duplicate face, base indices, weights,
    # skeleton, holsters, animation data, colliders or expression keys.
    f = t.form
    normals = np.round(t.norm * 32767).astype('<i2')
    delta = np.round((t.pos - f.pos*1000)*100).astype('<i2')
    changed = np.flatnonzero(np.any(delta != 0, axis=1))
    if hat:
        # Tuck only the roots of the remaining locks under the knit cuff.
        # Keep the moving fringe and all the original hair joint weights.
        ids = np.unique(f.parts['hair'])
        v = f.vertices[ids]
        x, y, z = (v['pos']*1000).T
        edge = 1549 + 46*np.clip((z+19)/156, -1, 1)
        tuck = s(-20, 22, y-edge) * s(35, 84, abs(x)) * s(-157, -68, z)
        delta = np.column_stack((-.19*x*tuck, -3*tuck, -.17*(z+19)*tuck))
        changed = np.flatnonzero(tuck>.001)
        edits = np.column_stack((ids[changed], np.round(delta[changed]*100), v['nrm'][changed])).astype('<i2')
    else:
        edits = np.column_stack((f.ids_used[changed], delta[changed], normals[changed])).astype('<i2')
    hide = hidden(t, hat)
    rows, indices, base = [], [], 0
    split = None
    for i, (pos, n, uv, w, width, tri) in enumerate(t.pieces + (garment.cloth if garment else [])):
        if i == len(t.pieces):
            split = sum(e.size for e in indices)
        # Closed tips and cut diamonds should not contribute zero area faces.
        a, b, c = pos[tri].transpose(1, 0, 2)
        keep = np.linalg.norm(np.cross(b-a, c-a), axis=1) > .02
        indices.append(tri[keep]+base)
        base += len(pos)
        j = np.argsort(-w, axis=1, kind='stable')[:, :4]
        weights = np.take_along_axis(w, j, axis=1)
        assert np.all(weights.sum(1) > .8)
        weights /= weights.sum(1, keepdims=True)
        verts = np.empty(len(pos), dtype=[('p', '<i2', 3), ('n', '<i2', 3),
                                         ('uv', '<u2', 2), ('j', 'u1', 4),
                                         ('w', 'u1', 4), ('edge', 'u1')])
        verts['p'] = np.round(pos * 10)
        verts['n'] = np.round(n * 32767)
        verts['uv'] = np.round(uv * 65535)
        verts['j'] = j
        verts['w'] = np.round(weights*255)
        verts['edge'] = np.round(width*255)
        rows.append(verts)
    indices = np.concatenate(indices).astype('<u2')
    assert base < 65536 and indices.max() < base
    joints = len(f.joints)
    more = []
    if garment:
        # Version 2: the garment ends the index stream and may have joints and springs of its own.
        own = garment.strands
        joints += len(own.joints)
        more = [pack('<3I', indices.size-split, len(own.joints), len(own.chains)),
                *(pack('<B3f', parent, *at) for parent, at in own.joints),
                *(pack(f'<2B{len(ids)}B10f', len(ids), sewn, *ids, *tip, *spring) for ids, sewn, tip, spring in own.chains)]
    data = [pack('<4s7I', b'KAIF', 2 if garment else 1, len(f.vertices), len(edits), base,
                 indices.size, len(hide), joints), *more, edits.tobytes(),
            np.array(hide, dtype='<u4').tobytes(), np.concatenate(rows).tobytes(), indices.tobytes()]
    path.write_bytes(b''.join(data))
    print(f'{path.name}: {len(edits)} adjustments, {base} trim vertices, {indices.size//3} triangles')


def make(style, form, texels, hit, out):
    t = Tailor(form, style)
    from importlib import import_module
    pattern = import_module(SEWN[style])
    look = pattern.sew(t)
    encode(t, out / (style + '.fit'), garment=look)
    look.canvas.save(out / (style + '_cloth.png'), out / (style + '_relief_map.png'))
    if style == 'field':
        pattern.atlas(form, t.swatches, out / 'field.png')
        return
    if style == 'reef':
        from build_kaia import paint_gear, save
        save(out / 'reef_gear.png', *paint_gear(marine=True), size=(256, 512))
    if style == 'winter':
        # This only adds the hat and hides whole ponytail locks. Both files
        # reference the same parka atlas and share its materials.
        t.pieces = []
        knit_hat(t)
        encode(t, out / 'hat.fit', True)
    atlas(texels, hit, style, t.swatches, out / (style + '.png'))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('styles', nargs='*', help=', '.join(STYLES))
    parser.add_argument('--source', type=Path, default=ROOT / 'kaia.bin', help='fit on another body')
    parser.add_argument('--out', type=Path, default=ROOT / 'wear')
    args = parser.parse_args()
    out = args.out
    out.mkdir(parents=True, exist_ok=True)
    form = DressForm(args.source)
    if not args.styles or any(k in args.styles for k in ('winter', 'track', 'casual')):
        hands(form, out)
    if not args.styles or any(k in args.styles for k in SWIM):
        diver_gloves(form, out)
    texels, hit = (None, None) if args.styles == ['field'] else unwrap(form)
    for style in args.styles or STYLES:
        if style not in STYLES:
            parser.error('unknown pattern ' + style)
        make(style, form, texels, hit, out)


if __name__ == '__main__':
    main()
