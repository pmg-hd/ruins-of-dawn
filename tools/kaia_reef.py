"""The reef look: a two-piece of the same neoprene as the wetsuit, cut for warm water."""
import numpy as np
from scipy.ndimage import gaussian_filter1d
from scipy.spatial import cKDTree

import kaia_patterns as pat
import kaia_sew as w
from kaia_clothes import BORDER, HEIGHT, SIDE, SIZE, SKIN, TAU, WIDTH, curve, s, unit
from kaia_finish import NYLON, WAX, Finish, FittedCloth, Garment, band, belt, buckle, conceal, leg_ring, shoulder, throat, waist
from kaia_tide import NIGHT, THREAD, boots, cuffs, emblem, evenly, flow, mix, panels, puller, spot, tiles

NAVY, BLUE, PALE = '2a4886', '3c7cc2', 'cfe6f6'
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


def on_cloth(cloth, p, n):
    """Back onto the light mesh of the cloth, where smoothing took a line off it."""
    tri = cloth.low.tri()
    near = tri[abs(cloth.p[tri, 1].mean(1)-900) < 70]
    share = np.array([(i, j, 6-i-j) for i in range(7) for j in range(7-i)])/6
    at, out = (np.einsum('sk,tkc->tsc', share, v[near]).reshape(-1, 3) for v in (cloth.p, cloth.n))
    _, i = cKDTree(at).query(p)
    out = unit(out[i])
    return p+out*((at[i]-p)*out).sum(1, keepdims=True), unit(n+out)


def briefs_cloth(x, y, z):
    u = abs(x)
    flank = np.where(u > 60, 30-abs(z+4+.10*(y-960)), -99.)
    spine = np.where((z < 0) & (y > 868), x, 99.)
    colour, alpha, kind, height = panels(x, y, z, ((flank, BLUE),), (spine,), plain=NAVY)
    d = evenly(flank, x, y, z)
    mix(colour, PALE, .9*np.maximum(s(1.5, 1., abs(d-7.5)), s(1.1, .6, abs(d-11.5))))
    return colour, alpha, kind, height


def lower(f, m):
    """Legs, hips and the briefs in one surface: skin up to the edge, neoprene from there on. Nothing can open between them."""
    cloth, body = f.pants, f.coat
    boxes = {'rightHip': (8, 8, 700, 300), 'leftHip': (716, 8, 700, 300), 'rightLeg': (8, 316, 700, 250), 'leftLeg': (716, 316, 700, 250)}
    for name, grid in cloth.low.charts.items():
        fine = cloth.fine.charts[name]
        f.canvas.place(name, boxes[name], grid.shape, spot(cloth.p[grid], briefs_cloth), cloth.p[grid], cloth.n[grid],
                       cloth.q[fine], cloth.fine_n[fine], cloth.hollow[fine])
        rows, cols = grid.shape
        i = np.arange(rows*cols).reshape(rows, cols)
        q = np.stack([i[:-1, :-1], i[:-1, 1:], i[1:, 1:], i[1:, :-1]], -1).reshape(-1, 4)
        if name in cloth.low.flipped:
            q = q[:, ::-1]
        tri = np.vstack([q[:, [0, 1, 2]], q[:, [0, 2, 3]]])
        at = grid.ravel()
        uv = f.canvas.uv(name, *np.meshgrid(np.arange(rows), np.arange(cols), indexing='ij')).reshape(-1, 2)
        # Neoprene.
        mine = [cloth.p[at], cloth.n[at], cloth.w[at], uv]
        mine, part, _ = clipped(mine, tri, briefs(body.p[at]))
        part = part[mine[0][part][..., 1].min(1) < TOP]
        part_ = clipped(mine, part, TOP-mine[0][:, 1])[:2]
        f.piece(part_[0][0], unit(part_[0][1]), part_[0][3], part_[0][2], part_[1])
        # Skin, and a little of it under the edge.
        own, part, _ = clipped([body.p[at], body.n[at], body.w[at]], tri, 5-briefs(body.p[at]))
        f.skin.append((own[0], unit(own[1]), own[2], part))
    # The edges, on the whole mesh so that they close.
    tri = cloth.low.tri()
    whole = [cloth.p, cloth.n, cloth.w, body.p]
    points, left, rim = clipped(whole, tri, briefs(body.p))
    legs = loops(rim)
    points_, _, rim = clipped(whole, tri, TOP-cloth.p[:, 1])
    return (points, legs), (points_, loops(rim))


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
    if ('ffceb4', SKIN) not in t.swatches:
        t.swatches.append(('ffceb4', SKIN))
    i = t.swatches.index(('ffceb4', SKIN))
    uv = np.tile([((i+.5)*WIDTH)/SIZE, (SIZE+BORDER*.5)/HEIGHT], (len(p), 1))
    t.pieces.append((p, n, uv, load, np.full(len(p), .5), tri))


# ---------- The top ----------
def softly(a, b, round_=7.):
    """The smaller of both, without a corner where they meet."""
    return -round_*np.logaddexp(-a/round_, -b/round_)+round_*.15


def whole(fit, lines, start=lambda p: p[:, 1]):
    """One line for each opening. Pieces that end where another starts go together, and closed ones start where `start` is highest."""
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
            i = int(start(fit.at(line)[0][:-1]).argmax())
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
    fit.edges[1] = whole(fit, fit.edges[1], lambda p: -p[:, 2])
    return FittedCloth(fit)


FLANK = flow((1120, 58), (1150, 62), (1185, 74), (1215, 87), (1245, 99), (1280, 112), (1350, 125))


def top_cloth(x, y, z):
    u, front = abs(x), z > 28
    flank = np.where(z > -5, u-FLANK(y)+45*s(44, 14, z), 1172+.55*(u-60)-y+60*s(-52, -14, z))
    cup = np.where(front & (flank < 1) & (y < 1200), y-1176-.0030*(u-54)**2, 99.)
    colour, alpha, kind, height = panels(x, y, z, ((flank, BLUE),), (cup,), plain=NAVY)
    mix(colour, PALE, .9*s(1.6, 1., abs(evenly(flank, x, y, z)-7.5))*front)
    mix(colour, 'dcecf8', .9*emblem(x, y, 58, 1262)*front)
    return colour, alpha, kind, height


# ---------- Sewing ----------
def dress(f, m, top):
    t, low = f.t, f.pants
    (legs, leg_lines), (rim, waist_lines) = lower(f, m)
    f.fitted('top', (8, 574, 1500, 560), top, top.where(top_cloth))
    for n, style in ((0, dict(smooth=14)), (2, dict(step=7.5, repeat=10))):
        for line, closed in top.fit.edges[n]:
            f.bind('bind', top, line, closed, span=9., lift=1.9, under=2., below=1347, **style)
    for line, closed in top.fit.edges[1]:
        f.bind('band', top, line, closed, step=9., repeat=8, span=25., lift=2.6, under=2.4)
    shoulder(f, m, top, 'yoke', 'bind', 0, 2)
    # A short zip at the front.
    fit = top.fit
    ys = np.linspace(1133, 1269, 31)
    rows = np.interp(ys, fit.p[:, 0, 1], np.arange(len(fit.p)))
    p, n, load = fit.at(np.column_stack([rows, np.zeros(31)]))
    n = unit(n*(0, 1, 1))
    f.strip('zip', p+n*(1.2+1.8*s(1164, 1156, ys))[:, None], n, load, 16, 8, lift=(-2, 1.2, 1.7, 1.7, 1.2, -2))
    puller(t, p[-1]-(0, 3, 0), n[-1], load[-1], 20.)
    # Both leg openings, all the way around, and the waistband.
    for line in leg_lines:
        p, n, load, own = even_line(legs, line, 11.)
        p, n = on_cloth(low, p, n)
        into = np.cross(n, np.gradient(np.vstack([p[-2], p, p[1]]), axis=0)[1:-1])
        into *= np.sign((briefs(own+unit(into)*3)-briefs(own)).mean())
        f.binding('bind', p, unit(n), load, into, 10., 10, 1.7, 3.6)
    for line in waist_lines:
        p, n, load, _ = even_line(rim, line, 15.)
        f.binding('band', p, unit(n*(1, .2, 1)), load, np.broadcast_to((0., -1, 0), p.shape), 34., 14, 1.9, 2.6)
    at = np.interp(999, low.surf('leftHip').p[:, 4, 1], np.arange(len(low.surf('leftHip').p)))
    columns = low.low.charts['leftHip'].shape[1]
    buckle(t, *belt(f, low, at, 23, 'strap', 'leftHip', 'rightHip', columns), metal='8fa0ad', dark='262a33')
    # Loops of the waistband over the belt.
    for side, name in SIDE:
        hip = low.surf(name+'Hip')
        for c in (.23, .40, .72):
            p, n, load = hip.at(np.linspace(at-1.45, at+1.35, 5), np.full(5, c*(columns-1)))
            n = unit(n*(1, .2, 1))
            f.strip('bind', p+n*np.array([2.4, 5.6, 6.4, 5.6, 2.4])[:, None], n, load, 12., 8, lift=(-2, .8, 1.2, 1.2, .8, -2))
    for y, span in ((774, 25), (730, 20)):
        leg_ring(f, 'strap', -1, y, span)
    boots(f)
    cuffs(f)


def sew(t):
    m = pat.Mannequin(t.form, t.pos, bare=True)
    top = racer(m)
    sheet, load, low = m.even()
    sheet.p = meet(m, sheet)
    body = Garment(sheet, sheet.p, load, low)
    # The cloth is the same surface, a little further out.
    n = w.average(sheet, body.fine_n, 4, .5)
    cloth = Garment(sheet, sheet.p+unit(n)*3.2, load, low)
    f = Finish(t, body, cloth)
    f.skin = []
    f.strands = pat.together()
    conceal(t, m, [(top, 12.)], 190., False, lambda x, y, z: y > 1338, WAIST, top.fit)
    waist(t, m, *WAIST, 700.)
    y = t.pos[t.form.tri, 1]
    t.covered |= (y.min(1) > 700) & (y.max(1) < 1150) & (t.form.arm[t.form.tri].max(1) < .3)
    f.tile('bind', (1430, 8, 300, 34), (150, 14), band(NIGHT, thread=THREAD, kind=NYLON, alpha=WAX, inset=3.4))
    f.tile('band', (1430, 52, 300, 82), (150, 40), band(BLUE, thread=THREAD, kind=NYLON, alpha=WAX, inset=5.))
    f.tile('yoke', (1430, 144, 170, 62), (110, 42), band(NAVY, kind=NYLON, alpha=WAX, sewn=False))
    throat(t)
    tiles(f, 1146)
    dress(f, m, top)
    for piece in f.skin:
        skin_piece(t, *piece)
    return f
