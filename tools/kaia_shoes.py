"""Low shoes, socks and her bare shins, for the looks without boots.

The scan wears boots. Here they go, and each look puts a pair of its own on the same last: see `Runner` and `Canvas`."""
import numpy as np
from scipy.interpolate import CubicSpline, LinearNDInterpolator
from scipy.ndimage import gaussian_filter, gaussian_filter1d

import kaia_clothes as k
import kaia_sew as w
from kaia_clothes import SIDE, SKIN, TAU, curve, s, unit
from kaia_finish import CLOTH, HIDE, NYLON, TWILL, WAX, noise
from kaia_patterns import leg_axis

MIDDLE = 47.                   # of each foot
AROUND = 44                    # columns, from the tip of the toes over the outside to the heel and back on the inside
# The last from above, in millimetres out from the middle of the foot and ahead, and the mouth of the shoe over each point.
LAST = ((-5, 134), (10, 132), (25, 121), (37.5, 99), (42.5, 73), (40, 42), (35, 8), (32.5, -30), (30, -62), (19, -85), (0, -92),
        (-19, -85), (-29, -62), (-30, -30), (-29.5, 8), (-34, 42), (-39.5, 73), (-38, 99), (-27, 122))
MOUTH = ((0, 103, 19), (5, 103, 19), (10, 102, 18), (15, 100, 16), (19, 96, 11), (24, 87, 1), (28.5, 76, -15), (31, 67, -36), (28, 71, -60), (16, 84, -79), (0, 91, -85),
         (-16, 84, -79), (-28, 73, -60), (-31, 70, -36), (-28.5, 78, -15), (-24, 88, 1), (-19, 96, 11), (-15, 100, 16), (-10, 102, 18))


def mix(colour, into, where):
    colour += (k.rgb(into)-colour)*np.asarray(where, 'f8')[..., None]


def flex(p):
    """Weights: the toes bend at the ball, and the leg takes over above the ankle."""
    y, z = p[..., 1], p[..., 2]
    leg = s(88, 158, y)
    toes = s(68, 104, z)*(1-leg)
    return {'Toes': toes, 'Foot': 1-toes-leg, 'LowerLeg': leg}


def joints(t, name, p):
    out = np.zeros((*p.shape[:-1], len(t.form.ids)))
    for part, share in flex(p).items():
        out[..., t.form.ids[name+part]] += share
    return out


class Runner:
    """A running shoe: knitted mesh with welded overlays on a thick foam sole."""
    knit, cover, accent, foam, rubber, lace = '69734c', '353b2a', 'c3cc8a', 'eee8da', '2c2f26', 'e9e4d6'
    lining, bold = '2b2f24', 1.    # and how broad its mark is
    rows = 11

    def base(self, z):
        """Where the upper meets the sole."""
        return curve(z, (-92, 34), (-30, 31), (40, 25), (90, 23), (134, 24)) + 7*s(92, 134, z)

    def ground(self, z):
        return 9*s(96, 134, z)**1.5 + 5*s(-74, -92, z)

    def flare(self, z):
        return curve(z, (-92, 4.5), (-30, 3.), (60, 3.), (134, 2.))

    def upper(self, u, y, z, t, flat):
        """Colour, alpha, kind and height of the upper. `u` outwards, `t` from the sole to the mouth, `flat`: millimetres around and up."""
        a, b = flat
        over = y-self.base(z)
        colour = np.tile(k.rgb(self.knit).astype('f8'), (*u.shape, 1))
        kind, alpha = np.full(u.shape, CLOTH, 'u1'), np.full(u.shape, TWILL, 'u1')
        # Engineered mesh: open holes over the toes, closer at the sides.
        hole = np.hypot((a+1.9*(np.floor(b/3.3) % 2)) % 3.8-1.9, b % 3.3-1.65)
        open_ = s(1.35, .7, hole)
        colour *= (1-.34*open_*s(-50, 40, z)-.14*open_)[..., None]
        height = -.5*open_+.25*noise(a, b, 4)
        throat = self.throat(z)
        # The tongue shows between the eyestays.
        tongue = np.where(z > 8, throat-abs(u), -99.)
        mix(colour, self.lining, s(-.5, .8, tongue))
        height = np.where(tongue > 0, .5*np.cos(z*TAU/4.4)-1.2, height)
        overlays = (
            (18*s(62, 126, z)+5-over+6*s(-20, -80, z), .9),                                         # mudguard
            (np.minimum(-46-z+.32*(y-60), 80-y+9*s(18, 0, abs(u)))*.9, 1.1),                    # heel counter
            (np.where(z > 9, np.minimum(throat+11+4*s(60, 20, z)-abs(u), 88-z), -99.), 1.2),        # eyestay
        )
        for d, lift in overlays:
            d = np.minimum(d, -tongue)
            on = s(-.4, .6, d)
            mix(colour, self.cover, on)
            kind, alpha = np.where(d > 0, NYLON, kind), np.where(d > 0, WAX, alpha)
            height = height*(1-on)+on*lift
            stitch = np.exp(-((d-2.6)/.5)**2)*s(-.3, .3, np.cos((a+b)*TAU/3.4))
            mix(colour, self.accent, .6*stitch)
            height += .5*stitch
        self.mark(colour, height, u, y, z, tongue)
        # Eyelets of the laces.
        for i, (z0, half) in enumerate(self.eyes()):
            r = np.hypot(abs(u)-half, (z-z0))
            mix(colour, self.accent, s(3.6, 3., r))
            mix(colour, '15170f', s(1.9, 1.4, r))
            height += .8*s(3.8, 3., r)-1.4*s(1.9, 1.3, r)
        # Padded collar and lining.
        rim = s(.90, .96, t)*(1-s(4, 12, z)*s(.3, -.5, throat-abs(u)-3))
        mix(colour, self.lining, rim)
        height = np.where(rim > .5, .35*np.cos(a*TAU/3.), height)
        colour *= (1-.20*s(9, 0, over)*s(0, 3, over))[..., None]
        return colour, alpha, kind, height

    def mark(self, colour, height, u, y, z, tongue):
        """A wave that rises from the heel to the laces, with a thinner one under it."""
        rise = 44+30*s(-52, 26, z)+3.5*np.sin(z*.06)
        for off, half in ((0., 2.9*s(-50, -8, z)+.7), (-8.5, 1.9*s(-46, -6, z)*s(44, 10, z)+.2)):
            on = s(-.3, .5, np.minimum.reduce([self.bold*half-abs(y-rise-self.bold*off), z+46, 32-z, abs(u)-15]))*(tongue < 0)
            mix(colour, self.accent, on)
            height += .7*on

    def throat(self, z):
        """Half the width between the eyestays."""
        return curve(z, (10, 15), (30, 12.5), (55, 9.5), (78, 6.5), (84, 0), (200, -20))

    def eyes(self):
        return [(z, float(self.throat(z))+5.5) for z in (21, 34, 47, 60, 73)]

    def sole(self, r, a, z, u):
        """`r` from 0 at the upper to 1 at the ground and 2 in the middle below."""
        colour = np.tile(k.rgb(self.foam).astype('f8'), (*r.shape, 1))
        height = .3*noise(a*1.4, r*40, 9)
        wave = .44+.10*np.sin(z*.035+.6)
        mix(colour, self.accent, s(.035, .015, abs(r-wave))*s(70, 30, z))
        height -= 1.2*s(.05, .01, abs(r-wave))
        for c in (.16, .26):
            height -= .6*s(.02, .005, abs(r-c))*s(-10, -40, z)
        grip = s(.76, .79, r)
        mix(colour, self.rubber, grip)
        lug = s(-.25, .25, np.cos(a*TAU/11))
        height += grip*(1.5*lug*s(1.25, 1.1, r)+1.2*s(1.1, 1.25, r)*np.sign(np.sin(a*TAU/16)*np.sin(r*TAU*2.6)))
        colour *= (1-.16*s(.06, 0, r))[..., None]
        return colour, np.full(r.shape, WAX, 'u1'), np.full(r.shape, HIDE, 'u1'), height


class Trainer(Runner):
    """A heavier trainer of ivory leather, with grey overlays, a broad wave and a tab at the heel."""
    knit, cover, accent, foam, rubber, lace = 'f1ebdd', 'c9ced2', '2f4a78', 'f4efe3', '2a3f63', 'f6f2e8'
    lining, bold = '2a3f63', 1.5

    def base(self, z):
        return super().base(z)+2.

    def flare(self, z):
        return super().flare(z)+1.2

    def mark(self, colour, height, u, y, z, tongue):
        """The same wave, broader, and a tab at the heel."""
        super().mark(colour, height, u, y, z, tongue)
        tab = s(-.4, .5, np.minimum(13-abs(u), y-60))*(z < -60)
        mix(colour, self.accent, tab)
        height += .8*tab


class Canvas(Runner):
    """A canvas shoe: a rubber toe cap, a taped sole and metal eyelets."""
    knit, cover, accent, foam, rubber, lace = '6c7350', 'efe7d6', 'efe7d6', 'f1eadb', 'd9cfbb', 'f3ede0'
    lining = '4b5138'
    tape, eyelet = '3c4230', 'c9c6bb'

    def base(self, z):
        return 24.+3*s(100, 134, z)

    def ground(self, z):
        return 5*s(104, 134, z)**1.5

    def flare(self, z):
        return 1.6+0*z

    def upper(self, u, y, z, t, flat):
        a, b = flat
        over = y-self.base(z)
        colour = np.tile(k.rgb(self.knit).astype('f8'), (*u.shape, 1))
        kind, alpha = np.full(u.shape, TWILL, 'u1'), np.full(u.shape, TWILL, 'u1')
        weave = np.cos(a*TAU/1.9)*np.cos(b*TAU/1.9)
        colour *= (1+.05*weave+.05*noise(a, b, 3))[..., None]
        height = .3*weave
        throat = self.throat(z)
        tongue = np.where(z > 8, throat-abs(u), -99.)
        colour *= (1-.13*s(-.5, .8, tongue))[..., None]
        height = np.where(tongue > 0, height-1.4, height)
        thread = lambda d: np.exp(-(d/.45)**2)*s(-.3, .3, np.cos((a+b)*TAU/3.2))
        # Seams: the eyestay in two rows, the quarter at the side and the strip at the heel.
        stay = np.where(z > -4, np.minimum(throat+12-abs(u), 90-z), -99.)
        quarter = z+14-.55*(y-50)
        back = 9-abs(u)-60*s(-70, -40, z)
        for d in (stay-1., stay-3.6, np.where(abs(u) > 14, quarter, 99.), np.where(z < -60, 9-abs(u), 99.)):
            line = thread(d)*(tongue < 0)
            mix(colour, self.lace, .75*line)
            height += .5*line
        height += .7*s(-.3, .5, np.minimum(stay, -tongue))+.7*s(-.3, .4, back)
        # Rubber over the toes, with a bumper in front.
        cap = z-92+.0045*u*u
        on = s(-.4, .6, cap)
        mix(colour, self.cover, on)
        mix(colour, self.tape, on*s(1.3, .8, abs(cap-2.2)))
        kind, alpha = np.where(cap > 0, HIDE, kind), np.where(cap > 0, WAX, alpha)
        height = height*(1-on)+1.3*on
        for z0, half in self.eyes():
            r = np.hypot(abs(u)-half, z-z0)
            mix(colour, self.eyelet, s(3.3, 2.8, r))
            mix(colour, '1c1d18', s(1.7, 1.3, r))
            height += .9*s(3.5, 2.8, r)-1.6*s(1.8, 1.2, r)
        rim = s(.90, .95, t)*(1-s(4, 12, z)*s(.3, -.5, throat-abs(u)-3))
        mix(colour, self.lining, .8*rim)
        colour *= (1-.22*s(7, 0, over)*s(0, 2, over))[..., None]
        return colour, alpha, kind, height

    def sole(self, r, a, z, u):
        colour = np.tile(k.rgb(self.foam).astype('f8'), (*r.shape, 1))
        height = .15*noise(a, r*30, 9)
        mix(colour, self.tape, s(.035, .02, abs(r-.24)))
        height -= .8*s(.05, .015, abs(r-.24))
        # Ribs around the toes.
        height += .6*np.cos(r*TAU/.09)*s(84, 92, z)*s(.34, .4, r)*s(.86, .8, r)
        mix(colour, self.rubber, s(.88, .92, r))
        height += s(1.05, 1.15, r)*.9*np.sign(np.sin(a*TAU/9)*np.sin(r*TAU*4))
        colour *= (1-.16*s(.06, 0, r))[..., None]
        return colour, np.full(r.shape, WAX, 'u1'), np.full(r.shape, HIDE, 'u1'), height


def around(points, n=AROUND):
    """A closed curve through `points` at `n` + 1 even steps along `LAST`."""
    q = np.array((*LAST, LAST[0]), 'f8')
    d = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(q, axis=0), axis=1))])
    v = np.array((*points, points[0]), 'f8')
    return CubicSpline(d, v, bc_type='periodic')(np.linspace(0, d[-1], n+1)), np.linspace(0, d[-1], n+1)


def upper(cut):
    """The left upper as a grid: (out, height, ahead), from the sole to the mouth and a little way in, and the share of that way."""
    (low, along), (top, _) = around(LAST), around(MOUTH)
    u, z = low.T
    start = np.column_stack([u, cut.base(z), z])
    t = np.linspace(0, 1, cut.rows)
    way = lambda v: np.interp(t, np.linspace(0, 1, 11), v)[:, None]
    toe = s(-6, 104, z)
    heel = s(-10, -60, z)
    rise = way((0, .13, .25, .34, .41, .49, .58, .68, .79, .90, 1))*toe+way(np.linspace(0, 1, 11))*(1-toe)
    ahead = way((0, -.008, .012, .05, .12, .23, .37, .52, .68, .84, 1))
    side = way((0, -.04, -.02, .05, .15, .28, .43, .58, .72, .86, 1))
    move = ahead*toe+(side*(1-heel)+way(np.linspace(0, 1, 11))*heel)*(1-toe)
    p = np.empty((cut.rows, len(u), 3))
    p[..., 1] = start[:, 1]+(top[:, 1]-start[:, 1])*rise
    for i in (0, 2):
        p[..., i] = start[:, i]+(top[:, i]-start[:, i])*move
    # Full at the heel and hollow under the ankle bones.
    out = unit(np.column_stack([u, 0*u, (z+20)*.6]))
    belly = np.sin(np.pi*t)[:, None]*(2.2*heel-1.6*s(20, -10, z)*(1-heel))
    p += out*belly[..., None]
    p[:, :-1] = gaussian_filter1d(p[:, :-1], .7, axis=1, mode='wrap')
    p[:, -1] = p[:, 0]
    # The padded edge turns in.
    into = unit((p[-1].mean(0)-p[-1])*(1, 0, 1))
    rim = [p[-1]+into*1.6+(0, 2., 0), p[-1]+into*4.6+(0, 1., 0), p[-1]+into*6.5-(0, 12., 0)]
    return np.concatenate([p, rim]), along


def sole(cut):
    """The left sole from under the upper down and in to the middle of the tread, and how far along that is: 1 at the ground, 2 in the middle."""
    low, along = around(LAST)
    u, z = low.T
    d = np.gradient(low[:-1], axis=0)
    d[0] = low[1]-low[-2]
    out = unit(np.column_stack([-d[:, 1], d[:, 0]]))
    out *= np.sign((out*(low[:-1]-(0, 20))).sum())
    out = np.vstack([out, out[:1]])
    top, ground, flare = cut.base(z), cut.ground(z), cut.flare(z)
    rows, r = [], []
    for share, far in ((-.10, -2.), (-.07, .8), (.0, 1.4), (.35, .55), (.78, 1.), (.95, .9), (1., -.6)):
        reach = far if share < .1 else flare*far
        y = top+1.5-(top+1.5-ground)*max(share, 0)+(2. if share < -.08 else 1.6 if share < 0 else 0)
        rows.append(np.column_stack([u+out[:, 0]*reach, y, z+out[:, 1]*reach]))
        r.append(max(share, 0))
    for share, r_ in ((.55, 1.4), (.02, 2.)):
        rows.append(np.column_stack([u*share, ground+1.2, np.clip(z, -84, 124)]))
        r.append(r_)
    r[:3] = 0., .01, .04
    return np.array(rows), np.array(r), along


def tiles(f, cut, box):
    """Paints one pair into `box`: (left, top, width) on the canvas, 342 high."""
    x0, y0, wide = box
    p, along = upper(cut)
    rows, cols = p.shape[:2]
    t = np.minimum(1, np.arange(rows)/(cut.rows-1))+np.maximum(0, np.arange(rows)-cut.rows+1)*.05

    def on(x, y, a, b):
        r, c = y/b*(rows-1), x/a*(cols-1)
        q = w.read(p, r, c, 3)
        return cut.upper(q[..., 0], q[..., 1], q[..., 2], np.interp(r, np.arange(rows), t), (x, y))
    f.tile('upper', (x0, y0, wide, 210), (along[-1], 108), on)
    q, share, _ = sole(cut)

    def below(x, y, a, b):
        r, c = y/b*(len(q)-1), x/a*(cols-1)
        v = w.read(q, r, c, 1)
        return cut.sole(np.interp(r, np.arange(len(q)), share), x, v[..., 2], v[..., 0])
    f.tile('sole', (x0, y0+226, wide, 116), (along[-1], 64), below)


def shoes(f, cut):
    """Both shoes with their laces. `tiles` comes first."""
    t = f.t
    for side, name in SIDE:
        place = lambda v: np.stack([side*(MIDDLE+v[..., 0]), v[..., 1], v[..., 2]], -1)
        p, _ = upper(cut)
        q, _, _ = sole(cut)
        for tile, v in (('upper', p), ('sole', q)):
            centre = np.array([0, 48. if tile == 'upper' else 20., 20.])
            out = unit((v-centre)*((1, .9, .55) if tile == 'upper' else (1, 1.5, .5)))
            if tile == 'upper':
                out[-2:] *= -1
            at = place(v)
            f.grid(tile, at, out*(side, 1, 1), joints(t, name, at), .45, keep_normals=False)
        # Laces run from eye to eye and end in a bow.
        body = p[:cut.rows]
        skin = LinearNDInterpolator(body[3:, :-1][..., [0, 2]].reshape(-1, 2), body[3:, :-1, 1].ravel())

        def lie(u, z, lift):
            return np.column_stack([u, skin(u, z)+lift, z])
        eyes = cut.eyes()
        for i, (z, half) in enumerate(eyes):
            u = np.linspace(-half, half, 5)
            a = place(lie(u, np.full(5, z*1.), np.array((-.6, 1.9, 2.4, 1.9, -.6))))
            t.cord(a, 1.7, joints(t, name, a), cut.lace, TWILL, n=5, width=.25)
            if i:
                last, wide = eyes[i-1]
                for sign in (1, -1):
                    a = place(lie(np.linspace(-sign*wide, sign*half, 4), np.linspace(last, z, 4), np.array((-.4, 1.3+.5*sign, 1.3+.5*sign, -.4))))
                    t.cord(a, 1.5, joints(t, name, a), cut.lace, TWILL, n=4, width=.25)
        z, _ = eyes[0]
        knot = lie(np.zeros(1), np.array([z+2.]), 4.)[0]
        for sign in (1, -1):
            for path in (((0, 0, 0), (7, 4, 3), (15, 3, 7), (19, -4, 11), (15, -7, 12), (7, -2, 7), (1, 0, 2)),
                         ((0, 0, 1), (5, 1, 7), (10, -6, 15), (13, -13, 22))):
                path = np.array(path, 'f8')
                path = CubicSpline(np.arange(len(path)), path)(np.linspace(0, len(path)-1, 2*len(path)-1))
                a = place(knot+path*(sign, 1, 1))
                t.cord(a, 1.6, joints(t, name, a), cut.lace, TWILL, n=5, width=.25)
        a = place(knot+np.array(((-3, 0, 0), (0, 1.2, .5), (3, 0, 0))))
        t.cord(a, 2.6, joints(t, name, a), cut.lace, TWILL, n=5, width=.25)


# ---------- Her shins and socks ----------
def ankle(y, side, turn, n=32):
    """A ring around the bare left or right ankle and shin at height `y`, without boots."""
    back = curve(y, (60, -78), (90, -79), (112, -74), (140, -68.5), (178, -68), (215, -72), (255, -78), (300, -83))
    front = curve(y, (60, 26), (76, 21), (92, 13), (112, 5), (140, 0), (178, -3), (215, -3), (255, -2), (300, 0))
    wide = curve(y, (60, 26), (90, 27), (112, 26.5), (140, 25), (178, 25.5), (215, 29), (255, 33.5), (300, 37))
    x = curve(y, (60, 47), (190, 50), (300, 51))
    # A shin is narrower at the front, the tendon at the back narrower still.
    c = np.cos(turn)
    u = np.sin(turn)*(1-.10*np.maximum(c, 0)**2-curve(y, (80, .12), (130, .30), (190, .20), (260, .04))*np.maximum(-c, 0)**1.5)
    p = np.column_stack([u*wide, np.full(len(turn), y*1.), (front+back)/2+c*(front-back)/2])
    # The bones at either side.
    for sign, h, z, size in ((1, 93, -40, 3.2), (-1, 101, -30, 3.)):
        p[:, 0] += sign*size*np.exp(-((y-h)/13.)**2-((p[:, 2]-z)/13.)**2)*(p[:, 0]*sign > 0)
    p[:, 0] = side*(x+p[:, 0])
    return p


def leg_rows(f, side, heights, lift=0., n=32):
    """Rings around one leg, and the weights of the scan there. Above the ankle they follow its shape, without its edges."""
    turn = np.linspace(0, TAU, n+1)
    d = np.column_stack([side*np.sin(turn), 0*turn+1e-5, np.cos(turn)])
    heights = np.asarray(heights, 'f8')
    high = np.flatnonzero(heights > 262)
    rows = np.array([ankle(y, side, turn) for y in heights])
    load = np.zeros((*rows.shape[:2], len(f.t.form.ids)))
    if len(high):
        x, z = leg_axis(heights[high])
        centre = np.column_stack([side*x, heights[high], z])
        hits = [[f.t.cast(c, e, trunk=False, side=side) for e in d[:-1]] for c in centre]
        far = np.array([[np.linalg.norm((p-c)*(1, 0, 1)) for p, _ in row] for row, c in zip(hits, centre)])
        far = gaussian_filter(far, (1.3, 1.1), mode=('nearest', 'wrap'))
        far = np.hstack([far, far[:, :1]])
        own = centre[:, None]+d*(1, 0, 1)*far[..., None]
        rows[high] += (own-rows[high])*s(262, 306, heights[high])[:, None, None]
        load[high, :-1] = gaussian_filter(np.array([[w_ for _, w_ in row] for row in hits]), (1.6, 1.2, 0), mode=('nearest', 'wrap', 'nearest'))
        load[:, -1] = load[:, 0]
    for i, y in enumerate(heights):
        rows[i] += unit((rows[i]-rows[i].mean(0))*(1, 0, 1))*(lift(y) if callable(lift) else lift)
    return rows, load


def barefoot(t, high=318.):
    """Takes off the boots of the scan, and the legs up to `high`: to call after `conceal`."""
    t.covered |= (t.pos[t.form.tri, 1].max(1) < high) & (t.form.arm[t.form.tri].max(1) < .3)


def cuffs(f, tile, leg, side, name, heights, lift=(-2., 2.6, 4.2, 4.2, 2.6, -.5), n=32):
    """Ribbing from the hem of a trouser leg down to the last of `heights`, close around the ankle."""
    t = f.t
    hem, _, load = leg.at(np.zeros(leg.p.shape[1]-1), np.arange(leg.p.shape[1]-1))
    ring, _ = leg_rows(f, side, heights, n=n)
    flat = unit((ring-ring.mean(1, keepdims=True))*(1, 0, 1))
    p = ring+flat*np.array(lift)[:, None, None]
    # It starts on the hem itself: the nearest point all around.
    centre = hem.mean(0)
    angle = np.unwrap(np.arctan2(hem[:, 0]-centre[0], hem[:, 2]-centre[2]))
    order = np.argsort(angle % TAU)
    read = lambda v: np.stack([np.interp(np.arctan2(flat[0, :, 0], flat[0, :, 2]) % TAU, (angle % TAU)[order], v[order, i], period=TAU)
                               for i in range(v.shape[1])], 1)
    edge, own = read(hem), read(load)
    p = np.concatenate([[edge+(0, 9., 0)-flat[0]*4, edge-flat[0]*1.2-(0, 1., 0)], p])
    flat = np.concatenate([flat[:1], flat[:1], flat])
    way = s(edge[:, 1].mean(), heights[0]-8, p[..., 1])[..., None]
    weights = own*(1-way)+joints(t, name, p)*way
    r = np.concatenate([[0, .25], np.linspace(.6, 3.9, len(heights)-1), [4.]])
    for c in range(0, n, 8):
        sel = slice(c, c+9)
        f.grid(tile, p[:, sel], flat[:, sel], weights[:, sel], .45, r=r)


def shins(f, low, high=318.):
    """Her legs from `high`, which the clothes hide, down to `low`, in place of the boots of the scan: to call after `conceal`."""
    t = f.t
    found = []
    for side, name in SIDE:
        # Closer together at the knee, where they bend.
        ys = np.concatenate([np.arange(low, 262, 18.), np.arange(262, min(high, 500), 26.), np.arange(500, min(high, 640), 15.), np.arange(640, high, 27.), [high]])
        p, load = leg_rows(f, side, ys, lambda y: -18.*s(high-58, high-30, y)*(high > 400), n=24)
        below = s(300, 170, p[..., 1])[..., None]
        load = load*(1-below)+joints(t, name, p)*below
        load = np.where(load < .004, 0, load)
        found.append((side, p[:, :-1], (load/load.sum(-1, keepdims=True))[:, :-1]))
    barefoot(t, high)
    for side, p, load in found:
        t.grid(p, load, k.FAIR, SKIN, outward=p-p.mean(1, keepdims=True), width=.5)


def socks(f, tile, top, rib=26., low=62.):
    """Knitted socks up to `top`, with a ribbed cuff that holds them: tile rows run from the foot to the edge."""
    t = f.t
    for side, name in SIDE:
        ys = np.array([low, 74, 86, 98, 110, 124, *np.linspace(138, top-rib, max(2, int((top-rib-138)/16)+1)), top-rib+2, top-rib*.5, top-1.5, top, top-3])
        p, _ = leg_rows(f, side, ys, lambda y: 1.8+1.3*s(top-rib-1, top-rib+2, y))
        n = unit((p-p.mean(1, keepdims=True))*(1, 0, 1))
        p[-1] -= n[-1]*3.4
        n[-1] *= -1
        r = np.interp(ys, (low, top-rib, top), (0, 2.6, 4.))
        r[-1] = 4.
        for c in range(0, 32, 16):
            sel = slice(c, c+17)
            f.grid(tile, p[:, sel], n[:, sel], joints(t, name, p[:, sel]), .45, r=r, c=np.linspace(0, 4, 17))


def knitted(base, stripe=None, share=.65):
    """For socks: plain knit up to `share`, ribbed above."""
    def paint(x, y, a, b):
        colour = np.tile(k.rgb(base).astype('f8'), (*x.shape, 1))
        cuff = s(-.01, .01, y/b-share)
        stitch = np.cos(x*TAU/2.2)*np.cos(y*TAU/2.)
        rib = np.cos(x*TAU/3.4)
        colour *= (1+.03*noise(x, y, 5)+(1-cuff)*.03*stitch+cuff*.07*rib)[..., None]
        fold = (1-cuff)*.45*np.sin(y*.30+1.3*np.sin(x*.05))*s(.12, .25, y/b)
        for colour_, at, half in stripe or ():
            mix(colour, colour_, s(half+.4, half-.4, abs(y-at*b)))
        return colour, np.full(x.shape, TWILL, 'u1'), np.full(x.shape, CLOTH, 'u1'), (1-cuff)*.07*stitch+cuff*.42*rib+fold
    return paint
