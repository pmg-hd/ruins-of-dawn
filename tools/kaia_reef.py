"""The reef look: a two-piece of the same neoprene as the wetsuit, cut for warm water."""
import numpy as np
from scipy.ndimage import gaussian_filter1d
from scipy.spatial import cKDTree

import kaia_patterns as pat
import kaia_sew as w
from kaia_clothes import BORDER, FAIR, HEIGHT, METAL, SIDE, SIZE, SKIN, TAU, WIDTH, curve, s, unit
from kaia_finish import NYLON, WAX, Finish, FittedCloth, Garment, band, conceal, noise, shoulder, waist
from kaia_tide import NIGHT, THREAD, boots, cuffs, emblem, evenly, flow, mix, panels, spot, tiles

NAVY, BLUE, PALE = '234882', '318bc8', 'c5f3ff'
WAIST = 996., 1160.
TOP = 1017.                     # upper edge of the briefs


# ---------- The briefs ----------
# The edge at the leg, from the middle of the front around the hip to the middle of the back: angle and height.
LEG = flow((0, 864), (.25, 866), (.45, 878), (.70, 900), (.95, 921), (1.25, 938), (1.60, 943), (1.95, 932), (2.20, 911), (2.45, 892), (2.66, 877), (2.84, 867), (np.pi, 864))


def briefs(p):
    """How far above the edge at the leg, in millimetres of height. Between her legs the cloth goes under."""
    x, y, z = np.moveaxis(p, -1, 0)
    u = abs(x)
    edge = LEG(np.arctan2(u, z-2))
    return y - (864+(edge-864)*s(8, 42, u))


def clipped(points, tri, f):
    """The part of a mesh where `f` is positive. `points`: arrays with a row for each vertex.

    Returns the arrays, the triangles and the edges along the cut."""
    f = np.where(abs(f) < 1e-3, 1e-3, f)
    points, tri, rim, made, out = [list(v) for v in points], np.asarray(tri), [], {}, []

    def between(i, j):
        key = min(i, j), max(i, j)
        if key not in made:
            i, j = key
            t = f[i]/(f[i]-f[j])
            for v in points:
                v.append(v[i]+(v[j]-v[i])*t)
            made[key] = len(points[0])-1
        return made[key]
    inside = f[tri] > 0
    out += tri[inside.all(1)].tolist()
    for row, side in zip(tri[inside.any(1) & ~inside.all(1)], inside[inside.any(1) & ~inside.all(1)]):
        alone = side if side.sum() == 1 else ~side
        a, b, c = np.roll(row, -int(alone.argmax()))
        ab, ac = between(a, b), between(a, c)
        if side.sum() == 1:
            out.append([a, ab, ac])
            rim.append((ab, ac))
        else:
            out += [[ab, b, c], [ab, c, ac]]
            rim.append((ac, ab))
    return [np.array(v) for v in points], np.array(out), rim


def loops(rim):
    """Edges that follow each other, as closed lines."""
    after, found = dict(rim), []
    while after:
        first, at = after.popitem()
        line = [first, at]
        while at in after and at != first:
            at = after.pop(at)
            line.append(at)
        found.append(line)
    return found


def even_line(points, line, step, smooth=7):
    """Points, normals and weights along a closed line, `step` apart."""
    p = points[0][line]
    d = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(p, axis=0), axis=1))])
    at = np.linspace(0, d[-1], int(round(d[-1]/step))*4+1)
    out = []
    for v in points:
        v = np.stack([np.interp(at, d, v[line, c]) for c in range(v.shape[1])], 1)[:-1]
        for _ in range(smooth*4):
            v = (np.roll(v, 1, 0)+np.roll(v, -1, 0)+2*v)/4
        out.append(np.vstack([v, v[:1]])[::4])
    return out


def on_cloth(cloth, tri, p, n):
    """Back onto the light mesh of the cloth, where smoothing took a line off it."""
    near = tri[abs(cloth.p[tri, 1].mean(1)-900) < 70]
    share = np.array([(i, j, 6-i-j) for i in range(7) for j in range(7-i)])/6
    at, out = (np.einsum('sk,tkc->tsc', share, v[near]).reshape(-1, 3) for v in (cloth.p, cloth.n))
    _, i = cKDTree(at).query(p)
    out = unit(out[i])
    return p+out*((at[i]-p)*out).sum(1, keepdims=True), unit(n+out)


def jersey(x, y, z, flank, seam, shadow):
    """Flatlock seams, smooth stretch panels and fine embossed dots on the side inserts."""
    colour, alpha, kind, height = panels(x, y, z, ((flank, BLUE),), (seam,), plain=NAVY)
    d = evenly(flank, x, y, z)
    # Piping runs parallel to the panel even where the seam curves around a hip.
    tape = s(2.1, 1.3, abs(d-7.8))
    mix(colour, PALE, .92*tape)
    mix(colour, '163664', .77*s(1.5, .8, abs(d-12.)))
    # The surface is closed. Only the outer laminate has a texture.
    u, v = z+.5*abs(x), y
    dots = np.hypot((u+2.8*np.floor(v/4.8)) % 5.6-2.8, v % 4.8-2.4)
    grip = s(14, 25, d)*s(1.55, .64, dots)
    mix(colour, NIGHT, .36*grip)
    colour *= (1-.21*shadow-.12*s(-12, -2, d)*s(2, -2, d)+.055*noise(u, v))[..., None]
    return colour, alpha, kind, height+.52*tape-.36*grip


def briefs_cloth(x, y, z):
    u = abs(x)
    flank = np.where(u > 60, 38-abs(z+3+.19*(y-960)), -99.)
    # The reinforced yoke sweeps up from the centre to the two side panels.
    seam = np.where(flank < 0, y-958-.00165*u*u+10*s(20, -45, z), 99.)
    edge = briefs(np.stack([x, y, z], -1))
    colour, alpha, kind, height = jersey(x, y, z, flank, seam, s(967, 986, y)+s(20, 6, edge))
    gather = s(25, 60, u)*s(110, 68, u)*s(60, 10, edge)
    height += .55*gather*np.sin(.37*edge+.17*u)
    return colour, alpha, kind, height


def lower(f):
    """Legs, hips and the briefs in one surface: skin up to the edge, neoprene from there on. Nothing can open between them."""
    cloth, body = f.pants, f.coat
    boxes = {'rightHip': (8, 8, 700, 300), 'leftHip': (716, 8, 700, 300), 'rightLeg': (8, 316, 700, 250), 'leftLeg': (716, 316, 700, 250)}
    panels = []
    for name, grid in cloth.low.charts.items():
        fine = cloth.fine.charts[name]
        f.canvas.place(name, boxes[name], grid.shape, spot(cloth.p[grid], briefs_cloth), cloth.p[grid], cloth.n[grid],
                       cloth.q[fine], cloth.fine_n[fine], cloth.hollow[fine])
        rows, cols = grid.shape
        i = np.arange(rows*cols).reshape(rows, cols)
        q = np.stack([i[:-1, :-1], i[:-1, 1:], i[1:, 1:], i[1:, :-1]], -1).reshape(-1, 4)
        if name in cloth.low.flipped:
            q = q[:, ::-1]
        at = grid.ravel()
        # The quads fan out at the gusset. Cut across the shorter diagonal
        # on either leg so a long, skewed triangle cannot kink the binding.
        a, b, c, d = body.p[at[q]].transpose(1, 0, 2)
        flip = np.linalg.norm(a-c, axis=1) > np.linalg.norm(b-d, axis=1)
        q[flip] = np.roll(q[flip], -1, axis=1)
        tri = np.vstack([q[:, [0, 1, 2]], q[:, [0, 2, 3]]])
        panels.append(at[tri])
        uv = f.canvas.uv(name, *np.meshgrid(np.arange(rows), np.arange(cols), indexing='ij')).reshape(-1, 2)
        # Neoprene.
        mine = [cloth.p[at], cloth.n[at], cloth.w[at], uv]
        mine, part, _ = clipped(mine, tri, briefs(body.p[at]))
        part = part[mine[0][part][..., 1].min(1) < TOP]
        mine, part, _ = clipped(mine, part, TOP-mine[0][:, 1])
        used, index = np.unique(part, return_inverse=True)
        p, n, load, uv = (v[used] for v in mine)
        f.piece(p, unit(n), uv, load, index.reshape(-1, 3))
        # Skin, and a little of it under the edge.
        own, part, _ = clipped([body.p[at], body.n[at], body.w[at]], tri, 5-briefs(body.p[at]))
        used, index = np.unique(part, return_inverse=True)
        f.skin.append((own[0][used], unit(own[1][used]), own[2][used], index.reshape(-1, 3)))
    # The edges, on the whole mesh so that they close.
    tri = np.vstack(panels)
    whole = [cloth.p, cloth.n, cloth.w, body.p]
    points, _, rim = clipped(whole, tri, briefs(body.p))
    openings = loops(rim)
    if len(openings) != 2 or any(line[0] != line[-1] for line in openings):
        raise ValueError('expected a closed binding around each leg')
    return points, openings, tri


def meet(m, sheet, hem=696.):
    """Her clean thighs run out into the scanned ones just above the knees."""
    p = sheet.p.copy()
    turn = np.linspace(0, TAU, 73)[:-1]
    d = np.column_stack([np.sin(turn), 0*turn+1e-5, np.cos(turn)])
    for side, _ in SIDE:
        def far(points, faces, y):
            x, z = pat.leg_axis(y)
            near = (points[faces, 0]*side > 0).all(1) & (points[faces, 1] > y-90).all(1) & (points[faces, 1] < y+90).all(1)
            return pat.rays(points, faces[near], np.tile((side*x, y, z), (72, 1)), d)
        ratio = np.median([far(m.p, m.tri, y)/far(sheet.p, sheet.tri(), y) for y in (698., 700., 702., 704.)], axis=0)
        ratio = gaussian_filter1d(ratio, 1.5, mode='wrap')
        on = np.flatnonzero((p[:, 0]*side > 0) & (p[:, 1] < 830))
        x, z = pat.leg_axis(p[on, 1])
        q = p[on][:, [0, 2]]-np.column_stack([side*x, np.broadcast_to(z, x.shape)])
        k_ = np.interp(np.arctan2(q[:, 0], q[:, 1]) % TAU, np.append(turn, TAU), np.append(ratio, ratio[0]))
        y = p[on, 1]
        grow = 1+(k_-1)*s(820, 712, y) - .035*s(hem+16, hem, y)
        p[on, 0], p[on, 2] = side*x+q[:, 0]*grow, z+q[:, 1]*grow
    return p


def skin_piece(t, p, n, load, tri):
    """Skin in the same swatch as her waist."""
    if (FAIR, SKIN) not in t.swatches:
        t.swatches.append((FAIR, SKIN))
    i = t.swatches.index((FAIR, SKIN))
    uv = np.tile([((i+.5)*WIDTH)/SIZE, (SIZE+BORDER*.5)/HEIGHT], (len(p), 1))
    t.pieces.append((p, n, uv, load, np.full(len(p), .5), tri))


# ---------- The top ----------
def softly(a, b, round_=7.):
    """The smaller of both, without a corner where they meet."""
    return -round_*np.logaddexp(-a/round_, -b/round_)+round_*.15


def whole(fit, lines):
    """Join the pieces of each opening. Start each closed loop at its highest point."""
    around = fit.p.shape[1]-1
    lines, out = [(v.copy(), c) for v, c in lines], []
    while lines:
        line, closed = lines.pop()
        found = True
        while found and not closed:
            found = False
            for i, (other, shut) in enumerate(lines):
                a, b, c, d = (fit.at(v[None])[0][0] for v in (line[0], line[-1], other[0], other[-1]))
                if shut or min(np.linalg.norm(b-c), np.linalg.norm(a-d)) > 9:
                    continue
                first, last = (line, other) if np.linalg.norm(b-c) < np.linalg.norm(a-d) else (other, line)
                last[:, 1] += around*np.round((first[-1, 1]-last[0, 1])/around)
                line = np.vstack([first, last])
                del lines[i]
                found = True
                break
        if closed:
            i = int(fit.at(line)[0][:-1, 1].argmax())
            lap = line[-1]-line[0]
            line = np.vstack([line[i:-1], line[:i+1]+lap])
        out.append((line, closed))
    return out


def racer(m):
    arm = lambda y: curve(y, (1200, 190), (1222, 164), (1243, 146), (1262, 126), (1280, 109), (1307, 95), (1330, 88), (1369, 83), (1400, 82))
    back = lambda y: curve(y, (1184, 170), (1211, 98), (1238, 64), (1272, 50), (1310, 53), (1345, 66), (1369, 79), (1400, 82))
    fit = pat.Fitted(m, 1104, 1380, [
        lambda x, y, z, a: np.where(z > 0, 1270 + .0145*x**2, 1292 + .011*x**2) + 90*s(42, 56, abs(x)) + 20*s(20, -20, z)*s(0, 20, z) - y,
        lambda x, y, z, a: y - 1134 - 4*s(40, -60, z),
        # An even curve under her arm, from the edge in front to the one behind.
        lambda x, y, z, a: softly(arm(y)+(back(y)-arm(y))*s(25, -35, z)-abs(x),
                                  1229+44*s(0, 125, z)-y + 200*np.maximum(np.maximum(s(1294, 1310, y), s(100, 122, z)), np.maximum(s(-18, -34, z), s(106, 100, abs(x))*s(58, 66, z)))),
        lambda x, y, z, a: 1352-y,        # the straps go on from here
    ], ease=lambda p: 3. + 1.*s(1290, 1340, p[..., 1]) + 2.*s(72, 92, abs(p[..., 0]))*s(1200, 1240, p[..., 1]), cols=88)
    for n in (0, 2):
        fit.edges[n] = whole(fit, fit.edges[n])
    return FittedCloth(fit)


FLANK = flow((1120, 58), (1150, 62), (1185, 74), (1215, 87), (1245, 99), (1280, 112), (1350, 125))


def top_cloth(x, y, z):
    u, front = abs(x), z > 28
    ahead = u-FLANK(y)+45*s(44, 14, z)
    back = 1175+.57*(u-60)-y+60*s(-52, -14, z)
    flank = back+(ahead-back)*s(-21, 15, z)
    seam = np.where(front, y-1174-.0048*(u-52)**2, y-1226-.005*u*u)
    seam = np.where(flank < 1, seam, 99.)
    shadow = s(1179, 1156, y)+s(18, 6, u)*front
    colour, alpha, kind, height = jersey(x, y, z, flank, seam, shadow)
    # Tension from the underband and armholes. Keep the centre smooth at the zip.
    t = (y-1160)+.18*(u-48)+.0018*(u-48)**2
    stretch = s(12, 52, u)*s(155, 65, u)*s(1221, 1160, y)
    height += stretch*(.8*np.sin(t*.29)+.45*np.sin(t*.44+.04*x))
    mix(colour, NIGHT, .37*s(1227, 1230, y-.005*u*u)*(z < -15))
    mix(colour, PALE, .96*emblem(x, y, 53, 1261)*front)
    return colour, alpha, kind, height


def elastic(x, y, a, b):
    """A doubled strip of dark rubber, with two rows of cover stitching."""
    edge = np.minimum(y, b-y)
    colour, alpha, kind, height = band('183363', thread=THREAD, kind=NYLON, alpha=WAX, inset=3.2)(x, y, a, b)
    mix(colour, BLUE, .85*s(4.6, 5.3, edge))
    mix(colour, PALE, .85*s(1.2, .5, abs(y-6.2)))
    rib = s(6, 8, edge)*np.cos(x*TAU/4.5)
    colour *= (1+.045*rib)[..., None]
    return colour, alpha, kind, .55*height+.08*rib+.6*s(4, 6, edge)


def wrap(f, surface, tile, start, span, repeat, lift):
    """Fit each row to its own circumference and weights, including the turned edges.

    The first and last columns of the surface are the same seam. A straight
    extrusion of the bottom edge cuts through the flare of the ribs or hips.
    """
    p, n, load = surface.p, surface.n, surface.w
    cut = np.array([0., 0., .08, .5, .92, 1., 1.])
    levels = start+span*cut[:, None]
    r = np.array([np.interp(y, column, np.arange(len(p))) for y, column in zip(
        np.broadcast_to(levels, (len(cut), p.shape[1])).T, p[..., 1].T)]).T
    c = np.broadcast_to(np.arange(p.shape[1]), r.shape)
    normal = unit(w.read(n, r, c)*(1, .25, 1))
    at = w.read(p, r, c)+normal*np.array(lift)[:, None, None]
    weights = w.read(load, r, c)
    for i in range(0, p.shape[1]-1, repeat):
        sl = slice(i, i+repeat+1)
        f.grid(tile, at[:, sl], normal[:, sl], weights[:, sl], .35, r=cut*4)
    return at, normal, weights


def harness(f):
    """The belt and its six keepers share the same surface, even in a high step."""
    hip = f.pants.surf('leftHip', 'rightHip', flip=('rightHip',))
    wrap(f, hip, 'band', TOP, -36, 6, (-3., 1., 2.1, 2.4, 2.1, .8, -.5))
    p, n, load = wrap(f, hip, 'strap', TOP-6, -24, 6, (1., 4.5, 5.5, 5.8, 5.5, 4.5, 1.))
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
    # Cut the leg straps on the same clean thigh that is actually drawn.
    for y, span in ((774, 25), (730, 20)):
        wrap(f, f.pants.surf('rightLeg'), 'strap', y+span/2, -span, 7, (-4., .2, 1., 1.3, 1., .2, -4.))


# ---------- Sewing ----------
def dress(f, m, top):
    t, low = f.t, f.pants
    legs, leg_lines, panels = lower(f)
    f.fitted('top', (8, 574, 1500, 560), top, top.where(top_cloth))
    for n, style in ((0, dict(smooth=14)), (2, dict(step=7.5, repeat=10))):
        for line, closed in top.fit.edges[n]:
            f.bind('bind', top, line, closed, span=9., lift=1.9, under=2., below=1347, **style)
    start = 1133 + 4*s(40, -60, top.fit.p[4, :, 2])
    wrap(f, top.fit, 'band', start, 25, 11, (-3.5, 1., 2.3, 2.6, 2.3, 1., -.5))
    shoulder(f, m, top, 'yoke', 'bind', 0, 2)
    # A short zip at the front.
    fit = top.fit
    ys = np.linspace(1133, 1269, 31)
    rows = np.interp(ys, fit.p[:, 0, 1], np.arange(len(fit.p)))
    p, n, load = fit.at(np.column_stack([rows, np.zeros(31)]))
    n = unit(n*(0, 1, 1))
    f.strip('zip', p+n*(1.2+1.8*s(1164, 1156, ys))[:, None], n, load, 16, 8, lift=(-2, 1.2, 1.7, 1.7, 1.2, -2))
    # Slider and rubber pull tab sit on the curve of the closed zip.
    t.case(p[-1]+n[-1]*5, (10, 14, 6), load[-1], 'adbdca', METAL, bevel=2)
    t.case(p[-1]+n[-1]*9-(0, 5, 0), (5, 13, 4), load[-1], '657d94', METAL, bevel=2)
    t.case(p[-5]+n[-5]*8, (9, 18, 4), load[-5], '121e33', bevel=2)
    t.case(p[-5]+n[-5]*10, (5, 5, 2), load[-5], '70daef', bevel=1)
    # Both leg openings, all the way around, and the waistband.
    for line in leg_lines:
        p, n, load, own = even_line(legs, line, 8., smooth=3)
        p, n = on_cloth(low, panels, p, n)
        into = np.cross(n, np.gradient(np.vstack([p[-2], p, p[1]]), axis=0)[1:-1])
        into *= np.sign((briefs(own+unit(into)*3)-briefs(own)).mean())
        # Turn the tape in more narrowly where the two openings meet.
        room = s(7, 25, abs(p[:, :1]))
        f.binding('bind', p, unit(n), load, into, 4.+5.*room, 10, .8+1.2*room, 3.6)
    harness(f)
    boots(f)
    cuffs(f)


def sew(t):
    m = pat.Mannequin(t.form, t.pos, bare=True)
    top = racer(m)
    sheet, load, low = m.even()
    sheet.p = pat.seat(meet(m, sheet), 7., 16., 16.)
    body = Garment(sheet, sheet.p, load, low)
    # Neoprene spans the gap between the thighs. Leave enough width for a
    # flat gusset so the two bindings turn under without crossing each other.
    n = w.average(sheet, body.fine_n, 4, .5)
    shell = sheet.p+unit(n)*3.2
    x, y, z = shell.T
    gusset = s(14, 1, abs(x))*s(84, 54, abs(z))*s(898, 877, y)
    y -= np.maximum(y-856, 0)*gusset
    cloth = Garment(sheet, shell, load, low)
    f = Finish(t, body, cloth)
    f.skin = []
    f.strands = pat.together()
    conceal(t, m, [(top, 12.)], 190., False, lambda x, y, z: y > 1338, WAIST, top.fit)
    waist(t, m, *WAIST, 700.)
    pat.hide_hips(t, 700, 1150)
    f.tile('bind', (1430, 8, 300, 34), (150, 14), band(NIGHT, thread=THREAD, kind=NYLON, alpha=WAX, inset=3.4))
    f.tile('band', (1430, 52, 300, 82), (108, 25), elastic)
    f.tile('keeper', (1610, 144, 112, 48), (34, 13), band(BLUE, thread=PALE, kind=NYLON, alpha=WAX, inset=3.))
    f.tile('yoke', (1430, 144, 170, 62), (110, 42), band(NAVY, kind=NYLON, alpha=WAX, sewn=False))
    tiles(f, 1146)
    dress(f, m, top)
    for piece in f.skin:
        skin_piece(t, *piece)
    return f
