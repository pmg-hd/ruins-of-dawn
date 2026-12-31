#!/usr/bin/env python3
"""Builds the people and the dog of the harbour (assets/raiders).

  build_raiders.py --src DIR [--out assets/raiders]     DIR holds Sakurada_Fumiriya.vrm and HairSample_Male.vrm (CC0, VRoid)

Three raiders share one skeleton, broader and longer than the samples. Each has a single texture that all of its parts share, and the file
format of Kaia (see build_kaia.py). The hound is a blend of round shapes, turned into a mesh here. Needs meshoptimizer and scikit-image.
"""
import argparse, pathlib
import numpy as np
import meshoptimizer
from PIL import Image
from skimage.measure import marching_cubes
import build_kaia as K
from build_kaia import DEG, Mesh, Surface, block, cloth, join, lerp, make, pixels, ramp, rgb, smooth, strap_profile, unit, wrap

SIZE = 1024
# Places in the texture: x, y, width, height in pixels.
CELLS = {'tops': (0, 0, 512, 512), 'skin': (512, 0, 512, 512), 'bottoms': (0, 512, 320, 320), 'face': (320, 512, 320, 320),
         'shoes': (640, 512, 192, 192), 'gear': (832, 512, 192, 512), 'iris': (640, 704, 192, 96), 'white': (640, 800, 192, 96),
         'brow': (0, 832, 320, 64), 'eyeline': (0, 896, 320, 64), 'lash': (0, 960, 320, 64), 'coat': (320, 832, 320, 192)}
SCALE = 1.06

class Limb(K.Limb):
    """Forgives holes: `wrap` bridges them."""
    def cast(self, c, angle):
        return super().cast(c, angle) if self.surface.cast(self.at(c), self.out(angle)) else None

# ---------------------------------------------------------------- skeleton

def male_rig(vrm):
    rig = K.Rig()
    wanted = {h['bone'] for h in vrm.json['extensions']['VRM']['humanoid']['humanBones']} - {'leftEye', 'rightEye', 'jaw'}
    def walk(i, parent):
        name = vrm.names[i]
        if name in wanted: parent = rig.add(name, parent, vrm.world[i])
        for c in vrm.nodes[i].get('children', []): walk(c, parent)
    walk(vrm.names.index('hips'), None)
    return rig

def stretch(name):
    """How much each part of the body grows: across, up, forward."""
    n = name.lower()
    if n in ('chest', 'upperchest'): return (1.17, 1.04, 1.16)
    if n in ('spine', 'hips'): return (1.10, 1.0, 1.10)
    if n == 'neck': return (1.18, 0.92, 1.18)
    if n == 'head': return (0.96, 0.96, 0.98)
    if 'shoulder' in n: return (1.20, 1.10, 1.14)
    if 'upperarm' in n: return (1.03, 1.26, 1.26)
    if 'lowerarm' in n: return (1.02, 1.24, 1.24)
    if n in ('lefthand', 'righthand') or any(f in n for f in ('thumb', 'index', 'middle', 'ring', 'little')): return (1.06, 1.14, 1.14)
    if 'upperleg' in n: return (1.13, 1.0, 1.14)
    if 'lowerleg' in n: return (1.12, 1.0, 1.12)
    return (1.10, 1.0, 1.06)

def proportions(source):
    """Rig with the wanted proportions for the joints of `source`, and what turns one into the other."""
    rig = K.Rig()
    grow = np.array([stretch(n) for n in source.names])
    # Thigh and shin in proportion to those of Kaia, whose clips they play.
    leg = {'leftLowerLeg': 0.389, 'rightLowerLeg': 0.389, 'leftFoot': 0.449, 'rightFoot': 0.449}
    for i, (name, parent) in enumerate(zip(source.names, source.parent)):
        if parent < 0:
            at = np.array(source.pos[i])
        else:
            step = source.pos[i] - source.pos[parent]
            if name in leg:
                grow[parent, 1] = leg[name] / abs(step[1])
            at = rig.pos[parent] + step * grow[parent]
        rig.add(name, source.names[parent] if parent >= 0 else None, at)
    drop = rig.at('leftToes')[1] - source.at('leftToes')[1]
    rig.pos = [p - (0, drop, 0) for p in rig.pos]
    return rig, grow

def reshape(mesh, source, rig, grow):
    old, new = np.array(source.pos), np.array(rig.pos)
    j, w = mesh.joints, mesh.weights / mesh.weights.sum(1, keepdims=True)
    mesh.pos = ((new[j] + (mesh.pos[:, None] - old[j]) * grow[j]) * w[..., None]).sum(1)
    mesh.nrm = unit((mesh.nrm[:, None] / grow[j] * w[..., None]).sum(1))
    return mesh

# ---------------------------------------------------------------- mesh tools

def simplify(mesh, share, error=0.02):
    """Fewer triangles over the same vertices, so that seams, weights and textures stay."""
    if share >= 1: return mesh
    # Vertices in the same place count as one, or every seam of the texture would stay as it is.
    index = mesh.tri.astype(np.uint32).ravel()
    out = np.zeros_like(index)
    n = meshoptimizer.simplify(out, index, mesh.pos.astype(np.float32), target_index_count=int(len(index) * share) // 3 * 3, target_error=error)
    mesh.tri = out[:n].reshape(-1, 3).astype(int)
    return mesh.compact()

def cell(mesh, name, tile=1.0):
    x, y, w, h = CELLS[name]
    inset = 1.5
    uv = mesh.uv / (tile, 1)
    mesh.uv = (np.array((x + inset, y + inset)) + np.clip(uv, 0, 1) * (w - 2 * inset, h - 2 * inset)) / SIZE
    return mesh

def centres(m):
    return m.pos[m.tri].mean(1)

# ---------------------------------------------------------------- clothes and gear

HEAD = np.array((0.0, 0.118, 0.012))    # Middle of the skull from the head joint.

def shell(surface, centre, low, height, texture, joint, across=22, up=7, close=True):
    """Cloth over the skull. `low(a)` is the elevation of its border, `height(a, t)` the distance to the skin; angle 0 is forward."""
    pos, uv, tri = [], [], []
    for i in range(up + 1):
        for k in range(across + 1):
            a, t = (k / across * 2 + 1) * np.pi, max(i - 1, 0) / (up - 1)
            e = lerp(low(a), np.pi / 2 - 0.02, t)
            d = np.array((np.sin(a) * np.cos(e), np.sin(e), np.cos(a) * np.cos(e)))
            hit = surface.cast(centre, d, 0.4)
            pos.append(centre + d * ((hit[0] if hit else 0.082) + (height(a, t) if i else 0.001)))
            uv.append((k / across * 3, t))
    for i in range(up):
        for k in range(across):
            q = i * (across + 1) + k
            tri += K.fan([(q, q + 1, q + across + 2, q + across + 1)])
    n = len(pos)
    m = make(pos, K.strip(texture, *np.array(uv).T), np.tile((joint, 0, 0, 0), (n, 1)), np.tile((1.0, 0, 0, 0), (n, 1)), tri)
    # The seam at the back is one surface.
    ring = np.arange(up + 1) * (across + 1)
    m.nrm[ring] = m.nrm[ring + across] = unit(m.nrm[ring] + m.nrm[ring + across])
    return m if ((m.pos - centre) * m.nrm).sum() > 0 else K.flipped(m)

def border(a, front):
    """Edge of a cap: over the brow, just above the ears and down to the nape."""
    return (front - (front + 44) * ((1 - np.cos(a)) / 2) ** 1.7) * DEG

def tails(rig, at, texture, joint):
    """The two loose ends of a knot."""
    out = []
    j, w = np.array((rig.index[joint], 0, 0, 0)), np.array((1.0, 0, 0, 0))
    out.append(block((0.045, 0.036, 0.030), 0.012, texture, at, np.eye(3), j, w))
    for side, length in ((-1, 0.15), (1, 0.12)):
        rows = [[at + (side * (0.012 + 0.05 * t) + (c - 0.5) * lerp(0.022, 0.05, t), -length * t, -0.018 - 0.035 * np.sin(t * 2.4)) for c in (0, 0.5, 1)]
                for t in np.linspace(0, 1, 5)]
        grid = np.array(rows)
        n = grid.shape[0] * grid.shape[1]
        m = cloth(grid, 0.004, (0.0, 0.0, 0.4, 0.5), np.tile(j, (n, 1)), np.tile(w, (n, 1)))
        m.uv = K.strip(texture, m.uv[:, 0], 0.3 + 0.4 * m.uv[:, 1])
        out.append(m)
    return out

def yoke(tops, body, texture):
    """Back of the coat, where the sample has the hood that was cut off."""
    outer, inner = Surface(tops, slice(None)), Surface(body, slice(None))
    rows, js, ws = [], [], []
    for y in np.linspace(1.475, 1.285, 7):
        for x in np.linspace(-0.165, 0.165, 11):
            at, back = np.array((x, y - 1.2 * x * x * smooth(1.30, 1.47, y), 0.0)), np.array((0, 0, -1.0))
            near, far = inner.cast(at, back), outer.cast(at, back)
            hit = far or near or (0.05, (0, 0, 0, 0), (1.0, 0, 0, 0))
            rows.append((at[0], at[1], -max(far[0] if far else 0, (near[0] + 0.022) if near else 0.05)))
            js.append(hit[1]), ws.append(hit[2])
    grid = np.array(rows).reshape(7, 11, 3)
    z = grid[..., 2]
    for _ in range(3):
        soft = z.copy()
        soft[1:-1, 1:-1] = (z[:-2, 1:-1] + z[2:, 1:-1] + z[1:-1, :-2] + z[1:-1, 2:]) / 4
        z[:] = np.minimum(z, soft)
    z -= 0.007
    m = cloth(grid, 0.006, (0.0, 0.0, 1.0, 0.5), np.array(js), np.array(ws))
    m.uv = K.strip(texture, m.uv[:, 0], 0.25 + 0.5 * (m.uv[:, 1] % 0.5))
    n = len(rows)
    return m if m.nrm[:n, 2].sum() < 0 else K.flipped(m)

def boots(rig, trousers, texture, cuff, tall=True):
    out = []
    x = centres(trousers)[:, 0]
    for name, sign in (('left', 1), ('right', -1)):
        shin = Limb(Surface(trousers, x * sign > 0), rig.at(name + 'Foot'), rig.at(name + 'LowerLeg'))
        top = 0.40 if tall else 0.29
        out += [wrap(shin, [(0.07, 0.004), (0.10, 0.013), (0.24, 0.010), (top, 0.012)], texture, steps=16, tile=3, ease=3),
                wrap(shin, [(top - 0.04, 0.012), (top - 0.04, 0.022), (top + 0.03, 0.026), (top + 0.035, 0.004)] if tall else strap_profile(top - 0.02, top + 0.01, 0.019),
                     cuff, lambda a: 0.02 * np.cos(a), steps=16, tile=3, ease=3),
                wrap(shin, strap_profile(0.15, 0.175, 0.022), 'dark', steps=16, tile=3, ease=3)]
        # Each boot belongs to its own leg, however close the other one is.
        for m in out[-3:]:
            low = smooth(0.14, 0.09, m.pos[:, 1])
            m.joints = np.tile((rig.index[name + 'LowerLeg'], rig.index[name + 'Foot'], 0, 0), (len(m.pos), 1))
            m.weights = np.stack([1 - low, low, 0 * low, 0 * low], 1)
    return out

def mask(rig, surface, texture, bulk=1.0):
    """Scarf over nose and mouth, loose around the neck."""
    head, neck = rig.at('head'), rig.at('neck')
    axis = Limb(surface, neck + (0, -0.03, 0.012), head + (0, 0.10, 0.012))
    y = head[1]
    nose = y + 0.036
    out = wrap(axis, [(nose - 0.004, 0.001), (nose, 0.008), (nose - 0.022, 0.012), (y - 0.005, 0.016 * bulk), (y - 0.040, 0.020 * bulk), (y - 0.066, 0.044 * bulk),
                      (y - 0.115, 0.058 * bulk), (y - 0.150, 0.050 * bulk), (y - 0.158, 0.010)], texture, lambda a: 0.012 * (1 - np.cos(a)) / 2, steps=24, arc=(np.pi, 3 * np.pi), tile=5, ease=6)
    return [out]

def tricorne(rig, texture, trim):
    """Round crown and a wide brim turned up on three sides."""
    joint = rig.index['head']
    centre = rig.at('head') + HEAD + (0, 0.066, -0.012)
    around, out = 30, []
    def sheet(rows, strip_name):
        pos = np.array(rows).reshape(-1, 3)
        n, m = len(rows), around + 1
        tri = K.fan([(i * m + k, i * m + k + 1, (i + 1) * m + k + 1, (i + 1) * m + k) for i in range(n - 1) for k in range(around)])
        u, v = np.meshgrid(np.linspace(0, 4, m), np.linspace(0.1, 0.9, n))
        return make(centre + pos, K.strip(strip_name, u.ravel(), v.ravel()), np.tile((joint, 0, 0, 0), (len(pos), 1)), np.tile((1.0, 0, 0, 0), (len(pos), 1)), tri)
    angles = np.linspace(0, 2 * np.pi, around + 1)
    oval = lambda a, r: np.array((np.sin(a) * r * 0.93, 0, np.cos(a) * r * 1.10))
    crown = [[oval(a, r) + (0, y, 0) for a in angles] for r, y in ((0.112, -0.012), (0.110, 0.05), (0.096, 0.082), (0.06, 0.096), (0.001, 0.099))]
    up = lambda a: 0.5 - 0.5 * np.cos(3 * a)
    def brim(k, lift):
        rows = []
        for t in np.linspace(0, 1, 5):
            row = []
            for a in angles:
                fold = up(a) ** 0.7
                r = 0.110 + t * lerp(0.125, 0.058, fold)
                row.append(oval(a, r) + (0, -0.010 + k + lift(t) * fold - 0.012 * t * (1 - fold), 0))
            rows.append(row)
        return rows
    lift = lambda t: 0.105 * t ** 1.4
    top, under = brim(0.004, lift), brim(-0.004, lift)
    out += [sheet(crown, texture), sheet(top, texture), sheet([top[-1], under[-1]], trim), sheet(under[::-1], texture)]
    for k, m in enumerate(out):
        want = m.pos - centre if k in (0, 2) else np.tile((0, 1.0 if k == 1 else -1.0, 0), (len(m.pos), 1))
        out[k] = m if (want * m.nrm).sum() > 0 else K.flipped(m)
    band = [[oval(a, 0.1135) + (0, y, 0) for a in angles] for y in (0.004, 0.026)]
    b = sheet(band, trim)
    out.append(b if ((b.pos - centre) * b.nrm).sum() > 0 else K.flipped(b))
    # A feather over the left side.
    spine = [centre + (0.085 + 0.02 * t, 0.045 + 0.20 * t - 0.09 * t * t, -0.02 - 0.26 * t) for t in np.linspace(0, 1, 8)]
    wide = [0.006, 0.026, 0.036, 0.040, 0.038, 0.032, 0.020, 0.002]
    grid = np.array([[p + (0, -w * 0.7, -w * 0.2), p + (0.006, 0, 0), p + (0, w * 0.7, w * 0.4)] for p, w in zip(spine, wide)])
    f = cloth(grid, 0.003, (0, 0, 0.4, 0.5), np.tile((joint, 0, 0, 0), (24, 1)), np.tile((1.0, 0, 0, 0), (24, 1)))
    f.uv = K.strip('white', f.uv[:, 0], 0.2 + f.uv[:, 1] * 0.6)
    return out + [f]

def skirt(rig, surface):
    """Skirts of the long coat, open in front and slit at the back. They go with the hips and, further down, with the legs."""
    top, low = rig.at('hips')[1] + 0.115, 0.50
    waist = Limb(surface, (0, top - 0.2, 0.0), (0, top + 0.1, 0.0))
    hips, left, right = (rig.index[n] for n in ('hips', 'leftUpperLeg', 'rightUpperLeg'))
    out = []
    for first, last in ((17, 178), (182, 343)):
        rows, js, ws = [], [], []
        for t in np.linspace(0, 1, 8):
            row = []
            for a in np.linspace(first, last, 13) * DEG:
                r = (waist.cast(top, a) or (0.13,))[0] + 0.018
                r += 0.12 * t ** 0.9 + 0.012 * np.sin(a * 9) * t + (0.02 * t if abs(np.cos(a)) > 0.9 else 0)
                row.append((np.sin(a) * r, lerp(top, low, t), np.cos(a) * r * 0.96 - 0.02 * t))
                side = smooth(-0.07, 0.07, np.sin(a) * r)
                # Let each skirt follow its knee sooner in a crouch.
                pull = 0.81 * smooth(0.04, 0.72, t)
                js.append((hips, left, right, 0)), ws.append((1 - pull, pull * side, pull * (1 - side), 0))
            rows.append(row)
        k = 0.0 if first < 90 else 0.5
        m = cloth(np.array(rows), 0.006, (k + 0.005, 0.004, k + 0.495, 0.496), np.array(js), np.array(ws))
        outwards = m.pos[:len(m.pos) // 2] * (1, 0, 1)
        out.append(m if (m.nrm[:len(outwards)] * outwards[:len(m.nrm)]).sum() > 0 else K.flipped(m))
    return join(*out)

def torso_limb(rig, body):
    c = centres(body)
    y = rig.at('hips')[1]
    return Limb(Surface(body, (np.abs(c[:, 0]) < 0.26) & (c[:, 1] > y - 0.15) & (c[:, 1] < rig.at('neck')[1])), (0, y, 0.0), (0, y + 0.4, 0.0),
                swap={rig.index[s + 'UpperLeg']: rig.index['hips'] for s in ('left', 'right')})

def belt(rig, torso, texture, low, height, buckle='gold'):
    y = rig.at('hips')[1] + low
    out = [wrap(torso, strap_profile(y, y + height, 0.014), texture, steps=28, tile=6, ease=6)]
    if buckle:
        p, axes, j, w = torso.spot(y + height / 2, 0, 0.017)
        out += [block((0.060, height * 1.15, 0.010), 0.004, buckle, p, axes, j, w), block((0.034, height * 0.6, 0.013), 0.003, 'dark', p, axes, j, w)]
    return out

def pouch(torso, y, angle, size, texture='leather'):
    p, axes, j, w = torso.spot(y, angle * DEG, size[2] / 2 + 0.008)
    return [block(size, 0.010, texture, p, axes, j, w), block((size[0] * 1.06, size[1] * 0.45, size[2] * 1.12), 0.008, 'strap', p + axes @ (0, size[1] * 0.3, 0.001), axes, j, w)]

# ---------------------------------------------------------------- painting

def shading(image, low, high):
    """Folds of the original cloth, without its colour, around 1."""
    grey = image[..., :3].mean(-1)
    return 0.62 + 0.55 * smooth(low, high, grey)

def shrink(colour, name):
    _, _, w, h = CELLS[name]
    return pixels(Image.fromarray(np.round(np.clip(colour, 0, 1) * 255).astype('u1')).resize((w, h), Image.LANCZOS))

def gear_strips(colours):
    """The bands of the gear texture, `STRIPS` of build_kaia, in the colours of this raider: {name: (light, dark)}."""
    _, _, w, h = CELLS['gear']
    u, v = K.grid(w, h)
    n = len(K.STRIPS)
    row = np.minimum((v * n).astype(int), n - 1)
    t = np.clip(((v * n) % 1 - 0.06) / 0.88, 0, 1)
    worn = K.streaks(u, 5, (3, 7, 13)) * 0.5 + K.streaks(t * 0.5 + u * 0.13, 8, (9, 17)) * 0.5 - 0.5
    out = np.zeros((h, w, 3))
    for k, name in enumerate(K.STRIPS):
        light, dark = colours[name]
        c = lerp(rgb(dark), rgb(light), smooth(0.0, 0.25, np.minimum(t, 1 - t))[..., None]) * (1 + worn * 0.2)[..., None]
        if name == 'gold': c = ramp(t, (0, dark), (0.28, light), (0.42, '#fbe6b0'), (0.56, light), (1, dark))
        out[row == k] = c[row == k]
    return out

LEATHER = {'strap': ('#8a5f3c', '#553524'), 'leather': ('#6a4730', '#40291d'), 'dark': ('#3b3034', '#231c22'), 'gold': ('#d9ab52', '#8d6128'),
           'white': ('#e9e0cf', '#b9ab95')}

def forelocks(centre, surface, head, style):
    """Tapered temple strands, following the skull under each cap."""
    out = []
    for s in (-1, 1):
        for k in range(3):
            path = []
            for t in np.linspace(0, 1, 4):
                yaw = s * (0.84 + 0.176 * k + t * (0.23 if style == 'gunner' else -0.13))
                length = (0.58 if style == 'thug' else 0.78) + k * 0.09
                a = 0.16 - length * t
                d = np.array((np.sin(yaw)*np.cos(a), np.sin(a), np.cos(yaw)*np.cos(a)))
                hit = surface.cast(centre, d, 0.4)
                path.append(centre + d * ((hit[0] if hit else 0.088) + 0.004))
            out.append(K.tube(path, [0.009, 0.014, 0.010, 0.001], 'dark',
                              np.tile((head, 0, 0, 0), (4, 1)), np.tile((1., 0, 0, 0), (4, 1))))
    return out

def paint(look, vrm, images, meshes, style):
    """The texture of one raider: `meshes` still have the texture coordinates of the source."""
    sheet = np.zeros((SIZE, SIZE, 4))
    sheet[..., 3] = 1
    def put(name, colour, alpha=None):
        x, y, w, h = CELLS[name]
        sheet[y:y + h, x:x + w, :3] = shrink(colour, name)
        if alpha is not None: sheet[y:y + h, x:x + w, 3] = shrink(np.repeat(alpha[..., None], 3, -1), name)[..., 0]
    tan = lambda c: np.clip(c * np.array(look['skin']), 0, 1)
    body = pixels(vrm.image(images['skin']))[::2, ::2, :3]
    pos, seen = K.bake(meshes['skin'], 1024)
    ax = np.abs(pos[..., 0])
    hands = tan(body)
    if look['gloves']:
        # Fingerless gloves, worn over the knuckles with a double seam.
        y, z = pos[..., 1], pos[..., 2]
        grain = np.sin(210*ax + 37*y) * np.sin(167*z - 71*y)
        c = rgb(look['gloves']) * (1.14 + 0.095 * grain)[..., None]
        knuckles = smooth(0.677, 0.718, ax) * smooth(0.759, 0.740, ax)
        c = lerp(c, rgb('#bc885d'), (knuckles * (0.24 + 0.13*grain))[..., None])
        stitches = (np.abs(ax-0.646) < 0.005) | ((np.abs(ax-0.668) < 0.004) & (np.sin(310*z + 79*y)>0))
        c = lerp(c, rgb('#d8a95e'), (0.84*stitches)[..., None])
        mask = (ax > 0.630) & (ax < look['gloves_to'])
        hands = np.where(mask[..., None], c, hands)
    hands = np.where((ax < 0.12)[..., None], rgb(look['hair']), hands)
    put('skin', K.bleed(hands, seen))
    face = tan(pixels(vrm.image(images['face']))[..., :3])
    # Salt and sun on the cheeks. Bake against the facial mesh, not the
    # whole skin sheet, so the marks never cross the patch strap.
    pos, _ = K.bake(meshes['face'], face.shape[0])
    x, y, z = np.moveaxis(pos, -1, 0)
    front = smooth(0.035, 0.073, z)
    cheek = np.exp(-((np.abs(x)-0.051)/0.031)**2 - ((y-1.575)/0.017)**2) * front
    face = lerp(face, rgb('#a25238'), (0.43*cheek)[..., None])
    scar = smooth(0.003, 0.001, np.abs(x-0.052+(y-1.596)*0.42)) * (np.abs(y-1.597)<0.038)
    if style != 'gunner':
        face = lerp(face, rgb('#963f32'), (scar*0.64*front)[..., None])
    else:
        freckles = np.sin(871*x + 918*y) * np.cos(513*y - 341*x)
        face *= (1 - cheek * smooth(0.52, 0.87, freckles)*0.49)[..., None]
    put('face', face)
    tops = pixels(vrm.image(images['tops']))[::2, ::2]
    pos, seen = K.bake(meshes['tops'], 1024)
    put('tops', K.bleed(look['paint_tops'](tops, pos), seen))
    bottoms = pixels(vrm.image(images['bottoms']))
    pos, seen = K.bake(meshes['bottoms'], 1024)
    c = rgb(look['trousers']) * shading(bottoms, 0.03, 0.22)[..., None]
    c *= (1 - 0.25 * smooth(0.5, 0.15, pos[..., 1]))[..., None]
    put('bottoms', K.bleed(c, seen))
    shoes = pixels(vrm.image(images['shoes']))
    leather = rgb(look['gear']['leather'][0]) * shading(shoes, 0.08, 0.3)[..., None]
    pos, seen = K.bake(meshes['shoes'], shoes.shape[0])
    x, y, z = np.moveaxis(pos, -1, 0)
    salt = smooth(0.014, 0.003, np.abs(y - 0.031 + 0.004*np.sin(177*z+37*x)))
    welt = 0.25 + 0.18*np.sin(87*z + 131*x) + 0.11*np.cos(227*z - 92*x)
    put('shoes', K.bleed(lerp(leather, rgb('#f0dfbd'), (salt*welt)[..., None]), seen))
    put('gear', gear_strips(look['gear']))
    iris = pixels(vrm.image(images['iris']))
    grey = iris[..., :3].mean(-1)
    put('iris', ramp(grey, (0, '#120c10'), (0.25, look['eyes']), (0.6, '#d9b06a'), (0.9, '#fff6e4')), iris[..., 3])
    put('white', pixels(vrm.image(images['white']))[..., :3] * 0.96)
    for name in ('brow', 'eyeline', 'lash'):
        line = pixels(vrm.image(images[name]))
        put(name, np.tile(rgb(look['hair'] if name == 'brow' else '#241a20'), (*line.shape[:2], 1)), line[..., 3])
    put('coat', coat_cloth(look))
    return sheet

def coat_cloth(look):
    u, v = K.grid(640, 384)
    outside, down = v < 0.5, (v * 2) % 1
    half = (u * 2) % 1
    folds = 1 + 0.08 * np.sin(half * np.pi * 7 + 0.5) * smooth(0.1, 0.8, down)
    edge = np.minimum(np.minimum(half, 1 - half) * 0.5, (1 - down) * 0.5)
    trim = smooth(0.012, 0.016, edge) * smooth(0.034, 0.030, edge)
    c = rgb(look['coat'][0]) * (folds * (1.06 - 0.25 * down))[..., None]
    c = lerp(c, rgb('#c9994a'), (trim * 0.95)[..., None])
    return np.where(outside[..., None], c, rgb(look['coat'][1]) * folds[..., None])

def thug_tops(source, pos):
    """Leather jerkin over a striped shirt with its sleeves rolled up."""
    grey = source[..., :3].mean(-1)
    x, y, z = np.moveaxis(pos, -1, 0)
    ax = np.abs(x)
    shirt = (grey > 0.42) | (source[..., 2] > source[..., 0] + 0.22) | (ax > 0.225)
    stripes = smooth(-0.15, 0.15, np.sin(np.where(ax > 0.19, ax, y) * 2 * np.pi / 0.036))
    cloth_ = lerp(rgb('#e2d3b6'), rgb('#7d3b34'), stripes[..., None]) * (0.72 + 0.32 * smooth(0.3, 0.95, grey))[..., None]
    jerkin = rgb('#5c4233') * shading(source, 0.08, 0.34)[..., None]
    seam = smooth(0.0035, 0.0015, np.abs(ax - 0.085)) * (z > 0)
    front = smooth(0.006, 0.004, ax) * (z > 0)
    jerkin = lerp(jerkin, rgb('#2f2019'), np.maximum(seam * 0.7, front)[..., None])
    lace = (z > 0) & (ax < 0.03) & (np.abs(np.sin(y * 2 * np.pi / 0.05 + x * 45)) < 0.14)
    jerkin = lerp(jerkin, rgb('#c9a46a'), (lace * 1.0)[..., None])
    stitches = (np.abs(ax - 0.096) < 0.0038) & (np.sin(y*240) > -0.26)
    jerkin = lerp(jerkin, rgb('#c9a46a'), (stitches*0.78)[..., None])
    return np.where(shirt[..., None], cloth_, jerkin)

def gunner_tops(source, pos):
    """Oilskin smock with patches."""
    x, y, z = np.moveaxis(pos, -1, 0)
    ax = np.abs(x)
    fold = shading(source, 0.45, 0.93)
    c = rgb('#4f6a68') * fold[..., None]
    c = np.where((ax > 0.575)[..., None], rgb('#2f3a40') * fold[..., None], c)
    patch = (np.abs(x + 0.09) < 0.035) & (np.abs(y - 1.17) < 0.04) & (z > 0) | (np.abs(ax - 0.42) < 0.035) & (z < 0)
    c = np.where(patch[..., None], rgb('#8a7350') * fold[..., None], c)
    seam = (z > 0) & (ax < 0.0035) | (np.abs(ax - 0.21) < 0.0025)
    stitches = (np.abs(ax - 0.013) < 0.003) & (np.sin(y*240) > -0.26) & (z>0)
    stitches |= (np.abs(ax - 0.587) < 0.004) & (np.sin(y*135+z*97) > -0.15)
    c = lerp(c, rgb('#ddbd77'), (stitches*0.95)[..., None])
    return lerp(c, rgb('#26343a'), (seam * 0.8)[..., None])

def captain_tops(source, pos):
    """Coat of dark wine with golden braid, open over a pale shirt."""
    x, y, z = np.moveaxis(pos, -1, 0)
    ax = np.abs(x)
    fold = shading(source, 0.45, 0.93)
    c = rgb('#6a2432') * fold[..., None]
    chest = 0.030 + 0.045 * smooth(1.08, 1.42, y)
    shirt = (z > 0) & (ax < chest) & (ax < 0.15)
    vest = (y < 1.30 + ax * 0.9) & shirt
    c = np.where(shirt[..., None], rgb('#cfc3aa') * fold[..., None], c)
    c = np.where(vest[..., None], rgb('#3a3450') * fold[..., None], c)
    c = np.where((vest & (ax < 0.007) & ((y * 18) % 1 < 0.28))[..., None], rgb('#d9ab52'), c)
    line = lambda d, half: smooth(half + 0.0015, half, np.abs(d))
    gold = line(ax - chest - 0.010, 0.0045) * (z > 0) * (ax < 0.16)
    cuff = (ax > 0.50) & (ax < 0.61)
    c = np.where(cuff[..., None], rgb('#2c2a3c') * fold[..., None], c)
    gold = np.maximum.reduce([gold, line(ax - 0.50, 0.004), line(ax - 0.606, 0.004)])
    # Two embroidered tide marks around the sleeve, in its local T pose.
    wave = np.sin(np.arctan2(y-1.392, z-0.021)*6) * 0.013
    embroidery = line(ax - 0.546 + wave, 0.005) + 0.74*line(ax - 0.564 + wave, 0.003)
    gold = np.maximum(gold, embroidery * cuff)
    knobs = (z > 0) & (((ax - chest - 0.034) ** 2 + ((y * 14) % 1 / 14 - 0.035) ** 2) < 0.009 ** 2) & (y > 1.0) & (y < 1.36)
    return lerp(c, rgb('#d9ab52'), np.maximum(gold, knobs * 1.0)[..., None])

FUMIRIYA = {'skin': 'M00_001_Body_00', 'face': 'M00_000_Face_00', 'tops': 'M00_001_Tops_01', 'bottoms': 'M00_001_Bottoms_01', 'shoes': 'M00_001_Shoes_01',
            'iris': 'M00_000_EyeIris_00', 'white': 'M00_000_EyeWhite_00', 'brow': 'M00_000_FaceBrow_00', 'eyeline': 'M00_000_FaceEyeline_00', 'lash': 'M00_000_FaceEyelash_00'}
SAMPLE = {'skin': 'M00_001_00_Body_00', 'face': 'M00_000_00_Face_00', 'tops': 'M00_006_01_Tops_01', 'bottoms': 'M00_001_01_Bottoms_01', 'shoes': 'M00_001_01_Shoes_01',
          'iris': 'M00_000_00_EyeIris_00', 'white': 'M00_000_00_EyeWhite_00', 'brow': 'M00_000_00_FaceBrow_00', 'eyeline': 'M00_000_00_FaceEyeline_00', 'lash': 'M00_000_00_FaceEyelash_00'}

LOOKS = {
    'thug': dict(images=FUMIRIYA, skin=(0.90, 0.80, 0.74), gloves='#5d392b', gloves_to=0.736, paint_tops=thug_tops, trousers='#6d6a55', eyes='#6b3f24', hair='#2b1d1a',
                 coat=('#5c4233', '#3a2a22'), gear={**LEATHER, 'navy': ('#a33c34', '#6d2428'), 'teal': ('#c4553f', '#8a3230'), 'glow': ('#5d5348', '#3b342e')}),
    'gunner': dict(images=SAMPLE, skin=(0.96, 0.88, 0.82), gloves='#4a3428', gloves_to=0.748, paint_tops=gunner_tops, trousers='#4c4a56', eyes='#4a5a3a', hair='#4a3020',
                   coat=('#4f6a68', '#2f3a40'), gear={**LEATHER, 'navy': ('#c79a45', '#8f6528'), 'teal': ('#3d5568', '#263644'), 'glow': ('#53706d', '#4a6462')}),
    'captain': dict(images=SAMPLE, skin=(0.86, 0.75, 0.68), gloves='#2e2529', gloves_to=0.9, paint_tops=captain_tops, trousers='#3a3440', eyes='#8a2f28', hair='#1d1719',
                    coat=('#6a2432', '#2c2a3c'), gear={**LEATHER, 'navy': ('#2f2b3d', '#1b1826'), 'teal': ('#33293a', '#1f1826'), 'white': ('#f0e7d5', '#c9bca6'), 'glow': ('#6a2432', '#5c1f2c')}),
}

# ---------------------------------------------------------------- people

def raider(name, vrm, out):
    look = LOOKS[name]
    source = male_rig(vrm)
    rig, grow = proportions(source)
    take = lambda mesh, material: reshape(vrm.mesh(mesh, material, source), source, rig, grow)
    face = lambda material: take('Face.baked', material)
    skin, tops, bottoms, shoes = (take('Body.baked', m) for m in ('_Body_', '_Tops_', '_Bottoms_', '_Shoes_'))
    head_y = rig.at('head')[1]
    c = centres(skin)
    skull = Mesh(skin.pos, skin.nrm, skin.uv, skin.joints, skin.weights, skin.tri).keep(c[:, 1] > head_y + 0.012)
    chin = Mesh(skin.pos, skin.nrm, skin.uv, skin.joints, skin.weights, skin.tri).keep((c[:, 1] > rig.at('neck')[1] - 0.05) & (np.abs(c[:, 0]) < 0.09))
    fc = face('_Face_')
    # Nobody sees them under cloth: the trunk, the legs, and the arms inside the sleeves.
    sleeve = {'thug': 0.225}.get(name, 0.60)
    ax = np.abs(c[:, 0])
    under = join(Mesh(skin.pos, skin.nrm, skin.uv, skin.joints, skin.weights, skin.tri))
    skin = skin.keep(((ax > sleeve) & (c[:, 1] > 1.0)) | (c[:, 1] > head_y + 0.012))
    shown = join(fc)
    shown = shown.keep((centres(shown)[:, 1] > head_y + 0.012) | (centres(shown)[:, 2] < 0.035))
    if name != 'thug':
        # Without the hood on the back and its cords.
        t = centres(tops)
        tops = tops.keep(~((np.abs(t[:, 0]) < 0.13) & (t[:, 1] > rig.at('neck')[1] - 0.022)) & ~((np.abs(t[:, 0]) < 0.165) & (t[:, 1] > rig.at('neck')[1] - 0.004)) & ~((t[:, 2] < -0.105) & (t[:, 1] > rig.at('upperChest')[1] + 0.02)))
    else:
        t = centres(tops)
        tops = tops.keep(~((np.abs(t[:, 0]) < 0.085) & (t[:, 1] > rig.at('neck')[1] - 0.012)))
    worn = join(tops, bottoms)
    meshes = {'skin': skin, 'tops': tops, 'bottoms': bottoms, 'face': fc, 'shoes': shoes}
    sheet = paint(look, vrm, look['images'], meshes, name)

    torso, whole = torso_limb(rig, worn), join(fc, skull)
    ears = np.abs(centres(whole)[:, 0]) > 0.084
    whole = Surface(whole, ~ears)
    throat = join(fc, chin)
    throat = Surface(throat, np.abs(centres(throat)[:, 0]) < 0.082)
    centre, head = rig.at('head') + HEAD, rig.index['head']
    hips = rig.at('hips')[1]
    folds = lambda a, t: 0.012 + 0.003 * np.sin(a * 5 + t * 6) * (1 - t)
    gear = boots(rig, bottoms, *{'thug': ('leather', 'strap'), 'gunner': ('dark', 'strap', False)}.get(name, ('dark', 'gold')))
    gear += forelocks(centre, whole, head, name)
    if name != 'thug': gear.append(yoke(tops, under, 'glow'))
    if name == 'thug':
        gear += mask(rig, throat, 'navy') + [shell(whole, centre, lambda a: border(a, -4), folds, 'teal', head)]
        gear += tails(rig, centre + (0.0, -0.045, -0.118), 'teal', 'head')
        gear += [wrap(torso, [(hips + 0.03, 0.002), (hips + 0.035, 0.018), (hips + 0.075, 0.024), (hips + 0.115, 0.018), (hips + 0.12, 0.002)], 'navy', lambda a: 0.02 * np.sin(a), steps=26, tile=5, ease=6)]
        gear += belt(rig, torso, 'strap', 0.055, 0.035) + pouch(torso, hips + 0.02, -70, (0.075, 0.085, 0.035))
    elif name == 'gunner':
        gear += mask(rig, throat, 'teal', 1.15)
        gear += [shell(whole, centre, lambda a: border(a, -3), lambda a, t: 0.012 + 0.014 * np.sin(np.pi * min(t * 1.2, 1)), 'navy', head)]
        gear += belt(rig, torso, 'strap', 0.03, 0.045) + pouch(torso, hips + 0.0, 65, (0.085, 0.10, 0.04)) + pouch(torso, hips + 0.0, -120, (0.07, 0.08, 0.04))
        y = rig.at('chest')[1] + 0.045
        slope = lambda a: 0.165 * np.sin(a - 0.0)
        gear += [wrap(torso, strap_profile(y, y + 0.05, 0.013), 'leather', slope, steps=30, tile=6, ease=4)]
        for k in range(5):
            a = (-38 + k * 19) * DEG
            p, axes, j, w = torso.spot(y + 0.025 + slope(a), a, 0.020)
            gear.append(block((0.020, 0.050, 0.020), 0.008, 'gold' if k % 2 else 'dark', p, axes, j, w))
    else:
        gear += mask(rig, throat, 'navy', 1.05) + tricorne(rig, 'dark', 'gold')
        gear += [shell(whole, centre, lambda a: border(a, 0), lambda a, t: 0.017, 'teal', head, across=18, up=4)]
        gear += [wrap(torso, [(hips + 0.075, 0.004), (hips + 0.08, 0.022), (hips + 0.15, 0.024), (hips + 0.155, 0.004)], 'white', steps=26, tile=5, ease=6)]
        gear += belt(rig, torso, 'leather', 0.095, 0.04)
        tops_up = Surface(tops, slice(None))
        for side, sign in (('left', 1), ('right', -1)):
            at = rig.at(side + 'UpperArm') * (1.06, 1, 1)
            at = at + (0, tops_up.cast(at, np.array((0, 1.0, 0)))[0] + 0.004, 0)
            j, w = np.array((rig.index[side + 'Shoulder'], rig.index[side + 'UpperArm'], 0, 0)), np.array((0.6, 0.4, 0, 0))
            tilt = K.rotation_z(-0.22 * sign)
            gear.append(block((0.120, 0.020, 0.120), 0.009, 'gold', at, tilt, j, w))
            for k in range(6):
                gear.append(block((0.012, 0.045, 0.014), 0.004, 'gold', at + tilt @ (0.056 * sign, -0.026, -0.052 + k * 0.021), tilt, j, w))
        # The patch over his right eye.
        eye = rig.at('head') + (-0.034, 0.066, 0.0)
        z = (whole.cast(np.array((eye[0], eye[1], 0.0)), np.array((0, 0, 1.0))) or (0.09,))[0]
        gear.append(block((0.060, 0.052, 0.012), 0.006, 'dark', np.array((eye[0], eye[1], z + 0.004)), K.frame((-0.42, 0.0, 1.0)), (head, 0, 0, 0), (1.0, 0, 0, 0)))
        skull_axis = Limb(whole, rig.at('head') + (0, 0, 0.012), rig.at('head') + (0, 0.2, 0.012))
        gear.append(wrap(skull_axis, strap_profile(eye[1] + 0.004, eye[1] + 0.014, 0.004), 'dark', lambda a: 0.030 * np.sin(a + 0.35), steps=24, tile=4, ease=2))

    parts = [cell(simplify(skin, 0.4), 'skin'), cell(simplify(shown, 0.75), 'face'), cell(simplify(shoes, 0.6), 'shoes'),
             cell(simplify(tops, 0.5), 'tops'), cell(simplify(bottoms, 0.35 if name == 'captain' else 0.5), 'bottoms'), cell(face('_EyeWhite_'), 'white')]
    # Shoes and boots without a line inside the leg would flicker; everything else gets one.
    parts = [p.finish(w) for p, w in zip(parts, (0.7, 0.4, 0.8, 0.9, 0.9, 0.0))]
    parts.append(cell(join(*gear), 'gear', 7.0).finish(0.8))
    if name == 'captain': parts.append(cell(skirt(rig, torso.surface), 'coat').finish(0.9))
    lines = []
    for material, place in (('_EyeIris_', 'iris'), ('_FaceEyeline_', 'eyeline'), ('_FaceEyelash_', 'lash'), ('_FaceBrow_', 'brow')):
        m = face(material)
        if place == 'brow':
            # Drawn together over the nose.
            m.pos[:, 1] -= {'gunner': 0.006, 'thug': 0.016, 'captain': 0.011}[name] * np.clip(1 - np.abs(m.pos[:, 0]) / 0.06, 0, 1)
        lines.append(cell(m, place).finish(0))
    if name == 'captain':
        lines = [m.keep(centres(m)[:, 0] > 0.0).finish(0) for m in lines]
    whole = []
    for m in parts + lines: whole.append(m)
    everything = [('cloth', join_finished(parts)), ('lines', join_finished(lines))]
    rig.pos = [p * SCALE for p in rig.pos]
    for _, m in everything: m.pos = m.pos * SCALE
    low = min(m.pos[:, 1].min() for _, m in everything)
    rig.pos = [p - (0, low, 0) for p in rig.pos]
    for _, m in everything: m.pos = m.pos - (0, low, 0)
    print(name, {k: len(m.tri) for k, m in everything}, 'height', round(max(m.pos[:, 1].max() for _, m in everything), 3), 'hips', round(rig.at('hips')[1], 3))
    write(out / f'{name}.bin', rig, everything)
    K.save(out / f'{name}.png', sheet[..., :3], sheet[..., 3])

def join_finished(meshes):
    m = join(*meshes)
    m.width, m.outline = (np.concatenate([getattr(x, f) for x in meshes]) for f in ('width', 'outline'))
    return m

def write(path, rig, parts):
    K.MORPHS.clear()
    K.write_model(path, rig, parts)

# ---------------------------------------------------------------- hound

# Joint: parent, place. A dog of the size of a shepherd, facing +Z.
BONES = {
    'hips': (None, (0, 0.62, -0.30)), 'spine': ('hips', (0, 0.635, -0.08)), 'chest': ('spine', (0, 0.62, 0.16)), 'neck': ('chest', (0, 0.70, 0.30)),
    'head': ('neck', (0, 0.885, 0.44)), 'jaw': ('head', (0, 0.850, 0.475)), 'tail0': ('hips', (0, 0.66, -0.42)), 'tail1': ('tail0', (0, 0.60, -0.54)), 'tail2': ('tail1', (0, 0.50, -0.63)),
}
for _s, _n in ((1, 'left'), (-1, 'right')):
    BONES |= {
        _n + 'Ear': ('head', (0.045 * _s, 0.945, 0.435)),
        _n + 'Arm0': ('chest', (0.085 * _s, 0.56, 0.22)), _n + 'Arm1': (_n + 'Arm0', (0.095 * _s, 0.37, 0.155)), _n + 'Arm2': (_n + 'Arm1', (0.095 * _s, 0.105, 0.19)),
        _n + 'Leg0': ('hips', (0.080 * _s, 0.58, -0.30)), _n + 'Leg1': (_n + 'Leg0', (0.105 * _s, 0.385, -0.215)), _n + 'Leg2': (_n + 'Leg1', (0.100 * _s, 0.205, -0.385)), _n + 'Leg3': (_n + 'Leg2', (0.100 * _s, 0.055, -0.355)),
    }

def hound_shapes():
    """Round cones: joint, both ends, both radii, how softly it melts into the others."""
    at = {n: np.array(p, float) for n, (_, p) in BONES.items()}
    s = [('hips', (0, 0.61, -0.31), (0, 0.63, -0.20), 0.105, 0.100, 0.05), ('spine', (0, 0.625, -0.18), (0, 0.60, 0.02), 0.094, 0.118, 0.05),
         ('chest', (0, 0.585, 0.02), (0, 0.575, 0.20), 0.128, 0.128, 0.05), ('chest', (0, 0.66, 0.05), (0, 0.67, 0.22), 0.085, 0.080, 0.05),
         ('neck', (0, 0.66, 0.22), (0, 0.80, 0.365), 0.100, 0.076, 0.05), ('neck', (0, 0.80, 0.365), (0, 0.875, 0.43), 0.076, 0.068, 0.04),
         ('head', (0, 0.905, 0.435), (0, 0.905, 0.485), 0.072, 0.066, 0.03), ('head', (0, 0.887, 0.52), (0, 0.872, 0.645), 0.040, 0.027, 0.025),
         ('tail0', at['tail0'], at['tail1'], 0.034, 0.034, 0.03), ('tail1', at['tail1'], at['tail2'], 0.034, 0.030, 0.02), ('tail2', at['tail2'], (0, 0.42, -0.70), 0.030, 0.010, 0.02)]
    for k, n in ((1, 'left'), (-1, 'right')):
        side = lambda x, y, z: (x * k, y, z)
        s += [('head', side(0.038,0.894,0.477), side(0.043,0.87,0.523), 0.039, 0.027, 0.013),
              ('head', side(0.031,0.937,0.492), side(0.056,0.93,0.503), 0.023,0.012,0.009),
              (n + 'Ear', side(0.040, 0.945, 0.435), side(0.060, 1.040, 0.430), 0.033, 0.008, 0.014),
              (n + 'Arm0', side(0.072, 0.61, 0.17), at[n + 'Arm0'], 0.070, 0.066, 0.03), (n + 'Arm0', at[n + 'Arm0'], at[n + 'Arm1'], 0.060, 0.040, 0.02),
              (n + 'Arm1', at[n + 'Arm1'], at[n + 'Arm2'], 0.038, 0.027, 0.015), (n + 'Arm2', at[n + 'Arm2'], side(0.097, 0.040, 0.215), 0.028, 0.034, 0.015),
              (n + 'Arm2', side(0.097, 0.034, 0.215), side(0.100, 0.030, 0.262), 0.034, 0.028, 0.012),
              (n + 'Leg0', side(0.062, 0.60, -0.31), at[n + 'Leg1'], 0.092, 0.052, 0.04), (n + 'Leg1', at[n + 'Leg1'], at[n + 'Leg2'], 0.050, 0.027, 0.015),
              (n + 'Leg2', at[n + 'Leg2'], at[n + 'Leg3'], 0.027, 0.026, 0.012), (n + 'Leg3', side(0.100, 0.036, -0.355), side(0.102, 0.030, -0.300), 0.035, 0.029, 0.012)]
    return s

def cone(p, a, b, ra, rb):
    """Distance to a capsule whose radius goes from `ra` to `rb`."""
    a, b = np.array(a, float), np.array(b, float)
    ab = b - a
    t = np.clip(((p - a) @ ab) / max(ab @ ab, 1e-9), 0, 1)
    return np.linalg.norm(p - a - t[..., None] * ab, axis=-1) - lerp(ra, rb, t)

def melt(d, e, k):
    h = np.maximum(k - np.abs(d - e), 0) / k
    return np.minimum(d, e) - h * h * k * 0.25

def solid(shapes, step, box):
    lo, hi = np.array(box, float)
    axes = [np.arange(l, h + step, step) for l, h in zip(lo, hi)]
    p = np.stack(np.meshgrid(*axes, indexing='ij'), -1)
    def field(p):
        d = None
        for _, a, b, ra, rb, k in shapes:
            e = cone(p, a, b, ra, rb)
            d = e if d is None else melt(d, e, k)
        return d
    v, tri, _, _ = marching_cubes(field(p), 0.0, spacing=(step,) * 3)
    v = v + lo
    h = 0.004
    n = unit(np.stack([field(v + e) - field(v - e) for e in np.eye(3) * h], -1))
    a, b, c = (v[tri[:, k]] for k in range(3))
    if (np.cross(b - a, c - a) * n[tri[:, 0]]).sum() < 0: tri = tri[:, ::-1]
    return v, n, tri

def dressed(rig, shapes, v):
    """The nearest four shapes pull a vertex along, the closer the more."""
    d = np.stack([cone(v, a, b, ra, rb) for _, a, b, ra, rb, _ in shapes], -1)
    pull = np.exp(-np.maximum(d, 0) / 0.016)
    total = np.zeros((len(v), len(rig.names)))
    for k, s in enumerate(shapes): total[:, rig.index[s[0]]] = np.maximum(total[:, rig.index[s[0]]], pull[:, k])
    top = np.argsort(-total, 1)[:, :4]
    w = np.take_along_axis(total, top, 1)
    return top, w / w.sum(1, keepdims=True)

LOW, SPAN = np.array((-0.80, -0.02)), np.array((1.55, 1.12))    # What the side view of the hound shows: z and y.

def hound_coat(patrol):
    """Seen from the side: dark saddle and muzzle over a tan coat. The lowest rows hold plain colours."""
    n = 512
    u, v = K.grid(n, n)
    z, y = LOW[0] + u * SPAN[0], LOW[1] + (1 - v / 0.92) * SPAN[1]
    wobble = 0.010 * np.sin(z * 17) + 0.004 * np.sin(z * 61 + 1)
    c = ramp(y, (0.0, '#8a5c34'), (0.35, '#b07a45'), (0.7, '#c28b50'), (1.0, '#b87f48'))
    belly = smooth(0.545, 0.50, y + wobble) * smooth(-0.24, -0.16, z) * smooth(0.36, 0.26, z) * smooth(0.36, 0.47, y)
    c = lerp(c, rgb('#dcb884'), belly[..., None])
    saddle = smooth(0.60, 0.625, y + wobble + 0.10 * smooth(0.12, 0.34, z) * -1) * smooth(0.40, 0.34, z)
    tail = smooth(-0.40, -0.44, z)
    c = lerp(c, rgb('#3a2c2e'), np.maximum(saddle, tail)[..., None])
    # A different bib, mask and ear tips for the first watch, the garden
    # and the captain's dogs. The stroke direction follows the coat.
    mane = 0.005 * np.sin(450 * z + 190 * y) + 0.003 * np.cos(680 * z - 111 * y)
    bib = smooth(0.205, 0.29, z) * smooth(0.32, 0.41, y) * smooth((0.69,0.75,0.64)[patrol], 0.50, y + mane)
    c = lerp(c, rgb(('#efd7b0', '#fff2de', '#dbad78')[patrol]), bib[...,None])
    tip = (0.499, 0.544, 0.524)[patrol]
    muzzle = smooth(tip, tip + 0.028, z + (y - 0.88) * 0.3 + mane) * (y > 0.7)
    ear = smooth((0.949,0.988,0.968)[patrol], 1.005, y + mane) * (z > 0.3)
    c = lerp(c, rgb('#33272b'), np.maximum(muzzle, ear)[..., None])
    brow = np.exp(-((z - 0.499) / 0.031) ** 2 - ((y - 0.939) / 0.011) ** 2)
    c = lerp(c, rgb('#e6b66c'), brow[..., None])
    c = lerp(c, rgb('#503529'), smooth(0.086, 0.019, y + mane)[..., None])
    c *= 1 + (mane * 4.8)[...,None]
    for k, code in enumerate(SWATCHES.values()): c[int(n * 0.94):, k * 64:(k + 1) * 64] = rgb(code)
    return c

SWATCHES = {'red': '#a33c34', 'gold': '#d9ab52', 'nose': '#1c1519', 'eye': '#e0a03a', 'pupil': '#160f12', 'mouth': '#b5555a', 'tooth': '#f3ead8', 'shine': '#ffffff'}

def swatch(m, name):
    m.uv = np.tile(((list(SWATCHES).index(name) + 0.5) * 64 / 512, 0.97), (len(m.pos), 1))
    return m

def ball(at, radius, joint, name, squash=(1, 1, 1), rows=5, cols=8):
    e, a = np.meshgrid(np.linspace(-np.pi / 2, np.pi / 2, rows), np.linspace(0, 2 * np.pi, cols + 1), indexing='ij')
    d = np.stack([np.cos(e) * np.sin(a), np.sin(e), np.cos(e) * np.cos(a)], -1).reshape(-1, 3)
    tri = K.fan([(i * (cols + 1) + k, i * (cols + 1) + k + 1, (i + 1) * (cols + 1) + k + 1, (i + 1) * (cols + 1) + k) for i in range(rows - 1) for k in range(cols)])
    m = make(np.array(at) + d * radius * np.array(squash), np.zeros((len(d), 2)), np.tile((joint, 0, 0, 0), (len(d), 1)), np.tile((1.0, 0, 0, 0), (len(d), 1)), tri, d.copy())
    a_, b, c = (m.pos[m.tri[:, k]] for k in range(3))
    if (np.cross(b - a_, c - a_) * m.nrm[m.tri[:, 0]]).sum() < 0: m.tri = m.tri[:, ::-1]
    return swatch(m, name)

def hound(out):
    rig = K.Rig()
    for n, (parent, p) in BONES.items(): rig.add(n, parent, p)
    shapes = hound_shapes()
    def flesh(shapes, step, box, share):
        v, n, tri = solid(shapes, step, box)
        j, w = dressed(rig, shapes, v)
        m = simplify(Mesh(v, n, np.zeros((len(v), 2)), j, w, tri), share, 0.01)
        uv = (np.stack([m.pos[:, 2], m.pos[:, 1]], -1) - LOW) / SPAN
        m.uv = np.stack([uv[:, 0], (1 - uv[:, 1]) * 0.92], -1).clip(0.002, 0.998)
        return m
    # Ears are flat, and the body narrower than deep.
    body = flesh(shapes, 0.0105, ((-0.25, -0.02, -0.80), (0.25, 1.09, 0.75)), 0.075)
    jaw = flesh([('jaw', (0, 0.852, 0.50), (0, 0.842, 0.62), 0.030, 0.020, 0.01)], 0.006, ((-0.05, 0.79, 0.44), (0.05, 0.90, 0.66)), 0.18)
    jaw.finish(0.5)
    inside = jaw.nrm[:, 1] > 0.75
    jaw.uv[inside] = ((list(SWATCHES).index('mouth') + 0.5) / 8, 0.97)
    head = rig.index['head']
    neck = Limb(Surface(body, slice(None)), (0, 0.70, 0.268), (0, 0.80, 0.365))
    # The collar goes across the neck, not across the world.
    along = unit(np.array((0, 0.14, 0.145)))
    side = np.array((1.0, 0, 0))
    lift = np.cross(along, side)
    rings = []
    for t, h in ((0.0, 0.002), (0.004, 0.012), (0.034, 0.012), (0.038, 0.002)):
        o = np.array((0, 0.745, 0.305)) + along * t
        rings.append([o + d * (neck.surface.cast(o, d, 0.3)[0] + h) for a in np.linspace(0, 2 * np.pi, 19) for d in [side * np.cos(a) + lift * np.sin(a)]])
    pos = np.array(rings).reshape(-1, 3)
    tri = K.fan([(i * 19 + k, i * 19 + k + 1, (i + 1) * 19 + k + 1, (i + 1) * 19 + k) for i in range(3) for k in range(18)])
    collar = make(pos, np.zeros((len(pos), 2)), np.tile((rig.index['neck'], 0, 0, 0), (len(pos), 1)), np.tile((1.0, 0, 0, 0), (len(pos), 1)), tri)
    if ((collar.pos - (0, 0.76, 0.32)) * collar.nrm).sum() < 0: K.flipped(collar)
    small = [swatch(collar, 'red'), ball((0, 0.692, 0.392), 0.016, rig.index['neck'], 'gold'), ball((0, 0.884, 0.672), 0.017, head, 'nose', (1.15, 0.8, 0.8))]
    for s in (-1, 1):
        small += [ball((0.041 * s, 0.920, 0.522), 0.0185, head, 'eye', (0.8, 0.9, 0.8)), ball((0.0445 * s, 0.920, 0.5335), 0.0108, head, 'pupil', (0.9, 1.1, 0.8)),
                  ball((0.0490 * s, 0.9255, 0.5405), 0.0032, head, 'shine', rows=4, cols=6), ball((0.013 * s, 0.853, 0.640), 0.007, head, 'tooth', (0.7, 1.9, 0.7), 4, 6)]
        # Pads sit inside the load-bearing surface. Visible in a leap.
        for joint, z in [('Arm2', 0.219), ('Leg3', -0.343)]:
            j = rig.index[('left' if s > 0 else 'right') + joint]
            small.append(ball((0.1*s,0.007,z),0.026,j,'nose',(0.91,0.21,1.12),4,6))
            for x in (-0.017, 0., 0.017):
                small.append(ball((0.1*s+x,0.017,z+0.046),0.015,j,'nose',(0.61,0.63,1.04),4,6))
    m = join_finished([body.finish(0.8), jaw] + [x.finish(0.0 if k > 2 else 0.5) for k, x in enumerate(small)])
    print('hound', len(m.tri))
    write(out / 'hound.bin', rig, [('fur', m)])
    K.save(out / 'hound.png', np.concatenate([hound_coat(i) for i in range(3)], axis=1))

if __name__ == '__main__':
    args = argparse.ArgumentParser(description=__doc__)
    args.add_argument('--src', type=pathlib.Path, required=True)
    args.add_argument('--out', type=pathlib.Path, default=pathlib.Path(__file__).parent.parent / 'assets/raiders')
    args.add_argument('--only', default='thug,gunner,captain,hound')
    args = args.parse_args()
    args.out.mkdir(parents=True, exist_ok=True)
    only = args.only.split(',')
    if 'hound' in only: hound(args.out)
    people = {'thug': 'Sakurada_Fumiriya', 'gunner': 'HairSample_Male', 'captain': 'HairSample_Male'}
    for name in people:
        if name in only: raider(name, K.Vrm(args.src / f'{people[name]}.vrm'), args.out)
