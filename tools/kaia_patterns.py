"""Patterns for Kaia's clothes: the body they are cut on, trousers, tops and the springs of a loose hem.

A look describes its cuts with `Legs` and `Top`, drapes them with kaia_sew.py and
finishes them with kaia_finish.py. kaia_parka.py is the most complete example.
"""
from types import SimpleNamespace

import numpy as np
from scipy.ndimage import gaussian_filter, maximum_filter, minimum_filter
from scipy.spatial import cKDTree

import kaia_sew as w
from kaia_body import behind
from kaia_clothes import SIDE, TAU, curve, s, smooth_normals, unit

PIT, FOLD, CROTCH = 1246., 1322., 880.
FRONT, UNDER, BACK, HIGH = 15, 5, 15, 12
ROUND = 28            # columns of a leg
OUTER = 19            # of them reach the waist


def rays(p, tri, origin, direction, first=False, far=320.):
    """Farthest (or first) hit of each ray."""
    a, b, c = p[tri].transpose(1, 0, 2)
    e, f = b-a, c-a
    out = np.full(len(origin), np.nan)
    for i, (o, d) in enumerate(zip(origin, direction)):
        h = np.cross(d, f)
        det = (e*h).sum(1)
        det = np.where(abs(det) < 1e-6, np.inf, det)
        v = o-a
        u = (v*h).sum(1)/det
        q = np.cross(v, e)
        t, x = (f*q).sum(1)/det, (q @ d)/det
        for slack in (.01, .15):
            hit = (u > -slack) & (x > -slack) & (u+x < 1+slack) & (t > 0) & (t < far)
            if hit.any():
                out[i] = t[hit].min() if first else t[hit].max()
                break
    bad = np.isnan(out)
    if bad.any():
        out[bad] = np.interp(np.flatnonzero(bad), np.flatnonzero(~bad), out[~bad])
    return out


def outline(y):
    """How far her bare thighs reach to the side."""
    return curve(y, (692, 119), (704, 123), (728, 129.5), (752, 135.5), (764, 137.8), (788, 139.5), (830, 140), (870, 139.5), (900, 137.5),
                 (925, 134.5), (950, 130.5), (980, 124), (1004, 115))


def leg_axis(y):
    """Centre of the left leg at each height."""
    return (curve(y, (140, 46), (320, 51), (571, 57), (760, 75), (900, 84), (1000, 84)),
            curve(y, (140, -30), (409, -42), (520, -22), (570, -5), (834, 2), (1000, 2)))


class Mannequin:
    """Her body without pouches, straps and the moulded halter."""
    def __init__(self, form, feet=None, bare=False):
        """`feet`: the whole body with other shoes, in place of the boots. `bare`: round thighs, without the hem of her shorts."""
        import kaia_vest
        self.form, self.tri, self.bare = form, form.tri, bare
        p = kaia_vest.relax(form)
        if bare:
            p, even = self.thighs(p, form)
        x, y, z = p.T.copy()
        ids = np.unique(np.round(form.pos*1000, 3), axis=0, return_inverse=True)[1].ravel()
        # Trim whatever stands out from the legs and hips.
        side = np.sign(x)
        ys, angles = np.arange(236, 1060, 12.), np.arange(36)*TAU/36
        for sign in (-1, 1):
            ax, az = leg_axis(ys)
            grid = np.empty((len(ys), 36))
            for i, h in enumerate(ys):
                hip = h > 880
                o = np.array([0 if hip else sign*ax[i], h, az[i]])
                d = np.column_stack([np.sin(angles), np.zeros(36)+1e-5, np.cos(angles)])
                grid[i] = rays(p, self.tri, np.tile(o, (36, 1)), d, first=not hip, far=230.)
            low = grid.copy()
            for part in (ys <= 880, ys > 880):
                g = np.hstack([grid[part]]*3)
                g = maximum_filter(minimum_filter(g, (9, 9), mode='nearest'), (9, 9), mode='nearest')
                g = np.minimum(np.hstack([grid[part]]*3), gaussian_filter(g, (1.2, 1.)) + 1)
                low[part] = gaussian_filter(g, (.8, .6))[:, 36:72]
            if bare:
                # Measured already, and nothing stands out any more.
                i = np.searchsorted(ys, 692)
                low[i:i+17] = even[:17, (sign*np.arange(36)) % 36]
            self.legs = getattr(self, 'legs', {})
            self.legs[sign] = (ys, low)
            for hip in (False, True):
                sel = (side == sign) & (form.arm < .3) & ((y > 880) & (y < 1050) if hip else (y > 245) & (y <= 880))
                cx, cz = leg_axis(y[sel])
                cx = 0*cx if hip else sign*cx
                dx, dz = p[sel, 0]-cx, p[sel, 2]-cz
                r = np.hypot(dx, dz)
                a = (np.arctan2(dx, dz) % TAU)/(TAU/36)
                i = ((y[sel]-ys[0])/12).clip(0, len(ys)-1.001)
                i0, a0 = i.astype(int), a.astype(int)
                fi, fa = i-i0, a-a0
                lim = sum(low[i0+m, (a0+n) % 36]*(fi if m else 1-fi)*(fa if n else 1-fa) for m in (0, 1) for n in (0, 1))
                f = np.minimum(1, lim/np.maximum(r, 1))
                if bare:
                    f = 1+(f-1)*s(704, 692, y[sel])
                p[sel, 0], p[sel, 2] = cx+dx*f, cz+dz*f
        # Hips and waist without belt, band or cases.
        x, y = p[:, 0], p[:, 1]
        wide = curve(y, (690, 112), (780, 125), (860, 132), (925, 133), (985, 125), (1040, 110), (1085, 99), (1130, 99))
        if bare:
            wide = np.where((y > 692) & (y < 1126), 300, wide)
        trunk = form.arm < .3
        over = np.maximum(0, abs(x)-wide) * s(1130, 1100, y) * s(690, 720, y) * trunk
        p[:, 0] -= np.sign(x)*over*.97
        if feet is not None:
            p = p + (feet-p)*s(262, 240, form.pos[:, 1]*1000)[:, None]
            # The boots had a folded rim with an inside. Plain ankles instead.
            x, y = p[:, 0], p[:, 1]
            shin = s(305, 268, y)*s(126, 138, y)*(form.arm < .3)
            cx, cz = leg_axis(y)
            d = np.column_stack([x-np.sign(x)*cx, 0*y, p[:, 2]-cz])
            size = np.hypot(d[:, 0]/curve(y, (126, 29), (200, 29), (262, 38), (305, 46)), d[:, 2]/curve(y, (126, 34), (200, 34), (262, 43), (305, 50)))
            p = p + d*((1/np.maximum(size, .1)-1)*shin)[:, None]
        total = np.bincount(ids)[:, None]
        self.p = (np.column_stack([np.bincount(ids, p[:, c]) for c in range(3)])/total)[ids]
        self.n = smooth_normals(self.p, self.tri)
        self.pose = w.relaxed(form)
        self.q = w.skin(self.p, form.weights, self.pose)
        # What is left of buckles and pouches under the cloth has faces that look inwards.
        self.m = smooth_normals(self.q, self.tri)
        waist = np.flatnonzero((self.p[:, 1] > 950) & (self.p[:, 1] < 1180) & trunk)
        _, near = cKDTree(self.q[waist]).query(self.q[waist], k=40)
        for _ in range(3):
            self.m[waist] = unit(self.m[waist][near].sum(1))
        if feet is not None:
            self.m = np.where((shin > .5)[:, None], unit(d), self.m)

    @staticmethod
    def thighs(p, form):
        """Both legs up to the hips as one even shape, the same on either side."""
        ys, angles = np.arange(692, 905, 12.), np.arange(36)*TAU/36
        cx, cz = leg_axis(ys)
        both = []
        for sign in (-1, 1):
            d = np.column_stack([sign*np.sin(angles), np.zeros(36)+1e-5, np.cos(angles)])
            both.append([rays(p, form.tri, np.tile((sign*x, y, z), (36, 1)), d, first=True, far=200.) for x, y, z in zip(cx, ys, cz)])
        r = np.minimum(*np.array(both))
        r = gaussian_filter(r, (.8, 1.), mode=('nearest', 'wrap'))
        # Under the hem of the shorts the line goes on as it was.
        skin = np.searchsorted(ys, 772)
        end = np.minimum(r[np.searchsorted(ys, 868)], r[skin]*1.04)
        t = s(772, 890, ys)[:, None]
        r = np.where(ys[:, None] > 772, r[skin]+(end-r[skin])*t, r)
        side = np.sin(angles)
        r = np.where(side > .1, np.minimum(r, (outline(ys)-cx)[:, None]/np.maximum(side, .1)), r)
        r = gaussian_filter(r, (1., 1.2), mode=('nearest', 'wrap'))
        even = r
        q = p.copy()
        x, y, z = p.T
        sign = np.where(x < 0, -1, 1)
        sel = (form.arm < .3) & (y > 692) & (y < 886)
        ax, az = leg_axis(y[sel])
        dx, dz = abs(x[sel])-ax, z[sel]-az
        size = np.hypot(dx, dz)
        a = (np.arctan2(dx, dz) % TAU)/(TAU/36)
        lim = w.read(np.column_stack([r, r[:, :1]]), (y[sel]-ys[0])/12, a)
        f = 1+(np.minimum(1, lim/np.maximum(size, 1))-1)*s(692, 716, y[sel])
        q[sel, 0], q[sel, 2] = sign[sel]*(ax+dx*f), az+dz*f
        # The hips from one axis, without pockets and buckle.
        ys = np.arange(884, 1133, 8.)
        d = np.column_stack([np.sin(angles), np.zeros(36)+1e-5, np.cos(angles)])
        r = np.array([rays(p, form.tri, np.tile((0., h, 2.), (36, 1)), d, far=230.) for h in ys])
        r = np.minimum(r, r[:, (-np.arange(36)) % 36])
        g = np.hstack([r]*3)
        level = lambda n: maximum_filter(minimum_filter(g, (n, n), mode='nearest'), (n, n), mode='nearest')
        front = s(86, 64, abs((np.arange(108) % 36*10+180) % 360-180))*s(924, 948, ys)[:, None]
        g = level(5)*(1-front) + np.minimum(level(9), g)*front
        g += (level(7)-g)*s(1000, 1020, ys)[:, None]
        r = gaussian_filter(g, (1.4, 1.2), mode='nearest')[:, 36:72]
        x, z = np.sin(angles)*r, np.cos(angles)*r
        x *= 1+((outline(ys)/x.max(1)-1)*s(1004, 990, ys))[:, None]
        r, a = np.hypot(x, z), np.arctan2(x, z) % TAU
        r = np.array([np.interp(angles, b, c, period=TAU) for b, c in zip(a, r)])
        x, y, z = p.T
        sel = (form.arm < .3) & (y >= 886) & (y < 1126)
        dx, dz = x[sel], z[sel]-2
        size = np.hypot(dx, dz)
        lim = w.read(np.column_stack([r, r[:, :1]]), (y[sel]-ys[0])/8, (np.arctan2(dx, dz) % TAU)/(TAU/36))
        f = lim/np.maximum(size, 1)
        f = 1+(np.where(f < 1, f, 1+(f-1)*s(24, 14, lim-size))-1)*s(1126, 1105, y[sel])
        q[sel, 0], q[sel, 2] = dx*f, 2+dz*f
        return q, even

    def even(self):
        """Her legs and hips as a fine sheet, its weights and the size of the light mesh. Only for `bare`."""
        sheet = trousers(self, Bare())
        low = len(sheet.p)
        sheet = sheet.finer()
        sheet.p = w.average(sheet, sheet.p, 6, .5)
        # No step where legs and hips meet. The fold behind them stays.
        y, z = sheet.p[:, 1:].T
        at = s(44, 14, abs(y-884))*s(-52, -20, z)
        sheet.p += (w.average(sheet, sheet.p, 30, .6)-sheet.p)*at[:, None]*(1, .3, 1)
        return sheet, weights_of(self, sheet, sheet.p, 'trousers'), low

    def body(self, room):
        if not self.bare:
            return w.Body(self.q, self.m, room)
        sheet, load, _ = self.even()
        q, y = w.skin(sheet.p, load, self.pose), sheet.p[:, 1]
        own = (self.form.arm > .3) | (self.p[:, 1] < 700) | (self.p[:, 1] > 1100)
        keep = (y > 696) & (y < 1104)
        return w.Body(np.vstack([self.q[own], q[keep]]), np.vstack([self.m[own], smooth_normals(q, sheet.tri())[keep]]), room)


class Legs:
    """How trousers or shorts are cut. Every function takes heights."""
    hem, rows = 214., 48
    waist, band = 992., 8              # top edge, rows from the crotch to it
    room = 9.                          # around the hips, or a function of the height
    wide = ((690, 130), (780, 136), (880, 142))
    slim = ((214, 45), (262, 53), (300, 55), (420, 60), (571, 65), (700, 72), (880, 78))

    dent = None                        # dents deeper than this are filled
    most = None                        # upper limit, where the scan still wears boots
    around, outer = ROUND, OUTER       # columns of a leg, and how many of them reach the waist
    hips = True                        # False: something else goes on from the crotch

    def bag(self, y):
        return 11 + 4*s(470, 300, y) - 8*s(262, 218, y) + 4*s(90, 0, abs(y-571)) - 5*s(700, 860, y)

    pinned = 225., 985.                # held below and above these heights
    ankle = 43., 48.                   # size of the elastic at the lower end, if there is one
    gravity = 4.

    def slack(self, y, up):
        """Extra length of each thread at a height, `up` is 1 for those that run down the leg."""
        # Long in the shin: it bunches over the boot. Some play behind the knee.
        return 1 + up*(.13*s(460, 300, y) + .09*s(120, 20, abs(y-571)) + .05*s(760, 860, y) + .02)


class Bare(Legs):
    """No trousers at all: the line of her own legs."""
    hem, rows = 692., 17
    waist, band, room, ankle = 1108., 20, 0., None
    wide = ((690, 160), (880, 160))
    slim = ((690, 20), (880, 20))

    def bag(self, y):
        return 0.


def trousers(m, cut):
    """Two legs joined along the crotch. Front and back meet at the middle of the waist."""
    sheet = w.Sheet()
    ROUND, OUTER = cut.around, cut.outer
    rows = np.linspace(cut.hem, CROTCH, cut.rows)
    top = np.linspace(893, cut.waist, cut.band)
    ids = {}
    for sign, name in SIDE:
        ys, low = m.legs[sign]
        # Column 0 is the middle of the front. The outside comes first, then the back, then inside.
        outer = np.linspace(-.62, np.pi+.62, OUTER)
        inner = np.linspace(np.pi+.62, TAU-.62, ROUND-OUTER+2)[1:-1]
        turn = np.concatenate([outer, inner])
        grid = np.empty((len(rows), ROUND, 3))
        for i, y in enumerate(rows):
            cx, cz = leg_axis(y)
            r = np.array([np.interp((a*sign % TAU)/(TAU/36), np.arange(37), np.append(row, row[0]))
                          for a in turn for row in [low[np.argmin(abs(ys-y))]]])
            r = gaussian_filter(r, 1., mode='wrap') + cut.bag(y)
            r = np.maximum(r, curve(y, *cut.slim))
            if cut.most:
                r = np.minimum(r, curve(y, *cut.most))
            x = np.sin(turn)*r
            x = np.maximum(x, -(cx-3.))      # the legs stay on their own side
            x = np.minimum(x, curve(y, *cut.wide)-cx)
            grid[i] = np.column_stack([sign*(cx+x), np.full(ROUND, y), cz + np.cos(turn)*r])
        ids[name] = sheet.add(name+'Leg', grid, loop=True, flip=sign < 0)
    for sign, name in SIDE if cut.hips else ():
        panel = np.empty((len(top)+1, OUTER, 3))
        weld = np.full(panel.shape[:2], -1)
        weld[0] = ids[name][-1, :OUTER]
        around = np.linspace(0, np.pi, OUTER)
        for i, y in enumerate(top):
            d = np.column_stack([sign*np.sin(around), np.full(OUTER, 1e-5), np.cos(around)])
            r = rays(m.p, m.tri, np.tile((0, y, 2.), (OUTER, 1)), d) + (cut.room(y) if callable(cut.room) else cut.room)
            panel[i+1] = (0, y, 2.) + d*r[:, None]
            panel[i+1, [0, -1], 0] = 0
        if sign == 1:
            weld[1:, 0], weld[1:, -1] = first[1:, 0], first[1:, -1]
            weld[0] = ids[name][-1, :OUTER]
        first = sheet.add(name+'Hip', panel, weld, flip=sign < 0)
    # The gusset: both legs share the line between front and back.
    a, b = (ids[n][-1] for _, n in SIDE)
    swap = np.arange(len(sheet.p))
    for c in [0, OUTER-1, *range(OUTER, ROUND)]:
        swap[b[c]] = a[c]
        sheet.p[a[c]] = (sheet.p[a[c]] + sheet.p[b[c]])/2*(0, 1, 1)
    keep, new = np.unique(swap, return_inverse=True)
    sheet.p = sheet.p[keep]
    sheet.charts = {n: new[g] for n, g in sheet.charts.items()}
    return sheet


class Top:
    """How a coat, jacket or shirt is cut. Every method takes heights."""
    hem, rows = 884., 28
    hull = .7                          # how taut it hangs between the widest points
    above = 15., 4.                    # room over the chest, and how much of it goes towards the collar
    sleeves = True
    end, arm_rows = 513., 31
    reach = property(lambda self: self.end)   # a short sleeve is set in like the long one that ends there
    open = False                       # an open front follows `opening` all the way down
    bridge = 7.

    def ease(self, y):
        return curve(y, (884, 27), (960, 19), (1020, 9), (1075, 17), (1150, 18), (1250, 16))

    def opening(self, y):
        """Inner edge at the front: the neckline or the lapel."""
        return curve(y, (0, 0), (1318, 0), (1345, 22), (1372, 44), (1400, 52))

    def nape(self):
        return self.opening(1400)

    def shoulder(self, y):
        """Where the sleeve is set in."""
        return curve(y, (1246, 131), (1290, 120), (1322, 114), (1360, 116), (1400, 120))

    def girth(self, x):
        return curve(x, (132, 74), (200, 63), (330, 54), (440, 49), (480, 45), (513, 39))

    belt = 1042.                       # height of a belt that gathers it, or None
    wrist = 33., 37.                   # size of the end of the sleeve
    wrist_at = 1339., 13.
    cuff = 42.                         # a turned cuff as wide as a hand, or None
    gravity, pressure, room = 5., 3., 7.
    rim = 1316., 75.                   # the neckline stays in place above and inside of this

    def slack(self, y, up):
        """Extra length of the threads of the body."""
        return 1 + up*(.11*s(1150, 1050, y)*s(1020, 1035, y)+.02) - (1-up)*.10*s(22, 8, abs(y-self.belt))

    def sleeve_slack(self, x, along):
        return 1 + along*(.08 + .09*s(80, 0, abs(x-327)))


def top(m, cut, sheet=None):
    """Half a garment, mirrored: a tube up to the arms, two panels over the shoulder and sleeves.

    `sheet`: legs without hips, which this goes on from in one piece."""
    legs = {n: sheet.charts[n+'Leg'][-1, :FRONT+UNDER+BACK] for _, n in SIDE} if sheet else None
    sheet = sheet or w.Sheet()
    opening, sleeve, LOW = cut.opening, cut.shoulder, cut.rows
    columns = FRONT+UNDER+BACK
    probe = lambda o, d: np.asarray(o, 'f8') + np.asarray(d, 'f8')*rays(m.p, m.tri[m.form.arm[m.tri].mean(1) < .6], np.array([o], 'f8'), np.array([d], 'f8'))[0]
    lower = np.empty((LOW, columns, 3))
    for i, y in enumerate(np.linspace(cut.hem, PIT, LOW)):
        # Wide enough to fall straight from the chest and over the hips.
        a = np.linspace(0, np.pi, 64)
        d = np.column_stack([np.sin(a), np.full(64, 1e-5), np.cos(a)])
        r = rays(m.p, m.tri[m.form.arm[m.tri].mean(1) < .6], np.tile((0, max(y, 905), 12.), (64, 1)), d)
        q = d*r[:, None]
        # Taut between the widest points.
        full = np.vstack([q, q[::-1]*(-1, 1, 1)])
        angle = np.arctan2(full[:, 0], full[:, 2])
        directions = np.linspace(-np.pi, np.pi, 72, endpoint=False)
        support = (full[:, [0, 2]] @ np.array([np.sin(directions), np.cos(directions)])).max(0)
        reach = lambda g: (support / np.maximum(.05, np.cos(g-directions)) + 1e4*(np.cos(g-directions) < .3)).min()
        hull = np.array([reach(g) for g in a])
        r = r + (cut.hull(y) if callable(cut.hull) else cut.hull)*(hull-r)
        line = (0, y, 12.) + d*(r+cut.ease(y))[:, None]
        line[:, 1] = y
        step = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(line, axis=0), axis=1))])
        first = np.interp(opening(y), line[:20, 0], step[:20]) if cut.open else 0
        at = np.linspace(first, step[-1], columns)
        lower[i] = np.column_stack([np.interp(at, step, line[:, c]) for c in range(3)])
        lower[i, -1, 0] = 0
        if not cut.open:
            lower[i, 0, 0] = 0
    half = {}
    for sign, name in SIDE:
        flip = np.array([sign, 1, 1])
        weld = np.full((LOW, columns), -1)
        if half:
            weld[:, -1] = half['low'][:, -1]
            if not cut.open:
                weld[:, 0] = half['low'][:, 0]
        if legs:
            weld[0] = legs[name]
        low = sheet.add(name+'Body', lower*flip, weld, flip=sign < 0)
        panels = {}
        for rear, n in ((False, FRONT), (True, BACK)):
            grid = np.empty((HIGH+1, n, 3))
            weld = np.full((HIGH+1, n), -1)
            weld[0] = low[-1, :FRONT] if not rear else low[-1, -BACK:]
            for i in range(1, HIGH+1):
                r = i/HIGH
                for c in range(n):
                    g = c/(n-1)
                    top = 90. if not rear else 90. + 47*s(FRONT-1, n, c)
                    rise = (FOLD-PIT) / (FOLD-PIT+75)
                    y = PIT + (FOLD-PIT)*min(1, r/rise)
                    e = max(0, (r-rise)/(1-rise))
                    height = y + 75*e
                    if rear:
                        last = np.interp(c, (0, n-1), (sleeve(1400), cut.nape()))
                        x = (1-r)*sleeve(height)*(1-g) + r*last
                        angle = np.radians(180 - e*(180-top))
                    else:
                        x = opening(height) + (sleeve(height)-opening(height))*g
                        angle = np.radians(e*top)
                    d = np.array((0, np.sin(angle), np.cos(angle)))
                    at = probe((x, y, -16 if e else 0), d)
                    if not rear and height < 1330:
                        # Bridges the hollow of the chest.
                        at[2] = max(at[2], probe((max(x, 52), y, 0), d)[2]-cut.bridge)
                    grid[i, c] = at + d*(cut.above[0]-cut.above[1]*r)
            if rear:
                # The yoke closes behind the neck.
                grid[1:, -1, 0] = 0
                weld[-1, :] = -1
            panels[rear] = (grid, weld)
        front, fw = panels[False]
        if half:
            closed = np.array([opening(PIT + (FOLD-PIT)*min(1, i/HIGH*(151/76)) + 75*max(0, (i/HIGH-76/151)/(75/151))) < 1 for i in range(HIGH+1)])
            fw[closed, 0] = half['front'][closed, 0]
        front[:, 0, 0] = np.where(front[:, 0, 0] < 1, 0, front[:, 0, 0])
        fw[0] = low[-1, :FRONT]
        up = sheet.add(name+'Front', front*flip, fw, flip=sign < 0)
        back, bw = panels[True]
        bw[-1] = up[-1, ::-1]      # shoulder seam
        bw[1:-1, -1] = half['back'][1:-1, -1] if half else -1
        bw[0] = low[-1, -BACK:]
        rear = sheet.add(name+'Back', back*flip, bw, flip=sign < 0)
        half = half or {'low': low, 'front': up, 'back': rear}
        if not cut.sleeves:
            continue
        # Armhole, from the front of the seam under the arm and back over the shoulder.
        ring = np.concatenate([low[-1, FRONT-1:FRONT+UNDER+1], rear[1:, 0], up[-2:0:-1, -1]])
        tube = arm(cut, sheet.p[ring], sign)
        weld = np.full(tube.shape[:2], -1)
        weld[0] = ring
        sheet.add(name+'Sleeve', tube, weld, loop=True, flip=sign < 0)
    return sheet


def arm(cut, ring, sign):
    rows, end = cut.arm_rows, cut.end
    n = len(ring)
    start = ring*(sign, 1, 1)
    centre = np.array([0, 1345, -4.])
    angle = np.unwrap(np.arctan2(start[:, 1]-centre[1], start[:, 2]-centre[2]))
    even = np.linspace(angle[0], angle[0]+np.sign(angle[-1]-angle[0])*TAU*(1-1/n), n)
    out = np.empty((rows, n, 3))
    for i, t in enumerate(np.linspace(0, 1, rows)):
        x = 132 + (end-132)*t
        cy, cz = curve(x, (132, 1341), (330, 1339), (541, 1339)), curve(x, (121, -6), (330, -3), (541, 15))
        r = cut.girth(x)
        t *= (end-132)/(cut.reach-132)
        g = angle + (even-angle)*s(0, .5, t)
        loft = np.column_stack([np.full(n, x), cy+np.sin(g)*r, cz+np.cos(g)*r])
        lead = start + (np.maximum(x-start[:, 0], 0)*s(0, .22, t))[:, None]*(1, 0, 0)
        out[i] = lead + (loft-lead)*s(0, .24, t)
    out[0] = start
    return out*(sign, 1, 1)


def weights_of(m, sheet, p, kind):
    """Skinning of a garment: her own, without the parts that should not pull it. A 'suit' is both others."""
    form, ids = m.form, m.form.ids
    near = m.p
    use = np.ones(len(near), bool)
    if kind == 'trousers':
        use = near[:, 1] < 1100
    v = w.borrow(p, near[use], form.weights[use])

    def hand_over(a, b, amount=1.):
        moved = v[:, ids[a]]*amount
        v[:, ids[b]] += moved
        v[:, ids[a]] -= moved
    if kind != 'trousers':
        for side in ('left', 'right'):
            hand_over(side+'Bust', 'upperChest', .75)
    for name in ids:
        if 'Foot' in name or 'Toes' in name:
            hand_over(name, name[:5 if name[0] == 'r' else 4]+'LowerLeg')
        elif 'Hand' in name or any(e in name for e in ('Index', 'Middle', 'Ring', 'Little', 'Thumb')):
            hand_over(name, name[:5 if name[0] == 'r' else 4]+'LowerArm')
        elif 'Holster' in name:
            hand_over(name, 'hips')
    if kind != 'coat':
        # Each leg follows its own bones, right up to the crotch.
        apart = s(890, 840, p[:, 1])
        for side, name in SIDE:
            other = [i for n, i in ids.items() if n.startswith('left' if name == 'right' else 'right')]
            v[:, other] *= (1-apart*(p[:, 0]*side > 0))[:, None]
        v /= v.sum(1, keepdims=True)
    v = w.average(sheet, v, 14, .5)
    return v/v.sum(1, keepdims=True)


def steep(p, e):
    """How much each thread runs up and down."""
    return abs(p[e[:, 0], 1]-p[e[:, 1], 1]) / np.maximum(1e-6, np.linalg.norm(p[e[:, 0]]-p[e[:, 1]], axis=1))


def seat(p, full=7., dip=14., under=14., soft=5.):
    """Close-fitting cloth follows her behind, which the drape and the closed shape of `Mannequin` leave flat.

    `p`: points of the bind pose. `full`, `dip` and `soft` as in `kaia_body.behind`: taut, thin cloth goes deep into
    the fold, heavy cloth spans it. `under`: fills the step to the thighs, so that one runs into the other."""
    x, y, z = p.T
    u = abs(x)
    below = s(-22, -62, z)*s(8, 34, u)*s(128, 92, u)*np.exp(-((y-868)/np.where(y > 868, 15, 22))**2)
    return behind(p, full, dip, soft) - np.column_stack([0*x, 0*x, under*below])


def level(sheet, p, inward=99.):
    """The thighs run into the hips without a step. Points only move out, or `inward` at most, so that seams stay straight."""
    n = w.average(sheet, smooth_normals(p, sheet.tri()), 4, .5)
    gap = ((w.average(sheet, p, 40, .6)-p)*n).sum(1)*s(80, 30, abs(p[:, 1]-880))
    return p + n*np.maximum(gap, -inward)[:, None]


def calm(sheet, p):
    """No small folds at the front of the crotch: a raised thigh turns them to the light and they shine like stains."""
    x, y, z = p.T
    here = s(800, 845, y)*s(930, 900, y)*s(-15, 10, z)*s(105, 70, abs(x))
    return p + (w.average(sheet, p, 30, .6)-p)*here[:, None]


def fall_in(p, hem, by):
    """The back of a skirt falls straight from her behind to `hem`, in millimetres closer there, instead of standing out like a tail."""
    x, y, z = p.T
    return p + np.column_stack([0*x, 0*x, by*s(965, hem, y)*s(-20, -75, z)*s(165, 115, abs(x))])


def hide_hips(t, low, high):
    """Nothing of her body shows between these heights: close-fitting cloth lies nearer than `conceal` can tell."""
    y = t.pos[t.form.tri, 1]
    t.covered |= (y.min(1) > low) & (y.max(1) < high) & (t.form.arm[t.form.tri].max(1) < .3)


def fall_legs(m, cut, steps=240):
    """Trousers on the relaxed pose: fine sheet, weights, draped points and how many of them make the light mesh."""
    sheet = trousers(m, cut)
    low = len(sheet.p)
    t = sheet.finer()
    t.p = w.average(t, t.p, 4, .5)
    load = weights_of(m, t, t.p, 'trousers')
    start = w.skin(t.p, load, m.pose)
    y = t.p[:, 1]
    slack = lambda e: cut.slack(y[e].mean(1), steep(t.p, e))
    inv = np.ones(len(start))
    inv[(y < cut.pinned[0]) | (y > cut.pinned[1])] = 0
    if cut.ankle:
        for side, _ in SIDE:
            ring = (y < cut.pinned[0]) & (start[:, 0]*side > 0)
            centre = start[ring].mean(0)*(1, 0, 1)
            start[ring] = centre + unit((start[ring]-centre)*(1, 0, 1))*(cut.ankle[0], 0, cut.ankle[1]) + start[ring]*(0, 1, 0)
    p = w.drape(t, start, w.skin(t.p, load, m.pose), m.body(3.), slack, steps=steps, inv=inv, gravity=cut.gravity,
                bend=.05, squash=.9, friction=.75, verbose='trousers')
    return t, load, relieve(t, p, cut.dent) if cut.dent else p, low


def fall_top(m, cut, beneath_=(), steps=300):
    """A top over her body and the clothes `beneath_`: (sheet, draped points, room). The same four results."""
    sheet = top(m, cut)
    low = len(sheet.p)
    c = sheet.finer()
    c.p = w.average(c, c.p, 5, .5)
    load = weights_of(m, c, c.p, 'coat')
    begin = w.skin(c.p, load, m.pose)
    y, u = c.p[:, 1], abs(c.p[:, 0])
    sleeve = s(150, 190, u)*s(1220, 1250, y)*cut.sleeves
    both = w.Body(np.vstack([m.q, *[p for _, p, _ in beneath_]]),
                  np.vstack([m.m, *[smooth_normals(p, t if isinstance(t, np.ndarray) else t.tri()) for t, p, _ in beneath_]]),
                  np.concatenate([np.full(len(m.q), cut.room), *[np.full(len(p), room) for _, p, room in beneath_]]))

    def ease(e):
        on = sleeve[e].mean(1)
        along = abs(c.p[e[:, 0], 0]-c.p[e[:, 1], 0]) / np.maximum(1e-6, np.linalg.norm(c.p[e[:, 0]]-c.p[e[:, 1]], axis=1))
        return cut.slack(y[e].mean(1), steep(c.p, e))*(1-on) + cut.sleeve_slack(u[e].mean(1), along)*on
    inv = np.ones(len(begin))
    tight = begin.copy()
    cuffs = []
    for side, name in SIDE:
        if not (cut.sleeves and cut.cuff):
            continue
        ring = (u > cut.end-13) & (c.p[:, 0]*side > 0)
        inv[ring] = 0
        cuff = c.p[ring]*(1, 0, 0) + (0, *cut.wrist_at)
        cuff = cuff + unit((c.p[ring]-cuff)*(0, 1, 1))*(0, *cut.wrist)
        tight[ring] = w.skin(cuff, load[ring], m.pose)
        bone = np.eye(len(m.form.ids))[[m.form.ids[name+'LowerArm']]]
        a, b = (w.skin(np.array([[side*x, 1339., z]]), bone, m.pose)[0] for x, z in ((cut.end-73, 7), (cut.end, cut.wrist_at[1])))
        cuffs.append((np.flatnonzero((u > cut.end-43) & (c.p[:, 0]*side > 0) & (u < cut.end-13)), a, unit(b-a)))
    waist = (abs(y-cut.belt) < 17) & (u < 170) if cut.belt else np.zeros(len(y), bool)
    # Collar and hood keep the neckline in place.
    rim = np.concatenate([c.charts[n+'Front'][:, 0] for _, n in SIDE] + [c.charts[n+'Back'][-1] for _, n in SIDE])
    rim = rim[(y[rim] > cut.rim[0]) & (u[rim] < cut.rim[1])]
    inv[rim] = 0

    # The facings are stiff: an open front keeps its line and only settles.
    front = np.unique(np.concatenate([np.concatenate([c.charts[n+'Body'][:, 0], c.charts[n+'Front'][:, 0]]) for _, n in SIDE])) if cut.open else []

    def hold(p, t):
        p = p.copy()
        p[front] += (begin[front]-p[front])*(.12, .03, .05)
        if cut.belt:
            q = p[waist]
            d, i = both.tree.query(q, k=4)
            n = unit(both.n[i].mean(1))
            gap = ((q-both.p[i].mean(1))*n).sum(1)
            p[waist] -= n*(np.clip(gap-4, 0, 30)*.6*s(0, .3, t))[:, None]
        for i, a, d in cuffs:
            v = p[i]-a
            v -= d*(v @ d)[:, None]
            r = np.linalg.norm(v, axis=1, keepdims=True)
            p[i] -= v/r*np.maximum(0, r-curve(t, (0, cut.cuff+18), (.3, cut.cuff)))
        return p
    p = w.drape(c, tight, begin, both, ease, steps=steps, inv=inv, gravity=cut.gravity, bend=.07, pressure=cut.pressure,
                squash=.9, friction=.75, hold=hold, verbose='top')
    return c, load, relieve(c, p), low


def fall_suit(m, legs, cut, steps=160):
    """One piece from the thighs to the neck. It is elastic and hardly falls: it creases where she bends."""
    sheet = top(m, cut, trousers(m, legs))
    low = len(sheet.p)
    c = sheet.finer()
    c.p = w.average(c, c.p, 5, .5)
    load = weights_of(m, c, c.p, 'suit')
    begin = w.skin(c.p, load, m.pose)
    inv = np.ones(len(begin))
    for _, n in SIDE:
        inv[c.charts[n+'Leg'][0]] = inv[c.charts[n+'Sleeve'][-1]] = 0
        rim = np.concatenate([c.charts[n+'Front'][:, 0], c.charts[n+'Back'][-1]])
        inv[rim[(c.p[rim, 1] > cut.rim[0]) & (abs(c.p[rim, 0]) < cut.rim[1])]] = 0
    middle = lambda e: c.p[e].mean(1)
    p = w.drape(c, begin, begin, m.body(cut.room), lambda e: cut.stretch(middle(e), steep(c.p, e)), steps=steps, inv=inv,
                gravity=cut.gravity, bend=.25, squash=.95, friction=.6, verbose='suit')
    return c, load, relieve(c, p, 3.), low


def ironed(sheet, p, under, times=22, room=5.):
    """Presses the jacket beside her chest and under her arms, where the drape crumples and every dent would show.
    `p` in the bind pose. It stays `room` millimetres above the `FittedCloth` `under` it."""
    x, y, z = sheet.p.T
    soft = s(1150, 1180, y)*s(1310, 1280, y)*s(215, 185, abs(x))*np.maximum(s(0, 30, z), s(70, 100, abs(x)))
    q = p + (w.average(sheet, p, times, .5)-p)*soft[:, None]
    body = w.Body(under.p, under.n, room)
    near = np.flatnonzero((abs(x) < 150) & (y > 1060) & (y < 1320))
    for _ in range(8):
        d, i = body.tree.query(q[near])
        gap = ((q[near]-body.p[i])*body.n[i]).sum(1)
        q[near] += body.n[i]*(np.clip(room-gap, 0, 12)*(d < 30)*.6)[:, None]
    return q


def relieve(sheet, p, limit=5.):
    """Fills sharp dents, where the cloth buckled into a hole instead of a fold."""
    for _ in range(4):
        flat = w.average(sheet, p, 24, .6)
        n = w.average(sheet, smooth_normals(flat, sheet.tri()), 4, .5)
        deep = np.maximum(0, ((flat-p)*n).sum(1)-limit)
        p = p + n*np.maximum(.9*deep, w.average(sheet, deep, 4, .5))[:, None]
    return p


class Strands:
    """Joints and springs of a loose hem, and the weights that hang the cloth from them.
    `angles` on each side, `bends` from top to bottom where each strand has a joint or ends."""
    def __init__(self, form, p, angles, bends, swing, free, bone='hips', after=None, sewn=True):
        """`after`: other strands of the same look, whose joints come first. `sewn`: each holds on to the one before."""
        self.bends, self.free = bends, free
        self.ids = len(form.ids) + (len(after.joints) if after else 0)
        hips = form.ids[bone]
        angles = np.concatenate([angles, -np.asarray(angles)[::-1]])
        self.angles = angles % TAU
        self.joints, self.chains = [], []
        around = np.arctan2(p[:, 0], p[:, 2]-8)
        for i, a in enumerate(angles):
            points = []
            for y in bends:
                near = (abs(p[:, 1]-y) < 14) & (abs((around-a+np.pi) % TAU-np.pi) < .2)
                assert near.any(), f'no cloth at {y} mm for the strand at {a}'
                r = np.hypot(p[near, 0], p[near, 2]-8).mean()
                points.append(np.array([np.sin(a)*r, y, 8+np.cos(a)*r])/1000)
            own = self.ids+len(self.joints)
            self.joints += [(hips, points[0]), (own, points[1])]
            self.chains.append(([own, own+1], int(sewn and i > 0), points[2], list(swing.values())))

    def hang(self, p, load):
        out = np.hstack([load, np.zeros((len(load), self.ids+len(self.joints)-load.shape[1]))])
        y = p[:, 1]
        free = s(*self.free, y) * (abs(p[:, 0]) < 260)
        a = np.arctan2(p[:, 0], p[:, 2]-8) % TAU
        edge = np.append(self.angles, self.angles[0]+TAU)
        a = np.where(a < edge[0], a+TAU, a)
        i = np.searchsorted(edge, a, 'right').clip(1, len(edge)-1)-1
        f = (a-edge[i])/(edge[i+1]-edge[i])
        low = s(self.bends[1]+22, self.bends[1]-22, y)
        out *= (1-free)[:, None]
        rows = np.arange(len(p))
        for j, share in ((i, 1-f), ((i+1) % len(self.angles), f)):
            np.add.at(out, (rows, self.ids+2*j), free*share*(1-low))
            np.add.at(out, (rows, self.ids+2*j+1), free*share*low)
        return out


def together(*strands):
    return SimpleNamespace(joints=sum((e.joints for e in strands), []), chains=sum((e.chains for e in strands), []))


def stretched(m):
    """Her body as elastic cloth sees it: straight across the hollows of the chest."""
    import kaia_vest
    return m.p + kaia_vest.under(m.form)[0] - kaia_vest.relax(m.form)


class Fitted:
    """Cloth that lies on the body: a closed tube read off her shape and cut along any line.

    `cut(x, y, z, angle)` returns distances in mm, positive where there is cloth. Each one leaves its own edge."""
    def __init__(self, m, low, high, cuts, ease=3., rows=8., cols=72, shape=None):
        shape = stretched(m) if shape is None else shape
        form = m.form
        tri = form.tri[form.arm[form.tri].mean(1) < .55]
        ys = np.concatenate([np.arange(low, 1300, rows), np.arange(1300, high+.1, min(rows, 5.))])
        a = np.linspace(0, TAU, cols+1)
        self.angles = a
        axis = curve(ys, (890, -8), (1000, 17), (1109, 46), (1260, 38), (1320, 4), (1360, -8), (1395, -12))
        r = np.empty((len(ys), cols))
        for i, y in enumerate(ys):
            d = np.column_stack([np.sin(a[:-1]), np.full(cols, 1e-5), np.cos(a[:-1])])
            r[i] = rays(shape, tri, np.tile((0, y, axis[i]), (cols, 1)), d)
        # No scan bumps, same girth.
        r = gaussian_filter(r, (.9, .8), mode=('nearest', 'wrap'))
        r = np.column_stack([r, r[:, 0]])
        flat = np.stack([np.sin(a)*r, np.broadcast_to(ys[:, None], r.shape), axis[:, None]+np.cos(a)*r], -1)
        n = self.normals(flat)
        out = ease(flat) if callable(ease) else ease
        self.p = flat + n*np.asarray(out)[..., None]
        self.n = self.normals(self.p)
        load = w.borrow(self.p.reshape(-1, 3), m.p, form.weights)
        for side in ('left', 'right'):
            # Cloth spreads the movement that skin has.
            i, j = form.ids[side+'Bust'], form.ids['upperChest']
            load[:, j] += load[:, i]*.25
            load[:, i] *= .75
        self.w = load.reshape(*r.shape, -1)
        self.w = gaussian_filter(self.w, (.8, .8, 0), mode=('nearest', 'wrap', 'nearest'))
        self.w /= self.w.sum(-1, keepdims=True)
        self.rules, self.low = cuts, low
        self.cut(cuts)

    @staticmethod
    def normals(p):
        q = np.concatenate([p[:, -2:-1], p, p[:, 1:2]], 1)
        n = unit(np.cross(np.gradient(q, axis=1), np.gradient(q, axis=0))[:, 1:-1])
        side = p - p[:, :-1].mean(1, keepdims=True)
        return n if (n*side).sum() > 0 else -n

    def cut(self, cuts):
        rows, cols = self.p.shape[:2]
        x, y, z = self.p.transpose(2, 0, 1)
        field = [np.asarray(c(x, y, z, self.angles[None]), 'f8')*np.ones(x.shape) for c in cuts]
        points, ids = [], {}

        def point(rc):
            key = (round(rc[0], 4), round(rc[1], 4))
            if key not in ids:
                ids[key] = len(points)
                points.append(rc)
            return ids[key]
        faces, edges = [], [[] for _ in cuts]
        for i, j in np.ndindex(rows-1, cols-1):
            for corner in (((i, j), (i+1, j+1), (i, j+1)), ((i, j), (i+1, j), (i+1, j+1))):
                poly = [(float(r), float(c), *(f[r, c] for f in field)) for r, c in corner]
                seams = []
                for k_ in range(len(cuts)):
                    new, crossing = [], []
                    for a, b in zip(poly, poly[1:]+poly[:1]):
                        u, v = a[2+k_], b[2+k_]
                        if u >= 0:
                            new.append(a)
                        if (u >= 0) != (v >= 0):
                            t = u/(u-v)
                            mid = tuple(e+(g-e)*t for e, g in zip(a, b))
                            new.append(mid)
                            crossing.append((mid, u >= 0))
                    if len(crossing) == 2:
                        crossing.sort(key=lambda e: not e[1])
                        seams.append((k_, crossing[0][0], crossing[1][0]))
                    poly = new
                    if len(poly) < 3:
                        break
                if len(poly) < 3:
                    continue
                at = [point(e[:2]) for e in poly]
                faces += [(at[0], at[n], at[n+1]) for n in range(1, len(at)-1)]
                for k_, a, b in seams:
                    # Only what no later cut took away.
                    if point(a[:2]) in at and point(b[:2]) in at:
                        edges[k_].append((point(a[:2]), point(b[:2])))
        self.rc = np.array(points)
        self.faces = np.array([f for f in faces if len(set(f)) == 3])
        p, n, _ = self.at(self.rc)
        a, b, c = p[self.faces].transpose(1, 0, 2)
        if (np.cross(b-a, c-a)*n[self.faces[:, 0]]).sum() < 0:
            self.faces = self.faces[:, ::-1]
        self.edges = [self.chain(e) for e in edges]

    def chain(self, segments):
        """Joins the pieces of a cut into lines, closed across the back where the tube does."""
        cols = self.p.shape[1]-1
        where = lambda i: (round(self.rc[i][0], 2), round(self.rc[i][1] % cols, 2))
        follow = {where(a): (a, b) for a, b in segments if a != b}
        ends = {where(b) for _, b in follow.values()}
        out = []
        while follow:
            start = next((e for e in follow if e not in ends), next(iter(follow)))
            line, e = [], start
            while e in follow:
                a, b = follow.pop(e)
                line.append(self.rc[a])
                e = where(b)
            line.append(self.rc[b])
            if len(line) < 4:
                continue
            line = np.array(line)
            line[:, 1] = np.unwrap(line[:, 1], period=cols)
            out.append((line, e == start))
        return out

    def at(self, rc):
        r, c = np.asarray(rc, 'f8').T
        c = c % (self.p.shape[1]-1)
        load = w.read(self.w, r, c)
        return w.read(self.p, r, c), unit(w.read(self.n, r, c)), load/load.sum(-1, keepdims=True)


def rim_of(tri):
    """Points on the open edges of a mesh."""
    e = np.sort(np.vstack([tri[:, [0, 1]], tri[:, [1, 2]], tri[:, [2, 0]]]), 1)
    e, n = np.unique(e, axis=0, return_counts=True)
    return np.unique(e[n == 1])


def beneath(q, p, n, edge, margin, beyond=False, deep=75., skin=3.):
    """Which points `q` lie under the cloth `p`, farther than `margin` from its edge. `beyond`: or a little past it."""
    d, i = cKDTree(p).query(q, k=3)
    inside = np.median(((q[:, None]-p[i])*n[i]).sum(-1), 1) < skin
    far = cKDTree(edge).query(q)[0]
    # Where the edge itself is nearest, `q` lies beyond the cloth.
    return (d[:, 0] < deep) & inside & (far > margin) & (beyond | (far > d[:, 0]+1.5))
