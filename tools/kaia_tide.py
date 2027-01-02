"""The dive look: a short wetsuit in one piece, zipped at the front. Also the neoprene every dive look shares."""
import numpy as np
from scipy.interpolate import PchipInterpolator

import kaia_clothes as k
import kaia_patterns as pat
import kaia_sew as w
from kaia_clothes import SIDE, TAU, curve, s, unit
from kaia_finish import (METAL, NYLON, WAX, Finish, Garment, Surf, band, belt, buckle, case_straps, collar, conceal, loop_smooth,
                         neckline, noise, put, webbing)
from kaia_patterns import BACK, FRONT, UNDER

ROYAL, SKY, COAL, NIGHT = '2a4590', '3b92d2', '353943', '1a2140'
THREAD, STEEL = 'a9cdec', '9aa3ae'
AROUND = FRONT+UNDER+BACK
WRIST = 1339., 16.


def flow(*points):
    """A smooth line through points, for seams that run along her body."""
    at, value = np.array(points, 'f8').T
    line = PchipInterpolator(at, value)
    return lambda v: line(np.clip(v, at[0], at[-1]))


# ---------- Neoprene ----------
def mix(colour, code, amount):
    colour += (k.rgb(code)-colour)*amount[..., None]


def rubber(colour, *extra):
    """Foam rubber under smooth jersey."""
    return colour, np.full(colour.shape[:2], WAX, 'u1'), np.full(colour.shape[:2], NYLON, 'u1'), *extra


def evenly(d, x, y, z):
    """The same lines as `d`, in millimetres along the cloth, however steep it is there."""
    p = np.stack([x, y, z], -1)
    total = 0.
    for axis in (0, 1):
        step = abs(np.diff(d, axis=axis)) / np.maximum(np.linalg.norm(np.diff(p, axis=axis), axis=-1), 1e-3)
        pad = [(0, 0), (0, 0)]
        pad[axis] = (1, 1)
        step = np.pad(step, pad, mode='edge')
        # Where two rules meet, the one nearby counts.
        total = total + np.minimum(*((step[:-1], step[1:]) if axis == 0 else (step[:, :-1], step[:, 1:])))**2
    return d/np.sqrt(total).clip(.35, 2.5)


def panels(x, y, z, areas, seams, plain=ROYAL, seed=2.):
    """Foam rubber cut in panels. `areas`: (distance, colour), positive inside. `seams`: more distances.

    Panels are glued edge to edge and sewn flat, so they swell a little on both sides of every seam."""
    colour = np.tile(k.rgb(plain).astype('f8'), (*x.shape, 1))
    areas = [(evenly(d, x, y, z), code) for d, code in areas]
    seams = [evenly(d, x, y, z) for d in seams]
    for d, code in areas:
        mix(colour, code, s(-.5, .5, d))
    lines = [d for d, _ in areas] + list(seams)
    near = np.min([abs(d) for d in lines], axis=0)
    height = 1.5*(1-np.exp(-np.maximum(near-1, 0)/7))
    along = y + .7*(abs(x)+z)
    dash = s(-.25, .35, np.cos(along*(TAU/5.2)))
    side = np.exp(-((near-4.4)/.75)**2)
    height += side*(.75*dash-.35) - .5*np.exp(-(near/1.1)**2)
    height += .35*noise(x*.6+z*.4, y*.5, seed)
    mix(colour, THREAD, .62*side*dash)
    mix(colour, NIGHT, .85*s(1.5, .7, near))
    colour *= (1-.13*s(9, 1, near))[..., None]*(1+.025*noise(x, y+z, seed))[..., None]
    return rubber(colour, height)


def spot(plan, paint):
    """`paint(x, y, z)` for a chart whose points lie at `plan`."""
    return lambda r, c, mm: paint(*np.moveaxis(w.read(plan, r, c), -1, 0))


def emblem(x, y, u, v):
    """A sun over two waves, 1 where the print is. `u`, `v`: its centre."""
    a, b = (x-u), (y-v)
    r, g = np.hypot(a, b), np.arctan2(b, a)
    sun = s(.4, -.4, r-4.2)*(b > -.5)
    rays = s(.35, -.35, abs(r-7.6)-1.5)*s(.45, .75, np.cos(g*9))*(b > .5)
    waves = np.max([s(.35, -.35, abs(b+e-.9*np.sin(a*.75))-.55)*s(10, 9.2, abs(a)) for e in (3., 5.8)], axis=0)
    return np.maximum.reduce([sun, rays, waves])


def zipped(x, y, a, b):
    """A tape with both rows of teeth closed."""
    d = abs(y-b/2)
    colour = np.tile(k.rgb('23262f').astype('f8'), (*x.shape, 1))
    teeth = s(3.1, 2.4, d)*s(-.35, .25, np.cos(x*TAU/3.6 + np.pi*(y > b/2)))
    mix(colour, '767d88', teeth)
    edge = np.exp(-((d-b*.36)/.7)**2)*s(-.25, .35, np.cos(x*(TAU/4.6)))
    mix(colour, THREAD, .5*edge)
    return rubber(colour, 1.3*teeth + .5*edge + .9*s(0, 1.5, b/2-d))


def teeth(x, y, a, b):
    """The open edge of a zip: tape, seam and one row of teeth."""
    colour, alpha, kind, height = band(NIGHT, thread=THREAD, kind=NYLON, alpha=WAX, inset=b*.3)(x, y, a, b)
    row = s(b-4.4, b-3.6, y)*s(-.35, .25, np.cos(x*TAU/3.6))
    mix(colour, '8b929d', row)
    return colour, alpha, kind, height+1.3*row


def boot(x, y, a, b):
    """The shaft of a neoprene boot laid flat: the middle of the front at both ends, its outer side first."""
    u = x/a
    colour = np.tile(k.rgb(COAL).astype('f8'), (*x.shape, 1))
    stripe = 8.5 - abs(x-a*(.20+.05*s(b*.3, b, y)))
    heel = np.minimum(13 - abs(x-a*.5) + 10*s(b*.55, b, y), y-b*.34)
    for d, code in ((stripe, ROYAL), (heel, ROYAL)):
        mix(colour, code, s(-.5, .5, d))
    near = np.minimum.reduce([abs(stripe), abs(heel), abs(y-11)])
    dash = s(-.25, .35, np.cos((x+y)*(TAU/5.2)))
    side = np.exp(-((near-3.6)/.7)**2)
    height = 1.5*(1-np.exp(-np.maximum(near-1, 0)/7)) + side*(.7*dash-.3) - .5*np.exp(-(near/1.1)**2)
    mix(colour, THREAD, .6*side*dash)
    mix(colour, NIGHT, .9*s(1.5, .7, near))
    # Creases at the ankle, and a zip inside.
    height += 1.1*s(.55*b, .7*b, y)*s(b, .84*b, y)*np.sin(y*.42+np.sin(u*TAU*2)*1.3)
    d = abs(x-a*.78)
    tape = s(6.4, 5.8, d)*s(13, 15, y)
    mix(colour, '23262f', tape)
    row = s(3.1, 2.4, d)*s(-.35, .25, np.cos(y*TAU/3.6+np.pi*(x > a*.78)))*tape
    mix(colour, '767d88', row)
    height += .8*tape+1.2*row
    mark = emblem(-x, -y, -a*.335, -30)
    mix(colour, THREAD, .9*mark)
    colour *= (1+.03*noise(x, y, 5))[..., None]
    return rubber(colour, height + 1.2*s(0, 2.5, y))


def tiles(f, y):
    """Small cuts for every dive look, from height `y` in the sheet."""
    f.tile('boot', (8, y, 560, 360), (236, 152), boot)
    f.tile('hem', (580, y, 300, 44), (160, 22), band(NIGHT, thread=THREAD, kind=NYLON, alpha=WAX, inset=6.))
    f.tile('cuff', (890, y, 300, 90), (150, 44), band(COAL, thread=THREAD, kind=NYLON, alpha=WAX, inset=5.))
    f.tile('strap', (580, y+56, 200, 72), (110, 38), webbing('262a33'))
    f.tile('zip', (580, y+140, 300, 48), (110, 18), zipped)
    f.tile('teeth', (890, y+102, 300, 40), (110, 14), teeth)


def boots(f):
    """Neoprene boots from the instep to well above the ankle."""
    for side, _ in SIDE:
        centre = np.array([47*side, 0, -34.])
        rows, loads, out = [], [], []
        a = np.linspace(0, TAU, 33)
        for y, lift in ((237, 1.), (247, 6.), (244, 8.2), (236, 7.8), (214, 7.), (192, 6.2), (172, 5.6), (153, 5.2), (136, 5.), (121, 4.4), (108, 3.2), (98, 1.2), (93, -2.)):
            hits = [f.t.cast((centre[0], min(y, 240), -34), (side*np.sin(e), 1e-5, np.cos(e)), trunk=False, side=side) for e in a]
            p = np.array([h for h, _ in hits])
            n = unit((p-centre)*(1, 0, 1))
            far = np.linalg.norm((p-centre)*(1, 0, 1), axis=1)
            # Round above the ankle, where the scan has the rim of another boot.
            even = np.hypot(*(np.column_stack([np.sin(a), np.cos(a)])*(31, 37)).T)
            far += (np.minimum(far, even+2)-far)*s(150, 185, y)
            ring = loop_smooth(centre*(1, 0, 1)+n*(far+lift)[:, None]+(0, y, 0), 2)
            rows.append(ring)
            loads.append([load for _, load in hits])
            out.append(n)
        p, n, load = np.array(rows), np.array(out), np.array(loads)
        n[0] *= -1
        v = np.array([0, 0, .1, .5, 1.1, 1.6, 2.05, 2.5, 2.9, 3.25, 3.6, 3.85, 4.])
        for c in range(0, 32, 8):
            f.grid('boot', p[:, c:c+9], n[:, c:c+9], load[:, c:c+9], .5, r=v, c=np.linspace(c/8, c/8+1, 9))


def cuffs(f):
    """Straps of the gloves, with the computer on the left one."""
    a = np.linspace(0, TAU, 25)
    size = np.array([(501, 21, 28), (502, 25, 32), (506, 27, 34.5), (538, 28, 35.5), (543, 26, 33.5), (544, 20, 27)])
    for side, name in SIDE:
        p = np.array([np.column_stack([np.full(25, side*x), WRIST[0]+np.cos(a)*h, WRIST[1]+np.sin(a)*d]) for x, h, d in size])
        out = unit(p-np.array([side*524., *WRIST]))
        load = np.broadcast_to(f.t.weight(name+'LowerArm'), (*p.shape[:2], len(f.t.form.ids)))
        for c in range(0, 24, 8):
            f.grid('cuff', p[:, c:c+9], out[:, c:c+9], load[:, c:c+9], .5, r=np.array([0, .1, .5, 3.5, 3.9, 4]))
    k.gauge(f.t, WRIST[0]+30, WRIST[1])


def puller(t, at, out, load, length=26.):
    """Slider and pull of a zip at `at`."""
    t.case(at+out*3.5, (9, 15, 6), load, '8b929d', METAL, bevel=2)
    t.case(at+out*6.5-(0, 9+length/2, 0), (6.5, length, 3.5), load, '23262f', WAX, bevel=2)
    t.case(at+out*7.5-(0, 6, 0), (4, 9, 3.5), load, 'b4bac3', METAL, bevel=1.5)


# ---------- The suit ----------
class Short(pat.Legs):
    hem, rows = 718., 15
    around, outer, hips = 48, AROUND, False
    wide = ((690, 160), (880, 160))
    slim = ((690, 20), (880, 20))

    def bag(self, y):
        return 2.5


class Shell(pat.Top):
    hem, rows, belt = pat.CROTCH, 31, None
    end, reach, arm_rows = 246., 513., 11
    above = 6., 2.
    room, gravity, cuff = 3., 1., None
    rim = 1250., 75.

    def hull(self, y):
        return curve(y, (880, .05), (1000, .1), (1110, .2), (1170, .45), (1246, .6))

    def ease(self, y):
        return 3.5

    def girth(self, x):
        return curve(x, (132, 62), (160, 52), (200, 43.5), (246, 39.5))

    def opening(self, y):
        return curve(y, (0, 0), (1274, 0), (1300, 12), (1340, 29), (1372, 44), (1400, 52))

    def stretch(self, p, up):
        x, y, z = p.T
        waist = s(1040, 1062, y)*s(1120, 1090, y)
        # Cut a little small below the chest, so that it is taut. Only the waist has some to spare.
        return 1 - .015*s(1240, 1160, y) + up*(.05*waist + .012*s(1160, 1240, y))


LEAD = flow((690, 47), (760, 46), (850, 46), (930, 52), (1000, 63), (1060, 76), (1120, 82), (1170, 76), (1215, 56), (1260, 30))
TAIL = flow((690, -22), (760, -28), (850, -38), (930, -42), (1000, -26), (1060, -6), (1120, -2), (1180, -16), (1260, -44))
RAGLAN = flow((1200, 150), (1246, 131), (1285, 113), (1330, 92), (1365, 76), (1400, 60), (1420, 54))


def cut(x, y, z):
    """The panels of the suit: sky blue at the sides and arms, charcoal at the back and the waist."""
    u = abs(x)
    outside = u > np.where(y < 900, pat.leg_axis(y)[0], 30)
    lead, tail = (np.where(outside, d, -99.) for d in ((LEAD(y)-z)*.9, (z-TAIL(y))*.9))
    low = np.where(z > TAIL(y), 1024+.30*(z-TAIL(1024.)), 997+.24*u)
    high = 1106-.5*(z+6)
    thigh = np.minimum.reduce([lead, tail, low-y])
    chest = np.minimum.reduce([lead, tail, y-high])
    waist = np.minimum.reduce([lead, y-low, high-y])
    back = np.where(z < 20, np.minimum.reduce([-(z-TAIL(y))*.9, 1296-.9*u-y, y-low]), -99.)
    coal = np.maximum(waist, back)*.95
    arm = np.where(y > 1180, (u-RAGLAN(y))*.8, -99.)
    coal, chest = np.minimum(coal, -arm), np.minimum(chest, -arm)
    return thigh, chest, coal, arm


def suit_cloth(x, y, z):
    thigh, chest, coal, arm = cut(x, y, z)
    u, front = abs(x), z > 30
    free = np.maximum.reduce([thigh, chest, coal, arm])
    plain = lambda d, where: np.where(where & (free < 1), d, 99.)
    cup = plain(y-1168-.0030*(u-54)**2, front & (y > 1120) & (y < 1210))
    groin = plain((y-899-1.02*(u-10))*.7, front & (y < 1012) & (y > 886))
    colour, alpha, kind, height = panels(x, y, z, ((thigh, SKY), (chest, SKY), (coal, COAL), (arm, SKY)), (cup, groin))
    mix(colour, 'dcecf8', .9*np.maximum(emblem(x, y, 62, 1292), 0)*front)
    # Foam creases where she bends.
    height += .6*s(1122, 1080, y)*s(1034, 1052, y)*s(52, 84, u)*np.sin(y*.27+np.sin(u*.05+z*.03)*1.4)
    return colour, alpha, kind, height


def charts(f, suit, plan):
    boxes = {}
    for i, name in enumerate(('right', 'left')):
        boxes[name+'Body'] = (8+920*i, 8, 910, 730)
        boxes[name+'Leg'] = (8+1016*i, 750, 1006, 330)
        boxes[name+'Sleeve'] = (8+720*i, 1092, 710, 230)
        boxes[name+'Front'] = (8+330*i, 1334, 320, 320)
        boxes[name+'Back'] = (668+330*i, 1334, 320, 320)
    for name, g in suit.low.charts.items():
        put(f, name, suit, boxes[name], spot(plan[g], suit_cloth))


def dress(f, m, suit):
    t = f.t
    tiles(f, 1668)
    for side, name in SIDE:
        leg, arm = suit.surf(name+'Leg'), suit.surf(name+'Sleeve')
        for u, row, far in ((leg, 0, 1), (arm, len(arm.p)-1, len(arm.p)-2)):
            cols = np.linspace(0, u.p.shape[1]-1, 49)
            p, out, load = u.at(np.full(49, row*1.), cols)
            f.binding('hem', p, out, load, u.at(np.full(49, far*1.), cols)[0]-p, 13., 12, 2.2, 2.6)
    # The zip: closed from the belly to the chest, open above.
    halves = {}
    for side, name in SIDE:
        body, front = suit.surf(name+'Body'), suit.surf(name+'Front')
        half = halves[name] = Surf(body.p[:, :FRONT], body.n[:, :FRONT], body.w[:, :FRONT]).above(front)
        edge = half.p[:, 0]
        first = len(body.p)-1+int(np.flatnonzero(abs(front.p[:, 0, 0]) > 1)[0])-1
        at = np.linspace(first, len(half.p)-1, 29)
        p, n, load = half.at(at, 0.)
        f.binding('teeth', p, n, load, half.at(at, 1.)[0]-p, 12., 7, 2.6, 1.8)
    half = halves['left']
    low = np.interp(1066, edge[:len(body.p), 1], np.arange(len(body.p)))
    at = np.linspace(low, first+.15, 33)
    p, n, load = half.at(at, 0.)
    n = unit(n*(0, 1, 1))
    f.strip('zip', p+n*.8, n, load, 17, 8, lift=(-1.5, 1.2, 1.7, 1.7, 1.2, -1.5))
    t.case(p[0]+n[0]*1.5, (15, 7, 4), load[0], '23262f', WAX, bevel=2)
    puller(t, p[-1], n[-1], load[-1])
    path, load = neckline(suit, int(np.flatnonzero(abs(front.p[:, 0, 0]) > 1)[0])+3)
    collar(f, 'cuff', path, load, 17., lean=.42)
    buckle(t, *belt(f, suit, 9., 33, 'strap', 'leftBody', 'rightBody', AROUND), metal='8fa0ad', dark='262a33')
    case_straps(f, suit.surf('rightLeg'), Short(), heights=((797, 27), (744, 20)))
    boots(f)
    cuffs(f)


def sew(t):
    m = pat.Mannequin(t.form, t.pos, bare=True)
    a, wa, pa, low = pat.fall_suit(m, Short(), Shell())
    p = w.unskin(pa, wa, m.pose)
    suit = Garment(a, pat.seat(pat.level(a, p), 7., 16., 6.), wa, low)
    f = Finish(t, suit, suit)
    f.strands = pat.together()
    conceal(t, m, [(suit, 14.)], 190., seen=lambda x, y, z: (z > 20) & (y > 1250) & (abs(x) < 62))
    pat.hide_hips(t, 738, 1226)
    charts(f, suit, a.p[:low])
    dress(f, m, suit)
    return f
