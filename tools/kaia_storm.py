"""The storm look: a waterproof shell with taped seams, reinforced trousers and laced boots."""
import numpy as np

import kaia_clothes as k
import kaia_patterns as pat
import kaia_sew as w
from kaia_clothes import SIDE, TAU, curve, s
from kaia_finish import (CLOTH, METAL, NYLON, TWILL, WAX, Finish, Garment, Surf, band, belt, bends, boot_laces, bordered, buckle, case_straps, col,
                         conceal, creases, hood, knee, knee_seams, neck, paint_cloth, put, ribbed, ring_strap, rolled, row, snap, stacked,
                         turned_cuffs, webbing, wristband)
from kaia_patterns import BACK, FRONT, PIT, UNDER

RED, FLAME, NIGHT, TAPE = 'c23a28', 'dd6229', '2f3542', 'f5a14c'
TROUSER, PATCH = '383e4c', '292e3a'
SWAY = .25, .62, 1.0, 1.60, 2.25, 2.85
BENDS = 1018., 962., 904.
SWING = dict(stiffness=80., damping=9., gravity=9.8, radius=.050, air=.75, limit=.75, carry=.90)


class Shell(pat.Top):
    hem, rows, belt = 900., 27, 1040.
    pressure, gravity = 4.5, 4.

    def ease(self, y):
        return curve(y, (900, 24), (960, 18), (1020, 11), (1075, 20), (1150, 21), (1250, 17))

    def slack(self, y, up):
        # Stiff cloth: fewer and larger folds above the belt.
        return 1 + up*(.09*s(1160, 1060, y)*s(1018, 1033, y)+.02) - (1-up)*.10*s(22, 8, abs(y-self.belt))

    def sleeve_slack(self, x, along):
        return 1 + along*(.06 + .11*s(90, 0, abs(x-335)))


def tiles(f):
    nylon = dict(kind=NYLON, alpha=TWILL)
    f.tile('flap', (168, 1772, 190, 96), (98, 46), bordered('d0581f', thread='8c3a16', seed=2, **nylon))
    f.tile('tab', (168, 1880, 110, 42), (56, 22), bordered(NIGHT, thread='566074', seed=3, double=False, **nylon))
    f.tile('cargo', (368, 1772, 160, 150), (96, 90), bordered(PATCH, thread='5a6272', pleat=True, seed=4, **nylon))
    f.tile('cargoflap', (538, 1772, 170, 76), (100, 42), bordered(TROUSER, thread='5a6272', seed=5, **nylon))
    f.tile('strap', (538, 1860, 170, 62), (110, 38), webbing('23272f'))
    f.tile('hem', (958, 1772, 230, 40), (150, 22), band(NIGHT, thread='566074', inset=3., **nylon))
    f.tile('rib', (8, 1936, 150, 60), (110, 42), ribbed('2c313d'))

    def zip_(x, y, a, b):
        d = abs(y-b/2)
        colour = np.tile(k.rgb('1f232b').astype('f8'), (*x.shape, 1))
        teeth = s(3.2, 2.4, d)*s(-.3, .3, np.cos(x*TAU/3.4 + np.pi*(y > b/2)))
        colour += (k.rgb('c9a24e')-colour)*teeth[..., None]
        edge = s(1.6, .6, abs(d-b*.38))
        colour += (k.rgb(TAPE)-colour)*(.8*edge)[..., None]
        material = np.where(teeth > .5, WAX, TWILL).astype('u1')
        return colour, material, np.full(x.shape, NYLON, 'u1'), .9*teeth + .5*edge + s(0, 1.5, b/2-d)
    f.tile('zip', (958, 1826, 300, 44), (110, 18), zip_)

    def badge(x, y, a, b):
        d = np.hypot(x-a/2, y-b/2)
        colour = np.tile(k.rgb(NIGHT).astype('f8'), (*x.shape, 1))
        ring = s(1.2, .6, abs(d-a*.43))
        g = np.arctan2(y-b/2, x-a/2)
        star = s(.6, -.6, d-a*(.10+.24*abs(np.cos(g*2))**6))
        colour += (k.rgb('e8c98a')-colour)*np.maximum(ring, star)[..., None]
        return colour, np.full(x.shape, TWILL, 'u1'), np.full(x.shape, CLOTH, 'u1'), .8*np.maximum(ring, star) + 1.*s(0, 2, a/2-d)
    f.tile('badge', (168, 1936, 90, 90), (42, 42), badge)


def elbow(r, c):
    return (abs((r-15.)/5.)**3.4 + abs((c-13.)/5.4)**3.4)**(1/3.4)


def charts(f):
    coat, pants = f.coat, f.pants
    boxes = {}
    for i, name in enumerate(('right', 'left')):
        boxes[name+'Leg'] = (8+620*i, 8, 606, 985)
        boxes[name+'Body'] = (1252, 8+535*i, 720, 525)
        boxes[name+'Sleeve'] = (8+556*i, 1006, 546, 590)
        boxes[name+'Front'] = (1252+300*i, 1080, 290, 262)
        boxes[name+'Back'] = (1252+300*i, 1354, 290, 262)
        boxes[name+'Hip'] = (8+410*i, 1610, 400, 120)
    # Seams are welded and taped: no stitches, a flat ridge instead.
    taped = dict(stitch=(), groove=.8, pucker=.5)
    # Orange in front and behind, red at the sides, where the panels taper to her waist.
    flank = lambda r: 2.1*s(7.5, 0, abs(r-10.5)) - 1.3*s(15, 27, r)
    side = lambda r, c: abs(c-FRONT-UNDER/2) - 5.6 + flank(r)
    across = lambda fn, mm=12.: (lambda r, c, _: fn(r, c)*mm, lambda r, c, m: c*m[0].mean(), taped)
    edge = lambda fn: (lambda r, c, mm: s(-.05, .05, fn(r, c)))
    stripe = lambda fn, half_: (lambda r, c, mm: s(half_+.06, half_-.06, abs(fn(r, c))))
    chest = lambda r, c: r-5.4-1.2*c/FRONT
    yoke = lambda r, c: r-5.2+.8*s(0, BACK, c)
    cap = lambda r, c: -1.5-r + 8.9*s(-.25, .9, np.cos((c-16)*TAU/32))
    shaped = lambda fn, mm, **o: (lambda r, c, m: fn(r, c)*mm, lambda r, c, m: r*m[1].mean()+c*m[0].mean(), {**taped, **o})
    low = Shell.rows-1
    folds = creases(bends(25.2, 47., pat.ROUND, .9)+stacked(pat.ROUND, 14.2, 2.4, 5, seed=5), pat.ROUND)
    seams = {
        'Body': [shaped(side, 20.)],
        'Front': [across(chest), shaped(lambda r, c: side(low, c), 20.)],
        'Back': [across(yoke), shaped(lambda r, c: side(low, c+FRONT+UNDER), 20.)],
        'Sleeve': [row(0., **taped), across(cap, 11.), shaped(lambda r, c: elbow(r, c)-1, 26.), col(4., **taped)],
        'Leg': [col(9.2, **taped), col(22.5, **taped), *knee_seams(),
                row(13.5, stitch=(3.5, 8.))],
        'Hip': [],
    }
    areas = {
        # The hem is as dark as its binding, which lifts off in a wide step.
        'Body': [(edge(side), FLAME, None, None), (edge(lambda r, c: 1.15-r), NIGHT, None, None)],
        'Front': [(edge(lambda r, c: side(low, c)), FLAME, None, None), (edge(chest), NIGHT, None, None),
                  (stripe(lambda r, c: chest(r, c)+.45, .27), TAPE, None, None)],
        'Back': [(edge(lambda r, c: side(low, c+FRONT+UNDER)), FLAME, None, None), (edge(yoke), NIGHT, None, None),
                 (stripe(lambda r, c: yoke(r, c)+.45, .27), TAPE, None, None)],
        'Sleeve': [(edge(cap), NIGHT, None, None), (stripe(lambda r, c: cap(r, c)+.45, .25), TAPE, None, None),
                   (lambda r, c, mm: s(1.02, .98, elbow(r, c)), NIGHT, None, None),
                   (stripe(lambda r, c: r-23.2, .33), TAPE, None, None)],
        # Harder wearing cloth on the knees and round the shins.
        'Leg': [(edge(lambda r, c: 13.5-r), PATCH, None, None), (lambda r, c, mm: s(1.01, .99, knee(r, c)), PATCH, None, None),
                (stripe(lambda r, c: r-14.2, .2), TAPE, None, None)],
    }
    thin = {'Leg': ((7, 20), (33, 46)), 'Sleeve': ((3, 11),)}
    for garment, base in ((pants, TROUSER), (coat, RED)):
        for name in garment.low.charts:
            kind = name.replace('left', '').replace('right', '')
            put(f, name, garment, boxes[name], paint_cloth(base, seams[kind], kind=NYLON, areas=areas.get(kind, ()), seed=len(name)*3,
                                                           thread='7c8496' if base == TROUSER else '8c2a1e',
                                                           relief=folds if kind == 'Leg' else None, shade=.05), thin.get(kind, ()))


def dress(f):
    t, coat, pants = f.t, f.coat, f.pants
    tiles(f)
    charts(f)
    low = Shell.rows
    halves = {}
    for side, name in SIDE:
        b, g = coat.surf(name+'Body'), coat.surf(name+'Front')
        cut = lambda u, e: Surf(u.p[:, :e], u.n[:, :e], u.w[:, :e])
        halves[name] = cut(b, FRONT).above(g)
    n_ = 5
    join = lambda a, b: np.concatenate([b[:, n_:0:-1], a[:, :n_+1]], 1)
    l, r = halves['left'], halves['right']
    front = Surf(join(l.p, r.p), join(l.n, r.n), join(l.w, r.w))
    # A wide zip up to the chin.
    at = np.linspace(.15, low-1+6.4, 31)
    p, n, load = front.at(at, np.full(31, float(n_)))
    for _ in range(6):
        n[1:-1] = k.unit(n[:-2]+n[2:]+n[1:-1])
    f.strip('zip', p, n, load, 21, 6, lift=(-1, 1.8, 2.2, 2.2, 1.8, -1))
    pull, d, load_ = front.at(low-1+5.4, float(n_))
    t.case(pull+d*6, (8, 20, 5), load_, 'e9b45c', METAL, bevel=2)
    t.case(pull+d*6+(0, -17, 1), (7, 17, 4), load_, NIGHT, WAX, bevel=2)
    for side, name in SIDE:
        u = halves[name]
        # Welded pockets on the skirt behind a zip, below the belt.
        f.patch('flap', u, (9.3, 2.4), (4.2, 11.6), 2.2, 3.4, (7, 7))
        line, out, load = u.at(np.linspace(8.6, 3.1, 9), np.linspace(5.4, 6.3, 9))
        f.strip('zip', line+out*5.2, out, load, 13, 9, lift=(-2, .8, 1.2, 1.2, .8, -2))
        arm = coat.surf(name+'Sleeve')
        wristband(f, arm, side, 29.6)
        ring_strap(f, arm, 26.4, 17, 'hem')
        f.patch('tab', rolled(arm, 0), (25.2, 27.5), (17., 22.4), 4.2, .9, (5, 6))
        hem = coat.surf(name+'Body')
        cols = np.linspace(0, FRONT+UNDER+BACK-1, 29)
        p, n, load = hem.at(np.zeros(29), cols)
        f.binding('hem', p, n, load, hem.at(np.ones(29), cols)[0]-p, 17, 12, 1.8, 3.)
        # A drawcord with its stopper at each side of the hem.
        p, n, load = hem.at(.7, 17.)
        t.case(p+n*6, (9, 13, 9), load, 'e9b45c', WAX, bevel=3)
        t.cord([p+n*6+(0, -4, 0), p+n*8+(0, -20, 0), p+n*6+(0, -34, 2)], 1.6, load, '20242c', TWILL, n=5, width=.25)
        # A long zip on each side of her chest, straight to the eye.
        at, cols = np.linspace(low-1+4.4, low-1-2.6, 11), np.linspace(3, 12, 37)
        across = abs(u.at(*np.meshgrid(at, cols, indexing='ij'))[0][..., 0])
        c = [np.interp(x, line, cols) for x, line in zip(np.linspace(60, 70, 11), np.maximum.accumulate(across, 1))]
        line, out, load = u.at(at, np.array(c))
        f.strip('zip', line+out*3.2, out, load, 12, 6, lift=(-2, .8, 1.2, 1.2, .8, -2))
    buckle(t, *belt(f, coat, (Shell.belt-Shell.hem)/(PIT-Shell.hem)*(low-1)), metal='6d7480')
    case_straps(f, pants.surf('rightLeg'), pat.Legs())
    leg = pants.surf('leftLeg')
    f.patch('cargo', leg, (40.6, 33.8), (5.6, 12.4), 2.5, 7., (7, 7))
    f.patch('cargoflap', leg, (41.2, 37.9), (5.3, 12.7), 7.6, 1.4, (5, 9), arch=-.4)
    p, n, load = leg.at(38.3, 9.)
    snap(t, p+n*9.6, n, load)
    f.patch('badge', coat.surf('leftSleeve'), (8.3, 11.6), (16.6, 20.6), 2.6, .8, (7, 7), round_=1.9)
    path, out, load = hood(f, (963, 1634, 1070, 130), RED, over=coat, kind=NYLON, thread='8c2a1e')
    ends = np.linspace(0, 1, len(path))
    t.cord(path, 1.5+5*s(0, .1, ends)*s(1, .9, ends), load, NIGHT, WAX, n=7, width=.45)
    neck(f)
    for side, _ in SIDE:
        # Cords of the hood, with a knot and a metal end.
        u = halves['left' if side > 0 else 'right']
        at = np.linspace(low-1+8.4, low-1+1.4, 11)
        p, n, load = u.at(at, np.linspace(3.9, 2.7, 11)+.2*np.sin(np.linspace(0, 4, 11)))
        t.cord(p+n*3.4, 2.2, load, 'e9dcc0', TWILL, n=5, width=.3)
        t.case(p[-1]+n[-1]*3.6+(0, -7, 0), (7, 16, 7), load[-1], 'c9a24e', METAL, bevel=2)
    boots(f)


def boots(f):
    """Laced to the calf, with a padded collar and an orange tab behind."""
    t = f.t
    boot_laces(t, '4a505c')
    size = (152, 35, 51), (165, 38, 54), (178, 44.5, 60.5), (190, 46.5, 62.5), (222, 48, 64)
    half, depth = (lambda y, i=i: curve(y, *((e[0], e[i]) for e in size)) for i in (1, 2))
    centre = lambda y: -28-9*s(165, 222, y)
    # The foot is narrower than the calf, and a little in front of it.
    offset = lambda h, u: np.stack([np.zeros((len(h), len(u))), np.zeros((len(h), len(u))), np.broadcast_to(centre(h), (len(h), len(u)))], 2)
    for side, name in SIDE:
        bone = name+'LowerLeg'
        at = lambda *profile: t.turned((49*side, 0, 0), profile, bone, colour, material, n=28, offset=offset)
        colour, material = '272b33', WAX
        at(*size, (226, 50.5, 66.5), (234, 52, 68), (241, 50.5, 66.5), (244, 46, 61), (238, 42, 55))
        colour, material = 'e08a3c', TWILL
        at((223, 48.5, 64), (224.5, 51, 67), (227, 51, 67), (228.5, 49, 65))
        t.case((49*side, 224, -37-69), (17, 40, 3), bone, 'e08a3c', TWILL, bevel=1.5)
        # Laces over the tongue, between two rows of hooks.
        spot = lambda x, y, out: np.array([side*49+x, y, centre(y)+depth(y)*np.sqrt(1-(x/half(y))**2)+out])
        for y in (164, 178, 192, 206, 218):
            for sign in (1, -1):
                t.cord([spot(sign*x, y+e*6.5, 2.4+.5*sign*(1-abs(e))) for x, e in ((-15, -1), (-7.5, -.5), (0, 0), (7.5, .5), (15, 1))],
                       1.8, bone, '4a505c', TWILL, n=4, width=.25)
                t.case(spot(sign*17, y+6, 1.), (6, 5, 4), bone, '8a8f98', METAL, bevel=1)


def sew(t):
    m = pat.Mannequin(t.form)
    a, wa, pa, low_a = pat.fall_legs(m, pat.Legs())
    b, wb, pb, low_b = pat.fall_top(m, Shell(), [(a, pa, 4.)])
    b_ = pat.fall_in(turned_cuffs(b, w.unskin(pb, wb, m.pose)), 880, 29.)
    a_ = w.unskin(pa, wa, m.pose)
    # Slimmer where the coat hangs over them, but not between the legs.
    n = k.smooth_normals(a_, a.tri())
    a_ -= n*(24*s(790, 900, a_[:, 1])*s(-.7, 0, np.sign(a_[:, 0])*n[:, 0]))[:, None]
    strands = pat.Strands(t.form, b_, SWAY, BENDS, SWING, (1018, 984))
    f = Finish(t, Garment(b, b_, strands.hang(b_, wb), low_b), Garment(a, a_, wa, low_a))
    f.strands = strands
    conceal(t, m, [(f.pants, 30.), (f.coat, 13., True)])
    # The bow of the scanned boots is wider than the new shafts.
    y = t.pos[t.form.tri, 1]
    t.covered |= (y.min(1) > 166) & (y.max(1) < 262) & (t.form.arm[t.form.tri].max(1) < .3)
    # So are the ends of its laces and its heel, just under the lower rim.
    x, y, z = t.pos.T
    axis = np.column_stack([49*np.sign(x), y, np.full(len(y), -28.)])
    r = np.hypot((x-axis[:, 0])/(curve(y, (152, 35), (165, 38))-1.5), (z+28)/(curve(y, (152, 51), (165, 54))-1.5))
    near = (y > 138) & (y < 178) & (r > 1) & (t.form.arm < .3)
    t.pos = np.where(near[:, None], axis+(t.pos-axis)*(1-s(138, 148, y)*(1-1/np.maximum(r, 1)))[:, None], t.pos)
    t.norm = k.smooth_normals(t.pos, t.form.tri)
    t.lo, t.hi = t.pos[t.form.tri].min(1), t.pos[t.form.tri].max(1)
    # The coat hangs close, and its hem rides up when she runs: the trousers stay whole well above it.
    f.pants.gone &= f.pants.p[:, 1] > 970
    pat.hide_hips(t, 640, 1030)
    dress(f)
    return f
