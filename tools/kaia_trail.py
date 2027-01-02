"""The trail look: a racer top and running shorts, close at the hips and open at the hem."""
import numpy as np

import kaia_clothes as k
import kaia_patterns as pat
import kaia_sew as w
from kaia_clothes import SIDE, curve, s
from kaia_finish import (CLOTH, NYLON, TWILL, Finish, FittedCloth, Garment, band, belt, bordered, col, conceal,
                         drawcord, laces, leg_ring, noise, paint_cloth, pouch, put, ribbed, shoe_top, shoulder, socks, waist, webbing)
from kaia_patterns import OUTER

OLIVE, SHADE, LINE, CREAM = '66703f', '343a28', 'b7c07a', 'ebe4d8'
SHORTS, PANEL = '4a4f36', '2f3426'
WAIST = 1006., 1148.
CORD = dict(stiffness=14., damping=3., gravity=9.8, radius=.008, air=.7, limit=.9, carry=.95)


class Shorts(pat.Legs):
    hem, rows = 818., 9
    waist, band, room = 1018., 11, 3.5
    wide = ((690, 138), (818, 149), (880, 146))
    slim = ((690, 78), (880, 77))
    pinned = 0., 1004.
    ankle = None
    gravity = 4.5
    dent = 2.5

    def bag(self, y):
        return 17 - 9*s(826, 880, y)

    def slack(self, y, up):
        # Gathered by the elastic of the waist.
        return 1 + (1-up)*(.05*s(1000, 950, y)) + up*.01


def racer(m):
    arm = lambda y: curve(y, (1200, 190), (1222, 158), (1243, 139), (1262, 126), (1280, 112), (1307, 94), (1330, 88), (1369, 83), (1400, 82))
    back = lambda y: curve(y, (1180, 170), (1215, 96), (1260, 62), (1310, 58), (1345, 66), (1369, 76), (1400, 82))
    return FittedCloth(pat.Fitted(m, 1104, 1380, [
        lambda x, y, z, a: np.where(z > 0, 1292 + .0125*x**2, 1318 + .009*x**2) + 90*s(43, 58, abs(x)) + 20*s(20, -20, z)*s(0, 20, z) - y,
        lambda x, y, z, a: y - 1122 - 4*s(40, -60, z),
        lambda x, y, z, a: curve_mix(arm(y), back(y), s(25, -35, z))-abs(x),
        lambda x, y, z, a: 1352-y,        # the straps go on from here
    ], ease=lambda p: 2.6 + 1.2*s(1290, 1340, p[..., 1]) + 2.5*s(72, 92, abs(p[..., 0]))*s(1200, 1240, p[..., 1])))


def curve_mix(a, b, t):
    return a+(b-a)*t


def tiles(f):
    f.tile('band', (1252, 1300, 230, 60), (140, 36), ribbed(SHADE, pitch=4., stripe=[(LINE, .04, .2)]))
    f.tile('bind', (1492, 1300, 200, 34), (120, 14), band(SHADE, thread='6c7453', inset=3.))
    f.tile('waist', (1702, 1300, 230, 64), (140, 38), ribbed(PANEL, pitch=4.))
    f.tile('hem', (1252, 1370, 230, 36), (150, 18), band(PANEL, thread=LINE, kind=NYLON, inset=3.5))
    f.tile('yoke', (1862, 1370, 170, 62), (110, 36), band(OLIVE, sewn=False))
    f.tile('strap', (1492, 1370, 170, 62), (110, 38), webbing('2c2f26'))
    f.tile('welt', (1702, 1374, 150, 44), (88, 20), bordered(PANEL, thread=LINE, double=False, kind=NYLON))


def charts(f, top):
    boxes = {}
    for i, name in enumerate(('right', 'left')):
        boxes[name+'Leg'] = (8+620*i, 8, 606, 190)
        boxes[name+'Hip'] = (8+620*i, 210, 606, 260)
    # A darker panel runs down the side and opens towards the hem.
    wide = lambda r, hip: 26-2.2*r if hip else 46-2.2*r
    side = lambda hip: (lambda r, c, mm: s(.8, -.8, abs((c-9.2)*mm[0])-wide(r, hip)))
    piping = lambda hip: (lambda r, c, mm: s(1.9, 1.1, abs(abs((c-9.2)*mm[0])-wide(r, hip))))
    edge = lambda hip, sign: (lambda r, c, mm: (c-9.2)*mm[0]-sign*wide(r, hip), lambda r, c, mm: r*mm[1].mean(), dict(stitch=(4.,), groove=.7))
    for name in f.pants.low.charts:
        hip = 'Hip' in name
        seams = [edge(hip, 1), edge(hip, -1), col(0., stitch=(4., -4.)) if hip else col(22.5, stitch=(4.,))]
        areas = [(side(hip), PANEL, None, None), (piping(hip), LINE, None, None)]
        put(f, name, f.pants, boxes[name], paint_cloth(SHORTS, seams, kind=NYLON, areas=areas, seed=len(name)*3, thread='8d946a'))

    def knit(x, y, z):
        u = abs(x)
        # Side panels of a lighter mesh, and the darker back.
        flank = s(1.2, -1.2, curve(y, (1115, 92), (1180, 84), (1250, 96), (1320, 120))-u)
        mesh = (np.sin(y*1.9)*np.sin((x+z)*1.9) > .35)*flank
        fold = .8*s(1150, 1190, y)*s(1235, 1195, y)*np.sin(u*.09-y*.055)*(1-flank) + .55*s(1165, 1130, y)*np.sin(np.arctan2(x, z-20)*25+y*.03) - .35*mesh
        colour = np.tile(k.rgb(OLIVE).astype('f8'), (*x.shape, 1))
        colour += (k.rgb(SHADE)-colour)*flank[..., None]
        colour *= (1+.03*noise(x, y, 2)-.18*mesh)[..., None]
        rim = s(1.9, 1.1, abs(curve(y, (1115, 92), (1180, 84), (1250, 96), (1320, 120))-u))
        colour += (k.rgb(LINE)-colour)*(.8*rim)[..., None]
        return colour, np.full(x.shape, TWILL, 'u1'), np.full(x.shape, CLOTH, 'u1'), fold + .6*rim
    f.fitted('top', (8, 490, 1232, 560), top, top.where(knit))


def dress(f, m, top, cords):
    t, pants = f.t, f.pants
    tiles(f)
    charts(f, top)
    for n, style in ((0, dict(span=11., lift=1.8, smooth=14)), (2, dict(span=10., lift=1.3, step=6., repeat=12)), (1, dict(span=17., lift=2.2, step=6., repeat=12))):
        for line, closed in top.fit.edges[n]:
            f.bind('band' if n == 1 else 'bind', top, line, closed, under=1.5, below=None if n == 1 else 1347, **style)
    shoulder(f, m, top, 'yoke', 'bind', 0, 2)
    for side, name in SIDE:
        leg, hip = pants.surf(name+'Leg'), pants.surf(name+'Hip')
        cols = np.linspace(0, leg.p.shape[1]-1, 37)
        p, n, load = leg.at(np.zeros(37), cols)
        f.binding('hem', p, n, load, leg.at(np.ones(37), cols)[0]-p, 13., 9, 1.3, 1.8)
        line, out, load = hip.at(np.linspace(7.8, 3., 9), np.linspace(4.6, 6.6, 9))
        f.strip('welt', line+out*1.2, out, load, 11, 8, lift=(-1.5, .8, 1.2, 1.2, .8, -1.5))
    belt(f, pants, 10., 31, 'waist', 'leftHip', 'rightHip', OUTER)
    drawcord(f, pants, 10., cords, CREAM)
    pouch(t, '464839', k.INK)
    leg_ring(f, 'strap', -1, 774, 25)
    leg_ring(f, 'strap', -1, 730, 20)
    socks(t, CREAM)
    shoe_top(f, 'bind')
    laces(t, CREAM, 3)


def sew(t):
    m = pat.Mannequin(t.form, t.pos, bare=True)
    top = racer(m)
    a, wa, pa, low_a = pat.fall_legs(m, Shorts())
    a_ = pat.seat(pat.level(a, w.unskin(pa, wa, m.pose), 0.), 6., 12., 3., 9.)
    cords = pat.Strands(t.form, a_, (.085,), (1004., 974., 942.), CORD, (1006, 998), sewn=False)
    pants = Garment(a, a_, wa, low_a)
    f = Finish(t, pants, pants)
    f.strands = cords
    conceal(t, m, [(top, 12.), (pants, 12.)], 150., False, lambda x, y, z: y > 1338, WAIST, top.fit)
    waist(t, m, *WAIST, 830.)
    dress(f, m, top, cords)
    return f
