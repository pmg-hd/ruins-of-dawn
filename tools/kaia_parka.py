"""The winter look: a field parka, padded trousers and shearling, cut and sewn."""
import numpy as np

import kaia_clothes as k
import kaia_patterns as pat
import kaia_sew as w
from kaia_clothes import SIDE, TAU, s, smooth_normals, unit
from kaia_finish import (CLOTH, TWILL, WOOL, Finish, Garment, Surf, band, belt, bordered, buckle, case_straps, col, guard, hood, neck, paint_cloth,
                         put, ribbed, ring_strap, rolled, row, snap, turned_cuffs, webbing, wristband)
from kaia_patterns import BACK, FRONT, HIGH, PIT, UNDER

HEM, LOW, BELT = pat.Top.hem, pat.Top.rows, pat.Top.belt
SHELL, DARK = '626d49', '48523a'
TROUSER, FUR = '6b7053', 'fdf8ec'
# Strands that swing the skirt of the coat: angles on each side, and where each strand bends.
SWAY = .30, .95, 1.60, 2.25, 2.85
BENDS = 1018., 952., 888.
SWING = dict(stiffness=85., damping=9., gravity=9.8, radius=.042, air=.55, limit=.55, carry=.90)


def tiles(f):
    """Cuts shared by pockets, tabs and straps."""
    with_ = lambda **o: bordered(**{'base': SHELL, **o})
    f.tile('pocket', (8, 1772, 150, 150), (84, 84), with_(pleat=True, seed=1))
    f.tile('flap', (168, 1772, 190, 96), (98, 46), with_(seed=2, base='727d55'))
    f.tile('tab', (168, 1880, 110, 42), (56, 22), with_(seed=3, double=False))
    f.tile('cargo', (368, 1772, 160, 150), (96, 90), with_(pleat=True, seed=4, base=TROUSER))
    f.tile('cargoflap', (538, 1772, 170, 76), (100, 42), with_(seed=5, base='7b805f'))

    f.tile('strap', (538, 1860, 170, 62), (110, 38), webbing())

    f.tile('placket', (718, 1772, 230, 52), (150, 34), band('66714b'))
    f.tile('lining', (268, 1936, 90, 60), (60, 40), band('3d4433', sewn=False))

    f.tile('guard', (718, 1836, 160, 200), (92, 118), guard())

    def coat_fur(x, y, a, b):
        streak = np.sin(x*.9+2*np.sin(y*.09+x*.3)) + .6*np.sin(x*2.1+1.3*np.sin(y*.13))
        up = y/b                                          # 0 at the skin, 1 at the tip
        colour = k.rgb('d3c1a2')[None, None]*(1-s(0, .75, up))[..., None] + k.rgb(FUR)*s(0, .75, up)[..., None]
        return colour*(1+.05*streak)[..., None], np.full(x.shape, TWILL, 'u1'), np.full(x.shape, WOOL, 'u1'), .5*streak
    f.tile('fur', (888, 1836, 60, 90), (26, 40), coat_fur)

    f.tile('rib', (8, 1936, 150, 60), (110, 42), ribbed('434a38'))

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
        put(f, name, pants, boxes[name], paint_cloth(TROUSER, seams[kind], seed=len(name)),
            {'Leg': ((7, 20), (33, 46))}.get(kind, ()))
    for name, g in coat_.low.charts.items():
        kind = name.replace('left', '').replace('right', '')
        areas = []
        if kind == 'Sleeve':
            areas = [(lambda r, c, mm: s(1.02, .98, elbow_d(r, c)), DARK, None, None)]
        put(f, name, coat_, boxes[name], paint_cloth(SHELL, seams[kind], areas=areas, seed=len(name)*3),
            {'Sleeve': ((3, 11),)}.get(kind, ()))


def elbow_d(r, c):
    """Patch on the elbow. Columns of a sleeve start under the arm in front and go round the back."""
    x = (c-13.) / 5.2
    return (abs((r-15.)/4.3)**3.4 + abs(x)**3.4)**(1/3.4)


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
        wristband(f, arm_, side, 29.6)
        ring_strap(f, arm_, 26.2, 19)
        f.patch('tab', rolled(arm_, 0), (24.9, 27.5), (17., 22.), 4.2, .8, (5, 6))
        # The inside of the hem.
        hem, out, load = coat_.surf(name+'Body').at(*np.meshgrid([0, 2.2], np.arange(FRONT+UNDER+BACK), indexing='ij'))
        f.grid('lining', hem-out*2.2, -out, load, 0.)
        # Knees.
        leg = rolled(pants.surf(name+'Leg'), 10)
        f.patch('guard', leg, (29.2, 20.8), (8.7, 16.3), 3.4, 4.5, (9, 9), round_=1.3)
    buckle(t, *belt(f, coat_, (BELT-HEM)/(PIT-HEM)*(LOW-1)))
    # Straps that hold the case on her thigh, and a cargo pocket on the other.
    case_straps(f, pants.surf('rightLeg'), pat.Legs())
    leg = pants.surf('leftLeg')
    f.patch('cargo', leg, (40.6, 33.8), (5.6, 12.4), 2.5, 7., (7, 7))
    f.patch('cargoflap', leg, (41.2, 37.9), (5.3, 12.7), 7.6, 1.4, (5, 9), arch=-.4)
    p, n, load = leg.at(38.3, 9.)
    snap(t, p+n*9.6, n, load)
    f.patch('badge', coat_.surf('leftSleeve'), (4.9, 8.5), (16.6, 20.6), 2.6, .8, (7, 7), round_=1.9)
    path, out, load = hood(f, (963, 1634, 1070, 400), SHELL)
    t.cord(path, 10, load, 'efe6d3', TWILL, n=7, width=0)
    f.fur(path, out, load, 32, 16, 46, 3)
    neck(f)
    k.goggles(t)
    boots(f)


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


def sew(t):
    """Returns the finishing of the whole look. `t` keeps hardware, boots and the neck."""
    m = pat.Mannequin(t.form)
    a, wa, pa, low_a = pat.fall_legs(m, pat.Legs())
    b, wb, pb, low_b = pat.fall_top(m, pat.Top(), [(a, pa, 4.)])
    y = t.form.pos[:, 1]*1000
    t.pos = np.where((y < 245)[:, None], t.pos, m.p)
    t.norm = smooth_normals(t.pos, t.form.tri)
    bind = lambda p, load: w.unskin(p, load, m.pose)
    b_ = pat.fall_in(turned_cuffs(b, bind(pb, wb)), 862, 28.)
    a_ = bind(pa, wa)
    # Slimmer where the coat hangs over them.
    a_ -= smooth_normals(a_, a.tri())*(25*s(846, 912, a_[:, 1]))[:, None]
    strands = pat.Strands(t.form, b_, SWAY, BENDS, SWING, (1020, 985))
    f = Finish(t, Garment(b, b_, strands.hang(b_, wb), low_b), Garment(a, a_, wa, low_a))
    f.strands = strands
    # The clothes hide her body, except at the neck and the hands.
    c = t.pos[t.form.tri].mean(1)
    t.covered = (c[:, 1] > 236) & ~((c[:, 1] > 1290) & (abs(c[:, 0]) < 95)) & ~(abs(c[:, 0]) > 470)
    gone = np.ones(len(t.pos), bool)
    gone[t.form.tri[~t.covered]] = False
    t.pos[gone] = t.form.pos[gone]*1000
    dress(f)
    return f
