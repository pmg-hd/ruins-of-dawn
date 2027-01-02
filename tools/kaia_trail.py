"""The trail look: a racer top and running shorts, close at the hips and open at the hem."""
import numpy as np

import kaia_clothes as k
import kaia_patterns as pat
import kaia_sew as w
import kaia_shoes as feet
from kaia_clothes import SIDE, TAU, curve, s
from kaia_finish import (CLOTH, NYLON, TWILL, Finish, FittedCloth, Garment, band, belt, bordered, col, conceal,
                         drawcord, leg_ring, noise, paint_cloth, pouch, put, ribbed, shoulder, softly, waist, webbing, whole, wrap)
from kaia_patterns import OUTER
from kaia_tide import evenly, flow, mix

OLIVE, SHADE, LINE, CREAM = '6b7645', '30362a', 'b9c285', 'ebe4d8'
SHORTS, PANEL = '424836', '2c3127'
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
    arm = lambda y: curve(y, (1200, 190), (1222, 164), (1243, 146), (1262, 126), (1280, 110), (1307, 95), (1330, 88), (1369, 83), (1400, 82))
    back = lambda y: curve(y, (1180, 170), (1211, 98), (1238, 66), (1272, 55), (1310, 56), (1345, 66), (1369, 77), (1400, 82))
    fit = pat.Fitted(m, 1092, 1380, [
        lambda x, y, z, a: np.where(z > 0, 1284 + .0130*x**2, 1312 + .0095*x**2) + 90*s(43, 57, abs(x)) + 20*s(20, -20, z)*s(0, 20, z) - y,
        lambda x, y, z, a: y - 1120 - 4*s(40, -60, z),
        # An even curve under her arm, from the edge in front to the one behind.
        lambda x, y, z, a: softly(arm(y)+(back(y)-arm(y))*s(25, -35, z)-abs(x),
                                  1231+42*s(0, 125, z)-y + 200*np.maximum(np.maximum(s(1294, 1310, y), s(100, 122, z)), np.maximum(s(-18, -34, z), s(106, 100, abs(x))*s(58, 66, z)))),
        lambda x, y, z, a: 1352-y,        # the straps go on from here
    ], ease=lambda p: 2.8 + 1.1*s(1290, 1340, p[..., 1]) + 2.*s(72, 92, abs(p[..., 0]))*s(1200, 1240, p[..., 1]), cols=88)
    for n in (0, 2):
        fit.edges[n] = whole(fit, fit.edges[n])
    return FittedCloth(fit)


# Half the width of the olive panel, at the front and at the back.
FRONT = flow((1110, 56), (1150, 61), (1185, 74), (1215, 89), (1245, 103), (1280, 116), (1350, 126))
BACK = flow((1110, 92), (1150, 84), (1185, 74), (1215, 63), (1245, 52), (1280, 46), (1350, 44))


def jersey(x, y, z):
    """Two-way stretch: a dense knit in front and at the back, open mesh at the sides and a piping between them."""
    u = abs(x)
    side = u-BACK(y)-(FRONT(y)-BACK(y))*s(-24, 24, z)+30*s(26, 0, abs(z))
    d = evenly(side, x, y, z, 10.)
    flank = s(-.5, .5, d)
    around = np.where(u > 60, z-x, x)
    colour = np.tile(k.rgb(OLIVE).astype('f8'), (*x.shape, 1))
    rib = np.cos(around*TAU/2.6)
    colour *= (1+.035*rib+.035*noise(x, y, 2))[..., None]
    mix(colour, SHADE, flank)
    hole = np.hypot((around+2.2*(np.floor(y/3.8) % 2)) % 4.4-2.2, y % 3.8-1.9)
    mesh = s(8, 16, d)*s(1.5, .8, hole)
    colour *= (1-.45*mesh)[..., None]
    # Piping, and a flat seam on either side of it.
    pipe = s(1.7, 1., abs(d))
    mix(colour, LINE, .95*pipe)
    near = np.minimum(abs(d-4.6), abs(d+4.6))
    stitch = s(.75, .35, near)*s(-.35, .3, np.cos((y+.6*around)*TAU/3.4))
    mix(colour, LINE, .55*stitch)
    # Tension runs from the band and the armholes to the fullest point. Nothing shines in the middle.
    t = (y-1152)+.20*(u-40)+.0018*(u-48)**2
    pull = s(6, 46, u)*s(150, 70, u)*s(1222, 1160, y)*s(1138, 1150, y)
    height = pull*(.95*np.sin(t*.27)+.5*np.sin(t*.42+.05*x))
    arm = s(1196, 1222, y)*s(1290, 1262, y)*s(52, 84, u)*(z > 20)
    height += .7*arm*np.sin((y+1.15*u)*.17)
    centre = s(34, 8, u)*s(1160, 1190, y)*s(1284, 1240, y)*(z > 30)
    height += .5*centre*np.sin(y*.20+.9*np.cos(x*.07))
    height += .9*pipe+.45*stitch-.35*mesh-.5*s(4., 1.5, abs(d))*(1-pipe)
    colour *= (1-.11*s(1168, 1148, y)-.10*s(5, 2, abs(d))*(1-pipe))[..., None]
    return colour, np.full(x.shape, TWILL, 'u1'), np.full(x.shape, CLOTH, 'u1'), height


def elastic(x, y, a, b):
    """The underband: soft ribs, a brushed edge and a woven line."""
    edge = np.minimum(y, b-y)
    colour = np.tile(k.rgb(SHADE).astype('f8'), (*x.shape, 1))
    rib = np.cos(y*TAU/3.1)*s(2.5, 4., edge)
    colour *= (1+.06*rib+.04*noise(x, y, 7))[..., None]
    mix(colour, LINE, .85*s(1., .5, abs(y-3.)))
    loops = s(-.2, .5, np.cos(x*TAU/2.4))*s(1.8, .9, edge)
    return colour, np.full(x.shape, TWILL, 'u1'), np.full(x.shape, NYLON, 'u1'), .42*rib+.3*loops+1.*s(0, 2.4, edge)


def tiles(f):
    f.tile('band', (1252, 1300, 230, 60), (108, 28), elastic)
    f.tile('bind', (1492, 1300, 200, 34), (120, 14), band(SHADE, thread='6c7453', inset=3.))
    f.tile('waist', (1702, 1300, 230, 64), (140, 38), ribbed(PANEL, pitch=4.))
    f.tile('hem', (1252, 1370, 230, 36), (150, 12), band(LINE, sewn=False))
    f.tile('yoke', (1862, 1370, 170, 62), (110, 36), band(OLIVE, sewn=False))
    f.tile('strap', (1492, 1370, 170, 62), (110, 38), webbing('2c2f26'))
    f.tile('welt', (1702, 1374, 150, 44), (88, 20), bordered(PANEL, thread=LINE, double=False, kind=NYLON))


def charts(f, top):
    boxes = {}
    for i, name in enumerate(('right', 'left')):
        boxes[name+'Leg'] = (8+620*i, 8, 606, 190)
        boxes[name+'Hip'] = (8+620*i, 210, 606, 260)
    # The side seam opens towards the hem: a notch of mesh with a piping on both edges, as running shorts have it.
    gap = lambda r, mm: 17*np.sqrt(np.maximum(0, 1-r*mm[1]/46.))-1.
    off = lambda c, mm: abs((c-9.2)*mm[0])
    notch = lambda r, c, mm: s(.5, -.5, off(c, mm)-gap(r, mm))*(r*mm[1] < 46)
    piping = lambda r, c, mm: s(1.9, 1.2, abs(off(c, mm)-np.maximum(0, gap(r, mm))))*(r*mm[1] < 47)

    def gathers(r, c, mm):
        """The elastic of the waist draws the cloth together, the thighs pull it smooth again."""
        x = c*mm[0]
        return .9*s(5.5, 9.5, r)*np.sin(x*.36+.9*np.sin(x*.07))*(.7+.3*np.sin(x*.11+1.))
    for name in f.pants.low.charts:
        hip = 'Hip' in name
        side = col(9.2, stitch=(4., -4.))
        seams = [side, col(0., stitch=(), groove=.6)] if hip else [(lambda r, c, mm: np.where(r*mm[1] > 46, (c-9.2)*mm[0], 99.), side[1], side[2]), col(22.5, stitch=(4.,))]
        areas = [] if hip else [(notch, PANEL, None, None), (piping, LINE, None, None)]
        put(f, name, f.pants, boxes[name], paint_cloth(SHORTS, seams, kind=NYLON, areas=areas, seed=len(name)*3, thread='7d8463',
                                                      relief=gathers if hip else None))
    f.fitted('top', (8, 490, 1232, 560), top, top.where(jersey))


def dress(f, m, top, cords):
    t, pants = f.t, f.pants
    tiles(f)
    charts(f, top)
    for n, style in ((0, dict(smooth=14)), (2, dict(step=7.5, repeat=10))):
        for line, closed in top.fit.edges[n]:
            f.bind('bind', top, line, closed, span=9., lift=1.7, under=1.8, below=1347, **style)
    start = 1119 + 4*s(40, -60, top.fit.p[4, :, 2])
    wrap(f, top.fit, 'band', start, 28, 11, (-3.5, .9, 2.1, 2.4, 2.1, .9, -.5))
    shoulder(f, m, top, 'yoke', 'bind', 0, 2)
    for side, name in SIDE:
        leg, hip = pants.surf(name+'Leg'), pants.surf(name+'Hip')
        # A point on every column of the cloth, so that it never comes through.
        cols = np.linspace(0, leg.p.shape[1]-1, 2*leg.p.shape[1]-1)
        p, n, load = leg.at(0*cols, cols)
        f.binding('hem', p, n, load, leg.at(0*cols+1, cols)[0]-p, 5.5, 12, 1.9, 2.)
        line, out, load = hip.at(np.linspace(7.8, 3., 9), np.linspace(4.6, 6.6, 9))
        f.strip('welt', line+out*1.2, out, load, 11, 8, lift=(-1.5, .8, 1.2, 1.2, .8, -1.5))
    belt(f, pants, 10., 31, 'waist', 'leftHip', 'rightHip', OUTER)
    drawcord(f, pants, 10., cords, CREAM)
    pouch(t, '464839', k.INK)
    leg_ring(f, 'strap', -1, 774, 25)
    leg_ring(f, 'strap', -1, 730, 20)
    feet.tiles(f, feet.Runner(), (8, 1450, 1500))
    f.tile('sock', (1520, 1450, 420, 220), (180, 96), feet.knitted(CREAM, ((LINE, .80, 1.6), (LINE, .86, 1.6))))
    feet.shins(f, 190., 876.)
    feet.socks(f, 'sock', 208.)
    feet.shoes(f, feet.Runner())


def sew(t):
    m = pat.Mannequin(t.form, t.pos, bare=True)
    top = racer(m)
    a, wa, pa, low_a = pat.fall_legs(m, Shorts())
    a_ = pat.seat(pat.calm(a, pat.level(a, w.unskin(pa, wa, m.pose), 0.)), 6., 12., 3., 9.)
    # The hem rises at the sides.
    x, y, z = a_.T
    ax, az = pat.leg_axis(y)
    a_[:, 1] += 17*np.exp(-((np.arctan2(abs(x)-ax, z-az)-np.pi/2)/.55)**2)*s(882, 818, y)
    cords = pat.Strands(t.form, a_, (.085,), (1004., 974., 942.), CORD, (1006, 998), sewn=False)
    pants = Garment(a, a_, wa, low_a)
    f = Finish(t, pants, pants)
    f.strands = cords
    conceal(t, m, [(top, 12.), (pants, 12.)], 150., False, lambda x, y, z: y > 1338, WAIST, top.fit)
    waist(t, m, *WAIST, 830.)
    # Nobody sees her body inside the shorts, and there it would come through when she lifts a leg.
    y = t.pos[t.form.tri, 1]
    t.covered |= (y.max(1) > 850) & (y.max(1) < 1004) & (t.form.arm[t.form.tri].max(1) < .3)
    dress(f, m, top, cords)
    return f
