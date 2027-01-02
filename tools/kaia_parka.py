"""The winter look: a field parka, padded trousers and shearling, cut and sewn."""
import numpy as np
from scipy.ndimage import gaussian_filter, maximum_filter, minimum_filter

import kaia_clothes as k
import kaia_sew as w
from kaia_clothes import SIDE, TAU, curve, s, smooth_normals, unit

HEM, PIT, FOLD, BELT = 884., 1246., 1322., 1042.
FRONT, UNDER, BACK, LOW, HIGH = 15, 5, 15, 28, 12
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


def leg_axis(y):
    """Centre of the left leg at each height."""
    return (curve(y, (140, 46), (320, 51), (571, 57), (760, 75), (900, 84), (1000, 84)),
            curve(y, (140, -30), (409, -42), (520, -22), (570, -5), (834, 2), (1000, 2)))


class Mannequin:
    """Her body without pouches, straps and the moulded halter."""
    def __init__(self, form):
        import kaia_vest
        self.form, self.tri = form, form.tri
        p = kaia_vest.relax(form)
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
                p[sel, 0], p[sel, 2] = cx+dx*f, cz+dz*f
        # Hips and waist without belt, band or cases.
        x, y = p[:, 0], p[:, 1]
        wide = curve(y, (690, 112), (780, 125), (860, 132), (925, 133), (985, 125), (1040, 110), (1085, 99), (1130, 99))
        trunk = form.arm < .3
        over = np.maximum(0, abs(x)-wide) * s(1130, 1100, y) * s(690, 720, y) * trunk
        p[:, 0] -= np.sign(x)*over*.97
        total = np.bincount(ids)[:, None]
        self.p = (np.column_stack([np.bincount(ids, p[:, c]) for c in range(3)])/total)[ids]
        self.n = smooth_normals(self.p, self.tri)
        self.pose = w.relaxed(form)
        self.q = w.skin(self.p, form.weights, self.pose)
        self.m = smooth_normals(self.q, self.tri)

    def body(self, room):
        return w.Body(self.q, self.m, room)


def trousers(m):
    """Two legs joined along the crotch. Front and back meet at the middle of the waist."""
    form = m.form
    sheet = w.Sheet()
    rows = np.concatenate([np.linspace(214, 880, 48)])
    top = np.linspace(893, 992, 8)
    angles = np.linspace(0, TAU, ROUND, endpoint=False)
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
            bag = 11 + 4*s(470, 300, y) - 8*s(262, 218, y) + 4*s(90, 0, abs(y-571)) - 5*s(700, 860, y)
            r = gaussian_filter(r, 1., mode='wrap') + bag
            r = np.maximum(r, curve(y, (214, 45), (262, 53), (300, 55), (420, 60), (571, 65), (700, 72), (880, 78)))
            x = np.sin(turn)*r
            x = np.maximum(x, -(cx-3.))      # the legs stay on their own side
            x = np.minimum(x, curve(y, (690, 130), (780, 136), (880, 142))-cx)
            grid[i] = np.column_stack([sign*(cx+x), np.full(ROUND, y), cz + np.cos(turn)*r])
        ids[name] = sheet.add(name+'Leg', grid, loop=True, flip=sign < 0)
    for sign, name in SIDE:
        panel = np.empty((len(top)+1, OUTER, 3))
        weld = np.full(panel.shape[:2], -1)
        weld[0] = ids[name][-1, :OUTER]
        around = np.linspace(0, np.pi, OUTER)
        for i, y in enumerate(top):
            d = np.column_stack([sign*np.sin(around), np.full(OUTER, 1e-5), np.cos(around)])
            r = rays(m.p, m.tri, np.tile((0, y, 2.), (OUTER, 1)), d) + 9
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


def coat(m):
    """Half a coat, mirrored: a tube up to the arms, two panels over the shoulder and sleeves."""
    sheet = w.Sheet()
    columns = FRONT+UNDER+BACK
    probe = lambda o, d: np.asarray(o, 'f8') + np.asarray(d, 'f8')*rays(m.p, m.tri[m.form.arm[m.tri].mean(1) < .6], np.array([o], 'f8'), np.array([d], 'f8'))[0]
    opening = lambda y: curve(y, (0, 0), (1318, 0), (1345, 22), (1372, 44), (1400, 52))
    sleeve = lambda y: curve(y, (1246, 131), (1290, 120), (1322, 114), (1360, 116), (1400, 120))
    lower = np.empty((LOW, columns, 3))
    for i, y in enumerate(np.linspace(HEM, PIT, LOW)):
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
        r = r + .7*(hull-r)
        ease = curve(y, (884, 27), (960, 19), (1020, 9), (1075, 17), (1150, 18), (1250, 16))
        line = (0, y, 12.) + d*(r+ease)[:, None]
        line[:, 1] = y
        step = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(line, axis=0), axis=1))])
        at = np.linspace(0, step[-1], columns)
        lower[i] = np.column_stack([np.interp(at, step, line[:, c]) for c in range(3)])
        lower[i, [0, -1], 0] = 0
    half = {}
    for sign, name in SIDE:
        flip = np.array([sign, 1, 1])
        weld = np.full((LOW, columns), -1)
        if half:
            weld[:, 0], weld[:, -1] = half['low'][:, 0], half['low'][:, -1]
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
                        last = np.interp(c, (0, n-1), (sleeve(1400), opening(1400)))
                        x = (1-r)*sleeve(height)*(1-g) + r*last
                        angle = np.radians(180 - e*(180-top))
                    else:
                        x = opening(height) + (sleeve(height)-opening(height))*g
                        angle = np.radians(e*top)
                    d = np.array((0, np.sin(angle), np.cos(angle)))
                    at = probe((x, y, -16 if e else 0), d)
                    if not rear and height < 1330:
                        # Bridges the hollow of the chest.
                        at[2] = max(at[2], probe((max(x, 52), y, 0), d)[2]-7)
                    grid[i, c] = at + d*(15-4*r)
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
        # Armhole, from the front of the seam under the arm and back over the shoulder.
        ring = np.concatenate([low[-1, FRONT-1:FRONT+UNDER+1], rear[1:, 0], up[-2:0:-1, -1]])
        tube = arm(m, sheet.p[ring], sign)
        weld = np.full(tube.shape[:2], -1)
        weld[0] = ring
        sheet.add(name+'Sleeve', tube, weld, loop=True, flip=sign < 0)
        half = half or {'low': low, 'front': up, 'back': rear}
    return sheet


def arm(m, ring, sign, rows=31, end=513.):
    n = len(ring)
    start = ring*(sign, 1, 1)
    centre = np.array([0, 1345, -4.])
    angle = np.unwrap(np.arctan2(start[:, 1]-centre[1], start[:, 2]-centre[2]))
    even = np.linspace(angle[0], angle[0]+np.sign(angle[-1]-angle[0])*TAU*(1-1/n), n)
    out = np.empty((rows, n, 3))
    for i, t in enumerate(np.linspace(0, 1, rows)):
        x = 132 + (end-132)*t
        cy, cz = curve(x, (132, 1341), (330, 1339), (541, 1339)), curve(x, (121, -6), (330, -3), (541, 15))
        r = curve(x, (132, 74), (200, 63), (330, 54), (440, 49), (480, 45), (513, 39))
        g = angle + (even-angle)*s(0, .5, t)
        loft = np.column_stack([np.full(n, x), cy+np.sin(g)*r, cz+np.cos(g)*r])
        lead = start + (np.maximum(x-start[:, 0], 0)*s(0, .22, t))[:, None]*(1, 0, 0)
        out[i] = lead + (loft-lead)*s(0, .24, t)
    out[0] = start
    return out*(sign, 1, 1)


def weights_of(m, sheet, p, kind):
    """Skinning of a garment: her own, without the parts that should not pull it."""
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
    if kind == 'coat':
        for side in ('left', 'right'):
            hand_over(side+'Bust', 'upperChest', .75)
    for name in ids:
        if 'Foot' in name or 'Toes' in name:
            hand_over(name, name[:5 if name[0] == 'r' else 4]+'LowerLeg')
        elif 'Hand' in name or any(e in name for e in ('Index', 'Middle', 'Ring', 'Little', 'Thumb')):
            hand_over(name, name[:5 if name[0] == 'r' else 4]+'LowerArm')
        elif 'Holster' in name:
            hand_over(name, 'hips')
    if kind == 'trousers':
        # Each leg follows its own bones, right up to the crotch.
        apart = s(890, 840, p[:, 1])
        for side, name in SIDE:
            other = [i for n, i in ids.items() if n.startswith('left' if name == 'right' else 'right')]
            v[:, other] *= (1-apart*(p[:, 0]*side > 0))[:, None]
        v /= v.sum(1, keepdims=True)
    v = w.average(sheet, v, 14, .5)
    return v/v.sum(1, keepdims=True)


def fall(m):
    """Both garments on the relaxed pose. Returns fine sheets with bind and draped points."""
    t = trousers(m).finer()
    t.p = w.average(t, t.p, 4, .5)
    load = weights_of(m, t, t.p, 'trousers')
    start = w.skin(t.p, load, m.pose)
    y = t.p[:, 1]
    body = m.body(3.)
    vertical = lambda p, e: abs(p[e[:, 0], 1]-p[e[:, 1], 1]) / np.maximum(1e-6, np.linalg.norm(p[e[:, 0]]-p[e[:, 1]], axis=1))

    def slack(e):
        h = y[e].mean(1)
        up = vertical(t.p, e)
        # Long in the shin: it bunches over the boot. Some play behind the knee.
        return 1 + up*(.13*s(460, 300, h) + .09*s(120, 20, abs(h-571)) + .05*s(760, 860, h) + .02)
    inv = np.ones(len(start))
    inv[(y < 225) | (y > 985)] = 0
    # Elastic at the ankle, tucked in the lining of the boot.
    for side, name in SIDE:
        ring = (y < 225) & (start[:, 0]*side > 0)
        centre = start[ring].mean(0)*(1, 0, 1)
        start[ring] = centre + unit((start[ring]-centre)*(1, 0, 1))*(43, 0, 48) + start[ring]*(0, 1, 0)
    pants = w.drape(t, start, w.skin(t.p, load, m.pose), body, slack, steps=240, inv=inv, gravity=4, bend=.05, squash=.9, friction=.75, verbose='trousers')

    c = coat(m).finer()
    c.p = w.average(c, c.p, 5, .5)
    load2 = weights_of(m, c, c.p, 'coat')
    begin = w.skin(c.p, load2, m.pose)
    y2, u2 = c.p[:, 1], abs(c.p[:, 0])
    sleeve = s(150, 190, u2)*s(1220, 1250, y2)
    both = w.Body(np.vstack([m.q, pants]), np.vstack([m.m, smooth_normals(pants, t.tri())]),
                  np.concatenate([np.full(len(m.q), 7.), np.full(len(pants), 4.)]))

    def ease(e):
        h, u = y2[e].mean(1), u2[e].mean(1)
        on = sleeve[e].mean(1)
        up = vertical(c.p, e)
        along = abs(c.p[e[:, 0], 0]-c.p[e[:, 1], 0]) / np.maximum(1e-6, np.linalg.norm(c.p[e[:, 0]]-c.p[e[:, 1]], axis=1))
        body_ = 1 + up*(.11*s(1150, 1050, h)*s(1020, 1035, h)+.02) - (1-up)*.10*s(22, 8, abs(h-BELT))
        arm_ = 1 + along*(.08 + .09*s(80, 0, abs(u-327)))
        return body_*(1-on) + arm_*on
    inv = np.ones(len(begin))
    tight = begin.copy()
    for side, name in SIDE:
        ring = (u2 > 500) & (c.p[:, 0]*side > 0)
        inv[ring] = 0
        centre = c.p[ring]*(1, 0, 0) + (0, 1339, 13)
        cuff = centre + unit((c.p[ring]-centre)*(0, 1, 1))*(0, 33, 37)
        tight[ring] = w.skin(cuff, load2[ring], m.pose)
    waist = (abs(y2-BELT) < 17) & (u2 < 170)
    # A turned cuff as wide as a hand.
    cuffs = []
    for side, name in SIDE:
        a, b = (w.skin(np.array([[side*x, 1339., z]]), np.eye(len(m.form.ids))[[m.form.ids[name+'LowerArm']]], m.pose)[0] for x, z in ((440, 7), (513, 13)))
        cuffs.append((np.flatnonzero((u2 > 470) & (c.p[:, 0]*side > 0) & (u2 < 500)), a, unit(b-a)))
    # Collar and hood keep the neckline in place.
    rim = np.concatenate([c.charts[n+'Front'][:, 0] for _, n in SIDE] + [c.charts[n+'Back'][-1] for _, n in SIDE])
    rim = rim[(y2[rim] > 1316) & (u2[rim] < 75)]
    inv[rim] = 0

    def belt(p, t):
        q = p[waist]
        d, i = both.tree.query(q, k=4)
        n = unit(both.n[i].mean(1))
        gap = ((q-both.p[i].mean(1))*n).sum(1)
        p = p.copy()
        p[waist] -= n*(np.clip(gap-4, 0, 30)*.6*s(0, .3, t))[:, None]
        for i, a, d in cuffs:
            v = p[i]-a
            v -= d*(v @ d)[:, None]
            r = np.linalg.norm(v, axis=1, keepdims=True)
            p[i] -= v/r*np.maximum(0, r-curve(t, (0, 60), (.3, 42)))
        return p
    coat_ = w.drape(c, tight, begin, both, ease, steps=300, inv=inv, gravity=5, bend=.07, pressure=3.,
                    squash=.9, friction=.75, hold=belt, verbose='coat')
    return (t, load, pants), (c, load2, coat_)


# ---------- Finishing ----------
SHELL, DARK = '626d49', '48523a'
TROUSER, THREAD, FUR = '6b7053', 'a3a179', 'fdf8ec'
TWILL, WAX, METAL = k.TWILL, k.WAX, k.METAL
CLOTH, NYLON, WOOL, HIDE = 64, 120, 190, 250      # threads the shader weaves, see `fibres` in mesh.wgsl
BOLT = 2048
# Strands that swing the skirt of the coat: angles on each side, and where each strand bends.
SWAY = np.array([.30, .95, 1.60, 2.25, 2.85])
BENDS = 1018., 952., 888.
SWING = dict(stiffness=85., damping=9., gravity=9.8, radius=.042, air=.55, limit=.55, carry=.90)


class Strands:
    """Joints and springs of the skirt, and the weights that hang the cloth from them."""
    def __init__(self, form, p):
        self.ids = len(form.ids)
        hips = form.ids['hips']
        angles = np.concatenate([SWAY, -SWAY[::-1]])
        self.angles = angles % TAU
        self.joints, self.chains = [], []
        around = np.arctan2(p[:, 0], p[:, 2]-8)
        for i, a in enumerate(angles):
            points = []
            for y in BENDS:
                near = (abs(p[:, 1]-y) < 14) & (abs((around-a+np.pi) % TAU-np.pi) < .2)
                r = np.hypot(p[near, 0], p[near, 2]-8).mean()
                points.append(np.array([np.sin(a)*r, y, 8+np.cos(a)*r])/1000)
            own = self.ids+len(self.joints)
            self.joints += [(hips, points[0]), (own, points[1])]
            self.chains.append(([own, own+1], int(i > 0), points[2], list(SWING.values())))

    def hang(self, p, load):
        out = np.hstack([load, np.zeros((len(load), len(self.joints)))])
        y = p[:, 1]
        free = s(1020, 985, y) * (abs(p[:, 0]) < 260)
        a = np.arctan2(p[:, 0], p[:, 2]-8) % TAU
        edge = np.append(self.angles, self.angles[0]+TAU)
        a = np.where(a < edge[0], a+TAU, a)
        i = np.searchsorted(edge, a, 'right').clip(1, len(edge)-1)-1
        f = (a-edge[i])/(edge[i+1]-edge[i])
        low = s(BENDS[1]+22, BENDS[1]-22, y)
        out *= (1-free)[:, None]
        rows = np.arange(len(p))
        for j, share in ((i, 1-f), ((i+1) % len(self.angles), f)):
            np.add.at(out, (rows, self.ids+2*j), free*share*(1-low))
            np.add.at(out, (rows, self.ids+2*j+1), free*share*low)
        return out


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
    def __init__(self, t, coat_, pants):
        self.t, self.coat, self.pants = t, coat_, pants
        self.canvas = w.Canvas(BOLT)
        self.cloth = []

    def piece(self, p, n, uv, load, tri, width=.55):
        self.cloth.append((p.reshape(-1, 3), n.reshape(-1, 3), uv.reshape(-1, 2), load.reshape(-1, load.shape[-1]),
                           np.broadcast_to(width, p.shape[:-1]).ravel(), tri))

    def grid(self, name, p, n, load, width=.55, loop=False, r=None, c=None):
        """A grid in the whole of chart `name`. Faces look along `n`."""
        rows, cols = p.shape[:2]
        i = np.arange(rows*cols).reshape(rows, cols)
        q = np.stack([i[:-1, :-1], i[:-1, 1:], i[1:, 1:], i[1:, :-1]], -1).reshape(-1, 4)
        tri = np.vstack([q[:, [0, 1, 2]], q[:, [0, 2, 3]]])
        flat, face = p.reshape(-1, 3), n.reshape(-1, 3)
        a, b, c_ = flat[tri].transpose(1, 0, 2)
        if (np.cross(b-a, c_-a)*face[tri].sum(1)).sum() < 0:
            tri = tri[:, ::-1]
        m = smooth_normals(flat, tri).reshape(p.shape)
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

    def fur(self, path, out, load, length, thick, clumps, seed=1, rings=((-1.6, .7), (-.7, .9), (.1, 1.), (.8, 1.), (1.7, .8))):
        """Overlapping tufts along a path, each a bent leaf with three sides."""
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
            bend = along*rng.uniform(-.45, .45, clumps)[:, None] + np.array([0, -1., 0])*np.cos(g-.3)[:, None].clip(0, 1)
            half = thick*.62*rng.uniform(.9, 1.2, clumps)[:, None]
            middle = root + d*far*.5
            tip = root + d*far*.93 + bend*far*.5
            rows = [np.stack([root-along*half, root+d*half*.35, root+along*half], 1),
                    np.stack([middle-along*half*1.02+bend*far*.16, middle+d*half*.2+bend*far*.16, middle+along*half*1.02+bend*far*.16], 1),
                    np.stack([tip-along*.4, tip, tip+along*.4], 1)]
            p = np.stack(rows, 1)                                   # clumps, rows, across
            lift = np.cross(along, d)
            bulge = np.zeros(p.shape)
            bulge[:, :, 1] = lift[:, None]*half[:, None]*np.array([.5, .55, 0])[None, :, None]
            for sign in (1, -1):
                q = p + bulge*sign
                i = np.arange(9).reshape(3, 3)[:, ::1 if sign > 0 else 2]    # the underside is plain
                c = np.stack([i[:-1, :-1], i[:-1, 1:], i[1:, 1:], i[1:, :-1]], -1).reshape(-1, 4)
                tri = np.vstack([c[:, [0, 1, 2]], c[:, [0, 2, 3]]])[:, ::int(sign)]
                every = (tri[None] + 9*np.arange(clumps)[:, None, None]).reshape(-1, 3)
                flat = q.reshape(-1, 3)
                # Lit like one soft body, with a hint of each tuft.
                round_ = unit((d*.75)[:, None, None] + lift[:, None, None]*sign*.45 + np.zeros(q.shape))
                a, b, c_ = flat[every].transpose(1, 0, 2)
                if (np.cross(b-a, c_-a)*round_.reshape(-1, 3)[every].sum(1)).sum() < 0:
                    every = every[:, ::-1]
                u, v = np.meshgrid([0, 2, 4], [0, 2, 4])
                uv = np.broadcast_to(self.canvas.uv('fur', v, u), (clumps, 3, 3, 2))
                who = np.broadcast_to(loads[:, None, None], (clumps, 3, 3, loads.shape[1]))
                self.piece(q, round_, uv, who, every, np.array([.3, .25, 0.])[None, :, None] if sign > 0 else 0.)


def noise(x, y, seed=0):
    return (np.sin(x*.031+seed)*np.sin(y*.043+seed*2.1) + .6*np.sin(x*.083-y*.061+seed*.7) + .4*np.sin(x*.017+y*.134+seed*1.3))/2


def paint_cloth(base, seams, kind=CLOTH, areas=(), alpha=TWILL, seed=0., thread=THREAD):
    """Dye with seams. Each seam: (distance function, position along, options), all in rows and columns."""
    def paint(r, c, mm):
        x, y = c*mm[0].mean(), r*mm[1].mean()
        colour = np.tile(k.rgb(base).astype('f8'), (*r.shape, 1))
        height = np.zeros(r.shape)
        material, threads = np.full(r.shape, alpha, 'u1'), np.full(r.shape, kind, 'u1')
        for where, code, kind_, alpha_ in areas:
            f = where(r, c, mm)
            colour += (k.rgb(code)-colour)*f[..., None]
            if kind_ is not None:
                threads[f > .5], material[f > .5] = kind_, alpha_
        colour *= (1 + .02*noise(x, y, seed))[..., None]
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


def row(at, **o):
    return (lambda r, c, mm: (r-at)*mm[1], lambda r, c, mm: c*mm[0].mean(), o)


def col(at, **o):
    return (lambda r, c, mm: (c-at)*mm[0], lambda r, c, mm: r*mm[1].mean(), o)


def tiles(f):
    """Cuts shared by pockets, tabs and straps."""
    def border(x, y, a, b, inset=3.5, thread=THREAD, base=SHELL, kind=CLOTH, alpha=TWILL, seed=0, pleat=False, double=True):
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
        colour += (k.rgb(thread)-colour)*(.45*show)[..., None]
        return colour, np.full(x.shape, alpha, 'u1'), np.full(x.shape, kind, 'u1'), height
    with_ = lambda **o: lambda x, y, a, b: border(x, y, a, b, **o)
    f.tile('pocket', (8, 1772, 150, 150), (84, 84), with_(pleat=True, seed=1))
    f.tile('flap', (168, 1772, 190, 96), (98, 46), with_(seed=2, base='727d55'))
    f.tile('tab', (168, 1880, 110, 42), (56, 22), with_(seed=3, double=False))
    f.tile('cargo', (368, 1772, 160, 150), (96, 90), with_(pleat=True, seed=4, base=TROUSER))
    f.tile('cargoflap', (538, 1772, 170, 76), (100, 42), with_(seed=5, base='7b805f'))

    def band_(x, y, a, b, base='66714b', sewn=True):
        edge = np.minimum(y, b-y)
        colour = np.tile(k.rgb(base).astype('f8'), (*x.shape, 1))*(1-.25*s(2.5, 0, edge))[..., None]
        dash = s(-.2, .3, np.cos(x*(TAU/4.6)))*sewn
        show = s(1.1, .5, abs(edge-4))*dash
        colour += (k.rgb(THREAD)-colour)*(.45*show)[..., None]
        height = 1.*s(0, 2.4, edge) + np.exp(-((edge-4)/.8)**2)*(.8*dash-.55*sewn) + .7*np.sin(x*.5+np.sin(x*.13))*np.exp(-abs(edge-4)/5)
        return colour, np.full(x.shape, TWILL, 'u1'), np.full(x.shape, CLOTH, 'u1'), height

    def webbing(x, y, a, b):
        colour = np.tile(k.rgb('2f322f').astype('f8'), (*x.shape, 1))
        edge = np.minimum(y, b-y)
        ribs = np.sin(y*TAU/3.1)
        colour *= (1+.10*ribs-.25*s(2, 0, edge))[..., None]
        return colour, np.full(x.shape, WAX, 'u1'), np.full(x.shape, NYLON, 'u1'), .22*ribs + .8*s(0, 1.5, edge)
    f.tile('strap', (538, 1860, 170, 62), (110, 38), webbing)

    f.tile('placket', (718, 1772, 230, 52), (150, 34), lambda x, y, a, b: band_(x, y, a, b))
    f.tile('lining', (268, 1936, 90, 60), (60, 40), lambda x, y, a, b: band_(x, y, a, b, '3d4433', False))

    def guard(x, y, a, b):
        edge = np.minimum(np.minimum(x, a-x), np.minimum(y, b-y))
        colour = np.tile(k.rgb('43433d').astype('f8'), (*x.shape, 1))
        ribs = s(.2, .8, np.sin((y-b/2)*TAU/17)*.5+.5)*s(12, 15, edge)
        colour *= (1-.35*s(3, 0, abs(edge-12)) + .10*ribs)[..., None]
        return colour, np.full(x.shape, WAX, 'u1'), np.full(x.shape, HIDE, 'u1'), 1.5*s(0, 4, edge) + 1.6*ribs - 1.2*np.exp(-((edge-12)/1.6)**2)
    f.tile('guard', (718, 1836, 160, 200), (92, 118), guard)

    def coat_fur(x, y, a, b):
        streak = np.sin(x*.9+2*np.sin(y*.09+x*.3)) + .6*np.sin(x*2.1+1.3*np.sin(y*.13))
        up = y/b                                          # 0 at the skin, 1 at the tip
        colour = k.rgb('d3c1a2')[None, None]*(1-s(0, .75, up))[..., None] + k.rgb(FUR)*s(0, .75, up)[..., None]
        return colour*(1+.05*streak)[..., None], np.full(x.shape, TWILL, 'u1'), np.full(x.shape, WOOL, 'u1'), .5*streak
    f.tile('fur', (888, 1836, 60, 90), (26, 40), coat_fur)

    def rib(x, y, a, b):
        wave = np.sin(x*TAU/5.2)
        colour = np.tile(k.rgb('434a38').astype('f8'), (*x.shape, 1))*(1+.16*wave)[..., None]
        return colour, np.full(x.shape, TWILL, 'u1'), np.full(x.shape, WOOL, 'u1'), 1.1*wave
    f.tile('rib', (8, 1936, 150, 60), (110, 42), rib)

    def badge(x, y, a, b):
        d = np.hypot(x-a/2, y-b/2)
        colour = np.tile(k.rgb('2f3a35').astype('f8'), (*x.shape, 1))
        ring = s(1.2, .6, abs(d-a*.43))
        g = np.arctan2(y-b/2, x-a/2)
        star = s(.6, -.6, d-a*(.10+.24*abs(np.cos(g*2))**6))
        colour += (k.rgb('d8bc7a')-colour)*np.maximum(ring, star)[..., None]
        return colour, np.full(x.shape, TWILL, 'u1'), np.full(x.shape, CLOTH, 'u1'), .8*np.maximum(ring, star) + 1.*s(0, 2, a/2-d)
    f.tile('badge', (168, 1936, 90, 90), (42, 42), badge)


def charts(f):
    coat_, pants = f.coat, f.pants
    half = FRONT+UNDER
    boxes = {}
    for i, name in enumerate(('right', 'left')):
        boxes[name+'Leg'] = (8+620*i, 8, 606, 985)
        boxes[name+'Body'] = (1252, 8+535*i, 720, 525)
        boxes[name+'Sleeve'] = (8+556*i, 1006, 546, 590)
        boxes[name+'Front'] = (1252+300*i, 1080, 290, 262)
        boxes[name+'Back'] = (1252+300*i, 1354, 290, 262)
        boxes[name+'Hip'] = (8+410*i, 1610, 400, 120)
    yoke = 6.
    seams = {
        'Body': [col(0., stitch=(), groove=.1), row(0.9, groove=.2, stitch=(0., 5.)), col(FRONT+.5), col(half+.5)],
        'Front': [row(HIGH-4.2, stitch=(3.5, 8.))],
        'Back': [row(yoke, stitch=(3.5, 8.))],
        'Sleeve': [row(0., stitch=(4., 8.)), row(24.5, stitch=(3.5,)),
                   (lambda r, c, mm: (elbow_d(r, c)-1)*26, lambda r, c, mm: r*mm[1].mean()+c*mm[0].mean(), dict(groove=.8, stitch=(4.,))),
                   col(4., stitch=(4.,))],
        'Leg': [col(9.2, stitch=(4., 8.5)), col(22.5, stitch=(4.,)),
                row(21.3, stitch=(3.5,)),
                row(29.5, stitch=(3.5,))],
        'Hip': [],
    }
    for name, g in f.pants.low.charts.items():
        kind = name.replace('left', '').replace('right', '')
        put(f, name, pants, boxes[name], paint_cloth(TROUSER, seams[kind], seed=len(name)))
    for name, g in coat_.low.charts.items():
        kind = name.replace('left', '').replace('right', '')
        areas = []
        if kind == 'Sleeve':
            areas = [(lambda r, c, mm: s(1.02, .98, elbow_d(r, c)), DARK, None, None)]
        put(f, name, coat_, boxes[name], paint_cloth(SHELL, seams[kind], areas=areas, seed=len(name)*3))


def elbow_d(r, c):
    """Patch on the elbow. Columns of a sleeve start under the arm in front and go round the back."""
    x = (c-13.) / 5.2
    return (abs((r-15.)/4.3)**3.4 + abs(x)**3.4)**(1/3.4)


def put(f, name, garment, box, paint):
    low, fine = garment.low.charts[name], garment.fine.charts[name]
    f.canvas.place(name, box, low.shape, paint, garment.p[low], garment.n[low], garment.q[fine], garment.fine_n[fine],
                   garment.hollow[fine])
    # Straight stretches need fewer rows: the relief still has every fold.
    keep = np.ones(len(low), bool)
    for a, b in {'Leg': ((7, 20), (33, 46)), 'Sleeve': ((3, 11),)}.get(name.replace('left', '').replace('right', ''), ()):
        keep[a:b:2] = False
    at = np.flatnonzero(keep)
    low = low[at]
    rows, cols = low.shape
    uv = f.canvas.uv(name, *np.meshgrid(at, np.arange(cols), indexing='ij'))
    i = np.arange(rows*cols).reshape(rows, cols)
    q = np.stack([i[:-1, :-1], i[:-1, 1:], i[1:, 1:], i[1:, :-1]], -1).reshape(-1, 4)
    if name in garment.low.flipped:
        q = q[:, ::-1]
    f.piece(garment.p[low], garment.n[low], uv, garment.w[low], np.vstack([q[:, [0, 1, 2]], q[:, [0, 2, 3]]]))


def dress(f):
    t, coat_, pants = f.t, f.coat, f.pants
    tiles(f)
    charts(f)
    sides = [('left', 1), ('right', -1)]
    halves = {}
    for name, _ in sides:
        b, g = coat_.surf(name+'Body'), coat_.surf(name+'Front')
        cut = lambda u, e: Surf(u.p[:, :e], u.n[:, :e], u.w[:, :e])
        halves[name] = cut(b, FRONT).above(g)

    def middle(n=5):
        l, r = halves['left'], halves['right']
        join = lambda a, b: np.concatenate([b[:, n:0:-1], a[:, :n+1]], 1)
        return Surf(join(l.p, r.p), join(l.n, r.n), join(l.w, r.w)), n

    # Storm flap over the zip, with snaps.
    front, c = middle()
    r = np.linspace(.15, LOW-1+5.5, 31)
    p, n, load = front.at(r, np.full(31, c+.35))
    for _ in range(6):
        n[1:-1] = unit(n[:-2]+n[2:]+n[1:-1])
    f.strip('placket', p, n, load, 36, 10, lift=(-1, 3.4, 4.2, 4.2, 3.4, -1))
    for at in (3, 8, 14.6, 19.5, 24.5, 29.5):
        p, n, load = front.at(at, c+.35)
        snap(t, p+n*4, n, load)
    for name, side in sides:
        u = halves[name]
        # Chest pockets ride on the moving panels, bellows pockets on the skirt.
        f.patch('pocket', u, (LOW-1+3.4, LOW-1-3.6), (3.9, 10.6), 2., 2.4)
        f.patch('flap', u, (LOW-1+4., LOW-1+.9), (3.6, 10.9), 4.4, 1.2, (5, 9), arch=-.45)
        f.patch('pocket', u, (9.9, 2.7), (3.5, 11.6), 2.5, 5., (7, 7))
        f.patch('flap', u, (10.3, 7.2), (3.2, 11.9), 6.6, 1.4, (5, 9), arch=-.45)
        for row_, lift in ((LOW-1+1.35, 6.), (7.75, 8.6)):
            p, n, load = u.at(row_, 7.25 if row_ > 20 else 7.55)
            snap(t, p+n*lift, n, load)
        # Cuff: ribbed wristband under a strap with a tab.
        arm_ = coat_.surf(name+'Sleeve')
        cols = np.linspace(0, arm_.p.shape[1]-1, 25)
        end, out, load = arm_.at(np.full(25, 29.6), cols)
        axis = np.array([side, 0, 0.])
        centre = end[:-1].mean(0)
        ring = [end-out*3-axis*9, end-out*1.5-axis*2, centre+(end-centre)*.90+axis*9, centre+(end-centre)*.84+axis*30, centre+(end-centre)*.66+axis*31]
        f.grid('rib', np.array(ring), np.broadcast_to(out, (5, *out.shape)), np.broadcast_to(load, (5, *load.shape)), .5)
        p, n, load = arm_.at(np.full(25, 26.2), cols)
        mid = p[:-1].mean(0)
        far = np.linalg.norm((p-mid)[:, 1:], axis=1)
        taut = mid + unit((p-mid)*(0, 1, 1))*np.maximum(far, far.mean()+3)[:, None]
        f.strip('strap', loop_smooth(taut, 2)+n*1.5, unit(loop_smooth(n, 4)), load, 19, 12)
        f.patch('tab', rolled(arm_, 0), (24.9, 27.5), (17., 22.), 4.2, .8, (5, 6))
        # The inside of the hem.
        hem, out, load = coat_.surf(name+'Body').at(*np.meshgrid([0, 2.2], np.arange(FRONT+UNDER+BACK), indexing='ij'))
        f.grid('lining', hem-out*2.2, -out, load, 0.)
        # Knees.
        leg = rolled(pants.surf(name+'Leg'), 10)
        f.patch('guard', leg, (29.2, 20.8), (8.7, 16.3), 3.4, 4.5, (9, 9), round_=1.3)
    # Belt around both halves.
    l, r = coat_.surf('leftBody'), coat_.surf('rightBody')
    cols = np.linspace(0, FRONT+UNDER+BACK-1, 29)
    at = (BELT-HEM)/(PIT-HEM)*(LOW-1)
    a, b = l.at(np.full(29, at), cols), r.at(np.full(29, at), cols)
    p, n, load = (np.vstack([x, y[-2::-1]]) for x, y in zip(a, b))
    n = loop_smooth(n, 6)
    # Taut over every fold it holds down.
    fold = np.vstack([u.at(np.full(99, at+d), np.linspace(0, FRONT+UNDER+BACK-1, 99))[0] for u in (l, r) for d in (-1., 0, 1.)])
    about = lambda q: (np.arctan2(q[:, 0], q[:, 2]-10), np.hypot(q[:, 0], q[:, 2]-10))
    (g, have), (around, far) = about(p), about(fold)
    level = loop_smooth(p[:, 1:2], 4)[:, 0]
    reach = np.array([far[abs((around-e+np.pi) % TAU-np.pi) < .13].max() for e in g])[:, None]
    reach = loop_smooth(np.maximum(loop_smooth(reach, 2), reach), 1)
    p = np.column_stack([np.sin(g)*reach[:, 0], level, 10+np.cos(g)*reach[:, 0]])
    f.strip('strap', p+n*.5, unit(n*(1, .25, 1)), load, 37, 8, lift=(-1.5, 2.6, 3.2, 3.2, 2.6, -1.5))
    p, n = p[0]+(0, 0, 7), n[0]
    hold = load[0]
    t.case(p, (54, 43, 8), hold, '8f9088', METAL, bevel=5)
    t.case(p+(0, 0, 4), (41, 30, 7), hold, '2b2d2b', bevel=4)
    t.case(p+(0, 0, 8), (17, 34, 5), hold, '9c9d94', METAL, bevel=3)
    # Straps that hold the case on her thigh, and a cargo pocket on the other.
    leg = pants.surf('rightLeg')
    for y, span in ((797, 27), (744, 20)):
        cols = np.arange(ROUND+1.)
        p, n, load = leg.at((y-214)/(880-214)*47, cols)
        f.strip('strap', loop_smooth(p, 1)+n*2.2, n, load, span, 12)
    leg = pants.surf('leftLeg')
    f.patch('cargo', leg, (40.6, 33.8), (5.6, 12.4), 2.5, 7., (7, 7))
    f.patch('cargoflap', leg, (41.2, 37.9), (5.3, 12.7), 7.6, 1.4, (5, 9), arch=-.4)
    p, n, load = leg.at(38.3, 9.)
    snap(t, p+n*9.6, n, load)
    f.patch('badge', coat_.surf('leftSleeve'), (4.9, 8.5), (16.6, 20.6), 2.6, .8, (7, 7), round_=1.9)
    hood(f)
    neck(f)
    k.goggles(t)
    boots(f)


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


def hood(f):
    """Lies open on the shoulders. Fur from one side of the neck to the other."""
    t = f.t
    bone = t.weight('upperChest')
    n = 47
    a = np.linspace(.27, TAU-.27, n)
    back = s(.25, -.9, np.cos(a))
    path = np.column_stack([112*np.sin(a), 1389 - 52*np.cos(a) - 26*s(-.5, -1, np.cos(a)) + 4*np.sin(a*3) + 11*np.exp(-((np.cos(a)-.45)/.3)**2),
                            -6 + np.where(np.cos(a) > 0, 103, 128)*np.cos(a)])
    profile = [(.60, 12, .62), (.74, 4, .76), (.92, -6, .92), (1.02, -24, 1.02), (1.03, -45, 1.05), (.96, -68, 1.06),
               (.84, -88, 1.0), (.66, -103, .84), (.45, -112, .6)]
    rows = []
    for i, (dx, dy, dz) in enumerate(profile):
        row_ = path*(dx, 1, dz)
        fold = np.sin(a*9+i*.9)*2.2 + np.sin(a*5.3-i*1.3)*2.6
        row_[:, 1] += dy*(.16+.95*back) + fold*.5
        row_[:, 2] -= back*(4+6*np.sin(i*.9)) + fold*back
        rows.append(row_)
    p = np.array(rows)
    centre = np.array([0, 1345, -8.])
    normal = unit(p-centre)
    load = np.broadcast_to(bone, (*p.shape[:2], len(bone)))
    seams = [col(23., stitch=(4., 8.)), col(14., stitch=(3.5,)), col(32., stitch=(3.5,)), row(6.6, stitch=(3.5, 8.), groove=.7)]
    f.canvas.place('hood', (963, 1634, 1070, 400), p.shape[:2], paint_cloth(SHELL, seams, seed=9), p, smooth_normals_like(p, normal))
    f.grid('hood', p, normal, load, .5)
    out = unit((path-(0, 1392, -6))*(1, .0, 1)) + (0, .55, 0)
    dark = np.tile(bone, (n, 1))
    t.cord(path[3:-3], 10, bone, 'efe6d3', TWILL, n=7, width=0)
    f.fur(path[3:-3], out[3:-3], dark[3:-3], 32, 16, 46, 3)


def smooth_normals_like(p, side):
    rows, cols = p.shape[:2]
    i = np.arange(rows*cols).reshape(rows, cols)
    q = np.stack([i[:-1, :-1], i[:-1, 1:], i[1:, 1:], i[1:, :-1]], -1).reshape(-1, 4)
    n = smooth_normals(p.reshape(-1, 3), np.vstack([q[:, [0, 1, 2]], q[:, [0, 2, 3]]])).reshape(p.shape)
    return n if (n*side).sum() > 0 else -n


def boots(f):
    t = f.t
    for side, name in SIDE:
        bone = t.weight(name+'LowerLeg')
        a = np.linspace(0, TAU, 21)
        path = np.column_stack([side*50+41*np.sin(a), np.full(21, 226.), -36+55*np.cos(a)])
        out = np.column_stack([np.sin(a), np.full(21, .25), np.cos(a)])
        t.cord(path, 11, bone, 'efe6d3', TWILL, n=6, width=0)
        f.fur(path, out, np.tile(bone, (21, 1)), 20, 12, 20, 5+side, ((-.9, 1.), (.1, 1.), (1.2, .85)))
        for i in range(7):
            # Lace crossing follows the actual vamp under toe roll.
            for sign in (1, -1):
                points, weights = [], []
                for q in (-1, 0, 1):
                    p, load = t.cast((side*46 + sign*16*q, 65 + i*15 + q*5, -112), (0, 0, 1), trunk=False)
                    points.append(p+[0, 0, 2.5 + .5*sign])
                    weights.append(load)
                t.cord(points, 2., np.array(weights), 'ae9371', TWILL, n=4, width=.25)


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


def neck(f):
    """A ribbed roll neck between the hood and her throat."""
    bone = f.t.weight('upperChest')*.5 + f.t.weight('neck')*.5
    a = np.linspace(0, TAU, 25)
    rows = [(1338, 62, 62), (1362, 60, 62), (1384, 57, 60), (1397, 52, 55), (1400, 47, 50), (1392, 43, 45)]
    p = np.array([np.column_stack([rx*np.sin(a), np.full(25, y)-6*np.cos(a), -12+rz*np.cos(a)]) for y, rx, rz in rows])
    out = p-np.array([0, 1360, -12.])
    out[-1] = (0, 1, 0)
    for i in range(0, 24, 8):
        cut = p[:, i:i+9]
        f.grid('rib', cut, out[:, i:i+9], np.broadcast_to(bone, (*cut.shape[:2], len(bone))), .4)


def sew(t):
    """Returns the finishing of the whole look. `t` keeps hardware, boots and the neck."""
    m = Mannequin(t.form)
    (a, wa, pa), (b, wb, pb) = fall(m)
    lows = len(trousers(m).p), len(coat(m).p)
    y = t.form.pos[:, 1]*1000
    t.pos = np.where((y < 245)[:, None], t.pos, m.p)
    t.norm = smooth_normals(t.pos, t.form.tri)
    bind = lambda p, load: w.unskin(p, load, m.pose)
    b_ = turned_cuffs(b, bind(pb, wb))
    a_ = bind(pa, wa)
    # Slimmer where the coat hangs over them.
    a_ -= smooth_normals(a_, a.tri())*(25*s(846, 912, a_[:, 1]))[:, None]
    strands = Strands(t.form, b_)
    f = Finish(t, Garment(b, b_, strands.hang(b_, wb), lows[1]), Garment(a, a_, wa, lows[0]))
    f.strands = strands
    # The clothes hide her body, except at the neck and the hands.
    c = t.pos[t.form.tri].mean(1)
    t.covered = (c[:, 1] > 236) & ~((c[:, 1] > 1290) & (abs(c[:, 0]) < 95)) & ~(abs(c[:, 0]) > 470)
    gone = np.ones(len(t.pos), bool)
    gone[t.form.tri[~t.covered]] = False
    t.pos[gone] = t.form.pos[gone]*1000
    dress(f)
    return f
