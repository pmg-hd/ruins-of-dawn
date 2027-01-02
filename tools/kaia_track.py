"""The track look: an open jacket with ribbed edges, a short top and trousers with side stripes."""
import numpy as np

import kaia_clothes as k
import kaia_patterns as pat
import kaia_sew as w
from kaia_clothes import SIDE, TAU, curve, s, unit
from kaia_finish import (CLOTH, METAL, NYLON, TWILL, WAX, Finish, FittedCloth, Garment, Surf, band, belt, bordered,
                         case_straps, col, collar, conceal, drawcord, hug, laces, neckline, noise, paint_cloth, put, ribbed,
                         row, shoe_top, turned_cuffs, waist, webbing, wristband)
from kaia_patterns import FRONT, OUTER, UNDER

NAVY, DEEP, CREAM, SKY = '2a3f63', '1c2c49', 'f1ebdd', '7fa3c4'
HEM = 29.
WAIST = 1006., 1138.
SWAY = .66, 1.10, 1.65, 2.25, 2.85
BENDS = 1196., 1154., 1110.
SWING = dict(stiffness=75., damping=8., gravity=9.8, radius=.022, air=.9, limit=.45, carry=.90)
CORD = dict(stiffness=14., damping=3., gravity=9.8, radius=.008, air=.7, limit=.9, carry=.95)


class Sweats(pat.Legs):
    hem, rows = 158., 50
    waist, band, room = 1020., 10, 3.5
    wide = ((690, 126), (728, 135), (780, 144), (880, 145))
    slim = ((158, 34), (214, 44), (300, 54), (420, 60), (571, 63), (700, 72), (880, 78))
    most = (158, 40), (200, 52), (262, 60), (300, 300)
    pinned = 166., 1008.
    ankle = 33., 37.
    dent = 2.5

    def bag(self, y):
        # Loose over the shin, close around the thigh.
        return 9 + 3*s(430, 300, y) + 2*s(90, 0, abs(y-571)) - 5.5*s(600, 800, y)

    def slack(self, y, up):
        return 1 + up*(.10*s(380, 240, y) + .08*s(115, 20, abs(y-568)) + .015)


class Jacket(pat.Top):
    hem, rows, belt = 1104., 14, None
    open = True
    hull, pressure, gravity, room = .8, 2., 4.5, 6.
    above = 14., 4.

    def ease(self, y):
        return curve(y, (1104, 19), (1130, 24), (1180, 20), (1250, 14))

    def opening(self, y):
        return curve(y, (1100, 66), (1180, 66), (1246, 67), (1322, 62), (1360, 54), (1400, 52))

    def slack(self, y, up):
        return 1 + up*(.03 + .05*s(1175, 1130, y))

    def sleeve_slack(self, x, along):
        return 1 + along*(.07 + .09*s(85, 0, abs(x-330)))


def short_top(m):
    arm = lambda y: curve(y, (1246, 150), (1280, 134), (1307, 116), (1330, 100), (1369, 84), (1400, 74))
    return FittedCloth(pat.Fitted(m, 1093, 1395, [
        lambda x, y, z, a: 1304 + .0125*x**2 + 40*s(45, -5, z) - y,
        lambda x, y, z, a: y - 1112 - 5*s(40, -60, z),
        lambda x, y, z, a: arm(y)-abs(x),
        lambda x, y, z, a: 1352-y,        # the rest lies under the jacket
    ], ease=2.2))


def tiles(f):
    knit = [(CREAM, .36, .46), (SKY, .54, .64)]
    f.tile('rib', (8, 1772, 190, 76), (120, 48), ribbed(NAVY, stripe=knit))
    f.tile('waist', (428, 1772, 210, 64), (130, 38), ribbed(DEEP, pitch=4.2))
    f.tile('collar', (648, 1772, 220, 84), (140, 50), ribbed(NAVY, pitch=4.6, stripe=[(CREAM, .74, .84)]))
    f.tile('trim', (878, 1772, 200, 30), (120, 11), band(SKY, sewn=False))
    f.tile('strap', (8, 1858, 170, 62), (110, 38), webbing('1d2635'))
    f.tile('welt', (188, 1858, 150, 44), (88, 20), bordered(DEEP, thread=SKY, double=False, kind=NYLON))
    f.tile('cord', (348, 1858, 100, 30), (60, 12), band(CREAM, sewn=False))

    def edge(x, y, a, b):
        colour, alpha, kind, height = band(NAVY, thread=SKY, kind=NYLON, inset=5.)(x, y, a, b)
        teeth = s(b-4.2, b-3.4, y)*s(-.3, .3, np.cos(x*TAU/3.4))
        colour += (k.rgb('d8dce0')-colour)*teeth[..., None]
        return colour, np.where(teeth > .5, WAX, alpha).astype('u1'), kind, height+.9*teeth
    f.tile('zip', (878, 1814, 230, 44), (140, 20), edge)

    def badge(x, y, a, b):
        d = np.hypot(x-a/2, y-b/2)
        colour = np.tile(k.rgb(NAVY).astype('f8'), (*x.shape, 1))
        ring = s(1.2, .6, abs(d-a*.43))
        g = np.arctan2(y-b/2, x-a/2)
        star = s(.6, -.6, d-a*(.10+.24*abs(np.cos(g*2))**6))
        mark = np.maximum(ring, star)
        colour += (k.rgb(CREAM)-colour)*mark[..., None]
        return colour, np.full(x.shape, TWILL, 'u1'), np.full(x.shape, CLOTH, 'u1'), .8*mark + s(0, 2, a/2-d)
    f.tile('badge', (458, 1848, 90, 90), (42, 42), badge)


def charts(f, top):
    boxes = {}
    for i, name in enumerate(('right', 'left')):
        boxes[name+'Leg'] = (8+620*i, 8, 606, 985)
        boxes[name+'Body'] = (1252, 8+245*i, 720, 235)
        boxes[name+'Sleeve'] = (8+556*i, 1006, 546, 590)
        boxes[name+'Front'] = (1252+300*i, 500, 290, 262)
        boxes[name+'Back'] = (1252+300*i, 774, 290, 262)
        boxes[name+'Hip'] = (8+410*i, 1610, 400, 150)
    fine = dict(stitch=(3.5,))
    line = lambda at, half: (lambda r, c, mm: s(half+.7, half-.7, abs((c-at)*mm[0])))
    seams = {
        'Leg': [col(22.5, **fine), row(0., stitch=()), *[(lambda r, c, mm, e=e: (c-9.2)*mm[0]-e, lambda r, c, mm: r*mm[1].mean(), dict(stitch=(), groove=.6, pucker=.4)) for e in (-15, 15)]],
        'Hip': [col(0., stitch=(3.5, -3.5)), *[(lambda r, c, mm, e=e: (c-9.2)*mm[0]-e, lambda r, c, mm: r*mm[1].mean(), dict(stitch=(), groove=.6, pucker=.4)) for e in (-15, 15)]],
        'Body': [col(FRONT+UNDER/2, **fine)],
        'Front': [], 'Back': [row(5., **fine)],
        'Sleeve': [row(0., stitch=(3.5, 8.)), col(4., **fine), *[(lambda r, c, mm, e=e: (c-18.4)*mm[0]-e, lambda r, c, mm: r*mm[1].mean(), dict(stitch=(), groove=.6, pucker=.4)) for e in (-17, 17)]],
    }
    down = [(line(9.2, 15.), CREAM, None, None), (line(9.2, 4.), SKY, None, None)]
    areas = {
        'Body': [(lambda r, c, mm: s(HEM+.6, HEM-.6, r*mm[1]), NAVY, CLOTH, TWILL),
                 (lambda r, c, mm: s(2.1, 1.4, abs(r*mm[1]-10)), CREAM, None, None),
                 (lambda r, c, mm: s(2.1, 1.4, abs(r*mm[1]-17)), SKY, None, None)],
        'Leg': down, 'Hip': down,
        'Sleeve': [(line(18.4, 17.), NAVY, None, None), (line(18.4, 4.), SKY, None, None)],
        'Back': [(lambda r, c, mm: s(4.95, 5.05, r), NAVY, None, None), (lambda r, c, mm: s(.33, .2, abs(r-4.45)), SKY, None, None)],
    }
    ribs = {'Body': lambda r, c, mm: s(HEM+1, HEM-2, r*mm[1])*(.55*np.cos(c*mm[0]*TAU/4.4)-.6)}
    thin = {'Leg': ((9, 22), (35, 48)), 'Sleeve': ((3, 11),)}
    for garment, base, thread, yarn in ((f.pants, NAVY, '5f7699', CLOTH), (f.coat, CREAM, 'b9b3a4', NYLON)):
        for name in garment.low.charts:
            kind = name.replace('left', '').replace('right', '')
            put(f, name, garment, boxes[name], paint_cloth(base, seams[kind], kind=yarn, relief=ribs.get(kind), areas=areas.get(kind, ()), seed=len(name)*3, thread=thread), thin.get(kind, ()))

    def knit(x, y, z):
        fold = .9*s(1150, 1190, y)*s(1235, 1195, y)*np.sin(abs(x)*.09-y*.055) + .6*s(1150, 1116, y)*np.sin(np.arctan2(x, z-20)*23+y*.03)
        colour = np.tile(k.rgb(NAVY).astype('f8'), (*x.shape, 1))*(1+.03*noise(x, y, 2))[..., None]
        # Three thin lines across, under the chest.
        for at, code in ((1136, CREAM), (1142, SKY)):
            colour += (k.rgb(code)-colour)*s(2.2, 1.4, abs(y-at))[..., None]
        return colour, np.full(x.shape, TWILL, 'u1'), np.full(x.shape, CLOTH, 'u1'), fold
    f.fitted('top', (1252, 1048, 780, 340), top, top.where(knit))


def ankle(f, leg, side, tile='rib'):
    """Ribbing between the trousers and the shoe."""
    cols = np.linspace(0, leg.p.shape[1]-1, 25)
    end, out, load = leg.at(np.zeros(25), cols)
    out = unit((end-(47*side, 0, -34))*(1, 0, 1))
    rows = []
    for y, lift in ((171, 0.), (160, 4.), (148, 6.), (135, 6.), (122, 4.), (116, .5)):
        hits = [f.t.cast((47*side, y, -34), e+(0, 1e-5, 0), trunk=False, side=side)[0] for e in out]
        rows.append(hug(np.array(hits), out, lift))
    p = np.array(rows)
    for a in range(0, 24, 8):
        cut = p[:, a:a+9]
        f.grid(tile, cut, np.broadcast_to(out[a:a+9], cut.shape), np.broadcast_to(load[a:a+9], (*cut.shape[:2], load.shape[1])), .45)


def dress(f, top, cords):
    t, coat, pants = f.t, f.coat, f.pants
    tiles(f)
    charts(f, top)
    for line, closed in top.fit.edges[0]:
        if top.fit.at(line)[0][:, 2].mean() > 20:
            f.bind('trim', top, line, closed, span=9., repeat=10, lift=1.1, under=1.4)
    for line, closed in top.fit.edges[1]:
        f.bind('waist', top, line, closed, span=20., step=6., repeat=12, lift=2., under=1.6)
    path, load = neckline(coat, 9)
    collar(f, 'collar', path, load, 30., lean=.10)
    for side, name in SIDE:
        body, front, arm = coat.surf(name+'Body'), coat.surf(name+'Front'), coat.surf(name+'Sleeve')
        half = Surf(body.p[:, :FRONT], body.n[:, :FRONT], body.w[:, :FRONT]).above(front)
        rows = len(half.p)-1
        at = np.linspace(.2, rows-3.1, 25)
        p, n, load = half.at(at, 0.)
        f.binding('zip', p, n, load, half.at(at, 1.)[0]-p, 15., 8, 2.4, 1.4)
        wristband(f, arm, side, 29.6)
        # A slanted pocket at each hip.
        hip = pants.surf(name+'Hip')
        line, out, load = hip.at(np.linspace(7.6, 2.6, 9), np.linspace(5.2, 7.2, 9))
        f.strip('welt', line+out*1.2, out, load, 13, 8, lift=(-1.5, .8, 1.2, 1.2, .8, -1.5))
        ankle(f, pants.surf(name+'Leg'), side)
    p, n, load = coat.surf('leftBody').at(.6, .1)
    t.case(p+n*3+(0, -4, 0), (7, 18, 5), load, 'c9ced4', METAL, bevel=2)
    f.patch('badge', coat.surf('rightFront'), (5.2, 1.9), (6., 11.), 1.6, .6, (7, 7), round_=1.9)
    belt(f, pants, 9., 33, 'waist', 'leftHip', 'rightHip', OUTER)
    drawcord(f, pants, 9., cords, CREAM)
    case_straps(f, pants.surf('rightLeg'), Sweats())
    shoe_top(f, 'rib')
    laces(t, CREAM, 3)


def sew(t):
    m = pat.Mannequin(t.form, t.pos, bare=True)
    top = short_top(m)
    a, wa, pa, low_a = pat.fall_legs(m, Sweats())
    under = w.skin(top.p, top.w, m.pose)
    b, wb, pb, low_b = pat.fall_top(m, Jacket(), [(top.fit.faces, under, 4.)])
    a_, b_ = pat.seat(pat.level(a, w.unskin(pa, wa, m.pose)), 7., 13., 4., 8.), turned_cuffs(b, w.unskin(pb, wb, m.pose))
    hem = pat.Strands(t.form, b_, SWAY, BENDS, SWING, (1196, 1160), 'spine')
    cords = pat.Strands(t.form, a_, (.085,), (1006., 976., 944.), CORD, (1008, 1000), after=hem)
    f = Finish(t, Garment(b, b_, hem.hang(b_, wb), low_b), Garment(a, a_, wa, low_a))
    f.strands = pat.together(hem, cords)
    conceal(t, m, [(top, 14.), (f.pants, 14.), (f.coat, 24.)], 126., True,
            lambda x, y, z: (y > 1296) & (abs(x) < 60) & (z > -5), WAIST)
    waist(t, m, *WAIST, 262.)
    y = t.pos[t.form.tri, 1]
    t.covered |= (y.max(1) > 130) & (y.max(1) < 212) & (y.min(1) > 104)
    x = abs(t.pos[t.form.tri, 0])
    t.covered |= (x.min(1) > 66) & (x.max(1) < 470) & (y.min(1) > 1200)
    dress(f, top, cords)
    return f
