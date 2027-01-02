"""The dive look: a short wetsuit in one piece, zipped at the front. Also the neoprene every dive look shares."""
import numpy as np
from scipy.interpolate import PchipInterpolator
from scipy.ndimage import gaussian_filter

import kaia_clothes as k
import kaia_patterns as pat
import kaia_sew as w
from kaia_clothes import SIDE, TAU, curve, s, unit
from kaia_finish import (METAL, NYLON, WAX, Finish, Garment, Surf, band, clear_nape, collar, conceal, loop_smooth,
                         neckline, noise, put, webbing, wrap)
from kaia_patterns import BACK, FRONT, UNDER

ROYAL, SKY, COAL, NIGHT = '2a4590', '3b92d2', '353943', '1a2140'
THREAD, PALE = 'a9cdec', 'c5f3ff'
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


def evenly(d, x, y, z, soft=0.):
    """The same lines as `d`, in millimetres along the cloth, however steep it is there. `soft`: texels over which that changes."""
    p = np.stack([x, y, z], -1)
    total = 0.
    for axis in (0, 1):
        step = abs(np.diff(d, axis=axis)) / np.maximum(np.linalg.norm(np.diff(p, axis=axis), axis=-1), 1e-3)
        pad = [(0, 0), (0, 0)]
        pad[axis] = (1, 1)
        step = np.pad(step, pad, mode='edge')
        # Where two rules meet, the one nearby counts.
        total = total + np.minimum(*((step[:-1], step[1:]) if axis == 0 else (step[:, :-1], step[:, 1:])))**2
    if soft:
        total = gaussian_filter(total, soft)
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


def weight_belt(f, hip, top):
    """A diver's belt from height `top` down, with its keepers and a quick-release buckle. All of it lies on `hip`, even in a high step."""
    p, n, load = wrap(f, hip, 'strap', top, -24, 6, (1., 4.5, 5.5, 5.8, 5.5, 4.5, 1.))
    for c in (3, 7, 13, -4, -8, -14):
        path = p[1:-1, c].copy()
        path[[0, -1], 1] += [5., -5.]
        norm = n[1:-1, c]
        path += norm*np.array([-3., 1.2, 1.5, 1.2, -2.])[:, None]
        f.strip('keeper', path, norm, load[1:-1, c], 13., 4, lift=(-2, .8, 1.2, 1.2, .8, -2))
    # Brushed steel, a recessed push plate and two webbing slots.
    t, at, wt = f.t, p[3, 0], load[3, 0]
    t.case(at+(0, 0, 1), (57, 31, 8), wt, '141d31', bevel=4)
    t.case(at+(0, 0, 5), (38, 32, 7), wt, '91a4b5', METAL, bevel=4)
    t.case(at+(0, 0, 8), (24, 20, 3), wt, '334055', bevel=3)
    for side, _ in SIDE:
        t.case(at+(side*24, 0, 4), (4, 24, 3), wt, '97aabe', METAL, bevel=1.5)
    for h in (-4., 0., 4.):
        t.case(at+(0, h, 10), (14, 1.6, 1.5), wt, '94bece', METAL, bevel=.5)


def leg_straps(f, leg, heights):
    """Straps of the case, cut on the same thigh that is drawn: (upper edge less half, width)."""
    for y, span in heights:
        wrap(f, leg, 'strap', y+span/2, -span, 7, (-4., .2, 1., 1.3, 1., .2, -4.))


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


# Where the panels meet, by height: the seam at the front, from the hem up her side and over the raglan to the collar
# (how far ahead and, above the bust, how far out), the one behind and the raglan at the back.
LEAD = flow((690, 47), (760, 46), (850, 46), (930, 52), (1000, 63), (1060, 75), (1120, 80), (1165, 76), (1205, 71), (1230, 75),
            (1255, 85), (1283, 88), (1300, 84), (1323, 72), (1343, 62), (1372, 32), (1400, -14))
ASIDE = flow((1165, 92), (1205, 103), (1230, 118), (1255, 125), (1283, 118), (1300, 111), (1323, 101), (1343, 91), (1372, 75), (1400, 58))
TAIL = flow((690, -22), (760, -28), (850, -38), (930, -42), (1000, -28), (1060, -8), (1120, -4), (1180, -18), (1230, -40), (1290, -74))
RAGLAN = flow((1100, 236), (1200, 152), (1246, 131), (1285, 113), (1330, 92), (1365, 76), (1400, 60), (1420, 54))
SPINE = flow((960, 84), (1040, 84), (1100, 92), (1150, 140), (1400, 160))      # half the width of the dark back: as far as the other panels above the waist


def most(a, b, round_=9.):
    """The larger of two distances. Seams that meet run into each other in a curve, as one cuts foam rubber."""
    return round_*np.logaddexp(a/round_, b/round_) - round_*.35


def least(a, b, round_=9.):
    return -most(-a, -b, round_)


def cut(x, y, z):
    """The panels of the suit: sky blue from the sleeves down her sides, charcoal where the back bends.

    One line runs along the raglan, under the arm and down the side, and another one behind."""
    u = abs(x)
    arm = (u-RAGLAN(y))*.8
    # Her side faces sideways and her shoulder upwards: a slanted rule crosses both.
    lean = s(1165, 1225, y)
    ahead = (LEAD(y)-z)*(.9-.25*lean) + (u-ASIDE(y))*.7*lean
    outside = 60*s(-16, 4, u-np.where(y < 900, pat.leg_axis(y)[0], 30))-60
    sky = least(ahead, most((z-TAIL(y))*.9, arm, 12.), 4.) + outside*(y < 1200)
    # A wedge comes around from the small of her back to the front panel.
    low, high = curve(z, (-70, 1002), (-20, 1010), (30, 1030), (80, 1052)), curve(z, (-70, 1130), (-20, 1113), (30, 1090), (80, 1070))
    wedge = least(least(y-low, high-y, 5.), (LEAD(y)-z)*.9, 5.)
    back = SPINE(y)-u-160*s(2, 34, z)
    yoke = y-964-.0135*np.minimum(u, 74)**2+90*s(-30, 0, z)*s(70, 84, u)
    coal = least(most(back, wedge, 7.), most(yoke, wedge, 5.), 7.)
    coal = least(coal, -arm, 5.)
    return least(sky, -coal-.5, 1.5), coal


def flatlock(d, along):
    """Two needles and the thread that crosses the seam between them: (where it shows, height)."""
    needles = np.exp(-((abs(d)-2.7)/.55)**2)*s(-.35, .3, np.cos(along*(TAU/3.6)))
    way = abs((along/2.4) % 2-1)*2-1                       # back and forth
    cross = np.exp(-((d-2.5*way)/.42)**2)*s(3., 2.6, abs(d))
    thread = np.maximum(needles, .8*cross)
    return thread, .8*thread - .35*np.exp(-(abs(d)/3.4)**4)


def suit_cloth(x, y, z):
    """Laminated foam rubber: smooth jersey outside, an embossed and ribbed back, and seams sewn flat."""
    sky, coal = cut(x, y, z)
    u, front = abs(x), s(0, 25, z)
    colour = np.tile(k.rgb(ROYAL).astype('f8'), (*x.shape, 1))
    blue, dark = (evenly(d, x, y, z, 14.) for d in (sky, coal))
    mix(colour, SKY, s(-.5, .5, blue))
    mix(colour, COAL, s(-.5, .5, dark))
    near = np.minimum(abs(blue), abs(dark))
    d = np.where(abs(blue) < abs(dark), blue, dark)
    along = y+.75*(u+z)
    # Foam is pressed flat under the thread and swells beside it.
    thread, height = flatlock(d, along)
    height += 1.7*(1-np.exp(-np.maximum(near-3.2, 0)/8))
    mix(colour, NIGHT, .5*s(4.2, 2.8, near)+.4*s(.9, .3, near))
    mix(colour, THREAD, .78*thread)
    # Reflective piping beside the long seams at the front.
    pipe = s(1.5, .8, abs(blue+8.2))*s(6, 14, -dark)*front
    mix(colour, PALE, .85*pipe)
    height += .5*pipe
    # The back: a ribbed zone that stretches over the small of her back, and a fine honeycomb around it.
    inner = s(7, 15, dark)
    bend = s(1030, 1046, y)*s(1126, 1106, y)*s(-2, -24, z)*s(78, 62, u)*inner
    rib = np.cos((y-.0016*u*u)*(TAU/8.))
    height += bend*(.85*rib+.2)
    colour *= (1+.10*bend*rib)[..., None]
    v, h = np.where(abs(x) > 40, z*.8+u*.6, x), y
    cells = np.hypot((v+2.7*(np.floor(h/4.7) % 2)) % 5.4-2.7, h % 4.7-2.35)
    grip = inner*(1-s(0, .2, bend))*s(2.3, 1.7, cells)
    height += .45*grip
    colour *= (1+.09*grip)[..., None]
    # Soft folds where foam rubber gives: at the waist, in the crease of the hip and below the arm.
    waist = s(1042, 1066, y)*s(1128, 1102, y)*s(46, 74, u)*s(-20, 5, z)
    height += .8*waist*np.sin(.24*(y+.16*z)+.9*np.sin(z*.045+1.))
    way = (y-878)-.95*(u-16)
    crease = s(885, 905, y)*s(985, 945, y)*s(16, 40, u)*s(118, 92, u)*front
    height += .75*crease*np.sin(way*.21+.5*np.sin(u*.06))*s(46, 10, abs(way))
    pit = s(1160, 1196, y)*s(1250, 1222, y)*s(88, 112, u)
    height += .6*pit*np.sin((y-.5*z)*.26)
    # Light catches the chest. It is darker under it, along the inside of the legs and at the sides of the belt.
    shade = .10*s(1168, 1146, y)*s(1100, 1130, y)*front*s(98, 70, u) + .10*s(20, 8, u)*s(850, 800, y)
    shade += .14*s(7.5, 3., near)
    height += .3*noise(x*.6+z*.4, y*.5, 2.)
    colour *= ((1-shade)*(1+.03*noise(x, y+z, 2.)))[..., None]
    mix(colour, 'dcecf8', .95*emblem(x, y, 62, 1292)*front)
    # The same print on her left thigh, twice as large.
    print_ = emblem((8-z)/2.1, (y-812)/2.1, 0, 0)*(x > 0)*s(6, 9, blue)*(y < 880)
    mix(colour, PALE, .9*print_)
    return rubber(colour, height)


def charts(f, suit):
    boxes = {}
    for i, name in enumerate(('right', 'left')):
        boxes[name+'Body'] = (8+920*i, 8, 910, 730)
        boxes[name+'Leg'] = (8+1016*i, 750, 1006, 330)
        boxes[name+'Sleeve'] = (8+720*i, 1092, 710, 230)
        boxes[name+'Front'] = (8+330*i, 1334, 320, 320)
        boxes[name+'Back'] = (668+330*i, 1334, 320, 320)
    for name, g in suit.low.charts.items():
        # Drawn on the suit as she wears it: on the flat pattern, each stretched cell would bend the seams.
        put(f, name, suit, boxes[name], spot(suit.p[g], suit_cloth))


def dress(f, m, suit):
    t = f.t
    tiles(f, 1668)
    f.tile('keeper', (580, 1866, 112, 48), (34, 13), band(ROYAL, thread=PALE, kind=NYLON, alpha=WAX, inset=3.))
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
    low = np.interp(1052, edge[:len(body.p), 1], np.arange(len(body.p)))
    at = np.linspace(low, first+.15, 33)
    p, n, load = half.at(at, 0.)
    n = unit(n*(0, 1, 1))
    f.strip('zip', p+n*.8, n, load, 17, 8, lift=(-1.5, 1.2, 1.7, 1.7, 1.2, -1.5))
    t.case(p[0]+n[0]*1.5, (15, 7, 4), load[0], '23262f', WAX, bevel=2)
    puller(t, p[-1], n[-1], load[-1])
    path, load = neckline(suit, int(np.flatnonzero(abs(front.p[:, 0, 0]) > 1)[0])+3)
    collar(f, 'cuff', path, load, 21., lean=(.42, .16))
    weight_belt(f, suit.surf('leftBody', 'rightBody', flip=('rightBody',)), 1011.)
    leg_straps(f, suit.surf('rightLeg'), ((790, 25), (746, 20)))
    boots(f)
    cuffs(f)


def sew(t):
    m = pat.Mannequin(t.form, t.pos, bare=True)
    a, wa, pa, low = pat.fall_suit(m, Short(), Shell())
    # Foam rubber has a few soft folds, no crumples: not in the sleeve, under the arm or between the legs.
    x, y, z = a.p.T
    u = abs(x)
    sleeve = s(128, 165, u)*s(246, 226, u)*s(1180, 1225, y)
    pit = s(84, 104, u)*s(1160, 1195, y)*s(1330, 1290, y)*s(190, 165, u)
    inside = s(pat.leg_axis(y)[0]+16, pat.leg_axis(y)[0]-8, u)*s(722, 742, y)*s(878, 852, y)
    pa += (w.average(a, pa, 40, .6)-pa)*(.9*np.maximum.reduce([sleeve, pit, inside]))[:, None]
    body = m.body(3.4)
    for _ in range(3):
        out, need = body.contact(pa)
        pa += out*(need*np.minimum(1, sleeve+pit+inside))[:, None]
    p = clear_nape(w.unskin(pa, wa, m.pose))
    suit = Garment(a, pat.seat(pat.level(a, p), 7., 16., 6.), wa, low)
    f = Finish(t, suit, suit)
    f.strands = pat.together()
    conceal(t, m, [(suit, 14.)], 190., seen=lambda x, y, z: (z > 20) & (y > 1250) & (abs(x) < 62))
    pat.hide_hips(t, 738, 1226)
    charts(f, suit)
    dress(f, m, suit)
    return f
