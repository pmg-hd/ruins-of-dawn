"""The tide look: a short wetsuit in panels, zipped at the front."""
import numpy as np

import kaia_clothes as k
import kaia_patterns as pat
import kaia_sew as w
from kaia_clothes import SIDE, TAU, curve, s
from kaia_finish import (METAL, NYLON, WAX, Finish, FittedCloth, Garment, band, belt, buckle, col, conceal, leg_ring, noise,
                         paint_cloth, pouch, put, shoulder, webbing)
from kaia_patterns import OUTER

DEEP, OCEAN, FOAM, STEEL = '1b2a45', '2f5b8f', '83bed1', '9db4c4'
PULL = dict(stiffness=14., damping=3., gravity=9.8, radius=.008, air=.6, limit=.9, carry=.95)


class Shorty(pat.Legs):
    """Legs of elastic neoprene, close to the skin."""
    hem, rows = 796., 11
    waist, band, room = 1012., 12, 2.6
    wide = ((690, 140), (880, 150))
    slim = ((690, 60), (880, 60))
    pinned = 803., 1000.
    ankle = None
    gravity = 1.
    dent = 2.5

    def bag(self, y):
        return 2.6

    def slack(self, y, up):
        return .97


def torso(m):
    arm = lambda y: curve(y, (1200, 190), (1222, 158), (1243, 139), (1262, 126), (1280, 114), (1307, 102), (1330, 95), (1369, 88), (1400, 86))
    return FittedCloth(pat.Fitted(m, 990, 1380, [
        # Open at the throat as far as the zip goes.
        lambda x, y, z, a: np.where(z > 0, curve(abs(x), (0, 1290), (5, 1298), (24, 1318), (38, 1331)), 1350) + 90*s(38, 56, abs(x)) - y,
        lambda x, y, z, a: arm(y)-abs(x),
        lambda x, y, z, a: 1352-y,        # the straps go on from here
    ], ease=lambda p: 2.8 + 1.2*s(1290, 1340, p[..., 1]) + 2.5*s(72, 92, abs(p[..., 0]))*s(1200, 1240, p[..., 1])))


def rubber(colour, *extra):
    """Foam rubber under smooth jersey, with its glued and blind stitched seams."""
    return colour, np.full(colour.shape[:2], WAX, 'u1'), np.full(colour.shape[:2], NYLON, 'u1'), *extra


def tiles(f):
    f.tile('bind', (1252, 1300, 200, 34), (120, 14), band(OCEAN, thread=FOAM, kind=NYLON, alpha=WAX, inset=3.))
    f.tile('hem', (1252, 1344, 230, 50), (150, 26), band(FOAM, thread=DEEP, kind=NYLON, alpha=WAX, inset=5.))
    f.tile('yoke', (1252, 1404, 170, 62), (110, 42), band(DEEP, kind=NYLON, alpha=WAX, sewn=False))
    f.tile('strap', (1492, 1300, 170, 62), (110, 38), webbing('20293a'))

    def zip_(x, y, a, b):
        d = abs(y-b/2)
        colour = np.tile(k.rgb('141c2c').astype('f8'), (*x.shape, 1))
        teeth = s(3.4, 2.6, d)*s(-.3, .3, np.cos(x*TAU/3.6 + np.pi*(y > b/2)))
        colour += (k.rgb(STEEL)-colour)*teeth[..., None]
        edge = s(1.4, .6, abs(d-b*.40))
        colour += (k.rgb(OCEAN)-colour)*(.9*edge)[..., None]
        return rubber(colour, 1.*teeth + .5*edge + s(0, 1.5, b/2-d))
    f.tile('zip', (1672, 1300, 300, 48), (110, 20), zip_)


def charts(f, suit):
    boxes = {}
    for i, name in enumerate(('right', 'left')):
        boxes[name+'Leg'] = (8+620*i, 8, 606, 190)
        boxes[name+'Hip'] = (8+620*i, 210, 606, 260)
    flat = dict(stitch=(2.5, -2.5), groove=.9, pucker=.15)
    # The blue side panel comes down from the torso and sweeps to the front of the thigh.
    lead = lambda r, hip: curve(r + (0 if hip else -10), (-10, 3.2), (0, 4.6), (11, 6.6))
    tail = lambda r, hip: curve(r + (0 if hip else -10), (-10, 13.5), (0, 13.), (11, 12.2))
    for name in f.pants.low.charts:
        hip = 'Hip' in name
        a = lambda r, c, mm, hip=hip: (c-lead(r, hip))*mm[0]
        b = lambda r, c, mm, hip=hip: (c-tail(r, hip))*mm[0]
        along = lambda r, c, mm: r*mm[1].mean()
        seams = [(a, along, flat), (b, along, flat), col(0. if hip else 22.5, **flat)]
        areas = [(lambda r, c, mm, a=a, b=b: s(-.8, .8, a(r, c, mm))*s(.8, -.8, b(r, c, mm)), OCEAN, None, None),
                 (lambda r, c, mm, a=a: s(2.4, 1.6, abs(a(r, c, mm)-3.)), FOAM, None, None)]
        put(f, name, f.pants, boxes[name], paint_cloth(DEEP, seams, kind=NYLON, areas=areas, alpha=WAX, seed=len(name)*3, thread='7f97b3'))

    def foam(x, y, z):
        u = abs(x)
        side = curve(y, (990, 66), (1040, 62), (1110, 64), (1164, 72), (1230, 92), (1297, 104), (1380, 118))
        back = z < 0
        rear = curve(y, (990, 92), (1040, 80), (1110, 72), (1200, 84), (1300, 74), (1380, 60))
        d = np.where(back, u-rear, u-side)
        # Under the chest a seam shapes the front panel.
        cup = np.where(back, 99., y-1178-.0032*(u-52)**2)
        colour = np.tile(k.rgb(DEEP).astype('f8'), (*x.shape, 1))
        colour += (k.rgb(OCEAN)-colour)*s(-.8, .8, d)[..., None]
        colour += (k.rgb(FOAM)-colour)*s(2.4, 1.6, abs(d-3.))[..., None]
        height = np.zeros(x.shape)
        for e in (d, np.where(u < side, cup, 99.), np.where(back, y-1262, 99.)):
            height += w.line(e, y+u, .9, (2.5, -2.5), .55, .15, 1.)
            colour *= (1-.30*s(1.6, .4, abs(e)))[..., None]
        colour *= (1+.025*noise(x, y, 2))[..., None]
        # Rubber creases at the waist.
        height += .5*s(1120, 1060, y)*s(1016, 1034, y)*np.sin(y*.33+np.sin(np.arctan2(x, z)*3)*1.4)
        return rubber(colour, height)
    f.fitted('suit', (8, 490, 1232, 760), suit, suit.where(foam))


def dress(f, m, suit):
    t, pants = f.t, f.pants
    tiles(f)
    charts(f, suit)
    for n in (0, 1):
        for line, closed in suit.fit.edges[n]:
            f.bind('bind', suit, line, closed, below=1347, smooth=6 if n else 5, span=9., repeat=9, lift=1.1, under=1.5)
    shoulder(f, m, suit, 'yoke', 'bind', 0, 1)
    for side, name in SIDE:
        leg = pants.surf(name+'Leg')
        cols = np.linspace(0, leg.p.shape[1]-1, 37)
        p, n, load = leg.at(np.zeros(37), cols)
        f.binding('hem', p, n, load, leg.at(np.ones(37), cols)[0]-p, 16., 9, 1.1, 1.5)
    fit = suit.fit
    ys = np.linspace(1012, 1291, 37)
    rows = np.interp(ys, fit.p[:, 0, 1], np.arange(len(fit.p)))
    p, n, load = fit.at(np.column_stack([rows, np.zeros(37)]))
    f.strip('zip', p+n*.6, n, load, 19, 9, lift=(-1, 1.4, 1.9, 1.9, 1.4, -1))
    at, out, load = p[-1], n[-1], load[-1]
    t.case(at+out*5, (9, 18, 6), load, STEEL, METAL, bevel=2)
    path = at + out*7 + np.array([[0, -6, 0], [1, -16, 1], [0, -28, 1], [0, -44, 1]])
    t.cord(path, 2., np.tile(load, (4, 1)), FOAM, WAX, n=5, width=.3)
    buckle(t, *belt(f, pants, 10.4, 35, 'strap', 'leftHip', 'rightHip', OUTER), metal='8fa0ad', dark='1b2536')
    pouch(t, '24344f', k.INK, STEEL)
    leg_ring(f, 'strap', -1, 770, 25)
    leg_ring(f, 'strap', -1, 728, 20)
    k.wrists(t)
    k.shoes(t)


def sew(t):
    m = pat.Mannequin(t.form, t.pos)
    suit = torso(m)
    a, wa, pa, low_a = pat.fall_legs(m, Shorty(), 120)
    a_ = w.unskin(pa, wa, m.pose)
    pants = Garment(a, a_, wa, low_a)
    f = Finish(t, pants, pants)
    f.strands = pat.together()
    conceal(t, m, [(suit, 12.), (pants, 14.)], 190., False, lambda x, y, z: (y > 1338) | ((y > 1284) & (abs(x) < 60) & (z > -5)), None, suit.fit)
    dress(f, m, suit)
    return f
