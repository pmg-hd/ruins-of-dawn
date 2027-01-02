"""The winter look: a field parka, padded trousers and shearling, cut and sewn."""
import numpy as np

import kaia_clothes as k
import kaia_patterns as pat
import kaia_sew as w
from kaia_clothes import SIDE, TAU, s, smooth_normals, unit
from kaia_finish import (CLOTH, HIDE, METAL, TWILL, WAX, WOOL, Finish, Garment, Surf, band, belt, bends, boot_laces, bordered, buckle, case_straps, col, creases, guard, hood, knee,
                         knee_seams, neck, paint_cloth, put, ribbed, ring_strap, rolled, row, snap, stacked, turned_cuffs, webbing, wristband)
from kaia_patterns import BACK, FRONT, HIGH, PIT, UNDER

HEM, LOW, BELT = pat.Top.hem, pat.Top.rows, pat.Top.belt
SHELL, DARK = '5d674a', '454e39'
TROUSER, PATCH, FUR = '656a51', '555b46', 'fdf8ec'
# Strands that swing the skirt of the coat: angles on each side, and where each strand bends.
SWAY = .30, .95, 1.60, 2.25, 2.85
BENDS = 1018., 952., 888.
SWING = dict(stiffness=85., damping=9., gravity=9.8, radius=.042, air=.55, limit=.55, carry=.90)


def tiles(f):
    """Cuts shared by pockets, tabs and straps."""
    with_ = lambda **o: bordered(**{'base': SHELL, **o})
    f.tile('pocket', (8, 1772, 150, 150), (84, 84), with_(pleat=True, seed=1))
    f.tile('flap', (168, 1772, 190, 96), (98, 46), with_(seed=2, base='69744f'))
    f.tile('tab', (168, 1880, 110, 42), (56, 22), with_(seed=3, double=False))
    f.tile('cargo', (368, 1772, 160, 150), (96, 90), with_(pleat=True, seed=4, base=TROUSER))
    f.tile('cargoflap', (538, 1772, 170, 76), (100, 42), with_(seed=5, base='737a5c'))

    f.tile('strap', (538, 1860, 170, 62), (110, 38), webbing())

    f.tile('placket', (718, 1772, 230, 52), (150, 34), band('606b4a'))
    f.tile('lining', (268, 1936, 90, 60), (60, 40), band('3d4433', sewn=False))

    f.tile('guard', (718, 1836, 160, 200), (92, 118), guard())

    def coat_fur(x, y, a, b):
        streak = np.sin(x*2.1+1.3*np.sin(y*.13))
        up = y/b                                          # 0 at the skin, 1 at the tip
        tone = np.array([.86, .95, 1.])[np.minimum(2, (x/a*4/1.4).astype(int))]     # of each lock, side by side
        colour = k.rgb('b79f78')[None, None]*(1-s(0, .85, up))[..., None] + k.rgb(FUR)*(tone*s(0, .85, up))[..., None]
        return colour*(1+.03*streak)[..., None], np.full(x.shape, TWILL, 'u1'), np.full(x.shape, WOOL, 'u1'), .12*streak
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

    def visor(x, y, a, b):
        """One pane of tinted glass in a rubber frame. `x` runs up, `y` across."""
        v, u = 2*x/a-1, 2*y/b-1
        nose = np.exp(-(u/.17)**2)
        edge = ((abs(u)**3.4 + (abs(v-.16*nose)*(1+.22*nose))**3.4)**(1/3.4)-.80)*a/2
        glass = s(.5, -.5, edge)
        colour = np.tile(k.rgb('33383c').astype('f8'), (*x.shape, 1))*(1+.25*np.exp(-((edge-5)/1.4)**2))[..., None]
        sky = k.rgb('4b7389')+(k.rgb('8fb9c8')-k.rgb('4b7389'))*s(-.25, .25, v+.25*u*u)[..., None]
        shine = np.maximum(s(.05, .02, abs(u+.52-.22*v)), .7*s(.022, .008, abs(u+.40-.22*v)))*s(.9, .6, abs(v))
        sky += (k.rgb('eefafc')-sky)*.75*shine[..., None]
        colour += (sky-colour)*glass[..., None]
        material = np.where(glass > .5, METAL, WAX).astype('u1')
        return colour, material, np.full(x.shape, HIDE, 'u1'), 1.6*s(7, 3, edge)*s(0, 2, edge)
    f.tile('visor', (1118, 1010, 124, 268), (62, 150), visor)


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
    folds = creases(bends(25.2, 47., pat.ROUND, .9)+stacked(pat.ROUND, 14.2, 2.8, 5, seed=6), pat.ROUND)
    seams = {
        'Body': [col(0., stitch=(), groove=.1), row(0.9, groove=.2, stitch=(0., 5.)), col(FRONT+.5), col(half+.5)],
        'Front': [row(HIGH-4.2, stitch=(3.5, 8.))],
        'Back': [row(yoke, stitch=(3.5, 8.))],
        'Sleeve': [row(0., stitch=(4., 8.)), row(24.5, stitch=(3.5,)),
                   (lambda r, c, mm: (elbow_d(r, c)-1)*26, lambda r, c, mm: r*mm[1].mean()+c*mm[0].mean(), dict(groove=.8, stitch=(4.,), pucker=.1)),
                   col(4., stitch=(4.,))],
        'Leg': [col(9.2, stitch=(4., 8.5)), col(22.5, stitch=(4.,)),
                *knee_seams()],
        'Hip': [],
    }
    for name, g in f.pants.low.charts.items():
        kind = name.replace('left', '').replace('right', '')
        leg = kind == 'Leg'
        put(f, name, pants, boxes[name],
            paint_cloth(TROUSER, seams[kind], seed=len(name), relief=folds if leg else None, shade=.06,
                        areas=[(lambda r, c, mm: s(1.01, .99, knee(r, c)), PATCH, None, None)] if leg else ()),
            ((7, 20), (33, 46)) if leg else (), .3)
    for name, g in coat_.low.charts.items():
        kind = name.replace('left', '').replace('right', '')
        areas = []
        if kind == 'Sleeve':
            areas = [(lambda r, c, mm: s(1.02, .98, elbow_d(r, c)), DARK, None, None)]
        put(f, name, coat_, boxes[name], paint_cloth(SHELL, seams[kind], areas=areas, seed=len(name)*3),
            {'Sleeve': ((3, 11), (17, 24)), 'Body': ((2, 9),)}.get(kind, ()), .3)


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
    r = np.linspace(.15, LOW-1+9., 34)
    p, n, load = front.at(r, np.full(34, c+.35))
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
        f.grid('lining', hem-out*3.4, -out, load, 0.)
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
    t.cord(path, 10, load, 'd9c8a8', TWILL, n=7, width=0)
    f.fur(path, out, load, 34, 15, 47, 3)
    neck(f)
    goggles(f)
    boots(f)


def goggles(f):
    """Snow goggles, pulled down round her neck."""
    t = f.t
    t.turned((0, 0, -8), [(1361, 43, 48), (1363, 68, 78), (1386, 62, 67), (1394, 42, 43)], 'upperChest', '383635', WAX, n=24)
    u = np.concatenate([[-1, -1], np.linspace(-.95, .95, 15), [1, 1]])
    v = np.array([-1, -1, -.84, -.45, 0, .45, .84, 1, 1])
    uu, vv = np.meshgrid(u, v, indexing='ij')
    round_ = 1-.5*s(.62, 1, abs(uu))**2
    a = uu*1.12
    # Domed glass, and edges that turn back to her neck.
    dome = 5*(1-uu**2)*(1-vv**2)
    dome[[0, -1]] = dome[:, [0, -1]] = -15
    nose = 9*np.exp(-(uu/.16)**2)*np.clip(-vv, 0, 1)
    p = np.stack([76*np.sin(a)/np.sin(1.12), 25*vv*round_+nose, 38*np.cos(a)-38], -1)
    n = unit(np.stack([np.sin(a), .25*vv, np.cos(a)], -1))
    # They lean on the slope of her chest, low enough to leave the throat free for a choker.
    lean = .42
    turn = np.array([[1, 0, 0], [0, np.cos(lean), -np.sin(lean)], [0, np.sin(lean), np.cos(lean)]])
    p, n = p@turn+(0, 1336, 0), n@turn
    q = f.coat.q[f.coat.q[:, 2] > 20]
    near = [q[np.hypot(*(q[:, :2]-v).T) < 9, 2] for v in p[2:-2, 2:-2, :2].reshape(-1, 2)]
    under = np.array([z.max() if len(z) else -99 for z in near])
    p[..., 2] += np.max(under-p[2:-2, 2:-2, 2].ravel())-4
    bone = t.weight('upperChest')
    grow = lambda q: np.concatenate([[0, 0], np.linspace(.025, .975, len(q)-4), [1, 1]])*4
    f.grid('visor', p+n*dome[..., None], n, np.broadcast_to(bone, (*p.shape[:2], len(bone))), .5, r=grow(u), c=2+2*v)


def boots(f):
    t = f.t
    for side, name in SIDE:
        bone = t.weight(name+'LowerLeg')
        a = np.linspace(0, TAU, 21)
        path = np.column_stack([side*50+43.5*np.sin(a), np.full(21, 227.), -36+58*np.cos(a)])
        out = np.column_stack([np.sin(a), np.full(21, .25), np.cos(a)])
        t.cord(path, 12, bone, 'd9c8a8', TWILL, n=6, width=0)
        f.fur(path, out, np.tile(bone, (21, 1)), 23, 13, 20, 5+side, ((-.9, 1.), (0., 1.05), (1., .95)))
    boot_laces(t, 'ae9371')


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
