#!/usr/bin/env python3
"""Bakes every body animation into assets/anims/clips.bin (needs numpy).

  python3 tools/build_anims.py [--source Rogue.glb]

Most clips are authored here as key poses on a small control rig: hips, spine, head, FK or IK arms and planted feet.
Controls are interpolated first and solved to bone rotations afterwards, so hands and feet travel on clean arcs and planted
feet really stay planted. A few reactions are retargeted from the CC0 KayKit rig when --source points to its GLB; their
result is cached in assets/anims/retarget.npz so the bake also works without the source file.

Conventions: metres and degrees, Y up, character facing +Z, her left is +X. Sideways values of paired controls (hands, feet,
elbows) are "outwards", so the same numbers mirror on both sides.
"""
import argparse, json, pathlib, struct
import numpy as np

ROOT = pathlib.Path(__file__).resolve().parent.parent
OUT = ROOT / 'assets/anims'
FPS = 30
BONES = ['hips', 'spine', 'chest', 'upperChest', 'neck', 'head',
         'leftShoulder', 'leftUpperArm', 'leftLowerArm', 'leftHand', 'rightShoulder', 'rightUpperArm', 'rightLowerArm', 'rightHand',
         'leftUpperLeg', 'leftLowerLeg', 'leftFoot', 'leftToes', 'rightUpperLeg', 'rightLowerLeg', 'rightFoot', 'rightToes']
B = {n: i for i, n in enumerate(BONES)}
PARENT = [-1, 0, 1, 2, 3, 4, 3, 6, 7, 8, 3, 10, 11, 12, 0, 14, 15, 16, 0, 18, 19, 20]
# Joint positions of the T-pose, left side only (the right side mirrors X). Proportions of the lead's body, 1.6 m tall.
REST_L = {'hips': (0, .935, .007), 'spine': (0, .988, .017), 'chest': (0, 1.102, .031), 'upperChest': (0, 1.228, .017), 'neck': (0, 1.343, -.0165),
          'head': (0, 1.4165, -.007), 'leftShoulder': (.0224, 1.3154, -.0105), 'leftUpperArm': (.1087, 1.3005, -.005),
          'leftLowerArm': (.3277, 1.2903, -.0033), 'leftHand': (.5413, 1.2899, .0143), 'leftUpperLeg': (.0771, .8953, .0019),
          'leftLowerLeg': (.0562, .5299, -.0051), 'leftFoot': (.0455, .1049, -.0274), 'leftToes': (.047, .0404, .0831)}
REST = np.array([REST_L[n] if n in REST_L else np.multiply(REST_L['left' + n[5:]], (-1, 1, 1)) for n in BONES], float)
OFFSET = np.array([REST[i] - (REST[p] if p >= 0 else 0) for i, p in enumerate(PARENT)])
ANKLE = REST_L['leftFoot'][1]
HEEL, BALL = -.055, REST_L['leftToes'][2] - REST_L['leftFoot'][2]   # pivots of the foot, relative to the ankle along Z
FOOT_X = REST_L['leftFoot'][0]

# ---------- Quaternions, arrays of (x, y, z, w) ----------
def qmul(a, b):
    ax, ay, az, aw = np.moveaxis(np.asarray(a, float), -1, 0)
    bx, by, bz, bw = np.moveaxis(np.asarray(b, float), -1, 0)
    return np.stack([aw * bx + ax * bw + ay * bz - az * by, aw * by - ax * bz + ay * bw + az * bx,
                     aw * bz + ax * by - ay * bx + az * bw, aw * bw - ax * bx - ay * by - az * bz], -1)
def qinv(a): return np.asarray(a) * np.array([-1, -1, -1, 1.])
def qnorm(q): return q / np.maximum(np.linalg.norm(q, axis=-1, keepdims=True), 1e-12)
def qrot(q, v):
    v = np.broadcast_to(np.asarray(v, float), q.shape[:-1] + (3,))
    u, w = q[..., :3], q[..., 3:]
    t = 2 * np.cross(u, v)
    return v + w * t + np.cross(u, t)
def axis(k, deg):
    h = np.radians(np.asarray(deg, float)) / 2
    q = np.zeros(h.shape + (4,)); q[..., k] = np.sin(h); q[..., 3] = np.cos(h)
    return q
def rx(d): return axis(0, d)
def ry(d): return axis(1, d)
def rz(d): return axis(2, d)
def slerp(a, b, t):
    t = np.asarray(t, float)[..., None] if np.ndim(t) else t
    d = np.sum(a * b, -1, keepdims=True); b = np.where(d < 0, -b, b); d = np.clip(np.abs(d), 0, 1)
    th = np.arccos(d); s = np.sin(th); near = s < 1e-4; s = np.where(near, 1, s)
    return qnorm(np.where(near, a + (b - a) * t, (np.sin((1 - t) * th) * a + np.sin(t * th) * b) / s))
def unit(v): return v / np.maximum(np.linalg.norm(v, axis=-1, keepdims=True), 1e-9)
def basis_quat(x, y, z):
    """Quaternion whose rotated axes are the given orthonormal x, y, z."""
    m = np.stack([x, y, z], -1); t = m[..., 0, 0] + m[..., 1, 1] + m[..., 2, 2]
    cand = np.stack([
        np.stack([m[..., 2, 1] - m[..., 1, 2], m[..., 0, 2] - m[..., 2, 0], m[..., 1, 0] - m[..., 0, 1], 1 + t], -1),
        np.stack([1 + 2 * m[..., 0, 0] - t, m[..., 0, 1] + m[..., 1, 0], m[..., 0, 2] + m[..., 2, 0], m[..., 2, 1] - m[..., 1, 2]], -1),
        np.stack([m[..., 0, 1] + m[..., 1, 0], 1 + 2 * m[..., 1, 1] - t, m[..., 1, 2] + m[..., 2, 1], m[..., 0, 2] - m[..., 2, 0]], -1),
        np.stack([m[..., 0, 2] + m[..., 2, 0], m[..., 1, 2] + m[..., 2, 1], 1 + 2 * m[..., 2, 2] - t, m[..., 1, 0] - m[..., 0, 1]], -1)], -2)
    best = np.argmax(np.linalg.norm(cand, axis=-1), -1)
    return qnorm(np.take_along_axis(cand, best[..., None, None], -2)[..., 0, :])
def frame(primary, secondary):
    """Rotation taking +X to `primary` with +Y as close as possible to `secondary`."""
    x = unit(primary); z = unit(np.cross(x, secondary)); return basis_quat(x, np.cross(z, x), z)
def align(rest_dir, rest_hinge, d, hinge):
    rest = qinv(frame(np.asarray(rest_dir, float), np.asarray(rest_hinge, float)))
    return qnorm(qmul(frame(d, hinge), np.broadcast_to(rest, d.shape[:-1] + (4,))))

# ---------- Control rig ----------
TORSO = ['hx', 'hy', 'hz', 'hyaw', 'hpitch', 'hroll', 'sp', 'sy', 'sr', 'np', 'ny', 'nr']
SIDE = ['su', 'sf', 'as', 'aa', 'at', 'ae', 'px', 'py', 'pz', 'ex', 'ey', 'ez', 'ik', 'wf', 'wd', 'wt', 'gx', 'gy', 'gz', 'nx', 'ny', 'nz', 'gw',
        'fx', 'fy', 'fz', 'fp', 'fw', 'fr', 'kn', 'ff']
CHANNELS = TORSO + [s + c for s in 'LR' for c in SIDE]
MIRROR_SIGN = {'hx', 'hyaw', 'hroll', 'sy', 'sr', 'ny', 'nr'}
# Keyword of a key pose -> channels it sets, and the channels it forces.
GROUPS = {'hip': ('hx', 'hy', 'hz'), 'hr': ('hyaw', 'hpitch', 'hroll'), 'sp': ('sp', 'sy', 'sr'), 'hd': ('np', 'ny', 'nr')}
SIDE_GROUPS = {'s': ('su', 'sf'), 'a': ('as', 'aa', 'at', 'ae'), 'h': ('px', 'py', 'pz'), 'e': ('ex', 'ey', 'ez'), 'w': ('wf', 'wd', 'wt'),
               'g': ('gx', 'gy', 'gz', 'nx', 'ny', 'nz'), 'f': ('fx', 'fy', 'fz', 'fp', 'fw'), 'k': ('kn',), 'l': ('fr',)}
FORCED = {'a': {'ik': 0}, 'h': {'ik': 1}, 'g': {'gw': 1}, 'w': {'gw': 0}}

def neutral():
    """Relaxed, upright stance every key pose starts from."""
    p = dict.fromkeys(CHANNELS, 0.)
    p.update(hy=-.012, hpitch=4, sp=-5, np=0)
    for s in 'LR':
        p.update({s + 'as': 2, s + 'aa': 11, s + 'at': 12, s + 'ae': 16, s + 'wf': 6, s + 'ex': .5, s + 'ey': -.6, s + 'ez': -.6,
                  s + 'gy': -1, s + 'nz': 1, s + 'fx': FOOT_X + .02, s + 'fw': 6})
    return p
def pose(base=None, **kw):
    """Copy of `base` with some controls replaced. Prefix L, R or B (both) addresses arms and legs, e.g. Bh=(.2, 1.6, .3)."""
    p = dict(base or neutral())
    for k, v in kw.items():
        v = v if isinstance(v, (tuple, list)) else (v,)
        if k in GROUPS: p.update(zip(GROUPS[k], v)); continue
        if k in p: p[k] = v[0]; continue
        for s in ('LR' if k[0] == 'B' else k[0]):
            if k[1:] in SIDE: p[s + k[1:]] = v[0]; continue
            p.update({s + c: x for c, x in zip(SIDE_GROUPS[k[1:]], v)})
            p.update({s + c: x for c, x in FORCED.get(k[1:], {}).items()})
    return p
def mirrored(p):
    q = {}
    for c, v in p.items():
        if c in TORSO: q[c] = -v if c in MIRROR_SIGN else v
        else: q[('R' if c[0] == 'L' else 'L') + c[1:]] = v
    return q

def pchip(tk, vk, t, loop):
    """Shape-preserving cubic: extremes stay where the keys are, like clamped handles in an animation package."""
    tk, vk = np.asarray(tk, float), np.asarray(vk, float)
    if len(tk) == 1: return np.full(len(t), vk[0])
    if loop:
        d = tk[-1] - tk[0]
        tk = np.concatenate([tk[:-1] - d, tk, tk[1:] + d]); vk = np.concatenate([vk[:-1], vk, vk[1:]])
    h = np.diff(tk); s = np.diff(vk) / h; m = np.zeros(len(tk))
    w1, w2 = 2 * h[1:] + h[:-1], h[1:] + 2 * h[:-1]
    ok = s[1:] * s[:-1] > 0
    m[1:-1][ok] = (w1 + w2)[ok] / (w1[ok] / s[:-1][ok] + w2[ok] / s[1:][ok])
    t = np.clip(t, tk[0], tk[-1]); i = np.clip(np.searchsorted(tk, t, 'right') - 1, 0, len(h) - 1)
    u = (t - tk[i]) / h[i]; a, b = vk[i], vk[i + 1]
    return a + (b - a) * (3 * u**2 - 2 * u**3) + h[i] * (m[i] * (u**3 - 2 * u**2 + u) + m[i + 1] * (u**3 - u**2))

def times(dur): return np.arange(int(round(dur * FPS)) + 1) / FPS
def keyed(keys, loop=False, lag=None):
    """`keys` = [(seconds, pose)]. `lag` delays groups of channels by name prefix to get overlapping action."""
    T = times(keys[-1][0]); tk = [k for k, _ in keys]; end = keys[-1][0]; out = {}
    for c in CHANNELS:
        d = next((v for k, v in (lag or {}).items() if c.startswith(k) or c[1:].startswith(k)), 0)
        t = (T - d) % end if loop else np.maximum(T - d, 0) if d >= 0 else np.minimum(T - d, end)
        out[c] = pchip(tk, [p[c] for _, p in keys], t, loop)
        if loop: out[c][-1] = out[c][0]
    return out

# ---------- Solver: controls -> normalised pose ----------
def two_bone(root, target, a, b, pole):
    """Middle joint, reached end point and flexion axis of a two-bone chain."""
    d = target - root; L = np.linalg.norm(d, axis=-1, keepdims=True); n = d / np.maximum(L, 1e-6)
    L = np.clip(L, abs(a - b) + .02, (a + b) * .9985)
    p = unit(pole - n * np.sum(pole * n, -1, keepdims=True))
    c = (a * a + L * L - b * b) / (2 * a * L); s = np.sqrt(np.clip(1 - c * c, 0, 1))
    return root + a * (n * c + p * s), root + n * L, np.cross(p, n)
def solve(c, head='root', hands='chest'):
    """`head`/`hands`: space of the head angles and of the hand targets ('root' or 'chest')."""
    n = len(c['hx']); G = np.zeros((n, 22, 4)); G[..., 3] = 1; P = np.zeros((n, 22, 3))
    def child(b, q): i = B[b]; p = PARENT[i]; G[:, i] = qnorm(q); P[:, i] = P[:, p] + qrot(G[:, p], OFFSET[i])
    g = lambda b: G[:, B[b]]
    hips = np.stack([c['hx'], c['hy'], c['hz']], -1)
    G[:, 0] = qmul(ry(c['hyaw']), qmul(rx(c['hpitch']), rz(c['hroll']))); P[:, 0] = REST[0] + hips
    # The bend grows upwards: the lumbar region moves least.
    for b, w in (('spine', .3), ('chest', .36), ('upperChest', .34)):
        child(b, qmul(G[:, PARENT[B[b]]], qmul(ry(c['sy'] * w), qmul(rx(c['sp'] * w), rz(c['sr'] * w)))))
    look = qmul(ry(c['ny']), qmul(rx(c['np']), rz(c['nr'])))
    if head == 'chest': look = qmul(g('upperChest'), look)
    child('neck', slerp(g('upperChest'), look, .45)); child('head', look)
    for s, S, sg in (('L', 'left', 1), ('R', 'right', -1)): arm(c, s, S, sg, child, g, G, P, hands); leg(c, s, S, sg, child, g, P)
    local = G.copy()
    for i in range(1, 22): local[:, i] = qmul(qinv(G[:, PARENT[i]]), G[:, i])
    for k in range(1, n): local[k] *= np.where(np.sum(local[k] * local[k - 1], -1, keepdims=True) < 0, -1, 1)
    return qnorm(local), hips, P, G
def side_vec(c, s, sg, names): return np.stack([c[s + names[0]] * sg, c[s + names[1]], c[s + names[2]]], -1)
def arm(c, s, S, sg, child, g, G, P, space):
    chest = g('upperChest'); iu, il, ih = B[S + 'UpperArm'], B[S + 'LowerArm'], B[S + 'Hand']
    ident = np.broadcast_to(np.array([0, 0, 0, 1.]), chest.shape)
    origin = P[:, B['upperChest']] if space == 'chest' else 0
    space_q = chest if space == 'chest' else ident
    target = side_vec(c, s, sg, ('px', 'py', 'pz'))
    target = origin + qrot(space_q, target - REST[B['upperChest']]) if space == 'chest' else target
    # Raising the arm lifts the clavicle: without it an overhead reach looks dislocated.
    sh0 = P[:, B['upperChest']] + qrot(chest, REST[iu] - REST[B['upperChest']])
    reach = qrot(qinv(chest), unit(target - sh0))
    lift = np.clip(np.degrees(np.arcsin(np.clip(reach[:, 1], -1, 1))) + 20, 0, 110) * .24 * c[s + 'ik'] + np.clip(np.abs(c[s + 'as']) - 70, 0, 110) * .2 * (1 - c[s + 'ik'])
    child(S + 'Shoulder', qmul(chest, qmul(rz(sg * (c[s + 'su'] + lift)), ry(-sg * c[s + 'sf']))))
    shoulder = P[:, B[S + 'Shoulder']] + qrot(g(S + 'Shoulder'), OFFSET[iu])
    ru, rl = OFFSET[il], OFFSET[ih]; hinge0 = np.array([0, -sg, 0.])   # elbow flexion turns the forearm towards +Z
    # FK: arm hanging, then twist, abduction and swing.
    hang = qmul(rx(-c[s + 'as']), qmul(rz(sg * c[s + 'aa']), qmul(ry(-sg * c[s + 'at']), rz(-sg * 90))))
    fk_u = qmul(chest, hang); fk_l = qmul(fk_u, ry(-sg * c[s + 'ae']))
    # IK
    pole = qrot(space_q, side_vec(c, s, sg, ('ex', 'ey', 'ez')))
    mid, end, hinge = two_bone(shoulder, target, np.linalg.norm(ru), np.linalg.norm(rl), pole)
    ik_u, ik_l = align(ru, hinge0, mid - shoulder, hinge), align(rl, hinge0, end - mid, hinge)
    up, low = slerp(fk_u, ik_u, c[s + 'ik']), slerp(fk_l, ik_l, c[s + 'ik'])
    # Wrist: relative to the forearm, or fixed in space for grips. Half of the roll is taken by the forearm.
    along = np.array([sg, 0, 0.])
    local = qmul(low, qmul(rx(c[s + 'wt']), qmul(rz(-sg * c[s + 'wf']), ry(-sg * c[s + 'wd']))))
    fingers, palm = side_vec(c, s, sg, ('gx', 'gy', 'gz')), side_vec(c, s, sg, ('nx', 'ny', 'nz'))
    fingers, palm = qrot(space_q, fingers), qrot(space_q, palm)
    fixed = align(along, (0, -1, 0), fingers, palm)
    hand = slerp(local, fixed, c[s + 'gw'])
    rel = qmul(qinv(low), hand); twist = qnorm(np.stack([rel[:, 0], 0 * rel[:, 0], 0 * rel[:, 0], rel[:, 3]], -1) + 1e-9)
    low = qmul(low, slerp(ident, twist, .5))
    child(S + 'UpperArm', up); child(S + 'LowerArm', low); child(S + 'Hand', hand)
def leg(c, s, S, sg, child, g, P):
    iu, il, ih, it = (B[S + x] for x in ('UpperLeg', 'LowerLeg', 'Foot', 'Toes'))
    hips = g('hips'); hip = P[:, 0] + qrot(hips, OFFSET[iu]); w = c[s + 'ff'][:, None]
    yaw, pitch = ry(sg * c[s + 'fw']), c[s + 'fp']
    # `f` is where the flat sole would be; the foot then rolls over the ball (heel up) or the heel (toes up).
    pivot = np.where(pitch >= 0, BALL, HEEL)[:, None] * np.array([0, 0, 1.]) - np.array([0, ANKLE, 0])
    foot = qmul(yaw, qmul(rx(pitch), rz(sg * c[s + 'fr'])))
    base = side_vec(c, s, sg, ('fx', 'fy', 'fz')) + np.array([0, ANKLE, REST[ih][2]])
    ankle = base + qrot(yaw, pivot) - qrot(foot, pivot)
    follow = slerp(np.broadcast_to(np.array([0, 0, 0, 1.]), hips.shape), hips, c[s + 'ff'])
    ankle = ankle * (1 - w) + (P[:, 0] + qrot(hips, ankle - REST[0])) * w
    foot = qmul(follow, foot)
    # The knee points between the pelvis and the foot.
    a = sg * (c[s + 'fw'] * .6 + c[s + 'kn'])
    half = slerp(hips, foot, .3); fwd = qrot(half, np.array([0, 0, 1.])); fwd = fwd * [1, 0, 1] * (1 - w) + fwd * w
    down = unit(ankle - hip); pole = unit(fwd - down * np.sum(fwd * down, -1, keepdims=True)); side = np.cross(down, pole)
    pole = pole * np.cos(np.radians(a))[:, None] - side * np.sin(np.radians(a))[:, None]
    mid, end, hinge = two_bone(hip, ankle, np.linalg.norm(OFFSET[il]), np.linalg.norm(OFFSET[ih]), pole)
    child(S + 'UpperLeg', align(OFFSET[il], (1, 0, 0), mid - hip, hinge))
    child(S + 'LowerLeg', align(OFFSET[ih], (1, 0, 0), end - mid, hinge))
    child(S + 'Foot', foot)
    # Toes stay flat on the ground while the heel lifts, and relax in the air.
    ground = (1 - np.clip(c[s + 'fy'] / .07, 0, 1)) * (1 - c[s + 'ff'])
    child(S + 'Toes', qmul(foot, rx(-np.clip(pitch, 0, 65) * ground + np.clip(pitch, 0, 30) * .25 * (1 - ground))))

# ---------- Locomotion ----------
def hermite(u, a, b, ma, mb): return a * (2 * u**3 - 3 * u**2 + 1) + b * (3 * u**2 - 2 * u**3) + ma * (u**3 - 2 * u**2 + u) + mb * (u**3 - u**2)
def gait(cycle, speed, duty, front, lift, heel_up, strike, direction=(0, 1), track=.02, bob=.02, drop=-.03, sway=.015, twist=7, tilt=4, lean=4,
         chest=0, arms=(20, -15, 30, 20), abduct=8, toe_out=3, counter=1.5, base=None, bob_phase=0.):
    """One full stride (left contact at phase 0) of a treadmill gait: planted feet slide back at exactly `speed`.

    front = how far ahead of the hips the foot lands; lift = swing clearance; heel_up / strike = foot pitch when pushing off / landing;
    arms = (swing forward, swing back, elbow when forward, elbow when back)."""
    T = times(cycle); ph = T / cycle; tau = 2 * np.pi; ctl = {k: np.full(len(T), float(v)) for k, v in (base or neutral()).items()}
    travel = speed * cycle * duty
    for s, off, sg in (('L', 0, 1), ('R', .5, -1)):
        p = (ph - off) % 1; stance = p < duty; u = np.clip(p / duty, 0, 1); w = np.clip((p - duty) / (1 - duty), 0, 1)
        slope = -travel / duty * (1 - duty)
        z = np.where(stance, front - travel * u, hermite(w, front - travel, front, slope * .8, slope * .55))
        early = np.sin(np.pi * np.clip(w, 0, 1) ** .72); late = np.clip(w - .5, 0, .5) * 2
        y = np.where(stance, 0, lift * early ** 1.5 * (1 - .35 * late))
        # Landing foot flattens quickly; heel peels off during the last part of the stance.
        roll = np.where(stance, strike * np.clip(1 - u / .22, 0, 1) ** 2 + heel_up * .72 * np.clip((u - .55) / .45, 0, 1) ** 2,
                        np.interp(w, [0, .22, .5, .8, 1], [heel_up * .72, heel_up, heel_up * .45, strike * .8, strike]))
        ctl[s + 'fx'] = np.full(len(T), track) + z * direction[0] * sg
        ctl[s + 'fz'] = z * direction[1] - (0 if direction[1] else .0); ctl[s + 'fy'] = y; ctl[s + 'fp'] = roll; ctl[s + 'fw'] = np.full(len(T), float(toe_out))
        # Arms mirror the opposite leg with a soft delay in the forearm.
        a = .5 - .5 * np.cos(tau * (p - .04)); lagged = .5 - .5 * np.cos(tau * (p - .10))
        ctl[s + 'as'] = arms[1] + (arms[0] - arms[1]) * a; ctl[s + 'ae'] = arms[3] + (arms[2] - arms[3]) * lagged
        ctl[s + 'aa'] = np.full(len(T), float(abduct)) + 3 * (1 - a); ctl[s + 'wf'] = 8 - 12 * np.sin(tau * (p - .16)) * min(1, (arms[0] - arms[1]) / 60)
        ctl[s + 'sf'] = 6 * (a - .5) * min(1.5, (arms[0] - arms[1]) / 40)
    mid = duty / 2
    c2, c1, s1 = np.cos(2 * tau * (ph - mid - bob_phase)), np.cos(tau * (ph - mid)), np.cos(tau * (ph - .02))
    ctl['hy'] = drop + bob * c2; ctl['hx'] = sway * c1; ctl['hz'] = np.zeros(len(T))
    ctl['hyaw'] = -twist * s1 * direction[1]; ctl['hroll'] = -tilt * c1; ctl['hpitch'] = lean + 1.2 * c2
    ctl['sy'] = twist * counter * np.cos(tau * (ph - .05)) * direction[1]; ctl['sr'] = tilt * 1.15 * c1; ctl['sp'] = chest - 1.5 * np.cos(2 * tau * (ph - mid - .06))
    ctl['np'] = np.full(len(T), 1.) - 1.2 * np.cos(2 * tau * (ph - mid - .1)); ctl['ny'] = 1.5 * np.cos(tau * (ph - .1)); ctl['nr'] = -1.2 * c1
    return ctl

# ---------- Clips ----------
CLIPS = {}
def clip(name, ctl, loop=False, speed=0., duty=0., **space):
    rot, hips, _, _ = solve(ctl, **space)
    if loop: rot[-1] = rot[0] * np.where(np.sum(rot[-1] * rot[0], -1, keepdims=True) < 0, -1, 1); hips[-1] = hips[0]
    CLIPS[name] = dict(rot=rot, hips=hips, loop=loop, speed=speed, duty=duty)

def locomotion():
    def add(name, cycle, speed, duty, *a, **k): clip(name, gait(cycle, speed, duty, *a, **k), True, speed, duty)
    add('walk', 1.0, 1.45, .62, .30, .045, 55, -20)
    add('jog', .72, 3.3, .40, .32, .20, 75, -8, bob=-.03, drop=-.055, twist=8, lean=8, arms=(35, -35, 95, 75), abduct=14)
    add('run', .62, 5.2, .31, .36, .34, 95, -4, bob=-.035, drop=-.06, twist=10, lean=12, arms=(48, -52, 105, 80), abduct=16)

def standing():
    a = neutral()
    clip('idle', keyed([(0, a), (2, a)], True), True)

def main():
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0]); ap.add_argument('--source', help='KayKit Rogue.glb'); args = ap.parse_args()
    build(args.source); OUT.mkdir(parents=True, exist_ok=True); size = pack(OUT / 'clips.bin')
    print(f'{len(CLIPS)} clips, {sum(len(c["hips"]) for c in CLIPS.values()) / FPS:.1f} s, {size} bytes')
def build(source=None):
    standing(); locomotion()
def pack(path):
    """'RDA1', u32 header size, JSON header, then i16 frames: hips (1/8000 m) and 22 quaternions (1/32767)."""
    head = dict(fps=FPS, offset=OFFSET.round(5).tolist(), rest_hips=REST[0].round(5).tolist(),
                clips=[dict(name=n, frames=len(c['hips']), looped=c['loop'], speed=c['speed'], duty=c['duty']) for n, c in CLIPS.items()])
    text = json.dumps(head, separators=(',', ':')).encode(); text += b' ' * (-len(text) % 4); body = b''
    for c in CLIPS.values():
        hips = np.clip(c['hips'] * 8000, -32767, 32767).round(); rot = (c['rot'].reshape(len(hips), -1) * 32767).round()
        body += np.concatenate([hips, rot], 1).astype('<i2').tobytes()
    data = b'RDA1' + struct.pack('<I', len(text)) + text + body
    path.write_bytes(data); return len(data)

if __name__ == '__main__': main()
