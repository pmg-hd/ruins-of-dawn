"""The town look: jeans with turn-ups, a tucked cotton shirt and an open overshirt with rolled sleeves."""
import numpy as np

import kaia_clothes as k
import kaia_patterns as pat
import kaia_sew as w
from kaia_clothes import SIDE, TAU, curve, s, unit
from kaia_finish import (CLOTH, HIDE, TWILL, WAX, Finish, FittedCloth, Garment, Surf, band, belt, bordered, buckle,
                         case_straps, col, collar, conceal, laces, leather, neckline, noise, paint_cloth, put, row,
                         turn_up, watch, webbing)
from kaia_patterns import BACK, FRONT, OUTER, UNDER

INDIGO, FADED, PALE, GOLD = '35506f', '7593ae', 'a5b7c6', 'c9924c'
OLIVE, MOSS, KHAKI = '64714b', '4c5838', 'b9ae7c'
MILK, EDGE = 'f3ecdd', 'e2d8c4'
SWAY = .62, 1.05, 1.60, 2.25, 2.85
BENDS = 1050., 1014., 976.
SWING = dict(stiffness=70., damping=8., gravity=9.8, radius=.035, air=.85, limit=.60, carry=.90)


class Jeans(pat.Legs):
    hem, rows = 128., 52
    waist, band = 1022., 10
    wide = ((690, 124), (728, 133), (780, 142), (880, 144))
    slim = ((128, 41), (214, 43), (300, 50), (420, 58), (571, 59), (700, 70), (880, 78))
    most = (128, 43), (214, 46), (262, 52), (300, 300)
    pinned = 100., 1010.
    ankle = None

    def room(self, y):
        # The shirt is tucked in at the top.
        return 4 + 4*s(945, 975, y)

    def bag(self, y):
        return 4.5 + 2*s(90, 0, abs(y-571)) - 2*s(640, 820, y)

    def slack(self, y, up):
        return 1 + up*(.05*s(330, 210, y) + .07*s(110, 20, abs(y-565)) + .02*s(760, 860, y) + .01)


class Overshirt(pat.Top):
    hem, rows, belt = 966., 23, None
    open = True
    hull, pressure, gravity, room = .75, 0., 5., 6.
    above = 14., 4.
    end, arm_rows, cuff = 402., 23, None

    def ease(self, y):
        return curve(y, (966, 24), (1020, 19), (1075, 24), (1150, 18), (1250, 13))

    def opening(self, y):
        return curve(y, (930, 74), (1120, 64), (1246, 66), (1322, 62), (1360, 54), (1400, 52))

    def girth(self, x):
        return curve(x, (132, 70), (200, 60), (330, 54), (402, 51))

    def slack(self, y, up):
        return 1 + up*.03

    def sleeve_slack(self, x, along):
        return 1 + along*(.06 + .08*s(75, 0, abs(x-327)))


def tee(m):
    """Cotton that follows her and folds over the belt."""
    ease = lambda p: 2.5 + 5*s(1125, 1055, p[..., 1])*s(1010, 1034, p[..., 1])
    arm = lambda y: curve(y, (1246, 150), (1280, 134), (1307, 116), (1330, 100), (1369, 84), (1400, 74))
    return FittedCloth(pat.Fitted(m, 999, 1395, [
        lambda x, y, z, a: 1302 + .0125*x**2 + 40*s(45, -5, z) - y,
        lambda x, y, z, a: arm(y)-abs(x),
        lambda x, y, z, a: 1352-y,        # the rest lies under the overshirt
    ], ease=ease))


def tiles(f):
    f.tile('turn', (8, 1772, 190, 74), (120, 40), denim_back)
    f.tile('pocket', (208, 1772, 150, 160), (88, 96), jean_pocket)
    f.tile('loop', (368, 1772, 40, 110), (13, 44), bordered(INDIGO, inset=3., thread=GOLD, double=False, shown=.8))
    f.tile('cuff', (418, 1772, 190, 90), (110, 44), band(MOSS, thread=KHAKI))
    f.tile('facing', (618, 1772, 230, 52), (150, 28), band(OLIVE, thread=KHAKI, inset=3.5))
    f.tile('hem', (618, 1834, 230, 40), (150, 20), band(OLIVE, thread=KHAKI, inset=3.5))
    f.tile('collar', (858, 1772, 250, 130), (150, 74), band(MOSS, thread=KHAKI, inset=5.))
    f.tile('chest', (8, 1856, 150, 160), (84, 92), bordered(OLIVE, thread=KHAKI, pleat=True, seed=2))
    f.tile('flap', (168, 1942, 180, 84), (90, 40), bordered(MOSS, thread=KHAKI, seed=5))
    f.tile('belt', (368, 1892, 230, 56), (150, 34), leather('5a3b26', 'b78a55'))
    f.tile('strap', (368, 1958, 170, 62), (110, 38), webbing('2f2a25'))
    f.tile('rib', (618, 1884, 200, 40), (120, 12), cotton_rib)
    f.tile('patch', (858, 1912, 110, 80), (52, 36), bordered('9b6a3f', thread='d9b27a', kind=HIDE, alpha=WAX, double=False))


def cotton_rib(x, y, a, b):
    wave = np.sin(x*TAU/3.2)
    colour = np.tile(k.rgb(EDGE).astype('f8'), (*x.shape, 1))*(1+.05*wave)[..., None]
    return colour, np.full(x.shape, TWILL, 'u1'), np.full(x.shape, CLOTH, 'u1'), .5*wave + .8*s(0, 1.5, np.minimum(y, b-y))


def denim_back(x, y, a, b):
    """The pale reverse of the cloth, with its seam."""
    edge = np.minimum(y, b-y)
    twill = np.sin((x+y)*2.1)
    colour = np.tile(k.rgb(PALE).astype('f8'), (*x.shape, 1))*(1 + .05*twill + .05*noise(x*2, y*2, 3) - .22*s(3, 0, edge))[..., None]
    dash = s(-.2, .3, np.cos(x*(TAU/4.6)))
    colour += (k.rgb(GOLD)-colour)*(.7*s(1.1, .5, abs(edge-6))*dash)[..., None]
    return colour, np.full(x.shape, TWILL, 'u1'), np.full(x.shape, CLOTH, 'u1'), 1.2*s(0, 3, edge) + np.exp(-((edge-6)/.9)**2)*(.8*dash-.6) + .5*noise(x*3, y*3, 1)


def jean_pocket(x, y, a, b):
    colour, alpha, kind, height = bordered(INDIGO, inset=3.5, thread=GOLD, shown=.85)(x, y, a, b)
    # The curved stitching across a back pocket.
    for lift in (0, 5):
        d = y - (b*.46 + lift + 9*np.cos((x/a-.5)*TAU)*.8)
        dash = s(-.2, .3, np.cos(x*(TAU/4.6)))
        colour = colour + (k.rgb(GOLD)-colour)*(.85*s(1.1, .5, abs(d))*dash)[..., None]
        height = height + np.exp(-(d/.8)**2)*(.8*dash-.5)
    fade = s(.75, .1, np.hypot(x/a-.5, y/b-.45)*1.4)*.28
    return colour + (k.rgb(FADED)-colour)*fade[..., None], alpha, kind, height


def charts(f, shirt):
    boxes = {}
    for i, name in enumerate(('right', 'left')):
        boxes[name+'Leg'] = (8+620*i, 8, 606, 985)
        boxes[name+'Body'] = (1252, 8+435*i, 720, 425)
        boxes[name+'Sleeve'] = (8+556*i, 1006, 546, 440)
        boxes[name+'Front'] = (1252+300*i, 880, 290, 262)
        boxes[name+'Back'] = (1252+300*i, 1154, 290, 262)
        boxes[name+'Hip'] = (8+410*i, 1460, 400, 150)
    gold = dict(stitch=(4., 8.))
    wash = lambda r, c, mm: .55*s(5.2, 0, abs(c-2.8-.02*(r-34)))*(s(13, 0, abs(r-41)) + .7*s(7, 0, abs(r-30)))
    seat = lambda r, c, mm: .40*s(4.2, 0, abs(c-14.))*s(11, 0, abs(r-46))
    whiskers = lambda r, c, mm: .34*s(.55, .1, abs(np.sin((r-.55*c)*1.05)))*s(7, 2, c)*s(42, 47, r)
    shin = lambda r, c, mm: .28*s(6, 0, abs(c-2.8))*s(28, 12, r)
    fly = lambda r, c, mm: np.where(r < 2.2, 30., (c-1.7)*mm[0])
    slash = lambda r, c, mm: (r-9.5+.48*(c-3.2)+.05*(c-3.2)**2)*mm[1]
    seams = {
        'Leg': [col(9.2, **gold), col(22.5, stitch=(3.,))],
        'Hip': [(slash, lambda r, c, mm: c*mm[0].mean(), dict(stitch=(4., 8.), inside=lambda r, c, mm: s(3., 3.3, c)*s(9.1, 8.8, c))), col(9.2, **gold),
                (fly, lambda r, c, mm: r*mm[1].mean(), dict(stitch=(0., 4.), groove=.3, pucker=.3)), col(0., stitch=()), col(OUTER-1., **gold, groove=.25, pucker=.3), row(8.4, stitch=(3., -3.)),
                ((lambda r, c, mm: (r-3.2-.25*(c-11))*mm[1]), lambda r, c, mm: c*mm[0].mean(), dict(stitch=(4.,), inside=lambda r, c, mm: s(9.3, 9.6, c)))],
        'Body': [col(FRONT+UNDER/2, stitch=(4., 8.)), col(FRONT+UNDER+BACK*.55, stitch=(4.,))],
        'Front': [], 'Back': [row(4.4, stitch=(3.5, 8.))],
        'Sleeve': [row(0., stitch=(4., 8.)), col(4., stitch=(4.,))],
    }
    areas = {'Leg': [(wash, FADED, None, None), (seat, FADED, None, None), (shin, FADED, None, None), (whiskers, PALE, None, None)],
             'Hip': [(lambda r, c, mm: .30*s(5, 0, abs(c-14))*s(8, 1, r), FADED, None, None)]}
    thin = {'Leg': ((5, 24), (36, 50)), 'Sleeve': ((3, 9),)}
    for garment, base, thread in ((f.pants, INDIGO, GOLD), (f.coat, OLIVE, KHAKI)):
        for name in garment.low.charts:
            kind = name.replace('left', '').replace('right', '')
            put(f, name, garment, boxes[name], paint_cloth(base, seams[kind], areas=areas.get(kind, ()), seed=len(name)*3, thread=thread), thin.get(kind, ()))

    def cotton(x, y, z):
        # Soft folds rise from the belt and hang from the chest.
        a = np.arctan2(x, z-20)
        low = s(1130, 1040, y)
        fold = low*(1.5*np.sin(a*17+.02*y)+1.1*np.sin(a*29-.035*y+1)) + 1.1*s(1120, 1180, y)*s(1235, 1190, y)*np.sin(abs(x)*.09-y*.055)
        colour = np.tile(k.rgb(MILK).astype('f8'), (*x.shape, 1))*(1+.018*noise(x, y, 2)+.02*fold*low)[..., None]
        return colour, np.full(x.shape, TWILL, 'u1'), np.full(x.shape, CLOTH, 'u1'), fold
    f.fitted('tee', (1252, 1430, 780, 330), shirt, shirt.where(cotton))


def dress(f, shirt):
    t, coat, pants = f.t, f.coat, f.pants
    tiles(f)
    charts(f, shirt)
    for line, closed in shirt.fit.edges[0]:
        if shirt.fit.at(line)[0][:, 2].mean() < 20:
            continue                       # the back of the neck is out of sight
        f.bind('rib', shirt, line, closed, span=11., repeat=10, lift=1.2, under=1.5)
    path, load = neckline(coat, 8)
    collar(f, 'collar', path, load, 20., 42., points=18., over=coat)
    hips = {}
    for side, name in SIDE:
        body, front, arm = coat.surf(name+'Body'), coat.surf(name+'Front'), coat.surf(name+'Sleeve')
        half = Surf(body.p[:, :FRONT], body.n[:, :FRONT], body.w[:, :FRONT]).above(front)
        rows = len(half.p)-1
        # Front edge with its buttons, hem and the rolled sleeves.
        at = np.linspace(.35, rows-4.2, 33)
        p, n, load = half.at(at, 0.)
        f.binding('facing', p, n, load, half.at(at, 1.)[0]-p, 24., 8, 1.7, 1.6)
        for r in np.linspace(2.2, rows-8, 6):
            p, n, load = half.at(r, 1.05)
            button(t, p+n*2.6, n, load, 'd9c79a' if side > 0 else '3b432c')
        cols = np.linspace(0, FRONT+UNDER+BACK-1, 29)
        p, n, load = body.at(np.zeros(29), cols)
        f.binding('hem', p, n, load, body.at(np.ones(29), cols)[0]-p, 16., 9, 1.6, 1.8)
        turn_up(f, arm, arm.p.shape[0]-1, 44., 'cuff', 3.)
        f.patch('chest', front, (5.8, .35), (4., 11.6), 1.8, 1.4)
        f.patch('flap', front, (6.2, 4.), (3.8, 11.8), 3.4, .9, (5, 9), arch=-.25)
        p, n, load = front.at(4.3, 7.8)
        button(t, p+n*5.2, n, load, 'd9c79a')
        # Jeans: turn-ups, back pockets and the loops for the belt.
        leg = pants.surf(name+'Leg')
        turn_up(f, leg, 0, 40., 'turn', 2.5)
        hip = pants.surf(name+'Hip')
        whole = Surf(leg.p[:, :OUTER], leg.n[:, :OUTER], leg.w[:, :OUTER]).above(hip)
        hips[name] = whole
        top = len(leg.p)-1
        f.patch('pocket', whole, (top+5.6, top-.9), (12.3, 16.6), 2.4, 1.4, (11, 11))
    buckle_at = belt(f, pants, 8.2, 31, 'belt', 'leftHip', 'rightHip', OUTER)
    buckle(t, *buckle_at, metal='b8a77c', dark='3d2a1d')
    for name, u in hips.items():
        top = len(u.p)-1
        for c in (4., 10.5, 16.2):
            f.patch('loop', u, (top+.1, top-3.1), (c-.45, c+.45), 6.5, .8, (7, 4))
    f.patch('patch', hips['right'], (top-.1, top-2.6), (13.2, 15.6), 1.6, .6, (5, 5))
    case_straps(f, pants.surf('rightLeg'), Jeans())
    laces(t, k.MILK)
    watch(t, '3c2a1e', k.MILK)
    # A leather cuff on the other wrist.
    t.turned((0, 1339, 13), [(-499, 15, 23), (-501, 20, 28), (-533, 20, 28), (-535, 15, 23)], 'rightLowerArm', '5a3b26', WAX, axis=0)
    for x in (-508, -526):
        t.turned((0, 1339, 13), [(x-2, 20.2, 28.2), (x, 21.6, 29.6), (x+2, 20.2, 28.2)], 'rightLowerArm', 'b78a55', TWILL, axis=0)


def button(t, p, n, load, colour):
    a = unit(np.cross(n, (0, 1, .1)))
    b = np.cross(n, a)
    ring = np.arange(8)*(TAU/8)
    disc = np.array([[p + n*h + (a*np.cos(g)+b*np.sin(g))*r for g in ring] for h, r in ((-1.5, 5.4), (1.2, 5.4), (1.6, 4.4), (.8, 3.4), (.8, .01))])
    t.grid(disc, load, colour, WAX, outward=np.broadcast_to(n, disc.shape)+(disc-p)*.1, width=.25)


def sew(t):
    m = pat.Mannequin(t.form, t.pos)
    shirt = tee(m)
    bare = pat.Mannequin(t.form, t.pos, bare=True)
    a, wa, pa, low_a = pat.fall_legs(bare, Jeans())
    a_ = pat.seat(pat.calm(a, pat.level(a, w.unskin(pa, wa, m.pose))), 4., 11., 4., 9.)
    pa = w.skin(a_, wa, m.pose)
    under = w.skin(shirt.p, shirt.w, m.pose)
    b, wb, pb, low_b = pat.fall_top(m, Overshirt(), [(shirt.fit.faces, under, 4.), (a, pa, 4. + 10*s(36, 20, abs(a.p[:, 1]-1007)))])
    b_ = w.unskin(pb, wb, m.pose)
    strands = pat.Strands(t.form, b_, SWAY, BENDS, SWING, (1050, 1018))
    f = Finish(t, Garment(b, b_, strands.hang(b_, wb), low_b), Garment(a, a_, wa, low_a))
    f.strands = strands
    conceal(t, m, [(shirt, 16.), (f.pants, 16.), (f.coat, 60.)], 150., True,
            lambda x, y, z: (y > 1296) & (abs(x) < 72) & (z > -5))
    pat.hide_hips(t, 200, 1045)
    dress(f, shirt)
    return f
