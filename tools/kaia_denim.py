"""The town look: jeans with turn-ups, a tucked cotton shirt and an open bomber jacket with ribbed edges."""
import numpy as np
from scipy.ndimage import gaussian_filter1d

import kaia_clothes as k
import kaia_patterns as pat
import kaia_sew as w
import kaia_shoes as feet
from kaia_clothes import SIDE, TAU, curve, s
from kaia_finish import (CLOTH, HIDE, NYLON, TWILL, WAX, Finish, FittedCloth, Garment, Surf, belt, bends, bordered,
                         buckle, case_straps, col, collar, conceal, creases, leather, neckline, noise, paint_cloth, put,
                         ribbed, row, stacked, turn_up, watch, webbing, wristband, zipper)
from kaia_patterns import FRONT, OUTER, UNDER

INDIGO, FADED, PALE, GOLD = '35506f', '7593ae', 'a5b7c6', 'c9924c'
OLIVE, MOSS, KHAKI = '64714b', '434e31', '8f9a68'
MILK, EDGE = 'f3ecdd', 'e2d8c4'
HEM = 40.                          # ribbing at the lower edge of the jacket
SWAY = .62, 1.05, 1.60, 2.25, 2.85
BENDS = 1140., 1092., 1040.
SWING = dict(stiffness=95., damping=9., gravity=9.8, radius=.03, air=.85, limit=.35, carry=.92)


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


class Bomber(pat.Top):
    hem, rows, belt = 1024., 20, 1040.
    open = True
    hull, pressure, gravity, room = .8, 1.5, 5., 6.
    above = 14., 4.
    end, arm_rows, cuff = 424., 24, 47.
    wrist, wrist_at = (43., 45.), (1339., 11.)

    def ease(self, y):
        return curve(y, (1024, 12), (1060, 20), (1100, 27), (1150, 23), (1250, 14))

    def opening(self, y):
        return curve(y, (980, 70), (1120, 68), (1246, 67), (1322, 62), (1360, 54), (1400, 52))

    def girth(self, x):
        return curve(x, (132, 72), (200, 62), (330, 56), (400, 53), (424, 50))

    def slack(self, y, up):
        # Long enough to fall over the ribbing, which holds it close.
        return 1 + up*(.03 + .13*s(1180, 1090, y)*s(1060, 1076, y)) - (1-up)*.13*s(30, 17, abs(y-self.belt))

    def sleeve_slack(self, x, along):
        # Pushed up: it gathers over the forearm.
        return 1 + along*(.06 + .08*s(75, 0, abs(x-327)) + .13*s(345, 400, x))


def tee(m):
    """Cotton that follows her and folds over the belt."""
    ease = lambda p: 2.5 + 5*s(1125, 1055, p[..., 1])*s(1010, 1034, p[..., 1])
    # Cut deep under the arms, where the jacket hides it and would let it through as she aims.
    arm = lambda y: curve(y, (1195, 150), (1222, 118), (1250, 104), (1280, 100), (1307, 98), (1330, 94), (1369, 84), (1400, 74))
    return FittedCloth(pat.Fitted(m, 999, 1395, [
        lambda x, y, z, a: 1302 + .0125*x**2 + 40*s(45, -5, z) - y,
        lambda x, y, z, a: arm(y)-abs(x),
        lambda x, y, z, a: 1352-y,        # the rest lies under the jacket
    ], ease=ease))


def tiles(f):
    f.tile('turn', (8, 1772, 190, 74), (120, 40), denim_back)
    f.tile('pocket', (208, 1772, 150, 160), (88, 96), jean_pocket)
    f.tile('loop', (368, 1772, 40, 110), (13, 44), bordered(INDIGO, inset=3., thread=GOLD, double=False, shown=.8))
    f.tile('cuff', (418, 1772, 190, 90), (110, 46), ribbed(MOSS))
    f.tile('zip', (618, 1772, 230, 44), (140, 20), zipper(MOSS, KHAKI, 'c8b27a'))
    f.tile('collar', (858, 1772, 250, 110), (140, 56), ribbed(MOSS, pitch=4.6))
    f.tile('welt', (8, 1856, 180, 44), (100, 22), bordered(MOSS, thread=KHAKI, double=False, kind=NYLON))
    f.tile('arm', (8, 1910, 130, 124), (66, 62), bordered(OLIVE, thread=KHAKI, seed=5, kind=NYLON))
    f.tile('tape', (618, 1826, 230, 30), (90, 11), metal_zip)
    f.tile('belt', (368, 1892, 230, 56), (150, 34), leather('5a3b26', 'b78a55'))
    f.tile('strap', (368, 1958, 170, 62), (110, 38), webbing('2f2a25'))
    f.tile('rib', (618, 1884, 200, 40), (120, 12), cotton_rib)
    f.tile('patch', (858, 1912, 110, 80), (52, 36), bordered('9b6a3f', thread='d9b27a', kind=HIDE, alpha=WAX, double=False))


def metal_zip(x, y, a, b):
    """A closed zip between two strips of tape."""
    colour = np.tile(k.rgb(MOSS).astype('f8'), (*x.shape, 1))
    d = abs(y-b/2)
    teeth = s(2.1, 1.5, d)*s(-.4, .2, np.cos(x*TAU/3.2+np.pi*(y > b/2)))
    colour += (k.rgb('c8b27a')-colour)*teeth[..., None]
    return colour, np.where(teeth > .5, WAX, TWILL).astype('u1'), np.full(x.shape, NYLON, 'u1'), .9*teeth+.5*s(0, 1.5, np.minimum(y, b-y))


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
        boxes[name+'Body'] = (1252, 8+312*i, 720, 302)
        boxes[name+'Sleeve'] = (8+556*i, 1006, 546, 440)
        boxes[name+'Front'] = (1252+300*i, 634, 290, 262)
        boxes[name+'Back'] = (1252+300*i, 908, 290, 262)
        boxes[name+'Hip'] = (8+410*i, 1460, 400, 150)
    gold = dict(stitch=(4., 8.))
    # Worn at the thigh, the knee and along the folds.
    legs = creases(bends(29.9, 51., pat.ROUND, .8)+stacked(pat.ROUND, 14.7, 2.6, 5, seed=3), pat.ROUND)
    wash = lambda r, c, mm: .50*s(6.5, 0, abs(c-2.8-.02*(r-34)))*(s(13, 0, abs(r-41)) + .7*s(8, 0, abs(r-30)))
    seat = lambda r, c, mm: .30*s(4.2, 0, abs(c-14.))*s(11, 0, abs(r-46))
    worn = lambda r, c, mm: s(.5, 2.4, legs(r, c, mm))*.34
    shin = lambda r, c, mm: .24*s(6, 0, abs(c-2.8))*s(28, 12, r)
    fly = lambda r, c, mm: np.where(r < 2.2, 30., (c-1.7)*mm[0])
    slash = lambda r, c, mm: (r-9.5+.48*(c-3.2)+.05*(c-3.2)**2)*mm[1]
    seams = {
        'Leg': [col(9.2, **gold), col(22.5, stitch=(3.,))],
        'Hip': [(slash, lambda r, c, mm: c*mm[0].mean(), dict(stitch=(4., 8.), inside=lambda r, c, mm: s(3., 3.3, c)*s(9.1, 8.8, c))), col(9.2, **gold),
                (fly, lambda r, c, mm: r*mm[1].mean(), dict(stitch=(0., 4.), groove=.3, pucker=.3)), col(0., stitch=()), col(OUTER-1., **gold, groove=.25, pucker=.3), row(8.4, stitch=(3., -3.)),
                ((lambda r, c, mm: (r-3.2-.25*(c-11))*mm[1]), lambda r, c, mm: c*mm[0].mean(), dict(stitch=(4.,), inside=lambda r, c, mm: s(9.3, 9.6, c)))],
        'Body': [(lambda r, c, mm: np.where(r*mm[1] > HEM, (c-FRONT-UNDER/2)*mm[0], 99.), lambda r, c, mm: r*mm[1].mean(), dict(stitch=(4.,)))],
        'Front': [], 'Back': [row(4.4, stitch=(3.5, 8.))],
        'Sleeve': [row(0., stitch=(4., 8.)), col(4., stitch=(4.,))],
    }
    areas = {'Leg': [(wash, FADED, None, None), (seat, FADED, None, None), (shin, FADED, None, None), (worn, PALE, None, None)],
             'Hip': [(lambda r, c, mm: .30*s(5, 0, abs(c-14))*s(8, 1, r), FADED, None, None)],
             'Body': [(lambda r, c, mm: s(HEM+.6, HEM-.6, r*mm[1]), MOSS, CLOTH, TWILL)]}
    thin = {'Leg': ((5, 24), (36, 50)), 'Sleeve': ((3, 9),)}

    def ribs(r, c, mm):
        """Ribbing below, and the gathers it makes in the cloth above."""
        y, x = r*mm[1]-HEM, c*mm[0]
        return s(1, -2, y)*(.6*np.cos(x*TAU/4.6)-.8) + .9*s(0, 4, y)*s(48, 6, y)*np.sin(x*.30+1.1*np.sin(x*.06)+y*.02)
    relief = {'Leg': legs, 'Body': ribs}
    for garment, base, thread, yarn, shade in ((f.pants, INDIGO, GOLD, CLOTH, .18), (f.coat, OLIVE, KHAKI, NYLON, .10)):
        for name in garment.low.charts:
            kind = name.replace('left', '').replace('right', '')
            put(f, name, garment, boxes[name], paint_cloth(base, seams[kind], kind=yarn, areas=areas.get(kind, ()), seed=len(name)*3, thread=thread,
                                                           relief=relief.get(kind), shade=shade), thin.get(kind, ()))

    def cotton(x, y, z):
        # Soft folds rise from the belt and hang from the chest.
        a = np.arctan2(x, z-20)
        low = s(1130, 1040, y)
        fold = low*(2.1*np.sin(a*15+.02*y)+1.4*np.sin(a*26-.035*y+1)) + 1.1*s(1120, 1180, y)*s(1235, 1190, y)*np.sin(abs(x)*.09-y*.055)
        colour = np.tile(k.rgb(MILK).astype('f8'), (*x.shape, 1))*(1+.018*noise(x, y, 2)+.02*fold*low)[..., None]
        return colour, np.full(x.shape, TWILL, 'u1'), np.full(x.shape, CLOTH, 'u1'), fold
    f.fitted('tee', (1252, 1182, 780, 340), shirt, shirt.where(cotton))


def dress(f, shirt):
    t, coat, pants = f.t, f.coat, f.pants
    tiles(f)
    charts(f, shirt)
    for line, closed in shirt.fit.edges[0]:
        if shirt.fit.at(line)[0][:, 2].mean() < 20:
            continue                       # the back of the neck is out of sight
        f.bind('rib', shirt, line, closed, span=11., repeat=10, lift=1.2, under=1.5)
    path, load = neckline(coat, 9)
    collar(f, 'collar', path, load, 31., lean=(.16, .06))
    hips = {}
    for side, name in SIDE:
        body, front, arm = coat.surf(name+'Body'), coat.surf(name+'Front'), coat.surf(name+'Sleeve')
        half = Surf(body.p[:, :FRONT], body.n[:, :FRONT], body.w[:, :FRONT]).above(front)
        rows = len(half.p)-1
        # Front edge with its zip, and ribbing on the forearms.
        at = np.linspace(.2, rows-3.1, 29)
        p, n, load = half.at(at, 0.)
        f.binding('zip', p, n, load, half.at(at, 1.)[0]-p, 15., 8, 2.4, 1.4)
        wristband(f, arm, side, arm.p.shape[0]-1.4, 'cuff', forearm=452.)
        # A slanted pocket on each side, and a small one with a zip on her left arm.
        line, out, load = body.at(np.linspace(5.4, 12.2, 9), np.linspace(10.6, 7.4, 9))
        f.strip('welt', line+out*1.5, out, load, 15, 8, lift=(-1.5, .8, 1.4, 1.4, .8, -1.5))
        if side > 0:
            f.patch('arm', arm, (4.6, 9.4), (15.6, 21.2), 2.4, .9, (8, 10))
            line, out, load = arm.at(np.linspace(5.6, 8.4, 7), np.linspace(16.6, 16.6, 7))
            f.strip('tape', line+out*4., out, load, 9, 6, lift=(-1.5, .3, .6, .6, .3, -1.5))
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
    shoe = feet.Canvas()
    feet.tiles(f, shoe, (1130, 1540, 905))
    feet.shins(f, 64., 176.)
    feet.barefoot(t)
    feet.shoes(f, shoe)
    watch(t, '3c2a1e', k.MILK)
    # A leather cuff on the other wrist.
    t.turned((0, 1339, 13), [(-499, 15, 23), (-501, 20, 28), (-533, 20, 28), (-535, 15, 23)], 'rightLowerArm', '5a3b26', WAX, axis=0)
    for x in (-508, -526):
        t.turned((0, 1339, 13), [(x-2, 20.2, 28.2), (x, 21.6, 29.6), (x+2, 20.2, 28.2)], 'rightLowerArm', 'b78a55', TWILL, axis=0)


def sew(t):
    m = pat.Mannequin(t.form, t.pos)
    shirt = tee(m)
    bare = pat.Mannequin(t.form, t.pos, bare=True)
    a, wa, pa, low_a = pat.fall_legs(bare, Jeans())
    a_ = pat.seat(pat.calm(a, pat.level(a, w.unskin(pa, wa, m.pose))), 4., 11., 4., 9.)
    pa = w.skin(a_, wa, m.pose)
    under = w.skin(shirt.p, shirt.w, m.pose)
    b, wb, pb, low_b = pat.fall_top(m, Bomber(), [(shirt.fit.faces, under, 4.), (a, pa, 4. + 10*s(36, 20, abs(a.p[:, 1]-1007)))])
    b_ = w.unskin(pat.relieve(b, pb, 3.), wb, m.pose)
    b_ = pat.ironed(b, b_, shirt, 14)
    # The elastic runs around her in one even line.
    left, right = (b.charts[name+'Body'] for name in ('left', 'right'))
    for i in range(len(left)):
        g = np.concatenate([left[i], right[i, -2::-1]])
        on = s(1078, 1058, b.p[left[i, 0], 1])
        b_[g] += (gaussian_filter1d(b_[g], 5., axis=0, mode='nearest')-b_[g])*on
    strands = pat.Strands(t.form, b_, SWAY, BENDS, SWING, (1140, 1096), 'spine')
    f = Finish(t, Garment(b, b_, strands.hang(b_, wb), low_b), Garment(a, a_, wa, low_a))
    f.strands = strands
    conceal(t, m, [(shirt, 16.), (f.pants, 16.), (f.coat, 60.)], 150., True,
            lambda x, y, z: (y > 1296) & (abs(x) < 72) & (z > -5))
    pat.hide_hips(t, 200, 1045)
    # Her arms, up to the cuffs.
    x, y = abs(t.pos[t.form.tri, 0]), t.pos[t.form.tri, 1]
    t.covered |= (x.min(1) > 66) & (x.max(1) < 451) & (y.min(1) > 1200)
    dress(f, shirt)
    return f
