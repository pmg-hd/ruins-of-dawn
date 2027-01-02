#!/usr/bin/env python3
"""Bakes every body animation into assets/anims/clips.bin (needs numpy).

  python3 tools/build_anims.py

Most clips are authored here as key poses on a small control rig: hips, spine, head, FK or IK arms and planted feet.
Controls are interpolated first and solved to bone rotations afterwards, so hands and feet travel on clean arcs and planted
feet really stay planted.
No motion-capture or third-party clips are used.
"""

import json, pathlib, struct
import numpy as np

ROOT = pathlib.Path(__file__).resolve().parent.parent
OUT = ROOT / "assets/anims"
FPS = 30
BONES = [
    "hips",
    "spine",
    "chest",
    "upperChest",
    "neck",
    "head",
    "leftShoulder",
    "leftUpperArm",
    "leftLowerArm",
    "leftHand",
    "rightShoulder",
    "rightUpperArm",
    "rightLowerArm",
    "rightHand",
    "leftUpperLeg",
    "leftLowerLeg",
    "leftFoot",
    "leftToes",
    "rightUpperLeg",
    "rightLowerLeg",
    "rightFoot",
    "rightToes",
]
B = {n: i for i, n in enumerate(BONES)}
PARENT = [-1, 0, 1, 2, 3, 4, 3, 6, 7, 8, 3, 10, 11, 12, 0, 14, 15, 16, 0, 18, 19, 20]
# Joint positions of the T-pose, left side only (the right side mirrors X). Must match assets/kaia/kaia.bin, see `check_rig`.
REST_L = {
    "hips": (0, 0.983, 0.0074),
    "spine": (0, 1.0359, 0.0172),
    "chest": (0, 1.1499, 0.0314),
    "upperChest": (0, 1.2772, 0.0174),
    "neck": (0, 1.3918, -0.016),
    "head": (0, 1.4663, -0.0066),
    "leftShoulder": (0.0224, 1.3644, -0.010),
    "leftUpperArm": (0.1087, 1.3496, -0.0047),
    "leftLowerArm": (0.3277, 1.3394, -0.0028),
    "leftHand": (0.5413, 1.3389, 0.0148),
    "leftUpperLeg": (0.0771, 0.9434, 0.0018),
    "leftLowerLeg": (0.0558, 0.5713, -0.0056),
    "leftFoot": (0.0450, 0.1410, -0.0285),
    "leftToes": (0.0464, 0.0760, 0.0820),
}
REST = np.array([REST_L[n] if n in REST_L else np.multiply(REST_L["left" + n[5:]], (-1, 1, 1)) for n in BONES], float)
OFFSET = np.array([REST[i] - (REST[p] if p >= 0 else 0) for i, p in enumerate(PARENT)])
ANKLE = REST_L["leftFoot"][1]
# The foot rolls over the heel, or over the joint of the toes, which stay flat; both relative to the ankle.
HEEL = np.array([0, -ANKLE, -0.055])
TOES = np.array(REST_L["leftToes"]) * [0, 1, 1] - np.array(REST_L["leftFoot"]) * [0, 1, 1]
FOOT_X = REST_L["leftFoot"][0]
CHEST_AT = np.array([0, 1.228, 0.017])  # chest-space hand targets are written as if the upper chest rested here


# ---------- Quaternions, arrays of (x, y, z, w) ----------
def qmul(a, b):
    ax, ay, az, aw = np.moveaxis(np.asarray(a, float), -1, 0)
    bx, by, bz, bw = np.moveaxis(np.asarray(b, float), -1, 0)
    return np.stack(
        [
            aw * bx + ax * bw + ay * bz - az * by,
            aw * by - ax * bz + ay * bw + az * bx,
            aw * bz + ax * by - ay * bx + az * bw,
            aw * bw - ax * bx - ay * by - az * bz,
        ],
        -1,
    )


def qinv(a):
    return np.asarray(a) * np.array([-1, -1, -1, 1.0])


def qnorm(q):
    return q / np.maximum(np.linalg.norm(q, axis=-1, keepdims=True), 1e-12)


def qrot(q, v):
    v = np.asarray(v, float)
    u, w = q[..., :3], q[..., 3:]
    t = 2 * np.cross(u, v)
    return v + w * t + np.cross(u, t)


def axis(k, deg):
    h = np.radians(np.asarray(deg, float)) / 2
    q = np.zeros(h.shape + (4,))
    q[..., k] = np.sin(h)
    q[..., 3] = np.cos(h)
    return q


def rx(d):
    return axis(0, d)


def ry(d):
    return axis(1, d)


def rz(d):
    return axis(2, d)


def slerp(a, b, t):
    t = np.asarray(t, float)[..., None] if np.ndim(t) else t
    d = np.sum(a * b, -1, keepdims=True)
    b = np.where(d < 0, -b, b)
    d = np.clip(np.abs(d), 0, 1)
    th = np.arccos(d)
    s = np.sin(th)
    near = s < 1e-4
    s = np.where(near, 1, s)
    return qnorm(np.where(near, a + (b - a) * t, (np.sin((1 - t) * th) * a + np.sin(t * th) * b) / s))


def unit(v):
    return v / np.maximum(np.linalg.norm(v, axis=-1, keepdims=True), 1e-9)


def basis_quat(x, y, z):
    """Quaternion whose rotated axes are the given orthonormal x, y, z."""
    m = np.stack([x, y, z], -1)
    t = m[..., 0, 0] + m[..., 1, 1] + m[..., 2, 2]
    cand = np.stack(
        [
            np.stack([m[..., 2, 1] - m[..., 1, 2], m[..., 0, 2] - m[..., 2, 0], m[..., 1, 0] - m[..., 0, 1], 1 + t], -1),
            np.stack([1 + 2 * m[..., 0, 0] - t, m[..., 0, 1] + m[..., 1, 0], m[..., 0, 2] + m[..., 2, 0], m[..., 2, 1] - m[..., 1, 2]], -1),
            np.stack([m[..., 0, 1] + m[..., 1, 0], 1 + 2 * m[..., 1, 1] - t, m[..., 1, 2] + m[..., 2, 1], m[..., 0, 2] - m[..., 2, 0]], -1),
            np.stack([m[..., 0, 2] + m[..., 2, 0], m[..., 1, 2] + m[..., 2, 1], 1 + 2 * m[..., 2, 2] - t, m[..., 1, 0] - m[..., 0, 1]], -1),
        ],
        -2,
    )
    best = np.argmax(np.linalg.norm(cand, axis=-1), -1)
    return qnorm(np.take_along_axis(cand, best[..., None, None], -2)[..., 0, :])


def frame(primary, secondary):
    """Rotation taking +X to `primary` with +Y as close as possible to `secondary`."""
    x = unit(primary)
    z = unit(np.cross(x, secondary))
    return basis_quat(x, np.cross(z, x), z)


def align(rest_dir, rest_hinge, d, hinge):
    rest = qinv(frame(np.asarray(rest_dir, float), np.asarray(rest_hinge, float)))
    return qnorm(qmul(frame(d, hinge), np.broadcast_to(rest, d.shape[:-1] + (4,))))


# ---------- Control rig ----------
TORSO = ["hx", "hy", "hz", "hyaw", "hpitch", "hroll", "hlong", "sp", "sy", "sr", "np", "ny", "nr"]
SIDE = [
    "su",
    "sf",
    "as",
    "aa",
    "at",
    "ae",
    "px",
    "py",
    "pz",
    "ex",
    "ey",
    "ez",
    "ik",
    "wf",
    "wd",
    "wt",
    "gx",
    "gy",
    "gz",
    "nx",
    "ny",
    "nz",
    "gw",
    "fx",
    "fy",
    "fz",
    "fp",
    "fw",
    "fr",
    "kn",
    "ff",
    "qf",
    "qa",
    "qt",
    "qk",
    "jp",
    "jo",
    "jr",
    "qq",
    "jj",
]
CHANNELS = TORSO + [s + c for s in "LR" for c in SIDE]
MIRROR_SIGN = {"hx", "hyaw", "hroll", "hlong", "sy", "sr", "ny", "nr"}
# Keyword of a key pose -> channels it sets, and the channels it forces.
GROUPS = {"hip": ("hx", "hy", "hz"), "hr": ("hyaw", "hpitch", "hroll"), "hl": ("hlong",), "sp": ("sp", "sy", "sr"), "hd": ("np", "ny", "nr")}
SIDE_GROUPS = {
    "s": ("su", "sf"),
    "a": ("as", "aa", "at", "ae"),
    "h": ("px", "py", "pz"),
    "e": ("ex", "ey", "ez"),
    "w": ("wf", "wd", "wt"),
    "g": ("gx", "gy", "gz", "nx", "ny", "nz"),
    "f": ("fx", "fy", "fz", "fp", "fw"),
    "k": ("kn",),
    "l": ("fr",),
    # Lying down nothing stands on a sole. q: thigh forward, out and twisted out, and the bend of the knee. j: the foot as seen from
    # the shin, which is how ankles think: toes pointed, turned out and sole tipped outwards. With j alone `f` is where the ankle is.
    "q": ("qf", "qa", "qt", "qk"),
    "j": ("jp", "jo", "jr"),
}
FORCED = {"a": {"ik": 0}, "h": {"ik": 1}, "g": {"gw": 1}, "w": {"gw": 0}, "f": {"qq": 0, "jj": 0}, "q": {"qq": 1, "jj": 1}, "j": {"jj": 1}}


def neutral():
    """Relaxed, upright stance every key pose starts from."""
    p = dict.fromkeys(CHANNELS, 0.0)
    p.update(hy=-0.012, hpitch=4, sp=-5, np=0)
    for s in "LR":
        p.update(
            {
                s + "as": 2,
                s + "aa": 11,
                s + "at": 12,
                s + "ae": 16,
                s + "wf": 6,
                s + "ex": 0.5,
                s + "ey": -0.6,
                s + "ez": -0.6,
                s + "gy": -1,
                s + "nz": 1,
                s + "fx": FOOT_X + 0.02,
                s + "fw": 6,
            }
        )
    return p


def pose(base=None, **kw):
    """Copy of `base` with some controls replaced. Prefix L, R or B (both) addresses arms and legs, e.g. Bh=(.2, 1.6, .3)."""
    p = dict(base or neutral())
    for k, v in kw.items():
        v = v if isinstance(v, (tuple, list)) else (v,)
        if k in GROUPS:
            p.update(zip(GROUPS[k], v))
            continue
        if k in p:
            p[k] = v[0]
            continue
        for s in "LR" if k[0] == "B" else k[0]:
            if k[1:] in SIDE:
                p[s + k[1:]] = v[0]
                continue
            p.update({s + c: x for c, x in zip(SIDE_GROUPS[k[1:]], v)})
            # `f` without angles moves a lying foot and leaves it lying.
            forced = {"qq": 0} if k[1:] == "f" and len(v) < 4 else FORCED.get(k[1:], {})
            p.update({s + c: x for c, x in forced.items()})
    return p


def mirrored(p):
    q = {}
    for c, v in p.items():
        if c in TORSO:
            q[c] = -v if c in MIRROR_SIGN else v
        else:
            q[("R" if c[0] == "L" else "L") + c[1:]] = v
    return q


def pchip(tk, vk, t, loop):
    """Shape-preserving cubic: extremes stay where the keys are, like clamped handles in an animation package."""
    tk, vk = np.asarray(tk, float), np.asarray(vk, float)
    if len(tk) == 1:
        return np.full(len(t), vk[0])
    if loop:
        d = tk[-1] - tk[0]
        tk = np.concatenate([tk[:-1] - d, tk, tk[1:] + d])
        vk = np.concatenate([vk[:-1], vk, vk[1:]])
    h = np.diff(tk)
    s = np.diff(vk) / h
    m = np.zeros(len(tk))
    w1, w2 = 2 * h[1:] + h[:-1], h[1:] + 2 * h[:-1]
    ok = s[1:] * s[:-1] > 0
    m[1:-1][ok] = (w1 + w2)[ok] / (w1[ok] / s[:-1][ok] + w2[ok] / s[1:][ok])
    t = np.clip(t, tk[0], tk[-1])
    i = np.clip(np.searchsorted(tk, t, "right") - 1, 0, len(h) - 1)
    u = (t - tk[i]) / h[i]
    a, b = vk[i], vk[i + 1]
    return a + (b - a) * (3 * u**2 - 2 * u**3) + h[i] * (m[i] * (u**3 - 2 * u**2 + u) + m[i + 1] * (u**3 - u**2))


def times(dur):
    return np.arange(int(round(dur * FPS)) + 1) / FPS


def keyed(keys, loop=False, lag=None, over=None, head="root", hands="chest"):
    """`keys` = [(seconds, pose)]. `lag` delays groups of channels by name prefix ('a' = whole arms) to get overlapping action.
    `over` = {channel: curve} replaces a channel; `head`/`hands` = space of the head angles and of the hand targets."""
    T = times(keys[-1][0])
    tk = np.array([k for k, _ in keys])
    end = tk[-1]
    lag = lag or {}
    at = {c: np.array([p[c] for _, p in keys], float) for c in CHANNELS}
    for c, curve in (over or {}).items():
        at[c] = np.interp(tk, T, curve)

    def shifted(d):
        return (T - d) % end if loop else np.clip(T - d, 0, end)

    _, _, P, G = solve({**at, "space": (head, hands)})
    out = {"space": (head, hands)}
    for s, S in (("L", "left"), ("R", "right")):
        join_arms(at, out, s, S, tk, shifted(lag.get("a", 0)), P, G, hands)
        join_legs(at, out, s, S, tk, T, P, G)
    for c in CHANNELS:
        if c[1:] in ("ik", "gw", "qq", "jj"):
            continue
        arm = c[0] in "LR" and c[1:] in SIDE[: SIDE.index("fx")]
        d = lag.get("a", 0) if arm else next((v for k, v in lag.items() if k != "a" and (c.startswith(k) or c[1:].startswith(k))), 0)
        out[c] = pchip(tk, at[c], shifted(d), loop)
        if loop:
            out[c][-1] = out[c][0]
    out.update(over or {})
    return out


def segment(tk, t):
    """Index of the key before each time and eased progress to the next one."""
    i = np.clip(np.searchsorted(tk, t, "right") - 1, 0, max(len(tk) - 2, 0))
    j = np.minimum(i + 1, len(tk) - 1)
    u = np.clip((t - tk[i]) / np.maximum(tk[j] - tk[i], 1e-6), 0, 1)
    return i, j, u * u * (3 - 2 * u)


def join_arms(at, out, s, S, tk, t, P, G, space):
    """Keys may mix FK and IK arms, and free and fixed hands. Interpolating the raw controls between two kinds makes no sense, so
    FK keys get the equivalent IK target, and hands turn from one key to the next in quaternion space."""
    up, low, hand = (B[S + x] for x in ("UpperArm", "LowerArm", "Hand"))
    sg = 1 if s == "L" else -1
    fk = at[s + "ik"] < 0.5
    chest, origin = G[:, B["upperChest"]], P[:, B["upperChest"]]
    local = (lambda v: qrot(qinv(chest), v)) if space == "chest" else (lambda v: v)
    wrist = local(P[:, hand] - origin) + CHEST_AT if space == "chest" else P[:, hand]
    along = unit(P[:, hand] - P[:, up])
    pole = P[:, low] - P[:, up]
    pole = local(unit(pole - along * np.sum(pole * along, -1, keepdims=True)))
    for k, (a, b) in enumerate(zip(("px", "py", "pz"), ("ex", "ey", "ez"))):
        m = sg if k == 0 else 1
        at[s + a] = np.where(fk, wrist[:, k] * m, at[s + a])
        at[s + b] = np.where(fk, pole[:, k] * m, at[s + b])
    i, j, e = segment(tk, t)
    out[s + "ik"] = np.where(fk[i] & fk[j], 0.0, 1.0)
    turn = qmul(qinv(G[:, low]), G[:, hand])
    out[s + "hq"] = slerp(turn[i], turn[j], e)
    fixed = at[s + "gw"] > 0.5
    out[s + "gw"] = np.where(fixed[i] & fixed[j], 1.0, 0.0)


def join_legs(at, out, s, S, tk, T, P, G):
    """Between a key planted in root space and one that follows the hips, blends the two tracks instead of the numbers."""
    foot = B[S + "Foot"]
    hips = G[:, 0]
    free = at[s + "ff"] > 0.5
    i, j, e = segment(tk, T)
    kind = at[s + "qq"] * 2 + at[s + "jj"]
    for c in ("qq", "jj"):
        out[s + c] = np.minimum(at[s + c][i], at[s + c][j])
    # From a leg that stands to one that lies there is nothing in common but the joints.
    out[s + "joints"] = kind[i] != kind[j], [
        slerp(q[i], q[j], e) for q in (qmul(qinv(G[:, b0]), G[:, b1]) for b0, b1 in ((0, foot - 2), (foot - 2, foot - 1), (foot - 1, foot)))
    ]
    ankle, sole = P[:, foot], G[:, foot]
    near, turned = qrot(qinv(hips), ankle - P[:, 0]), qmul(qinv(hips), sole)
    out[s + "mix"] = np.where(free[i] != free[j], 1.0, 0.0)
    w = np.where(free[j], e, 1 - e)
    out[s + "follow"] = w
    lerp = lambda v: v[i] + (v[j] - v[i]) * e[:, None]
    out[s + "tracks"] = lerp(ankle), lerp(near), slerp(turned[i], turned[j], e)  # the sole always turns with the pelvis


# ---------- Solver: controls -> normalised pose ----------
def two_bone(root, target, a, b, pole):
    """Middle joint, reached end point and flexion axis of a two-bone chain."""
    d = target - root
    L = np.linalg.norm(d, axis=-1, keepdims=True)
    n = d / np.maximum(L, 1e-6)
    L = np.clip(L, abs(a - b) + 0.02, (a + b) * 0.9985)
    p = unit(pole - n * np.sum(pole * n, -1, keepdims=True))
    c = (a * a + L * L - b * b) / (2 * a * L)
    s = np.sqrt(np.clip(1 - c * c, 0, 1))
    return root + a * (n * c + p * s), root + n * L, np.cross(p, n)


def solve(c):
    head, hands = c.get("space", ("root", "chest"))
    n = len(c["hx"])
    G = np.zeros((n, 22, 4))
    G[..., 3] = 1
    P = np.zeros((n, 22, 3))

    def child(b, q):
        i = B[b]
        p = PARENT[i]
        G[:, i] = qnorm(q)
        P[:, i] = P[:, p] + qrot(G[:, p], OFFSET[i])

    g = lambda b: G[:, B[b]]
    hips = np.stack([c["hx"], c["hy"], c["hz"]], -1)
    G[:, 0] = qmul(ry(c["hyaw"]), qmul(rx(c["hpitch"]), qmul(rz(c["hroll"]), ry(c["hlong"]))))
    P[:, 0] = REST[0] + hips
    # The bend grows upwards: the lumbar region moves least.
    for b, w in (("spine", 0.3), ("chest", 0.36), ("upperChest", 0.34)):
        child(b, qmul(G[:, PARENT[B[b]]], qmul(ry(c["sy"] * w), qmul(rx(c["sp"] * w), rz(c["sr"] * w)))))
    look = qmul(ry(c["ny"]), qmul(rx(c["np"]), rz(c["nr"])))
    if head == "chest":
        look = qmul(g("upperChest"), look)
    child("neck", slerp(g("upperChest"), look, 0.45))
    child("head", look)
    for s, S, sg in (("L", "left", 1), ("R", "right", -1)):
        arm(c, s, S, sg, child, g, G, P, hands)
        leg(c, s, S, sg, child, g, P)
    local = G.copy()
    for i in range(1, 22):
        local[:, i] = qmul(qinv(G[:, PARENT[i]]), G[:, i])
    for k in range(1, n):
        local[k] *= np.where(np.sum(local[k] * local[k - 1], -1, keepdims=True) < 0, -1, 1)
    return qnorm(local), hips, P, G


def side_vec(c, s, sg, names):
    return np.stack([c[s + names[0]] * sg, c[s + names[1]], c[s + names[2]]], -1)


def arm(c, s, S, sg, child, g, G, P, space):
    chest = g("upperChest")
    iu, il, ih = B[S + "UpperArm"], B[S + "LowerArm"], B[S + "Hand"]
    ident = np.broadcast_to(np.array([0, 0, 0, 1.0]), chest.shape)
    origin = P[:, B["upperChest"]] if space == "chest" else 0
    space_q = chest if space == "chest" else ident
    target = side_vec(c, s, sg, ("px", "py", "pz"))
    target = origin + qrot(space_q, target - CHEST_AT) if space == "chest" else target
    # Raising the arm lifts the clavicle: without it an overhead reach looks dislocated.
    sh0 = P[:, B["upperChest"]] + qrot(chest, REST[iu] - REST[B["upperChest"]])
    reach = qrot(qinv(chest), unit(target - sh0))
    lift = np.clip(np.degrees(np.arcsin(np.clip(reach[:, 1], -1, 1))) + 20, 0, 110) * 0.24 * c[s + "ik"] + np.clip(
        np.abs(c[s + "as"]) - 70, 0, 110
    ) * 0.2 * (1 - c[s + "ik"])
    child(S + "Shoulder", qmul(chest, qmul(rz(sg * (c[s + "su"] + lift)), ry(-sg * c[s + "sf"]))))
    shoulder = P[:, B[S + "Shoulder"]] + qrot(g(S + "Shoulder"), OFFSET[iu])
    ru, rl = OFFSET[il], OFFSET[ih]
    hinge0 = np.array([0, -sg, 0.0])  # elbow flexion turns the forearm towards +Z
    # FK: arm hanging, then twist, abduction and swing.
    hang = qmul(rx(-c[s + "as"]), qmul(rz(sg * c[s + "aa"]), qmul(ry(-sg * c[s + "at"]), rz(-sg * 90))))
    fk_u = qmul(chest, hang)
    fk_l = qmul(fk_u, ry(-sg * c[s + "ae"]))
    # IK
    pole = qrot(space_q, side_vec(c, s, sg, ("ex", "ey", "ez")))
    mid, end, hinge = two_bone(shoulder, target, np.linalg.norm(ru), np.linalg.norm(rl), pole)
    ik_u, ik_l = align(ru, hinge0, mid - shoulder, hinge), align(rl, hinge0, end - mid, hinge)
    up, low = slerp(fk_u, ik_u, c[s + "ik"]), slerp(fk_l, ik_l, c[s + "ik"])
    # Wrist: relative to the forearm, or fixed in space for grips. Half of the roll is taken by the forearm.
    along = np.array([sg, 0, 0.0])
    local = qmul(low, qmul(rx(c[s + "wt"]), qmul(rz(-sg * c[s + "wf"]), ry(-sg * c[s + "wd"]))))
    fingers, palm = side_vec(c, s, sg, ("gx", "gy", "gz")), side_vec(c, s, sg, ("nx", "ny", "nz"))
    fingers, palm = qrot(space_q, fingers), qrot(space_q, palm)
    fixed = align(along, (0, -1, 0), fingers, palm)
    if s + "hq" in c:
        local = qmul(low, c[s + "hq"])
    hand = slerp(local, fixed, c[s + "gw"])
    rel = qmul(qinv(low), hand)
    twist = qnorm(np.stack([rel[:, 0], 0 * rel[:, 0], 0 * rel[:, 0], rel[:, 3]], -1) + 1e-9)
    low = qmul(low, slerp(ident, twist, 0.5))
    child(S + "UpperArm", up)
    child(S + "LowerArm", low)
    child(S + "Hand", hand)


def leg(c, s, S, sg, child, g, P):
    iu, il, ih, it = (B[S + x] for x in ("UpperLeg", "LowerLeg", "Foot", "Toes"))
    hips = g("hips")
    hip = P[:, 0] + qrot(hips, OFFSET[iu])
    w = c[s + "ff"][:, None]
    yaw, pitch = ry(sg * c[s + "fw"]), c[s + "fp"]
    # `f` is where the flat sole would be; the foot then rolls over the toes (heel up) or the heel (toes up).
    pivot = np.where(pitch[:, None] >= 0, TOES, HEEL)
    foot = qmul(yaw, qmul(rx(pitch), rz(sg * c[s + "fr"])))
    base = side_vec(c, s, sg, ("fx", "fy", "fz")) + np.array([0, ANKLE, REST[ih][2]])
    ankle = base + qrot(yaw, pivot) - qrot(foot, pivot)
    ankle = ankle * (1 - w) + (P[:, 0] + qrot(hips, ankle - REST[0])) * w
    foot = np.where(w > 0.5, qmul(hips, foot), foot)
    if s + "mix" in c:
        a, near, turned = c[s + "tracks"]
        f = c[s + "follow"][:, None]
        m = c[s + "mix"][:, None] > 0.5
        ankle = np.where(m, a * (1 - f) + (P[:, 0] + qrot(hips, near)) * f, ankle)
        foot = np.where(m, qmul(hips, turned), foot)
    # The knee bends around the side axis of the pelvis, turned halfway towards the foot. The bias decides when the leg points sideways.
    a = sg * (c[s + "fw"] * 0.55 + c[s + "kn"])
    down = unit(ankle - hip)
    side = qrot(hips, qrot(ry(a), np.array([1.0, 0, 0])))
    ahead = qrot(hips, qrot(ry(a), np.array([0, 0, 1.0])))
    pole = np.cross(down, side) + (0.2 + 0.9 * np.abs(np.sum(down * side, -1, keepdims=True)) ** 2) * ahead
    lengths = np.linalg.norm(OFFSET[il]), np.linalg.norm(OFFSET[ih])
    loose = c[s + "jj"][:, None] > 0.5
    if loose.any():
        ankle = np.where(loose, side_vec(c, s, sg, ("fx", "fy", "fz")), ankle)
    mid, end, hinge = two_bone(hip, ankle, *lengths, pole)
    shin = align(OFFSET[ih], (1, 0, 0), end - mid, hinge)
    # A planted foot keeps its ball where it is, and the heel comes up before the ankle bends too far.
    for _ in range(3):
        over = np.maximum(-ankle_angles(qmul(qinv(shin), foot), sg)[0] - BENT, 0) * (ankle[:, 1] < 0.35) * (1 - w[:, 0]) * ~loose[:, 0]
        if s + "mix" in c:
            over = over * (c[s + "mix"] < 0.5)
        if not (over > 0.1).any():
            break
        up = qmul(rx(over), np.array([0, 0, 0, 1.0]))
        ball = ankle + qrot(foot, TOES)
        foot = qmul(foot, up)
        ankle = ball - qrot(foot, TOES)
        mid, end, hinge = two_bone(hip, ankle, *lengths, pole)
        shin = align(OFFSET[ih], (1, 0, 0), end - mid, hinge)
    thigh = align(OFFSET[il], (1, 0, 0), mid - hip, hinge)
    free = qmul(hips, qmul(rx(-c[s + "qf"]), qmul(rz(sg * c[s + "qa"]), ry(sg * c[s + "qt"]))))
    straight = c[s + "qq"][:, None] > 0.5
    thigh, shin = np.where(straight, free, thigh), np.where(straight, qmul(free, rx(c[s + "qk"])), shin)
    foot = np.where(loose, qmul(shin, foot_turn(c[s + "jp"], c[s + "jo"], c[s + "jr"], sg)), foot)
    if s + "joints" in c:
        which, (a, b, d) = c[s + "joints"]
        which = which[:, None]
        thigh = np.where(which, qmul(hips, a), thigh)
        shin = np.where(which, qmul(thigh, b), shin)
        foot = np.where(which, qmul(shin, d), foot)
    # Whatever the pose asks for, no ankle bends further than this.
    foot = qmul(shin, limited(qmul(qinv(shin), foot), sg))
    child(S + "UpperLeg", thigh)
    child(S + "LowerLeg", shin)
    child(S + "Foot", foot)
    # Toes stay flat on the ground while the heel lifts, and relax in the air.
    ground = (1 - np.clip(c[s + "fy"] / 0.25, 0, 1)) * (1 - c[s + "ff"])
    curl = -np.clip(pitch, 0, 65) * ground + np.clip(pitch, 0, 30) * 0.25 * (1 - ground)
    lying = np.maximum(c[s + "jj"], c[s + "joints"][0] if s + "joints" in c else 0)
    child(S + "Toes", qmul(foot, rx(np.where(lying > 0.5, np.clip(c[s + "jp"] - 24, -20, 30) * 0.4, curl))))


# What an ankle can do, in degrees: toes pointed, toes up with her weight on it, turned out or in, and the sole tipped to a side.
# `check_ankles` and the test over all clips in src/anim.rs hold every clip to it.
POINTED, BENT, TURNED, TIPPED = 50, 42, 32, 28
# Lying down nothing forces it, so there it stays well inside.
RESTING = (48, 17, 20, 18)


def foot_turn(pointed, out, tipped, sg):
    return qmul(ry(sg * np.asarray(out, float)), qmul(rx(pointed), rz(sg * np.asarray(tipped, float))))


def ankle_angles(rel, sg):
    """Of a foot as seen from its shin: how far the toes are pointed, turned out and the sole tipped outwards."""
    ahead = qrot(rel, np.array([0, 0, 1.0]))
    pointed, out = np.degrees(np.arcsin(np.clip(-ahead[..., 1], -1, 1))), np.degrees(np.arctan2(ahead[..., 0], ahead[..., 2]))
    rest = qmul(qinv(qmul(ry(out), rx(pointed))), rel)
    tipped = np.degrees(2 * np.arctan2(rest[..., 2], rest[..., 3]))
    return pointed, out * sg, ((tipped + 180) % 360 - 180) * sg


def limited(rel, sg):
    """Bends softly into the limits instead of stopping dead."""

    def most(v, low, high):
        soft = 8.0
        over, under = np.maximum(v - (high - soft), 0), np.maximum((low + soft) - v, 0)
        give = lambda x: soft * (1 - np.exp(-x / soft))
        return v - over + give(over) + under - give(under)

    pointed, out, tipped = ankle_angles(rel, sg)
    return foot_turn(most(pointed, -BENT - 4, POINTED), most(out, -TURNED, TURNED), most(tipped, -TIPPED, TIPPED), sg)


def check_ankles():
    """No clip asks more of a foot than an ankle can do, and while she lies down far less."""
    worst = []
    for name, c in CLIPS.items():
        for side, sg in ("left", 1), ("right", -1):
            lying = name in LOUNGING + RESTS
            down, up, out, tip = RESTING if lying else (POINTED, BENT + 4, TURNED, TIPPED)
            pointed, turned, tipped = ankle_angles(c["rot"][:, B[side + "Foot"]], sg)
            for what, v, low, high in ("pointed", pointed, -up, down), ("turned", turned, -out, out), ("tipped", tipped, -tip, tip):
                over = max(v.max() - high, low - v.min())
                if over > 0.5:
                    worst.append(f"{name}: {side} foot {what} by {v.min():.0f}..{v.max():.0f} degrees, {low}..{high} allowed")
    if worst:
        raise SystemExit("\n".join(worst))


# ---------- Locomotion ----------
def hermite(u, a, b, ma, mb):
    return a * (2 * u**3 - 3 * u**2 + 1) + b * (3 * u**2 - 2 * u**3) + ma * (u**3 - 2 * u**2 + u) + mb * (u**3 - u**2)


def gait(
    cycle,
    speed,
    duty,
    front,
    lift,
    heel_up,
    strike,
    direction=(0, 1),
    track=0.02,
    bob=0.02,
    drop=-0.03,
    sway=0.015,
    twist=7,
    tilt=4,
    lean=4,
    chest=0,
    arms=(20, -15, 30, 20),
    abduct=8,
    toe_out=3,
    counter=1.5,
    base=None,
    bob_phase=0.0,
):
    """One full stride (left contact at phase 0) of a treadmill gait: planted feet slide back at exactly `speed`.

    front = how far ahead of the hips the foot lands; lift = swing clearance; heel_up / strike = foot pitch when pushing off / landing;
    arms = (swing forward, swing back, elbow when forward, elbow when back)."""
    T = times(cycle)
    ph = T / cycle
    tau = 2 * np.pi
    ctl = {k: np.full(len(T), float(v)) for k, v in (base or neutral()).items()}
    ctl["space"] = ("root", "chest")
    travel = speed * cycle * duty
    for s, off, sg in (("L", 0, 1), ("R", 0.5, -1)):
        p = (ph - off) % 1
        stance = p < duty
        u = np.clip(p / duty, 0, 1)
        w = np.clip((p - duty) / (1 - duty), 0, 1)
        slope = -travel / duty * (1 - duty)
        z = np.where(stance, front - travel * u, hermite(w, front - travel, front, slope * 0.8, slope * 0.55))
        early = np.sin(np.pi * np.clip(w, 0, 1) ** 0.72)
        late = np.clip(w - 0.5, 0, 0.5) * 2
        y = np.where(stance, 0, lift * early**1.5 * (1 - 0.35 * late))
        # Landing foot flattens quickly; heel peels off during the last part of the stance.
        roll = np.where(
            stance,
            strike * np.clip(1 - u / 0.22, 0, 1) ** 2 + heel_up * 0.72 * np.clip((u - 0.4) / 0.6, 0, 1) ** 1.7,
            np.interp(w, [0, 0.22, 0.5, 0.8, 1], [heel_up * 0.72, heel_up, heel_up * 0.5, strike * 0.8 + heel_up * 0.06, strike]),
        )
        ctl[s + "fx"] = np.full(len(T), track) + z * direction[0] * sg
        ctl[s + "fz"] = z * direction[1] - (0 if direction[1] else 0.0)
        ctl[s + "fy"] = y
        ctl[s + "fp"] = roll
        ctl[s + "fw"] = np.full(len(T), float(toe_out))
        # Arms mirror the opposite leg with a soft delay in the forearm.
        a = 0.5 - 0.5 * np.cos(tau * (p - 0.04))
        lagged = 0.5 - 0.5 * np.cos(tau * (p - 0.10))
        ctl[s + "as"] = arms[1] + (arms[0] - arms[1]) * a
        ctl[s + "ae"] = arms[3] + (arms[2] - arms[3]) * lagged
        ctl[s + "aa"] = np.full(len(T), float(abduct)) + 3 * (1 - a)
        ctl[s + "wf"] = 8 - 12 * np.sin(tau * (p - 0.16)) * min(1, (arms[0] - arms[1]) / 60)
        ctl[s + "sf"] = 6 * (a - 0.5) * min(1.5, (arms[0] - arms[1]) / 40)
    mid = duty / 2
    c2, c1, s1 = np.cos(2 * tau * (ph - mid - bob_phase)), np.cos(tau * (ph - mid)), np.cos(tau * (ph - 0.02))
    ctl["hy"] = drop + bob * c2
    ctl["hx"] = sway * c1
    ctl["hz"] = np.zeros(len(T))
    ctl["hyaw"] = -twist * s1 * direction[1]
    ctl["hroll"] = -tilt * c1
    ctl["hpitch"] = lean + 1.2 * c2
    ctl["sy"] = twist * counter * np.cos(tau * (ph - 0.05)) * direction[1]
    ctl["sr"] = tilt * 1.15 * c1
    ctl["sp"] = chest - 1.5 * np.cos(2 * tau * (ph - mid - 0.06))
    ctl["np"] = np.full(len(T), 1.0) - 1.2 * np.cos(2 * tau * (ph - mid - 0.1))
    ctl["ny"] = 1.5 * np.cos(tau * (ph - 0.1))
    ctl["nr"] = -1.2 * c1
    return ctl


# ---------- Clips ----------
CLIPS = {}


def steady(rot, loop, most=0.45):
    """Spreads turns of the arms that would take more than `most` radians in one frame over the frames around them."""
    for b in (B[s + part] for s in ("left", "right") for part in ("UpperArm", "LowerArm", "Hand")):
        q = rot[:, b]
        for _ in range(200):
            q[1:] *= np.cumprod(np.where(np.sum(q[1:] * q[:-1], -1) < 0, -1, 1))[:, None]
            quick = 2 * np.arccos(np.clip(np.sum(q[1:] * q[:-1], -1), -1, 1)) > most
            if not quick.any():
                break
            near = np.convolve(quick, np.ones(4), "full")[1 : len(q) + 1] > 0
            if not loop:
                near[[0, -1]] = False
            before, after = np.roll(q, 1, 0), np.roll(q, -1, 0)
            if loop:
                before[0], after[-1] = q[-2], q[1]
            same = lambda o: o * np.where(np.sum(o * q, -1, keepdims=True) < 0, -1, 1)
            mean = same(before) + 2 * q + same(after)
            q[near] = (mean / np.linalg.norm(mean, axis=-1, keepdims=True))[near]


def clip(name, ctl, loop=False, speed=0.0, duty=0.0, quick=False):
    """`quick`: a somersault or a kick, where arms really are that fast."""
    rot, hips, _, _ = solve(ctl)
    if not quick:
        steady(rot, loop)
    if loop:
        rot[-1] = rot[0] * np.where(np.sum(rot[-1] * rot[0], -1, keepdims=True) < 0, -1, 1)
        hips[-1] = hips[0]
    CLIPS[name] = dict(rot=rot, hips=hips, loop=loop, speed=speed, duty=duty)


def flipped(name, source):
    """Mirror image of a finished clip."""
    c = CLIPS[source]
    swap = [B[n.replace("left", "#").replace("right", "left").replace("#", "right")] for n in BONES]
    CLIPS[name] = {**c, "rot": c["rot"][:, swap] * [1, -1, -1, 1], "hips": c["hips"] * [-1, 1, 1]}


# --- Standing ---
def relaxed(side=1):
    """Weight on one leg, hip out, shoulders level. side=1 loads her right leg."""
    p = pose(
        hip=(-0.045, -0.014, -0.005),
        hr=(-6, 4, -7),
        sp=(-5, 7, 9),
        hd=(0, 2, 3),
        Rf=(0.045, 0, -0.03, 0, 7),
        Lf=(0.095, 0, 0.075, 0, 17),
        Lk=8,
        La=(6, 15, 16, 24),
        # Leave clearance for the grip just above the thigh strap.
        Ra=(-5, 18, 12, 13),
        Bw=(8, 0, 14),
    )
    return p if side > 0 else mirrored(p)


def standing():
    a, b = relaxed(1), relaxed(-1)
    mid = pose(hip=(0, -0.004, 0), hr=(0, 4, 0), Lf=(0.07, 0, 0.02, 0, 10), Rf=(0.07, 0, 0.02, 0, 10))
    b2 = pose(b, La=(1, 12, 14, 16), Ra=(6, 14, 18, 24), hd=(-1, -4, -2))
    clip(
        "idle",
        keyed(
            [
                (0, a),
                (4.2, pose(a, hd=(1, 5, 2), hip=(-0.049, -0.017, -0.002))),
                (5.2, pose(mid, Lf=(0.075, 0.0, 0.03, 14, 12))),
                (6.1, b2),
                (10, pose(b2, hip=(0.049, -0.017, 0), hd=(0, 3, -1))),
                (11.1, pose(mid, Rf=(0.075, 0, 0.03, 14, 12))),
                (12, a),
            ],
            True,
            lag={"n": 0.10, "a": 0.08, "w": 0.12, "s": 0.05},
        ),
        True,
    )
    # Looks around with the whole upper body following the eyes.
    lookl = pose(a, hd=(-3, 52, 3), sp=(-6, 18, 6), hr=(0, 4, -4), La=(8, 12, 14, 22))
    lookr = pose(a, hd=(-6, -48, -3), sp=(-6, -14, 6), hr=(-7, 4, -5), Rh=(0.17, 1.00, 0.07), Re=(1, 0.1, -0.7), Rw=(35, 10, 0))
    clip(
        "idle_look",
        keyed(
            [(0, a), (0.7, lookl), (1.5, pose(lookl, hd=(-8, 58, 2))), (2.3, lookr), (3.3, pose(lookr, hd=(-2, -56, -4))), (4.2, a)],
            lag={"a": 0.08, "w": 0.12, "sp": 0.08, "sy": 0.1, "p": 0.06},
        ),
    )
    # Tucks a strand of hair behind her ear.
    brush = pose(a, hd=(4, 10, 12), sp=(-4, 8, 6), Rh=(0.150, 1.345, 0.115), Re=(0.8, -1, 0.15), Rg=(-0.45, 1, -0.25, -0.75, -0.2, -0.8))
    behind = pose(brush, hd=(2, 16, 14), sp=(-6, 10, 6), Rh=(0.165, 1.36, 0.02), Re=(1, -0.8, -0.1), Rg=(-0.25, 1, -0.35, -0.95, -0.2, 0))
    away = pose(a, hd=(0, 4, -4), sp=(-7, 3, 8), Rh=(0.27, 1.20, 0.12), Re=(0.6, -1, -0.3), Rg=(0.3, 1, 0.3, -0.8, 0.2, 0.3))
    clip(
        "idle_hair",
        keyed(
            [
                (0, a),
                (0.65, brush),
                (1.0, pose(brush, Rh=(0.155, 1.36, 0.07))),
                (1.45, behind),
                (1.85, away),
                (2.8, pose(a, Rg=(0, -1, 0.1, -1, 0, 0))),
            ],
            lag={"n": 0.06, "w": 0.08},
        ),
    )
    # Rolls the shoulders and stretches the arms overhead.
    up = pose(
        a,
        hip=(0, 0.004, 0),
        hr=(0, 0, 0),
        sp=(-14, 0, 0),
        hd=(-16, 0, 0),
        Lh=(0.045, 1.80, 0.0),
        Rh=(0.045, 1.80, 0.0),
        Be=(1, 0.2, 0.1),
        Bg=(0.1, 1, 0, -0.2, 0.1, 1),
        Lf=(0.07, 0, 0.02, 0, 9),
        Rf=(0.06, 0, -0.01, 0, 8),
    )
    front = pose(
        up, sp=(-2, 0, 0), hd=(2, 0, 0), Lh=(0.05, 1.25, 0.36), Rh=(0.05, 1.25, 0.36), Be=(1, -0.3, 0), Bg=(-0.4, 0.3, 1, 0, -0.3, 1), hr=(0, 3, 0)
    )
    clip(
        "idle_stretch",
        keyed(
            [
                (0, a),
                (0.6, front),
                (1.35, up),
                (2.0, pose(up, sp=(-15, 0, 9), hip=(-0.03, 0.0, 0))),
                (2.7, pose(up, sp=(-15, 0, -9), hip=(0.03, 0, 0))),
                (3.7, a),
            ],
            lag={"n": 0.08},
        ),
    )
    # Tugs her left glove straight, then tries the grip of the fingers.
    show = dict(Lh=(0.10, 1.10, 0.27), Le=(1, -0.6, -0.3), Lg=(-0.75, 0.55, 0.35, -0.3, -0.35, 0.9))
    tug = pose(a, hd=(24, 10, 6), sp=(0, 6, 5), **show, Rh=(0.02, 1.12, 0.30), Re=(1, -0.5, -0.2), Rg=(0.8, 0.2, 0.55, 0.1, -1, 0.2))
    pulled = pose(tug, hd=(25, 12, 8), Lh=(0.115, 1.12, 0.26), Rh=(0.055, 1.09, 0.275))
    admire = pose(a, hd=(16, 14, -6), sp=(-4, 9, 7), Lh=(0.15, 1.20, 0.30), Le=(1, -0.8, -0.2), Lg=(-0.35, 0.95, 0.2, 0.3, 0, 1))
    clip(
        "idle_glove",
        keyed(
            [
                (0, a),
                (0.6, tug),
                (0.85, pulled),
                (1.05, tug),
                (1.3, pulled),
                (1.8, admire),
                (2.5, pose(admire, hd=(14, 12, 4), Lg=(-0.35, 0.95, 0.2, -0.2, 0, -1))),
                (3.3, a),
            ],
            lag={"n": 0.05, "w": 0.06},
        ),
    )
    # Shakes the free leg out: draws a small circle with the heel and taps the toe of the boot.
    tap = pose(
        a,
        hip=(-0.055, -0.012, -0.004),
        hr=(-4, 4, -9),
        hd=(20, 14, 6),
        sp=(0, 8, 10),
        La=(-14, 26, 8, 40),
        Ra=(-10, 24, 8, 42),
        Lf=(0.10, 0.0, -0.02, 52, 14),
    )
    lift = pose(tap, Lf=(0.11, 0.05, 0.0, 44, 20))
    clip(
        "idle_boot",
        keyed(
            [
                (0, a),
                (0.45, lift),
                (0.62, tap),
                (0.90, pose(tap, Lf=(0.10, 0.0, -0.02, 50, 40))),
                (1.25, pose(tap, Lf=(0.10, 0.0, -0.02, 50, -6))),
                (1.5, lift),
                (1.64, tap),
                (1.8, lift),
                (1.94, tap),
                (2.6, a),
            ],
            lag={"n": 0.06, "a": 0.06},
        ),
    )
    # A finger at the chin, then a glance up. Keep the right hand free of
    # the grapple in both stances. Bring it forward before lifting it.
    for name, base in [("idle_think", a), ("idle_think_r", b2)]:
        lift = pose(base, Rh=(.19, 1.13, .246), Re=(.75, -1, .25), Rg=(-.48, .68, .40, -.8, -.18, -.56))
        think = pose(base, hd=(3, 0, -4), Rh=(.046, 1.293, .195), Re=(1, -1, .45), Rg=(-.35, 1, -.47, -.78, 0, -1))
        up = pose(think, hd=(-2, 7, -7), Rh=(.029, 1.304, .192))
        clip(name, keyed([(0, base), (.45, lift), (.90, think), (1.40, think), (1.9, up), (2.65, up), (3.18, lift), (3.8, base)]))
    # Brakes on the front foot when she stops running.
    brake = pose(
        a,
        hip=(0, -0.075, -0.05),
        hr=(-10, -5, 0),
        sp=(2, 14, 0),
        hd=(3, 0, 0),
        Lf=(0.07, 0, 0.20, -12, 8),
        Rf=(0.07, 0, -0.24, 28, 14),
        Las=-20,
        Laa=22,
        Lae=45,
        Ras=28,
        Raa=20,
        Rae=60,
    )
    clip(
        "stop",
        keyed(
            [
                (0, brake),
                (0.12, pose(brake, hip=(0, -0.10, -0.02), hr=(-8, 2, 0), sp=(9, 10, 0), Lf=(0.07, 0, 0.20, 0, 8))),
                (0.38, pose(a, hip=(0, -0.03, 0), Lf=(0.08, 0, 0.10, 0, 12), Rf=(0.05, 0.05, -0.10, 22, 10), sp=(-3, 6, 2))),
                (0.62, a),
            ],
            lag={"n": 0.03, "a": 0.03, "w": 0.05},
        ),
    )
    for name in ("idle_look", "idle_hair", "idle_stretch", "idle_glove", "idle_boot", "stop"):
        flipped(name + "_r", name)


# --- Walking and running ---
READY = dict(Bh=(0.085, 1.27, 0.40), Be=(0.75, -1, -0.1), Bg=(0, 0.02, 1, -1, 0, 0), sp=(1, 0, 0), hd=(0, 0, 0))


def locomotion():
    def add(name, cycle, speed, duty, *a, **k):
        clip(name, gait(cycle, speed, duty, *a, **k), True, speed, duty)

    add("walk", 0.88, 1.8, 0.60, 0.35, 0.05, 58, -20, bob=0.018, sway=0.016, tilt=5, twist=8, lean=5, arms=(26, -20, 34, 20))
    add("jog", 0.72, 3.3, 0.40, 0.32, 0.20, 75, -8, bob=-0.03, drop=-0.055, twist=8, lean=8, arms=(35, -35, 95, 75), abduct=14)
    add("run", 0.62, 5.2, 0.31, 0.36, 0.34, 84, -4, bob=-0.035, drop=-0.06, twist=10, lean=12, arms=(48, -52, 105, 80), abduct=16)
    add("sprint", 0.54, 7.2, 0.25, 0.40, 0.42, 92, -2, bob=-0.035, drop=-0.07, twist=12, lean=17, chest=3, arms=(62, -66, 100, 75), abduct=14)

    # Aiming keeps the pistols steady, so only the legs and the pelvis move.
    def aimed(name, cycle, speed, duty, front, lift, heel, strike, direction, turn=0):
        c = gait(
            cycle,
            speed,
            duty,
            front,
            lift,
            heel,
            strike,
            direction,
            track=0.06,
            bob=-0.014,
            drop=-0.065,
            sway=0.012,
            twist=5,
            tilt=2.5,
            lean=5,
            base=pose(**READY),
        )
        steady = keyed([(0, pose(**READY)), (cycle, pose(**READY))])
        for k in CHANNELS:
            if k[1:] in ("as", "aa", "ae", "wf", "sf") or k in ("np", "ny", "nr"):
                c[k] = steady[k]
        # Sideways she turns the pelvis into the run and twists the torso back towards the target.
        c["hyaw"] += turn
        c["Lfw"] += turn
        c["Rfw"] -= turn
        c["sy"] = turn * 0.1 - c["hyaw"]
        c["sr"] = -c["hroll"]
        c["sp"] = 1 - (c["hpitch"] - 5) * 0.8
        clip(name, c, True, speed, duty)

    aimed("aim_f", 0.62, 3.2, 0.42, 0.36, 0.13, 58, -8, (0, 1))
    aimed("aim_b", 0.60, 3.2, 0.44, 0.36, 0.12, 22, 25, (0, -1))
    aimed("aim_l", 0.60, 3.2, 0.42, 0.36, 0.12, 45, -6, (1, 0), 48)
    aimed("aim_r", 0.60, 3.2, 0.42, 0.36, 0.12, 45, -6, (-1, 0), -48)
    stance = pose(**READY, hip=(0, -0.06, 0), hr=(-14, 5, 0), Lf=(0.075, 0, 0.13, 0, 4), Rf=(0.075, 0, -0.13, 8, 24))
    stance.update(sy=14)
    # Crouched, hands ready near the ground.
    low = dict(La=(26, 26, 26, 62), Ra=(14, 26, 26, 70), hd=(-4, 0, 0))
    add(
        "crouch_walk",
        0.92,
        1.6,
        0.62,
        0.30,
        0.07,
        42,
        -10,
        bob=0.012,
        drop=-0.31,
        sway=0.02,
        twist=6,
        tilt=3,
        lean=30,
        chest=16,
        arms=(34, 6, 72, 55),
        abduct=24,
        track=0.05,
    )
    CLIPS["crouch_walk"]["rot"][:, B["head"]] = qmul(CLIPS["crouch_walk"]["rot"][:, B["head"]], rx(-6))
    c = pose(**low, hip=(0, -0.36, -0.04), hr=(-12, 30, 0), sp=(16, 8, 0), Lf=(0.09, 0, 0.15, 0, 10), Rf=(0.09, 0, -0.17, 36, 16), Bk=8)
    # Whoever hides keeps an eye on both sides, and stays down.
    left = pose(c, hip=(0.012, -0.37, -0.03), hd=(-6, 34, 3), sp=(15, 16, 2), Lae=70)
    right = pose(c, hip=(-0.015, -0.375, -0.04), hd=(-3, -36, -3), sp=(17, -4, -2), Rae=78)
    clip(
        "crouch",
        keyed(
            [
                (0, c),
                (1.6, pose(c, hip=(0.01, -0.37, -0.04), hd=(-4, 6, 0))),
                (2.3, left),
                (3.6, pose(left, hd=(-8, 41, 2))),
                (4.7, pose(c, hip=(0.0, -0.376, -0.04), hd=(0, 2, 0))),
                (6.6, pose(c, hd=(-3, -6, 0))),
                (7.3, right),
                (8.5, pose(right, hd=(-6, -30, -4))),
                (9.6, c),
            ],
            True,
            lag={"a": 0.1, "sy": 0.12, "n": 0.0},
        ),
        True,
    )
    clip("aim_idle", keyed([(0, stance), (1.6, pose(stance, hip=(0, -0.066, 0.004))), (3.2, stance)], True), True)


# --- Airborne, landings and dodges ---
def spin(keys, dur):
    """Samples (seconds, degrees) keys linearly smoothed: a somersault must not slow down at every key."""
    T = times(dur)
    fine = np.interp(np.linspace(0, dur, 200), *zip(*keys))
    k = np.ones(25) / 25
    return np.interp(T, np.linspace(0, dur, 200), np.convolve(np.pad(fine, 12, "edge"), k, "valid"))


ROLL_RATE = 1.3  # see `rate` in anim.rs


def airborne():
    """Both jumps are played by vertical speed: 6 m/s up at the first frame, the apex in the middle, 9.5 m/s down at the last."""
    # She is mostly seen from behind, where only the arms tell what happens: never both out at the height of the shoulders.
    # Running: the right foot pushes off and the left knee leads. `leap_r` is the mirror image. The right arm throws her up and comes
    # down past her side, and both end up where the first stride after the landing needs them.
    push = pose(
        hip=(0, 0.02, 0.03),
        hr=(-10, 4, 0),
        sp=(-9, 14, 0),
        hd=(-8, 0, 0),
        Lf=(0.06, 0.36, 0.20, 24, 4),
        Rf=(0.05, 0.02, -0.40, 64, 6),
        La=(-46, 20, 0, 50),
        Ra=(96, 14, 10, 52),
    )
    climb = pose(
        push,
        hr=(-14, 10, 6),
        sp=(-3, 22, -7),
        hd=(-6, 0, 0),
        Lf=(0.06, 0.54, 0.32, 8, 4),
        Rf=(0.06, 0.20, -0.50, 74, 6),
        La=(-40, 44, 0, 36),
        Ra=(138, 32, 0, 24),
    )
    apex = pose(
        push,
        hr=(-10, 16, 4),
        sp=(4, 15, -5),
        hd=(4, 0, 0),
        Lf=(0.07, 0.48, 0.44, -4, 4),
        Rf=(0.07, 0.36, -0.46, 76, 8),
        La=(-20, 58, 0, 50),
        Ra=(92, 52, 0, 54),
        Bw=(-6, 0, 0),
    )
    fall = pose(
        apex,
        hr=(-2, 14, -2),
        sp=(8, 0, 2),
        hd=(12, 0, 0),
        Lf=(0.07, 0.28, 0.38, -8, 4),
        Rf=(0.07, 0.30, -0.28, 60, 8),
        La=(6, 58, 0, 70),
        Ra=(30, 50, 0, 70),
        Bw=(-14, 0, 0),
    )
    contact = pose(
        fall,
        hr=(-6, 8, 0),
        sp=(10, 6, 0),
        hd=(18, 0, 0),
        Lf=(0.07, 0.05, 0.24, -8, 4),
        Rf=(0.07, 0.20, -0.22, 50, 8),
        La=(-26, 44, 0, 58),
        Ra=(40, 38, 0, 72),
    )
    lag = {"a": 0.05, "w": 0.09, "n": 0.03}
    clip("leap", keyed([(0, push), (0.22, climb), (0.5, apex), (0.76, fall), (1, contact)], lag=lag))
    flipped("leap_r", "leap")
    # From a standstill both feet push and both arms swing up. They come down close to the body with bent elbows while the knees come up,
    # and open below the shoulders for the landing.
    push = pose(
        hip=(0, 0.03, 0.01),
        hr=(0, 0, 0),
        sp=(-12, 0, 0),
        hd=(-14, 0, 0),
        Lf=(0.07, 0.01, -0.03, 60, 6),
        Rf=(0.07, 0.01, -0.07, 64, 8),
        La=(112, 16, 0, 26),
        Ra=(124, 16, 0, 20),
    )
    climb = pose(
        push,
        hr=(3, 6, 0),
        sp=(-5, 0, 0),
        hd=(-10, 0, 0),
        Lf=(0.08, 0.24, 0.10, 34, 6),
        Rf=(0.08, 0.17, -0.08, 52, 8),
        La=(138, 26, 0, 34),
        Ra=(150, 22, 0, 28),
    )
    apex = pose(
        push,
        hr=(4, 14, 0),
        sp=(8, 0, 0),
        hd=(4, 0, 0),
        Lf=(0.09, 0.40, 0.20, 14, 6),
        Rf=(0.09, 0.31, -0.01, 40, 8),
        La=(62, 50, 0, 88),
        Ra=(74, 46, 0, 80),
        Bw=(-4, 0, 0),
    )
    fall = pose(
        apex,
        hr=(2, 12, 0),
        sp=(10, 0, 0),
        hd=(14, 0, 0),
        Lf=(0.10, 0.22, 0.17, 6, 10),
        Rf=(0.10, 0.16, 0.0, 22, 12),
        La=(16, 56, 0, 66),
        Ra=(8, 58, 0, 58),
        Bw=(-14, 0, 0),
    )
    contact = pose(
        fall, hr=(0, 8, 0), hd=(20, 0, 0), Lf=(0.10, 0.04, 0.11, 4, 12), Rf=(0.10, 0.03, -0.01, 14, 14), La=(-10, 56, 0, 44), Ra=(-16, 58, 0, 40)
    )
    clip("hop", keyed([(0, push), (0.24, climb), (0.5, apex), (0.76, fall), (1, contact)], lag=lag))
    # Long drop: arms windmill, legs run in the air.
    f = pose(hip=(0, 0, 0), hr=(-4, 8, 0), sp=(6, 6, 0), hd=(14, 0, 0))
    w1 = pose(
        f,
        hr=(0, 14, 5),
        hd=(26, 0, 0),
        La=(130, 40, 0, 40),
        Ra=(-20, 75, 0, 30),
        Lf=(0.09, 0.34, 0.22, 20, 8),
        Rf=(0.09, 0.20, -0.25, 50, 10),
        Bw=(-20, 0, 0),
    )
    w2 = pose(
        f,
        hr=(0, 12, 0),
        hd=(24, 0, 0),
        La=(60, 85, 0, 30),
        Ra=(50, 85, 0, 30),
        Lf=(0.09, 0.24, 0.02, 30, 8),
        Rf=(0.09, 0.28, 0.0, 35, 10),
        Bw=(-20, 0, 0),
    )
    clip("fall_long", keyed([(0, w1), (0.2, w2), (0.4, mirrored(w1)), (0.6, mirrored(w2)), (0.8, w1)], True), True)

    # The runtime scales this one by the speed of the impact.
    a = relaxed()
    crouch = pose(
        hip=(0, -0.24, -0.05),
        hr=(-6, 26, 0),
        sp=(18, 6, 0),
        hd=(8, 0, 0),
        Lf=(0.09, 0, 0.09, 0, 10),
        Rf=(0.09, 0, -0.10, 22, 14),
        Bk=6,
        La=(-26, 34, 10, 40),
        Ra=(-10, 38, 10, 46),
    )
    clip(
        "land",
        keyed(
            [
                (0, pose(crouch, hip=(0, -0.05, 0), hr=(-4, 10, 0), sp=(6, 4, 0), La=(-10, 56, 0, 44), Ra=(-16, 58, 0, 40))),
                (0.10, crouch),
                (0.17, pose(crouch, hip=(0, -0.23, -0.04), hd=(4, 0, 0))),
                (
                    0.36,
                    pose(
                        a,
                        hip=(-0.02, -0.02, 0),
                        sp=(-8, 5, 6),
                        hd=(-3, 0, 2),
                        La=(22, 20, 12, 34),
                        Ra=(16, 18, 12, 28),
                        Lf=(0.09, 0, 0.085, 0, 14),
                        Rf=(0.07, 0, -0.06, 6, 10),
                    ),
                ),
                (0.60, a),
            ],
            lag={"n": 0.04, "a": 0.05, "w": 0.07},
        ),
    )
    # Hard landing: absorbs with one hand on the ground, holds a beat and rises.
    low = pose(
        hip=(0, -0.47, -0.06),
        hr=(-12, 42, 0),
        sp=(26, -8, 0),
        hd=(20, 0, 0),
        Lf=(0.13, 0, 0.20, 0, 16),
        Rf=(0.10, 0, -0.24, 46, 12),
        Lk=14,
        Rk=10,
        Rh=(0.16, 0.13, 0.30),
        Re=(1, 0.4, -0.4),
        Rg=(-0.25, -0.35, 1, 0, -1, -0.3),
        La=(-34, 48, 0, 42),
        Bs=(6, 0),
    )
    clip(
        "land_hard",
        keyed(
            [
                (0, pose(crouch, hip=(0, -0.12, 0))),
                (0.10, low),
                (0.18, pose(low, hip=(0, -0.50, -0.05), hd=(24, 0, 0))),
                (0.42, pose(low, hip=(0, -0.48, -0.06), hd=(-4, 6, 0))),
                (0.72, pose(crouch, hip=(-0.01, -0.20, -0.02), Rf=(0.09, 0, -0.14, 24, 12), hd=(4, 0, 0), Lf=(0.10, 0, 0.14, 0, 14))),
                (1.05, a),
            ],
            lag={"n": 0.04},
            hands="root",
        ),
    )

    # Forward roll. Written with the hands and feet where they touch the ground, like the pull-up: `travel` is the way of the root.
    # She comes up into a stride: the left foot lands under her, stays, and the right one steps ahead of it. From there she runs on, or
    # closes the left foot and stands.
    T = times(0.80)
    fine = np.linspace(0, 0.8, 401) / ROLL_RATE
    k = np.clip((fine / 0.5 - 0.25) / 0.75, 0, 1)
    v = np.where(fine < 0.5, 8.6 + (3.12 - 8.6) * k * k * (3 - 2 * k), np.maximum(3.12 - 36 * (fine - 0.5), 0))
    travel = np.interp(T / ROLL_RATE, fine, np.cumsum(v) * (fine[1] - fine[0]))
    z = lambda t: float(np.interp(t, T, travel))
    grip = dict(Be=(1, 0.3, -0.2), Bg=(-0.3, -0.25, 1, 0, -1, -0.2))
    start = pose(
        hip=(0, -0.05, 0.05), sp=(12, 0, 0), hd=(10, 0, 0), Bh=(0.20, 0.95, 0.42), **grip, Lf=(0.07, 0.10, 0.16, 20, 4), Rf=(0.07, 0, -0.16, 40, 6)
    )
    dive = pose(
        start,
        hip=(0, -0.30, z(0.08) + 0.08),
        sp=(34, 0, 0),
        hd=(62, 0, 0),
        Bh=(0.20, 0.30, z(0.08) + 0.60),
        Lf=(0.07, 0.10, z(0.08) - 0.30, 50, 4),
        Rf=(0.07, 0.0, -0.10, 72, 6),
    )
    plant = pose(dive, hip=(0, -0.26, z(0.15)), sp=(66, 0, 0), hd=(168, 0, 0), Bh=(0.21, 0.07, z(0.15) + 0.34), Bf=(0.08, 0.46, 0.02, 50, 0), Bff=1)
    tuck = pose(
        plant,
        hip=(0, -0.62, z(0.24)),
        sp=(86, 0, 0),
        hd=(306, 0, 0),
        Bf=(0.09, 0.66, 0.24, 20, 4),
        Bh=(0.26, 0.20, z(0.24)),
        Be=(1, 0.5, 0.6),
        Bw=(20, 0, 10),
    )
    back = pose(tuck, hip=(0, -0.70, z(0.32)), sp=(76, 0, 0), hd=(388, 0, 0), Bf=(0.09, 0.62, 0.27, 6, 6), Bh=(0.20, 0.50, z(0.32) + 0.26))
    left, right = z(0.40) + 0.30, z(0.60) + 0.30
    up = pose(
        hip=(0, -0.48, z(0.40) - 0.03),
        hr=(0, 0, 0),
        sp=(40, 0, 0),
        hd=(384, 0, 0),
        Lf=(0.07, 0, left, 0, 6),
        Rf=(0.08, 0.20, z(0.40) + 0.16, 14, 8),
        Bh=(0.24, 0.56, z(0.40) + 0.30),
        Be=(1, 0, -0.8),
        Bg=(0, -0.6, 1, -0.6, -1, -0.3),
    )
    over = pose(
        hip=(0, -0.25, z(0.50)),
        sp=(26, 6, 0),
        hd=(372, 0, 0),
        Lf=(0.06, 0, left, 6, 6),
        Rf=(0.07, 0.20, z(0.50) + 0.16, 18, 6),
        La=(20, 24, 0, 78),
        Ra=(10, 28, 0, 80),
    )
    step = pose(
        over,
        hip=(0, -0.15, z(0.59) + 0.02),
        sp=(14, 8, 0),
        hd=(366, 0, 0),
        Lf=(0.06, 0, left, 46, 6),
        Rf=(0.07, 0.01, right, -10, 5),
        La=(36, 18, 0, 84),
        Ra=(-36, 20, 0, 66),
    )
    ride = pose(step, hip=(0, -0.13, z(0.66)), sp=(10, 6, 0), Lf=(0.06, 0.06, left + 0.05, 62, 6), Rf=(0.07, 0, right, 0, 6), La=(26, 18, 0, 70), Ra=(-26, 20, 0, 56))
    end = relaxed(-1)
    stand = pose(end, hip=(0.03, -0.02, z(0.8)), hd=(360, -2, -3), Lf=(0.05, 0, z(0.8) - 0.03, 0, 7), Rf=(0.085, 0, right, 0, 12))
    c = keyed(
        [(0, start), (0.08, dive), (0.15, plant), (0.24, tuck), (0.32, back), (0.40, up), (0.50, over), (0.59, step), (0.66, ride), (0.80, stand)],
        over={"hpitch": spin([(0, 14), (0.08, 44), (0.15, 118), (0.24, 214), (0.32, 300), (0.41, 384), (0.50, 378), (0.80, 364)], 0.80)},
        hands="root",
    )
    for name in ("hz", "Lfz", "Rfz", "Lpz", "Rpz"):
        c[name] = c[name] - travel * (1 - c[name[0] + "ff"] if name[1:] == "fz" else 1)
    for s in "LR":
        c[s + "tracks"][0][:, 2] -= travel
    clip("roll", settle(c, 0.24, 0.36), quick=True)
    # Cartwheel to her left; mirrored for the right.
    star = pose(
        sp=(-4, 0, 0), hd=(-14, 0, 0), Bh=(0.19, 1.74, 0.03), Be=(1, 0, 0.2), Bg=(0.25, 1, 0, 0, 0, 1), Bff=1, Bf=(0.40, 0.10, 0, 40, 10), Bs=(8, 0)
    )
    reach = pose(star, hip=(0.06, -0.10, 0), Lf=(0.32, 0, 0, 0, 30), Rf=(0.14, 0.10, 0, 30, 10), Bff=0)
    c = keyed(
        [
            (0, pose(reach, hip=(0, -0.06, 0), Bh=(0.30, 1.50, 0.1), Lf=(0.10, 0, 0, 0, 10), Rf=(0.08, 0, 0, 10, 10))),
            (0.13, reach),
            (0.24, pose(star, hip=(0, -0.10, 0))),
            (0.36, pose(star, hip=(0, -0.03, 0), Bf=(0.46, 0.16, 0, 45, 10))),
            (0.48, pose(star, hip=(0, -0.12, 0))),
            (0.60, pose(hip=(0, -0.12, 0), hd=(0, 0, 0), Bh=(0.34, 1.45, 0.12), Lf=(0.10, 0, 0, 12, 12), Rf=(0.16, 0, 0, 0, 14))),
            (0.75, pose(hip=(0, -0.03, 0), Lf=(0.09, 0, 0.03, 0, 10), Rf=(0.08, 0, -0.03, 0, 10))),
        ],
        over={"hroll": spin([(0, 0), (0.08, -12), (0.58, -352), (0.75, -360)], 0.75)},
        head="chest",
    )
    clip("cartwheel_l", c, quick=True)
    flipped("cartwheel_r", "cartwheel_l")
    # Back flip in a tuck.
    load = pose(hip=(0, -0.20, -0.05), hr=(0, 14, 0), sp=(6, 0, 0), hd=(0, 0, 0), Bf=(0.07, 0, 0, 0, 6), Ba=(24, 20, 0, 30))
    leap = pose(load, hip=(0, 0.08, -0.04), sp=(-14, 0, 0), hd=(-12, 0, 0), Bf=(0.06, 0.09, 0.01, 45, 4), Ba=(122, 18, 0, 18))
    tuck = pose(leap, hip=(0, 0.28, 0), sp=(34, 0, 0), hd=(24, 0, 0), Bff=1, Bf=(0.09, 0.42, 0.28, 30, 0), Bh=(0.13, 0.86, 0.30), Be=(1, 0.1, -0.3))
    c = keyed(
        [
            (0, load),
            (0.09, pose(load, hip=(0, -0.24, -0.06), Ba=(60, 18, 0, 30))),
            (0.20, leap),
            (0.30, pose(tuck, hip=(0, 0.22, 0), Bh=(0.17, 1.22, 0.36), sp=(14, 0, 0), Bf=(0.08, 0.30, 0.20, 34, 0))),
            (0.38, tuck),
            (0.48, pose(tuck, hip=(0, 0.18, 0))),
            (0.58, pose(load, hip=(0, -0.06, -0.02), Bf=(0.08, 0.02, 0.04, 6, 8), Ba=(40, 40, 0, 40), Bff=0)),
            (0.66, pose(load, hip=(0, -0.20, -0.03), Ba=(20, 36, 0, 40))),
            (0.85, relaxed()),
        ],
        over={"hpitch": spin([(0, 14), (0.12, 0), (0.18, -20), (0.56, -345), (0.64, -346), (0.85, -356)], 0.85)},
        head="chest",
    )
    clip("backflip", c, quick=True)


def hull():
    """For every bone, the vertices of the body that stick out furthest, relative to the joint: whatever they stay clear of, she does."""
    data = (ROOT / "assets/kaia/kaia.bin").read_bytes()
    joints, verts, indices, parts = struct.unpack_from("<4I", data, 8)
    at, owner = 36, []
    for _ in range(joints):
        n = data[at]
        name, parent = data[at + 1 : at + 1 + n].decode(), struct.unpack_from("<h", data, at + 1 + n)[0]
        attached = name.endswith(("Proximal", "Intermediate", "Distal", "Bust"))
        owner.append(B[name] if name in B else owner[parent] if attached else -1)
        at += 15 + n
    row = np.dtype([("pos", "<f4", 3), ("skip", "u1", 14), ("joint", "u1", 4), ("weight", "<u2", 4), ("outline", "u1", 8)])
    v = np.frombuffer(data, row, verts, at)
    at += row.itemsize * verts
    index = np.frombuffer(data, "<u4", indices, at)
    at += 4 * indices
    solid = np.zeros(verts, bool)
    for _ in range(parts):
        n = data[at]
        name = data[at + 1 : at + 1 + n].decode()
        first, count = struct.unpack_from("<2I", data, at + 1 + n)
        at += 9 + n
        solid[index[first : first + count]] |= name in ("skin", "face", "hair", "elastic", "outfit", "gear")
    bone = np.array(owner)[v["joint"][np.arange(verts), v["weight"].argmax(1)]]
    ways = np.array([(x, y, z) for x in (-1, 0, 1) for y in (-1, 0, 1) for z in (-1, 0, 1) if x or y or z], float)
    out = []
    for b in range(22):
        p = v["pos"][solid & (bone == b)] - REST[b]
        out.append(p[np.unique((p @ unit(ways).T).argmax(0))] if len(p) else np.zeros((0, 3)))
    return out


HULL = hull()


def lowest(P, G, bones=range(22)):
    """Height of the lowest point of the body in every frame."""
    return np.min([(P[:, b, None] + qrot(G[:, b, None], HULL[b]))[..., 1].min(1) for b in bones if len(HULL[b])], 0)


def settle(ctl, t0, t1, blend=0.08):
    """Moves the hips so the lowest part of the body just touches the ground between t0 and t1."""
    T = np.arange(len(ctl["hy"])) / FPS
    w = np.clip((T - t0) / blend + 1, 0, 1) * np.clip((t1 - T) / blend + 1, 0, 1)
    for _ in range(4):
        _, _, P, G = solve(ctl)
        low = lowest(P, G)
        ctl["hy"] = ctl["hy"] - np.where(low < 0, low, low * w)
    return ctl


# --- Ledges, walls, poles and rope: hand targets are wrists in root space ---
OVER = (0, 1, 0.55, 0, -0.45, 1)  # fingers hooked over an edge
HANG = 1.95  # the root hangs this far below the edge
TAUT, EDGE = 1.868, 0.295  # wrist of a hang with nearly straight arms: grips HANG up and 0.34 ahead of the root


def hanging():
    legs = dict(Lf=(0.05, 0.075, -0.01, 34, 4), Rf=(0.045, 0.10, -0.05, 42, 6))
    h = pose(hip=(0, 0.055, 0.0), hr=(0, 3, 0), sp=(-5, 0, 0), hd=(-14, 0, 0), Bh=(0.19, TAUT, EDGE), Be=(1, -0.5, -0.35), Bg=OVER, Bs=(6, 0), **legs)
    sway = pose(h, hip=(0.012, 0.049, -0.01), hr=(4, 2, 1.5), sp=(-6, -3, -1), Lf=(0.055, 0.085, -0.035, 38, 4), Rf=(0.05, 0.09, 0.0, 36, 6))
    sway2 = pose(
        h, hip=(-0.012, 0.059, 0.005), hr=(-4, 4, -1.5), sp=(-4, 3, 1), Lf=(0.05, 0.07, 0.02, 32, 4), Rf=(0.05, 0.14, -0.10, 48, 6), hd=(-10, -6, 0)
    )
    clip("hang", keyed([(0, h), (1.1, sway), (2.4, sway2), (3.4, h)], True, lag={"f": 0.15, "k": 0.1}, hands="root"), True)

    # One cycle moves the body half a metre to her left: the leading hand reaches out, the other one closes.
    step = 0.5
    T = times(1.0)
    ph = T

    def hand(off, x0, duty=0.66):
        p = (ph - off) % 1
        w = np.clip((p - duty) / (1 - duty), 0, 1)
        e = w * w * (3 - 2 * w)
        return x0 + np.where(p < duty, step * duty / 2 - step * p, -step * duty / 2 + step * duty * e), np.where(p < duty, 0, np.sin(np.pi * w))

    c = {k: np.full(len(T), v) for k, v in h.items()}
    tau = 2 * np.pi
    lx, lift = hand(0.34, 0.20)
    rx_, rift = hand(0.0, -0.20)
    c["space"] = ("root", "root")
    c["Lpx"] = lx
    c["Rpx"] = -rx_
    c["Lpy"] = TAUT + 0.055 * lift
    c["Rpy"] = TAUT + 0.055 * rift
    c["Lpz"] = EDGE - 0.03 * lift
    c["Rpz"] = EDGE - 0.03 * rift
    c["hx"] = 0.035 * np.sin(tau * (ph - 0.1))
    c["hy"] = 0.045 + 0.02 * np.cos(2 * tau * (ph - 0.2))
    c["hroll"] = 7 * np.sin(tau * (ph - 0.30))
    c["hyaw"] = 6 + 5 * np.sin(tau * (ph - 0.1))
    c["sr"] = -5 * np.sin(tau * (ph - 0.2))
    c["ny"] = np.full(len(T), 34.0)
    c["np"] = np.full(len(T), -10.0)
    c["sy"] = np.full(len(T), 4.0)
    for s, d in (("L", 0.0), ("R", 0.12)):
        swing = np.sin(tau * (ph - 0.45 - d))
        c[s + "fx"] = c[s + "fx"] + 0.07 * swing * (1 if s == "L" else -1)
        c[s + "fy"] = 0.10 + 0.03 * swing
        c[s + "fz"] = -0.03 - 0.04 * np.cos(tau * (ph - d))
    clip("shimmy_l", c, True, step)
    flipped("shimmy_r", "shimmy_l")

    # Loses the left hand and dangles from the right one until she recovers or falls.
    drop = pose(
        h,
        hip=(-0.09, 0.03, -0.04),
        hr=(26, 4, 9),
        sp=(-4, 10, 4),
        hd=(4, 26, 8),
        La=(-12, 32, 0, 22),
        Rh=(0.155, TAUT, EDGE),
        Lf=(0.10, 0.14, 0.18, 30, 6),
        Rf=(0.03, 0.08, -0.12, 46, 6),
    )
    kick = pose(
        drop,
        hip=(-0.10, 0.015, -0.06),
        hr=(36, 0, 12),
        hd=(10, 34, 10),
        La=(-38, 48, 0, 30),
        Lf=(0.14, 0.26, -0.10, 40, 8),
        Rf=(0.05, 0.20, 0.18, 20, 6),
    )
    swipe = pose(
        drop,
        hip=(-0.07, 0.04, -0.02),
        hr=(14, 4, 5),
        La=(118, 30, 0, 40),
        hd=(-20, 18, 6),
        Lf=(0.06, 0.22, 0.14, 24, 6),
        Rf=(0.05, 0.08, -0.14, 46, 6),
    )
    clip(
        "slip",
        keyed(
            [(0, h), (0.20, drop), (0.42, kick), (0.64, swipe), (0.78, pose(kick, La=(20, 60, 0, 20))), (1.0, drop)],
            lag={"n": 0.04, "Lf": 0.05, "Rf": 0.08},
            hands="root",
        ),
    )

    # Straight up a wall: opposite hand and foot move together. One cycle climbs 0.7 m.
    rise = 0.7
    duty = 0.6

    def limb(off, top):
        p = (ph - off) % 1
        w = np.clip((p - duty) / (1 - duty), 0, 1)
        e = w * w * (3 - 2 * w)
        return top - rise * duty + np.where(p < duty, rise * (duty - p), rise * duty * e), np.where(p < duty, 0, np.sin(np.pi * w))

    c = {
        k: np.full(len(T), v)
        for k, v in pose(h, hip=(0, 0.0, 0.02), hr=(0, 6, 0), sp=(-2, 0, 0), hd=(-24, 0, 0), Bg=(0, 1, 0.35, 0, -0.3, 1), Bk=26).items()
    }
    c["space"] = ("root", "root")
    for s, off in (("L", 0), ("R", 0.5)):
        y, l = limb(off, 1.80)
        c[s + "py"] = y
        c[s + "pz"] = 0.27 - 0.06 * l
        c[s + "px"] = 0.19 + 0.03 * l
        y, l = limb((off + 0.5) % 1, 0.62)
        c[s + "fy"] = y
        c[s + "fz"] = 0.13 - 0.05 * l
        c[s + "fx"] = 0.11 + 0.03 * l
        c[s + "fp"] = np.full(len(T), -6.0) + 14 * l
        c[s + "fw"] = np.full(len(T), 26.0)
    c["hx"] = 0.035 * np.cos(tau * (ph - 0.28))
    c["hroll"] = -7 * np.cos(tau * (ph - 0.28))
    c["hyaw"] = 8 * np.cos(tau * (ph - 0.05))
    c["sr"] = 9 * np.cos(tau * (ph - 0.25))
    c["hy"] = 0.02 * np.cos(2 * tau * (ph - 0.1))
    c["ny"] = 8 * np.cos(tau * (ph - 0.85))
    clip("wall", c, True, rise)


def climb_path(p):
    """Root of the pull-up, relative to the edge: the motion the player controller applies."""
    ss = lambda x: (lambda t: t * t * (3 - 2 * t))(np.clip(x, 0, 1))
    return np.stack([0 * p, HANG * (ss(p / 0.68) - 1), -0.34 + 0.74 * ss((p - 0.42) / 0.58)], -1)


def climbing():
    """Pull-up onto a ledge, written with the edge at the origin and the stone at y < 0 < z. Everything that is still below the edge
    stays in front of it: she hoists herself onto straight arms, swings a leg out and over, and steps up from the planted foot."""
    at = lambda y, z: (0, y - REST[0][1], z)  # height of the pelvis
    hang = pose(
        hip=at(-0.912, -0.34),
        hr=(0, 3, 0),
        sp=(-5, 0, 0),
        hd=(-14, 0, 0),
        Bh=(0.19, TAUT - HANG, EDGE - 0.34),
        Be=(1, -0.5, -0.35),
        Bg=OVER,
        Lf=(0.05, -1.875, -0.35, 34, 4),
        Rf=(0.045, -1.85, -0.39, 42, 6),
    )
    pull = pose(
        hang,
        hip=at(-0.46, -0.37),
        hr=(0, 6, 0),
        sp=(4, 0, 0),
        hd=(-22, 0, 0),
        Lf=(0.07, -1.28, -0.56, 50, 6),
        Rf=(0.07, -1.36, -0.46, 44, 6),
        Be=(1, -0.9, -0.7),
    )
    over = pose(
        hang,
        hip=at(-0.04, -0.33),
        hr=(0, 20, 0),
        sp=(18, 0, 0),
        hd=(4, 0, 0),
        Bh=(0.21, 0.02, -0.02),
        Bg=(0, 0, 1, 0, -1, 0),
        Be=(1, 0.7, -1),
        Lf=(0.07, -0.86, -0.50, 56, 6),
        Rf=(0.08, -0.80, -0.44, 50, 8),
    )
    press = pose(
        over,
        hip=at(0.23, -0.27),
        hr=(-10, 50, 6),
        sp=(22, 4, -4),
        hd=(4, 0, 0),
        Be=(1, 0.2, -0.6),
        Lf=(0.07, -0.42, -0.66, 66, 6),
        Rf=(0.24, -0.16, -0.34, 40, 30),
        Rk=40,
    )
    swing = pose(press, hip=at(0.29, -0.18), hr=(-14, 58, 8), Lf=(0.07, -0.30, -0.68, 70, 6), Rf=(0.22, 0.10, -0.06, 12, 24), Rk=30)
    plant = pose(swing, hip=at(0.38, 0.0), hr=(-8, 52, 2), hd=(0, 0, 0), Lf=(0.07, -0.05, -0.60, 72, 6), Rf=(0.10, 0, 0.34, 0, 12), Rk=14)
    follow = pose(plant, hip=at(0.55, 0.15), hr=(-4, 40, 0), sp=(16, 0, 0), Lf=(0.08, 0.13, -0.26, 66, 6), Ba=(-14, 26, 10, 40), Bw=(6, 0, 14))
    rise = pose(
        follow,
        hip=at(0.78, 0.29),
        hr=(-4, 24, 0),
        sp=(8, 0, 0),
        hd=(-6, 0, 0),
        Rf=(0.09, 0, 0.35, 0, 10),
        Lf=(0.08, 0.09, 0.24, 24, 10),
        Ba=(12, 20, 10, 40),
    )
    stand = pose(relaxed(), hip=(-0.02, -0.02, 0.40), Rf=(0.08, 0, 0.36, 0, 9), Lf=(0.095, 0, 0.475, 0, 17))
    c = keyed(
        [(0, hang), (0.22, pull), (0.38, over), (0.52, press), (0.62, swing), (0.71, plant), (0.80, follow), (0.89, rise), (1.0, stand)],
        lag={"n": 0.03},
        hands="root",
    )
    away = climb_path(times(1.0))
    for i, ax in ((1, "y"), (2, "z")):
        for name in ("h", "Lp", "Rp", "Lf", "Rf"):
            c[name + ax] = c[name + ax] - away[:, i]
    clip("climb", c)


def swinging():
    """Not played in time: the runtime picks a frame from the swing, legs behind (first) to legs ahead (last)."""
    bar = dict(Bh=(0.16, TAUT, -0.03), Be=(1, -0.2, -0.6), Bg=(0, 1, 0.5, 0, -0.5, 1), Bs=(8, 0))  # the root sits a little low, so the hips ride up
    back = pose(**bar, hip=(0, 0.06, -0.06), hr=(0, 20, 0), sp=(-20, 0, 0), hd=(-2, 0, 0), Bf=(0.045, 0.10, -0.44, 62, 2))
    down = pose(**bar, hip=(0, 0.05, 0), hr=(0, 0, 0), sp=(-4, 0, 0), hd=(0, 0, 0), Bf=(0.045, 0.04, -0.04, 40, 2))
    fore = pose(**bar, hip=(0, 0.09, 0.10), hr=(0, -26, 0), sp=(16, 0, 0), hd=(14, 0, 0), Bf=(0.045, 0.34, 0.60, 26, 2))
    clip("pole", keyed([(0, back), (0.5, down), (1, fore)], hands="root"))
    rope = dict(
        Rh=(0.035, TAUT + 0.06, -0.02),
        Lh=(0.02, TAUT - 0.12, 0.0),
        Re=(1, -0.3, -0.4),
        Le=(1, -0.8, -0.2),
        Bg=(-0.15, 1, 0.55, -1, 0, -0.1),
        Bs=(6, 0),
    )
    back = pose(
        **rope, hip=(0, 0.11, -0.10), hr=(8, 14, 0), sp=(-14, 0, 0), hd=(-4, 0, 0), Lf=(0.05, 0.30, -0.36, 58, 4), Rf=(0.04, 0.10, -0.42, 64, 4)
    )
    down = pose(**rope, hip=(0, 0.10, -0.05), hr=(6, 2, 0), sp=(-4, 0, 0), hd=(0, 0, 0), Lf=(0.06, 0.34, 0.06, 40, 6), Rf=(0.045, 0.06, -0.14, 48, 4))
    fore = pose(**rope, hip=(0, 0.13, 0.03), hr=(0, -22, 0), sp=(12, 0, 0), hd=(12, 0, 0), Lf=(0.06, 0.46, 0.50, 20, 4), Rf=(0.05, 0.30, 0.46, 30, 4))
    clip("rope", keyed([(0, back), (0.5, down), (1, fore)], hands="root"))


# --- Interaction and combat ---
def working():
    # The hands lie flat on the block, half a metre ahead.
    at = dict(Bh=(0.23, 0.98, 0.47), Be=(1, -0.7, -0.3), Bg=(-0.1, 1, 0.15, 0, -0.1, 1))
    c = gait(1.0, 1.3, 0.64, 0.14, 0.06, 58, -8, bob=0.008, drop=-0.19, sway=0.02, twist=5, tilt=3, lean=27, base=pose(**at, sp=(8, 0, 0)))
    c["sp"] += 12
    c["np"] += 4
    c["hz"] -= 0.10
    for s in "LR":
        c[s + "fz"] = c[s + "fz"] - 0.24
    c["space"] = ("root", "root")
    clip("push", c, True, 1.3, 0.64)
    # Sits back against the weight with stretched arms; short steps keep the feet clear of the block.
    c = gait(
        0.8,
        1.1,
        0.64,
        0.38,
        0.05,
        20,
        22,
        (0, -1),
        bob=0.008,
        drop=-0.22,
        sway=0.02,
        twist=4,
        tilt=3,
        lean=24,
        base=pose(**{**at, "Bh": (0.23, 0.83, 0.47)}),
    )
    c["sp"] += 10
    c["np"] += 4
    c["hz"] -= 0.18
    c["space"] = ("root", "root")
    clip("pull", c, True, 1.1, 0.64)
    lever()


LEVER_AT, LEVER_AWAY, LEVER_RATE = 0.92, 0.75, 1.3  # pivot height, distance to it, playback rate (see `rate` in anim.rs)


def lever():
    """Leans over to the handle, throws her weight back and rides it down. The hands follow the arc of the prop."""
    dur, hold, leave = 1.45, 0.40, 1.08
    T = times(dur)
    grip = dict(Be=(1, -0.7, -0.3), Bg=(-0.75, 0.1, 0.7, -0.6, 0, -0.75))
    ready = pose(relaxed(), hr=(-4, 6, -2), Lf=(0.08, 0, 0.10, 0, 8), Rf=(0.08, 0, -0.12, 6, 14))
    grab = pose(
        ready,
        hip=(0, -0.09, 0.22),
        hr=(-4, 26, 0),
        sp=(18, 0, 0),
        hd=(4, 0, 0),
        Lf=(0.08, 0, 0.10, 8, 8),
        Rf=(0.08, 0, -0.12, 30, 14),
        Bh=(0.07, 1.16, 0.86),
        **grip,
    )
    pull = pose(
        grab,
        hip=(0, -0.15, -0.10),
        hr=(-6, 6, 0),
        sp=(8, 0, 0),
        hd=(8, 0, 0),
        Lf=(0.08, 0, 0.10, 0, 8),
        Rf=(0.08, 0, -0.12, 0, 14),
        Bh=(0.07, 1.16, 0.46),
    )
    c = keyed(
        [(0, ready), (hold, grab), (0.58, pose(grab, hip=(0, -0.10, 0.23))), (0.80, pull), (leave, pose(pull, hip=(0, -0.17, -0.12))), (dur, ready)],
        lag={"n": 0.05},
        hands="root",
    )
    # The world starts to turn the handle 0.45 s after the button and eases it over.
    angle = -0.6 + 1.2 * (1 - np.exp(-np.clip(T / LEVER_RATE - 0.47, 0, None) / 0.13))
    on = np.interp(T, [hold - 0.12, hold, leave, leave + 0.12], [0, 1, 1, 0])
    on = on * on * (3 - 2 * on)
    fingers, palm = unit(np.array(grip["Bg"][:3])), unit(np.array(grip["Bg"][3:]))
    for s, along in (("L", 0.27), ("R", 0.40)):
        at = np.stack([0 * T, LEVER_AT + along * np.cos(angle), LEVER_AWAY - along * np.sin(angle)], -1) - 0.078 * fingers - 0.02 * palm
        for k, name in enumerate(("px", "py", "pz")):
            c[s + name] += (at[:, k] - c[s + name]) * on
    clip("lever", c)


GUARD = dict(La=(32, 24, 22, 98), Ra=(18, 26, 22, 108), Bw=(4, 0, 0))


LUNGE = 0.35  # every kick starts with a step this long: see `start_kick` in combat.rs


def lunge(t):
    """Way of the root since the kick began: it brakes at 14 m/s2."""
    return LUNGE - 7 * np.clip((LUNGE / 7) ** 0.5 - t, 0, None) ** 2


def stepping(T, start, land, final):
    """Track of a foot that steps ahead of the lunge, lands at `land` seconds and stays there: `final` metres before the root in the end."""
    e = np.clip(T / land, 0, 1)
    there = lambda t: final + LUNGE - lunge(t)
    return np.where(T < land, start + (there(land) - start) * e * e * (3 - 2 * e), there(T))


def on_ball(ctl, s, x, z):
    """Keeps the ball of a flat foot at a place while the heel swings around it. `z` = track of the foot when it points ahead."""
    a = np.radians(ctl[s + "fw"])
    ctl[s + "fx"], ctl[s + "fz"] = x - TOES[2] * np.sin(a), z + TOES[2] * (1 - np.cos(a))
    return ctl


def pivot(ctl, S, at, t0, t1, blend):
    """Moves the body so that she turns around the ball of one foot, and not around her hips. `at` = track of that foot."""
    T = np.arange(len(ctl["hx"])) / FPS
    w = np.clip((T - t0) / blend + 1, 0, 1) * np.clip((t1 - T) / blend + 1, 0, 1)
    ball = B[S + "Toes"]
    for _ in range(3):
        _, _, P, G = solve(ctl)
        # When she rolls onto the tip, rotating around the toe *joint*
        # drags the boot sideways. Anchor the contact patch of the curved
        # tread. Blend the nearest points as the load shifts to the edge.
        tread = P[:, ball, None] + qrot(G[:, ball, None], HULL[ball])
        height = tread[:, :, 1]
        low = height.min(axis=1)
        weights = np.exp((low[:, None] - height) / 0.005)
        patch = np.einsum("ni,nij->nj", weights, tread) / weights.sum(1, keepdims=True)
        ctl["hx"] = ctl["hx"] + (at[0] - patch[:, 0]) * w
        ctl["hz"] = ctl["hz"] + (at[1] - patch[:, 2]) * w
        ctl["hy"] = ctl["hy"] - low * w
    return ctl


def agility():
    # Absorb a strike on the left bracer. The right fist waits by the cheek.
    guard = pose(
        hip=(0.0, -0.095, -0.04), hr=(-27, 8, 1), sp=(5, 9, -3), hd=(6, -2, 2),
        Lf=(0.115, 0, 0.22, 0, 1), Rf=(0.16, 0, -0.255, 6, 35), Lk=12, Rk=4,
        Lh=(0.075, 1.405, 0.307), Le=(0.4, -1, 0.24), Ls=(1, 10),
        Rh=(0.166, 1.345, 0.175), Re=(0.6, -1, 0.12), Bw=(2, 0, 0),
    )
    catch = pose(guard, hip=(0.025, -0.12, -0.005), hr=(-32, 5, 0), sp=(4, 7, 5),
                 Lh=(-0.045, 1.37, 0.385), Le=(1.2, -1, 0.65), Rh=(0.145, 1.30, 0.23), hd=(9, 0, -3))
    clear = pose(guard, Lh=(0.30, 1.405, 0.34), Le=(0.7, -1, 0.45), hd=(5, 6, 1), sp=(1, 20, -4))
    clip("guard", keyed([(0, guard), (0.083, catch), (0.16, catch), (0.255, clear), (0.44, guard)], hands="root"))

    # Riposte, rotating through the rear foot into a right cross, then recoil.
    coil = pose(clear, hip=(-0.04, -0.133, -0.05), hr=(-35, 10, -3), sp=(1, -5, -2),
                Rh=(0.26, 1.19, 0.09), Lh=(0.14, 1.39, 0.315))
    cross = pose(guard, hip=(0.03, -0.061, 0.08), hr=(19, 10, 1), sp=(11, 30, 5), hd=(3, 0, 0),
                 Rs=(2, 21), Rh=(0.02, 1.27, 0.79), Re=(0.6, -1, -0.2),
                 Lh=(0.21, 1.36, 0.25), Ls=(0, -12), Rf=(0.115, 0, -0.24, 49, 1))
    back = pose(guard, hr=(4, 11, 0), Rh=(0.12, 1.28, 0.365), hip=(0.025, -0.08, 0.04))
    clip("counter", keyed([(0, clear), (0.055, coil), (0.155, cross), (0.20, cross),
                           (0.31, back), (0.495, guard)], hands="root"))

    # The airborne leg extends heel first. The other folds away from the hip.
    tuck = pose(hip=(0, 0, 0), hr=(9, -17, 1), sp=(8, -15, 0), hd=(9, 0, 1),
                Rf=(0.155, 0.48, 0.22, 3, 8), Rk=15, Lf=(0.14, 0.27, -0.31, 36, 3),
                La=(38, 34, 12, 98), Ra=(-18, 29, -8, 61))
    flying = pose(tuck, hip=(0.0, -0.065, 0.04), hr=(28, -41, 8), sp=(14, -12, -11), hd=(0, 2, -5),
                  Rf=(0.055, 0.66, 1.065, -63, 7), Rk=20, Lf=(0.195, 0.37, -0.37, 40, 16), Lk=12,
                  La=(32, 30, 22, 95), Ra=(-58, 47, -14, 34))
    land = pose(tuck, hr=(-4, 2, 0), sp=(7, 0, 2), Rf=(0.1, 0.16, 0.21, -4, 4),
                Lf=(0.11, 0.06, -0.23, 24, 2), La=(13, 48, 0, 50), Ra=(-8, 41, 0, 26))
    clip("air_kick", keyed([(0, tuck), (0.065, tuck), (0.145, flying), (0.258, flying),
                            (0.35, tuck), (0.445, land)], lag={"a": 0.018}), quick=True)

    # Drop onto the left palm and outside hip. Keep the right heel skimming
    # the ground, fold the left leg outwards, then drive up from that foot.
    dip = pose(hip=(0, -0.27, -0.01), hr=(9, -9, 0), sp=(7, -12, 1), hd=(3, 0, 0),
               Rf=(0.105, 0.08, 0.42, -22, 1), Lf=(0.19, 0, -0.12, 14, 25), Lk=12,
               La=(-34, 30, 4, 25), Ra=(36, 27, 17, 61))
    low = pose(dip, hip=(0.015, -0.821, 0.0), hr=(8, -60, -8), sp=(17, -21, 3), hd=(-7, -3, 0),
               Rf=(0.06, 0.0, 1.032, -76, 10), Rk=8, Lf=(0.27, 0.0, 0.34, 0, 36), Lk=7,
               Lh=(0.29, 0.032, -0.402), Le=(1, 0, -1), Lg=(0.28, -0.1, -1, 0, -1, 0),
               Ra=(57, 16, 0, 60))
    glide = pose(low, hip=(0.023, -0.828, 0.022), hr=(12, -65, -9), sp=(18, -16, 7),
                 Rf=(0.115, 0.0, 1.058, -72, 8), hd=(-9, 2, 2), Ra=(50, 23, 6, 53))
    fold = pose(dip, hip=(0.054, -0.56, 0.025), hr=(8, -10, -3), sp=(19, 9, 4),
                Rf=(0.13, 0, 0.57, -32, 5), Lf=(0.21, 0, 0.16, 1, 39), Lk=25,
                La=(-25, 36, 1, 26), Ra=(57, 13, 22, 52))
    up = pose(dip, hip=(0.03, -0.075, 0.012), hr=(-7, 15, 0), sp=(5, 11, 0),
              Rf=(0.125, 0.08, -0.16, 35, 2), Lf=(0.11, 0.0, 0.115, 0, 6),
              La=(-26, 16, 3, 55), Ra=(21, 18, 16, 75))
    clip("slide", keyed([(0, dip), (0.137, low), (0.30, glide), (0.415, fold), (0.535, up)], hands="root"), quick=True)


# --- Fists and feet, see src/combat/moves.rs ---
def track(T, start, lift, land, final, high=0.05):
    """Way and height of one foot in a strike that carries the root ahead by `lunge`: it stays where it is, steps between `lift` and
    `land`, and stays there. `start` and `final` are metres before the root."""
    e = np.clip((T - lift) / (land - lift), 0, 1)
    z = start + (final + LUNGE - start) * e * e * (3 - 2 * e)
    return z - lunge(T), high * np.sin(np.pi * e)


def strides(dur, L=None, R=None):
    """Curves for `keyed` that plant both feet, each given as the arguments of `track`."""
    T, out = times(dur), {}
    for s, a in (("L", L), ("R", R)):
        if a:
            out[s + "fz"], out[s + "fy"] = track(T, *a)
    return out


# Up on the balls of her feet, fists before the face, left side ahead.
FISTS = dict(Lh=(0.085, 1.365, 0.315), Le=(0.75, -1, 0.05), Rh=(0.10, 1.335, 0.205), Re=(0.75, -1, -0.15), Ls=(2, 8), Rs=(2, 2))


def brawl():
    f = pose(**FISTS, hip=(0, -0.075, 0), hr=(-24, 7, 0), sp=(4, 9, -1), hd=(4, 0, 0), Lf=(0.085, 0, 0.17, 4, 4), Rf=(0.105, 0, -0.19, 24, 24), Lk=5, Bw=(4, 0, 0))
    # The same with the right side ahead, where a cross or a right kick leaves her.
    o = pose(f, hip=(0.01, -0.08, 0.02), hr=(16, 7, 0), sp=(4, -4, 1), Lf=(0.105, 0, -0.17, 24, 24), Rf=(0.085, 0, 0.17, 4, 4),
             Lh=(0.10, 1.335, 0.205), Rh=(0.085, 1.365, 0.315))

    # Jab: off the rear foot, the left shoulder comes up to the chin and the right fist stays at the cheek.
    jab = pose(f, hip=(0.015, -0.085, 0.07), hr=(-34, 8, 0), sp=(6, -17, 3), hd=(5, 0, -3), Ls=(8, 22), Lh=(-0.015, 1.405, 0.735), Le=(0.9, -1, 0),
               Rh=(0.085, 1.385, 0.155), Rf=(0.105, 0, -0.19, 40, 24))
    clip("jab", keyed([(0, f), (0.035, pose(f, hip=(-0.01, -0.10, -0.01), hr=(-19, 7, 0), sp=(5, 12, 0), Lh=(0.12, 1.33, 0.25))),
                       (0.10, jab), (0.135, jab), (0.24, pose(f, hip=(0.01, -0.08, 0.03), hr=(-28, 7, 0), Lh=(0.07, 1.35, 0.40))), (0.40, f)],
                      hands="root", over=strides(0.40, (0.17, 0.0, 0.09, 0.19, 0.03), (-0.19, 0.10, 0.22, -0.19, 0.03))), quick=True)

    # Cross: the rear heel turns out and drives the hip, the shoulder and the right fist through the same line.
    load = pose(f, hip=(-0.02, -0.11, -0.01), hr=(-33, 9, 0), sp=(5, -10, -2), Rh=(0.15, 1.30, 0.13), Lh=(0.06, 1.38, 0.34))
    cross = pose(f, hip=(0.03, -0.075, 0.09), hr=(24, 11, 1), sp=(9, 31, 4), hd=(5, 0, 4), Rs=(5, 23), Rh=(-0.01, 1.375, 0.78), Re=(0.85, -1, 0),
                 Lh=(0.115, 1.36, 0.16), Ls=(3, -8), Rf=(0.105, 0, -0.17, 50, -2))
    clip("cross", keyed([(0, f), (0.055, load), (0.133, cross), (0.175, cross), (0.29, pose(f, hip=(0.015, -0.085, 0.05), hr=(-4, 8, 0), sp=(6, 14, 1), Rh=(0.08, 1.34, 0.40))),
                         (0.46, f)], hands="root", over=strides(0.46, (0.17, 0.0, 0.12, 0.20, 0.03), (-0.19, 0.16, 0.28, -0.19, 0.04))), quick=True)

    # Left hook: wound up to the left, then the whole frame turns as one, the elbow as high as the fist.
    wind = pose(f, hip=(0.03, -0.13, 0.0), hr=(2, 9, -4), sp=(6, 26, -5), hd=(4, 0, 0), Lh=(0.34, 1.25, 0.14), Le=(1, -0.5, -0.5), Rh=(0.07, 1.37, 0.20))
    hook = pose(f, hip=(-0.03, -0.075, 0.07), hr=(-50, 7, 4), sp=(5, -30, 5), hd=(4, 0, -4), Ls=(10, 20), Lh=(-0.03, 1.44, 0.53), Le=(1, 0.05, 0.1),
                Lg=(-1, 0.05, 0.25, 0.1, -1, 0.1), Rh=(0.10, 1.38, 0.12), Lf=(0.085, 0, 0.17, 30, -34), Rf=(0.105, 0, -0.19, 8, 24))
    past = pose(hook, hr=(-60, 7, 4), sp=(6, -38, 4), Lh=(-0.19, 1.42, 0.42), hip=(-0.04, -0.08, 0.06))
    clip("hook", keyed([(0, pose(f, sp=(5, 16, 0))), (0.085, wind), (0.167, hook), (0.21, past), (0.35, pose(f, hr=(-36, 7, 0), sp=(5, -6, 0), Lh=(0.10, 1.33, 0.34))), (0.52, f)],
                       hands="root", over=strides(0.52, (0.17, 0.0, 0.13, 0.19, 0.03), (-0.19, 0.03, 0.15, -0.19, 0.03))), quick=True)

    # Rising uppercut: sinks over the right leg, unwinds from the floor and leaves it with the fist above her head.
    sink = pose(f, hip=(-0.05, -0.27, -0.01), hr=(-44, 16, 3), sp=(17, -20, -8), hd=(-6, 0, 0), Rh=(0.24, 0.80, 0.02), Re=(0.5, -0.5, -1), Lh=(0.05, 1.20, 0.33),
                Lf=(0.095, 0, 0.17, 0, 4), Rf=(0.115, 0, -0.18, 30, 24))
    rise = pose(f, hip=(0.03, 0.03, 0.09), hr=(22, -3, -2), sp=(-6, 27, 7), hd=(-10, 0, 0), Rs=(14, 14), Rh=(0.03, 1.665, 0.40), Re=(0.6, -1, 0.2), Rg=(0.05, 1, 0.12, 0, 0.1, -1),
                Lh=(0.19, 1.13, 0.17), Lf=(0.09, 0, 0.16, 26, 2), Rf=(0.10, 0.03, -0.20, 62, 6))
    peak = pose(rise, hip=(0.03, 0.17, 0.07), hr=(32, -9, -2), sp=(-10, 32, 9), hd=(-16, 0, 0), Rh=(0.055, 1.985, 0.16), Lh=(0.24, 1.10, 0.05),
                Lf=(0.10, 0.20, 0.24, 36, 2), Rf=(0.10, 0.07, -0.16, 66, 6))
    drop = pose(f, hip=(0, -0.17, 0.0), hr=(0, 12, 0), sp=(12, 6, 0), Rh=(0.16, 1.28, 0.30), Lh=(0.17, 1.16, 0.28), hd=(6, 0, 0), Lf=(0.10, 0, 0.16, 6, 6), Rf=(0.11, 0, -0.17, 22, 20))
    clip("uppercut", keyed([(0, f), (0.10, sink), (0.145, pose(sink, hip=(-0.01, -0.19, 0.03), hr=(-14, 9, 0), sp=(8, 2, 0), Rh=(0.17, 0.98, 0.30), Re=(0.5, -1, -0.5))),
                            (0.233, rise), (0.34, peak), (0.43, pose(peak, hip=(0.02, 0.09, 0.03), hr=(22, -4, 0), sp=(-2, 20, 4), Rh=(0.11, 1.72, 0.27), Rg=(0.05, 1, 0.3, 0, 0.3, -1))),
                            (0.56, drop), (0.80, f)], hands="root"), quick=True)

    # Side kick: knee to the chest with her side turned to the target, then the whole leg locks out behind the heel.
    step = pose(f, hip=(0.02, -0.10, 0.03), hr=(20, 6, 0), sp=(6, 4, 0), Lf=(0.03, 0, 0.13, 0, 40), Rf=(0.08, 0.05, -0.14, 46, 6))
    tuck = pose(f, hip=(0.05, -0.05, 0.02), hr=(66, 2, -14), sp=(12, -20, 4), hd=(4, 4, 0), Lf=(0.02, 0, 0.06, 4, 92), Lk=-10, Rf=(-0.02, 0.66, 0.30, 0, -62), Rl=44, Rk=-20,
                Lh=(0.02, 1.37, 0.22), Rh=(0.15, 1.16, 0.25))
    thrust = pose(tuck, hip=(0.06, -0.015, 0.12), hr=(92, 0, -52), sp=(4, -26, -14), hd=(6, 6, -10), Lf=(0.02, 0, 0.06, 8, 118), Rf=(0.0, 1.06, 1.0, 0, -88), Rl=82, Rk=-20,
                  Lh=(0.10, 1.32, -0.20), Le=(0.4, -1, -0.5), Rh=(0.24, 1.02, 0.20), Re=(0.4, -1, -0.4))
    c = keyed([(0, f), (0.07, step), (0.16, tuck), (0.267, thrust), (0.34, pose(thrust, hip=(0.06, -0.02, 0.11))), (0.46, pose(tuck, hr=(58, 4, -10), Rf=(0.02, 0.50, 0.26, 10, -50))),
               (0.60, pose(o, hip=(0.01, -0.12, 0.02), hr=(26, 8, 0), Rf=(0.085, 0.0, 0.19, 0, 2), Lf=(0.09, 0, -0.14, 16, 34))), (0.80, o)], hands="root")
    T = times(0.80)
    clip("side_kick", on_ball_until(c, "L", 0.03, track(T, 0.10, 0.0, 0.10, 0.10, 0.04)[0], 0.48), quick=True)

    # Low sweep: down on the left foot and both hands by the floor, the right leg draws a full circle just above it.
    dur = 0.84
    low = pose(f, hip=(0.0, -0.56, -0.02), sp=(26, 0, 0), hd=(6, 0, 0), Bff=1, Lf=(0.05, 0.56, 0.10, 16, 0), Lk=12, Rf=(0.64, 0.60, 0.56, -18, 20), Rl=-20, Rk=0,
               La=(48, 40, 10, 40), Ra=(-34, 60, 0, 30))
    c = keyed([(0, f), (0.12, pose(low, hip=(0, -0.44, 0), sp=(24, -24, 0), Bff=0, Lf=(0.04, 0, 0.12, 0, 0), Rf=(0.30, 0.03, -0.14, 20, 20), Ra=(-30, 40, 0, 40))),
               (0.24, pose(low, Rf=(0.74, 0.60, 0.34, -14, 30), sp=(28, -16, 0))), (0.36, low), (0.50, pose(low, Rf=(0.60, 0.60, 0.48, -10, 20), sp=(24, 10, 0))),
               (0.62, pose(f, hip=(0, -0.30, 0), hr=(0, 12, 0), sp=(18, 12, 0), Lf=(0.09, 0, 0.14, 0, 6), Rf=(0.14, 0, -0.12, 18, 20))), (dur, f)], head="chest",
              over={"hyaw": spin([(0, -24), (0.10, -70), (0.16, -60), (0.50, 300), (0.60, 336), (dur, 336)], dur)})
    clip("sweep", settle(pivot(c, "left", (0.05, 0.12 + TOES[2]), 0.18, 0.56, 0.08), 0.14, 0.6), quick=True)

    # Both palms from the hip: the whole weight arrives behind them.
    gather = pose(f, hip=(0.0, -0.20, -0.06), hr=(-30, 8, 0), sp=(10, -8, 0), hd=(0, 0, 0), Lh=(0.17, 1.02, 0.06), Rh=(0.20, 1.00, 0.02), Be=(1, -0.3, -1),
                  Lg=(0.1, 0.9, 0.5, -0.1, -0.5, 1), Rg=(0.1, 0.9, 0.5, -0.1, -0.5, 1), Lf=(0.09, 0, 0.17, -6, 4), Rf=(0.11, 0, -0.19, 6, 28))
    palm = pose(f, hip=(0.0, -0.15, 0.13), hr=(-4, 13, 0), sp=(9, 4, 0), hd=(-2, 0, 0), Bs=(4, 20), Lh=(0.085, 1.33, 0.70), Rh=(0.085, 1.16, 0.71), Be=(1, -0.7, 0),
                Lg=(-0.25, 1, 0.1, 0, -0.1, 1), Rg=(-0.25, -1, 0.1, 0, 0.1, 1), Lf=(0.10, 0, 0.24, 0, 4), Rf=(0.11, 0, -0.26, 36, 20))
    clip("palms", keyed([(0, f), (0.12, gather), (0.217, palm), (0.31, pose(palm, hip=(0, -0.15, 0.14))), (0.44, pose(f, hip=(0, -0.12, 0.05), Bh=(0.13, 1.24, 0.42), Bw=(4, 0, 0))), (0.68, f)],
                        hands="root", over=strides(0.68, (0.17, 0.05, 0.19, 0.23, 0.07), (-0.19, 0.22, 0.36, -0.22, 0.03))), quick=True)

    # Axe kick: the right leg swings up past the face and comes down heel first.
    top = pose(f, hip=(0.04, 0.0, 0.03), hr=(10, -14, 2), sp=(8, -4, -2), hd=(2, 0, 0), Lf=(0.03, 0, 0.07, 16, 16), Rf=(0.05, 1.50, 0.50, -28, 0), Rk=4,
               La=(30, 52, 0, 40), Ra=(-30, 52, 0, 34))
    chop = pose(f, hip=(0.03, -0.06, 0.09), hr=(20, -6, -2), sp=(16, 6, -2), hd=(10, 0, 0), Lf=(0.04, 0, 0.05, 20, 18), Rf=(0.06, 0.80, 0.92, -42, 0), Rk=4,
                La=(-14, 50, 0, 40), Ra=(-44, 46, 0, 30))
    clip("axe_kick", keyed([(0, f), (0.09, pose(f, hip=(0.02, -0.11, 0.03), hr=(-6, 2, 0), Lf=(0.05, 0, 0.12, 0, 10), Rf=(0.09, 0.10, -0.22, 54, 10), La=(20, 36, 0, 60), Ra=(20, 30, 0, 60))),
                            (0.26, top), (0.31, pose(top, Rf=(0.05, 1.52, 0.54, -24, 0))), (0.40, chop),
                            (0.49, pose(o, hip=(0.01, -0.21, 0.07), hr=(18, 12, 0), sp=(22, 4, 0), Rf=(0.08, 0.0, 0.34, 0, 2), Lf=(0.09, 0, -0.15, 34, 20), La=(-20, 40, 0, 50), Ra=(10, 34, 0, 60))),
                            (0.62, pose(o, hip=(0.01, -0.16, 0.05), sp=(12, 0, 0))), (0.86, o)], lag={"a": 0.015}), quick=True)

    # Spinning back fist: turns away over her right shoulder and the knuckles arrive at the height of a temple.
    dur = 0.74
    coil = pose(f, hip=(0, -0.13, 0.02), sp=(6, -18, 0), Bff=1, Lf=(0.06, 0.12, 0.08, 16, 4), Rf=(0.10, 0.20, -0.08, 34, 4), Lh=(0.06, 1.33, 0.20), Rh=(-0.04, 1.35, 0.20), Re=(1, -0.2, 0.4))
    lash = pose(f, hip=(0.0, -0.08, 0.05), sp=(4, -34, 0), Lf=(0.10, 0, -0.16, 20, 30), Rf=(0.10, 0, 0.17, 2, 16), Ls=(2, 0), Rs=(6, -12), Lh=(0.12, 1.30, -0.02),
                Rh=(0.02, 1.50, 0.70), Re=(1, -0.3, 0.2), Rg=(0.15, 0.1, 1, 0.5, -1, 0))
    c = keyed([(0, f), (0.09, pose(coil, Bff=0, Lf=(0.03, 0, 0.16, 6, -30), Rf=(0.10, 0.02, -0.16, 46, 0))), (0.18, coil), (0.30, lash), (0.345, pose(lash, sp=(5, -46, 0), Rh=(0.20, 1.46, 0.62))),
               (0.50, pose(o, hip=(0, -0.11, 0.03), sp=(5, -10, 0))), (dur, o)], hands="root", head="chest",
              over={"hyaw": spin([(0, -24), (0.06, -40), (0.30, -302), (0.40, -336), (dur, -344)], dur)})
    clip("back_fist", settle(c, 0.0, 0.74), quick=True)

    # Right elbow across the face with a step in.
    cock = pose(f, hip=(-0.01, -0.12, 0), hr=(-36, 8, 0), sp=(5, -14, 0), Rh=(0.14, 1.40, 0.05), Re=(1, -0.1, -0.5), Lh=(0.06, 1.38, 0.32))
    elbow = pose(f, hip=(0.03, -0.085, 0.13), hr=(30, 9, 0), sp=(8, 40, 3), hd=(4, 0, 4), Rs=(12, 26), Rh=(-0.20, 1.42, 0.30), Re=(0.6, 0.15, 1.6), Rg=(-1, 0, -0.2, 0, -1, 0),
                 Lh=(0.00, 1.32, 0.34), Rf=(0.10, 0, -0.16, 48, 0), Lf=(0.09, 0, 0.22, 0, 6))
    clip("elbow", keyed([(0, f), (0.06, cock), (0.133, elbow), (0.18, pose(elbow, sp=(8, 46, 3))), (0.30, pose(f, hip=(0.01, -0.09, 0.05), hr=(-2, 7, 0), Rh=(0.05, 1.37, 0.28))), (0.48, f)],
                        hands="root", over=strides(0.48, (0.17, 0.0, 0.12, 0.23, 0.04), (-0.19, 0.15, 0.28, -0.19, 0.04))), quick=True)

    # Knee: both hands take hold and pull down while the right knee comes up through the middle.
    reach = pose(f, hip=(0.01, -0.07, 0.03), hr=(-12, 8, 0), sp=(6, 0, 0), Bh=(0.09, 1.50, 0.50), Be=(0.9, -1, 0), Rf=(0.09, 0.02, -0.20, 50, 10), Lf=(0.05, 0, 0.14, 0, 10))
    knee = pose(f, hip=(0.03, 0.02, 0.15), hr=(20, -20, -4), sp=(22, -6, 0), hd=(10, 0, 0), Bh=(0.13, 1.10, 0.36), Be=(1, -0.3, -0.6), Lf=(0.03, 0, 0.08, 36, 14), Rf=(0.08, 0.54, -0.02, 62, 0), Rk=4)
    clip("knee", keyed([(0, f), (0.08, reach), (0.167, knee), (0.22, pose(knee, Rf=(0.08, 0.56, 0.0, 62, 0))), (0.34, pose(o, hip=(0.01, -0.10, 0.04), Rf=(0.085, 0.08, 0.14, 10, 4))), (0.50, o)],
                       hands="root", over=strides(0.50, (0.17, 0.0, 0.10, 0.08, 0.03))), quick=True)

    # Flash kick: over backwards, and the right foot takes the chin along.
    dur = 0.96
    crouch = pose(f, hip=(0, -0.34, -0.02), sp=(22, 0, 0), hd=(0, 0, 0), La=(-40, 24, 0, 20), Ra=(-44, 24, 0, 20), Lf=(0.08, 0, 0.06, 0, 6), Rf=(0.10, 0, -0.10, 16, 10))
    fly = pose(f, hip=(0, 0.42, -0.14), sp=(-16, 0, 0), hd=(-16, 0, 0), Bff=1, Lf=(0.07, 0.34, 0.12, 30, 2), Rf=(0.06, 0.16, 0.66, 30, 2), La=(120, 30, 0, 10), Ra=(126, 30, 0, 10))
    ball_ = pose(fly, hip=(0, 0.50, -0.30), sp=(24, 0, 0), hd=(16, 0, 0), Lf=(0.08, 0.46, 0.26, 20, 2), Rf=(0.08, 0.42, 0.30, 20, 2), La=(70, 30, 0, 60), Ra=(70, 30, 0, 60))
    down = pose(f, hip=(0, -0.28, -0.05), hr=(-10, 0, 0), sp=(22, 4, 0), hd=(0, 0, 0), La=(10, 60, 0, 30), Ra=(20, 56, 0, 30), Lf=(0.10, 0, 0.10, 0, 8), Rf=(0.12, 0, -0.14, 20, 20))
    turn = np.interp(times(dur), [0, 0.12, 0.20, 0.30, 0.42, 0.60, 0.68, dur], [8, 16, -30, -130, -215, -330, -352, -353])
    c = keyed([(0, f), (0.12, crouch), (0.20, pose(fly, hip=(0, 0.06, -0.04), sp=(-10, 0, 0), Bff=0, Lf=(0.08, 0.03, 0.08, 50, 4), Rf=(0.07, 0.48, 0.62, -10, 2), La=(60, 30, 0, 20), Ra=(60, 30, 0, 20))),
               (0.30, fly), (0.44, ball_), (0.60, pose(down, hip=(0, -0.12, -0.10), Bff=1, Lf=(0.09, 0.14, 0.16, 10, 6), Rf=(0.11, 0.10, 0.0, 20, 14))), (0.69, down), (dur, f)],
              head="chest", over={"hpitch": turn})
    clip("flash_kick", settle(c, 0.66, 0.96), quick=True)

    # Hammer: both fists over the head and down with her whole weight, to one knee.
    high = pose(f, hip=(0, 0.07, 0.02), hr=(-6, -12, 0), sp=(-16, 0, 0), hd=(-8, 0, 0), Bs=(16, 4), Bh=(0.035, 1.98, -0.02), Be=(1, 0.2, 0.3), Lf=(0.07, 0.10, 0.16, 20, 4), Rf=(0.09, 0.05, -0.16, 60, 8))
    slam = pose(f, hip=(0, -0.47, 0.10), hr=(-4, 30, 0), sp=(38, 0, 0), hd=(20, 0, 0), Bs=(-4, 16), Bh=(0.035, 0.36, 0.62), Be=(1, -0.2, -0.2), Lf=(0.13, 0, 0.32, 0, 12), Rf=(0.11, 0.0, -0.30, 62, 8))
    clip("hammer", keyed([(0, f), (0.14, pose(f, hip=(0, -0.17, -0.02), sp=(12, 0, 0), Bh=(0.05, 1.10, 0.34))), (0.31, high), (0.36, pose(high, hip=(0, 0.09, 0.04))), (0.45, slam),
                          (0.58, pose(slam, hip=(0, -0.455, 0.09))), (0.74, pose(f, hip=(0, -0.24, 0.02), sp=(18, 4, 0), Bh=(0.11, 1.05, 0.36))), (0.96, f)], hands="root"), quick=True)

    # Leaping punch: off the left foot, the right knee and then the right fist lead through the air.
    spring = pose(f, hip=(0, -0.20, 0.03), hr=(-26, 16, 0), sp=(12, -8, 0), hd=(-8, 0, 0), Lf=(0.07, 0, 0.10, 20, 4), Rf=(0.09, 0.05, -0.34, 56, 8), La=(-30, 24, 0, 40), Ra=(-36, 24, 0, 60))
    soar = pose(f, hip=(0, 0.24, 0.02), hr=(-44, 2, 3), sp=(-6, -22, -3), hd=(2, 0, 0), Lh=(0.05, 1.66, 0.50), Le=(0.8, -1, 0), Rh=(0.25, 1.66, -0.08), Re=(1, 0.1, -0.6),
                Lf=(0.08, 0.24, -0.38, 70, 4), Rf=(0.08, 0.50, 0.20, 24, 4))
    strike = pose(f, hip=(0.03, 0.10, 0.12), hr=(30, 16, 0), sp=(12, 34, 5), hd=(-2, 0, 4), Rs=(4, 24), Rh=(-0.02, 1.42, 0.86), Re=(0.8, -1, 0.1), Lh=(0.20, 1.24, 0.02), Le=(0.7, -0.8, -0.8),
                  Lf=(0.10, 0.06, 0.26, -10, 4), Rf=(0.09, 0.30, -0.52, 74, 4))
    clip("leap_punch", keyed([(0, spring), (0.05, spring), (0.20, soar), (0.27, pose(soar, hip=(0, 0.22, 0.04))), (0.367, strike), (0.42, pose(strike, hip=(0.03, -0.08, 0.13), Lf=(0.10, 0, 0.30, 0, 4), Rf=(0.10, 0.10, -0.42, 66, 8))),
                              (0.56, pose(f, hip=(0.01, -0.20, 0.08), hr=(2, 12, 0), sp=(12, 10, 0), Lf=(0.10, 0, 0.24, 0, 4), Rf=(0.11, 0.0, -0.22, 40, 16), Rh=(0.10, 1.25, 0.38))), (0.80, f)], hands="root"), quick=True)

    # Flying side kick: both knees up, then the right leg shoots out with the left one folded below it.
    gather = pose(f, hip=(0.02, 0.30, 0.0), hr=(34, -6, -10), sp=(10, -8, 0), hd=(4, 0, 0), Lf=(0.06, 0.34, 0.02, 40, 20), Rf=(0.02, 0.58, 0.26, 10, -30), Rl=20, Lh=(0.08, 1.60, 0.24), Rh=(0.16, 1.44, 0.20))
    shoot = pose(f, hip=(0.02, 0.30, 0.04), hr=(82, 0, -46), sp=(4, -24, -10), hd=(2, 4, -8), Lf=(0.0, 0.44, 0.20, 30, 30), Lk=20, Rf=(0.0, 1.06, 0.98, 0, -86), Rl=78, Rk=-16,
                 Lh=(0.14, 1.56, -0.26), Le=(0.4, -1, -0.4), Rh=(0.25, 1.22, 0.16), Re=(0.4, -1, -0.4))
    clip("leap_kick", keyed([(0, pose(spring, hr=(6, 14, 0))), (0.05, pose(spring, hr=(8, 12, 0))), (0.20, gather), (0.28, pose(gather, hr=(56, -2, -24), Rf=(0.0, 0.84, 0.44, 0, -66), Rl=54)), (0.367, shoot),
                             (0.44, pose(shoot, hip=(0.02, 0.18, 0.08), hr=(76, 0, -38))), (0.57, pose(o, hip=(0.0, -0.16, 0.03), hr=(36, 10, -4), Rf=(0.08, 0.02, 0.26, -6, 0), Lf=(0.10, 0.02, -0.16, 30, 26))),
                             (0.66, pose(o, hip=(0.0, -0.22, 0.04), sp=(14, 0, 0))), (0.86, o)], hands="root"), quick=True)

    # Mule kick to somebody behind her: looks over the right shoulder, the chest goes down and the heel goes back.
    peek = pose(f, hip=(0.02, -0.12, 0.02), hr=(-8, 20, 0), sp=(16, -14, 0), hd=(18, -74, 0), Lf=(0.03, 0, 0.06, 0, 10), Rf=(0.07, 0.34, 0.06, 50, 2), La=(26, 30, 20, 90), Ra=(20, 24, 20, 90))
    mule = pose(peek, hip=(0.03, -0.09, 0.10), hr=(-16, 62, -6), sp=(-4, -18, 0), hd=(20, -104, -10), Lf=(0.03, 0, 0.06, 12, 14), Rf=(0.02, 0.98, -0.94, 88, 0), Rk=4, La=(66, 40, 0, 50), Ra=(40, 30, 20, 70))
    clip("mule_kick", keyed([(0, f), (0.09, peek), (0.20, mule), (0.27, pose(mule, hip=(0.03, -0.095, 0.095))), (0.38, pose(peek, hd=(14, -50, 0), Rf=(0.07, 0.40, -0.16, 60, 2))), (0.66, f)], lag={"a": 0.015}), quick=True)

    # From the air with the fist first, and the crouch over it where she lands.
    aim = pose(f, hip=(0, 0, 0), hr=(-34, 8, 0), sp=(2, -20, 0), hd=(20, 0, 0), Rh=(0.24, 1.72, -0.10), Re=(1, 0.1, -0.6), Lh=(0.08, 1.16, 0.46), Lf=(0.08, 0.36, 0.16, 20, 4), Rf=(0.08, 0.30, -0.20, 60, 4))
    dive = pose(f, hip=(0, 0, 0.02), hr=(16, 30, 0), sp=(24, 20, 0), hd=(14, 0, 0), Rs=(-4, 22), Rh=(0.02, 0.70, 0.62), Re=(1, -0.3, -0.4), Lh=(0.34, 1.40, -0.20), Le=(0.6, -0.4, -1),
                Lf=(0.10, 0.30, 0.10, 10, 4), Rf=(0.10, 0.34, -0.30, 60, 4))
    clip("dive", keyed([(0, aim), (0.10, aim), (0.20, dive), (0.60, pose(dive, hip=(0, 0, 0.03)))], hands="root"), quick=True)
    crash = pose(f, hip=(0, -0.53, 0.02), hr=(14, 30, 0), sp=(32, 14, 0), hd=(0, 0, 0), Rs=(-6, 18), Rh=(0.03, 0.10, 0.46), Re=(1, 0.2, -0.3), Lh=(0.44, 1.08, -0.16), Le=(0.4, -0.2, -1),
                 Lf=(0.14, 0, 0.26, 0, 14), Rf=(0.12, 0.0, -0.32, 62, 10))
    clip("crash", keyed([(0, crash), (0.07, pose(crash, hip=(0, -0.555, 0.02))), (0.24, pose(crash, hip=(0, -0.52, 0.02), hd=(-10, 0, 0))), (0.40, pose(f, hip=(0, -0.27, 0), sp=(20, 6, 0), Rh=(0.13, 0.98, 0.34), Lh=(0.16, 1.1, 0.24))), (0.62, f)],
                        hands="root"), quick=True)

    # Point blank: draws on the turn, right arm, left arm, and lets them sink.
    draw = pose(f, hip=(0, -0.11, 0.0), hr=(-10, 7, 0), sp=(6, 0, 0), Bh=(0.17, 1.08, 0.18), Be=(0.9, -0.5, -0.8))
    right = pose(f, hip=(0.01, -0.10, 0.05), hr=(16, 9, 0), sp=(6, 22, 2), hd=(4, 0, 3), Rs=(4, 18), Rh=(0.02, 1.36, 0.70), Lh=(0.14, 1.22, 0.26), Rg=(0, 0, 1, -1, 0, 0), Lg=(0, 0.3, 1, -1, 0, 0))
    left = pose(f, hip=(0.0, -0.11, 0.07), hr=(-26, 9, 0), sp=(7, -20, 0), hd=(4, 0, -3), Ls=(4, 18), Lh=(0.02, 1.36, 0.70), Rh=(0.13, 1.30, 0.34), Lg=(0, 0, 1, -1, 0, 0), Rg=(0, 0.5, 1, -1, 0, 0))
    clip("point_blank", keyed([(0, f), (0.08, draw), (0.167, right), (0.20, pose(right, Rh=(0.03, 1.40, 0.62))), (0.30, left), (0.335, pose(left, Lh=(0.03, 1.40, 0.62))), (0.46, pose(left, hip=(0, -0.09, 0.05), sp=(5, -10, 0))), (0.64, f)],
                              hands="root"), quick=True)

    # The finisher: a round kick, a second one out of the same turn in the air, and both palms against the floor.
    dur = 1.34
    wind = pose(f, hip=(0, -0.24, 0), sp=(12, -26, 0), Bff=1, Lf=(0.08, 0.24, 0.10, 6, 4), Rf=(0.12, 0.24, -0.10, 20, 6), La=(40, 50, 10, 50), Ra=(-20, 50, 0, 40))
    first = pose(f, hip=(0.04, 0.02, 0), sp=(4, 10, 0), Bff=1, Lf=(0.05, 0.0, 0, 30, 0), Rf=(0.86, 0.96, 0.12, 20, 10), La=(20, 76, 0, 16), Ra=(-20, 66, 0, 20))
    high = pose(f, hip=(0.0, 0.40, 0), sp=(2, 14, 0), Bff=1, Lf=(0.86, 0.98, 0.10, 20, 10), Rf=(0.10, 0.30, -0.14, 50, 6), La=(24, 80, 0, 14), Ra=(24, 80, 0, 14))
    floor = pose(f, hip=(0, -0.58, 0.02), sp=(40, 0, 0), hd=(-6, 0, 0), Lf=(0.17, 0.0, 0.20, 0, 16), Rf=(0.15, 0.0, -0.22, 56, 14), La=(64, 20, 0, 8), Ra=(64, 20, 0, 8))
    c = keyed([(0, f), (0.14, wind), (0.30, first), (0.46, pose(high, hip=(0, 0.30, 0), Lf=(0.24, 0.50, 0.10, 40, 6), Rf=(0.34, 0.50, -0.06, 40, 6))), (0.60, high),
               (0.76, pose(high, hip=(0, 0.20, 0), Lf=(0.14, 0.30, 0.10, 20, 6), Rf=(0.12, 0.24, -0.10, 30, 6), La=(130, 30, 0, 10), Ra=(130, 30, 0, 10), sp=(-8, 0, 0))), (0.90, floor),
               (1.04, pose(floor, hip=(0, -0.57, 0.02))), (1.18, pose(f, hip=(0, -0.26, 0), sp=(18, 4, 0), Lf=(0.10, 0, 0.16, 0, 6), Rf=(0.12, 0, -0.18, 24, 20))), (dur, f)],
              lag={"a": 0.02}, head="chest", over={"hyaw": spin([(0, -24), (0.12, -60), (0.17, -50), (0.30, 90), (0.60, 440), (0.80, 690), (0.90, 696), (dur, 696)], dur)})
    clip("tempest", settle(c, 0.88, 1.10), quick=True)


def on_ball_until(ctl, s, x, z, until):
    """Like `on_ball` for the standing foot of a kick, and lets go of it after `until` seconds."""
    T = np.arange(len(ctl["hx"])) / FPS
    w = np.clip((until - T) / 0.10 + 1, 0, 1)
    a = np.radians(ctl[s + "fw"])
    ctl[s + "fx"] = ctl[s + "fx"] * (1 - w) + (x - TOES[2] * np.sin(a)) * w
    ctl[s + "fz"] = ctl[s + "fz"] * (1 - w) + (z + TOES[2] * (1 - np.cos(a))) * w
    return ctl


# --- On a lounger ---
def lounging():
    """The root is the lounger (see `lounger` in build_home.py): cushion at 0.43, hips over the origin, feet towards +Z, back raised by
    38 degrees. She comes from its left. The hands rest on the arms of it, so every hand target is in root space."""
    cushion = 0.437
    arm = dict(h=0.705, x=0.395)
    left = dict(Lh=(arm["x"], arm["h"], 0.20), Le=(0.9, -0.5, -0.7), Lg=(0.06, -0.10, 1, 0, -1, 0))
    right = dict(Rh=(arm["x"], arm["h"], 0.20), Re=(0.9, -0.5, -0.7), Rg=(0.06, -0.10, 1, 0, -1, 0))
    belly = dict(Rh=(0.085, 0.765, -0.05), Re=(1, -0.35, -0.5), Rg=(-0.93, 0.05, 0.28, 0, -0.85, -0.5))
    # Ankles this high lie with the heel on the cushion, and with one heel on the other instep.
    low, high, far = cushion + 0.115, cushion + 0.212, 0.822
    lie = pose(hip=(0, -0.440, 0.02), hr=(0, -47, 0), sp=(-6, 0, 0), hd=(-24, 0, 0),
               Bf=(0.075, low, far), Bj=(28, 4, 4), Bk=9, **left, **right)
    # Ankles crossed, one hand on her belly.
    calm = pose(lie, hip=(0.008, -0.440, 0.02), hr=(3, -47, 2), sp=(-6, -4, -2), hd=(-23, -8, 3),
                Lf=(0.045, low, far), Rf=(-0.03, high, far), Lj=(27, 5, 4), Rj=(30, 0, 6), Lk=10, Rk=14, **belly)
    toes = lambda pointed, out=0, tip=6, base=calm, **k: pose(base, Rj=(pointed, out, tip), **k)
    clip(
        "lounge",
        keyed(
            [
                (0, calm),
                (1.1, toes(20, 5, hd=(-22, -6, 4))),
                (2.1, toes(40, -3, hd=(-23, -3, 2))),
                (3.0, toes(22, 6, hd=(-25, 2, 0))),
                (4.0, toes(38, -2, hd=(-26, 10, -3))),
                (5.6, pose(calm, hd=(-24, 14, -5), sp=(-6, -1, -3))),
                (7.0, toes(23, 3, hd=(-23, 4, -2))),
                (9.0, calm),
            ],
            True,
            lag={"n": 0.10, "s": 0.05},
            hands="root",
        ),
        True,
    )
    # One sole on the cushion, the other ankle on that knee: the free foot draws circles and keeps time.
    knee = pose(lie, hip=(0, -0.440, 0.02), hr=(0, -45, 0), sp=(-4, 0, 0), hd=(-10, 6, 4),
                Lf=(0.085, cushion + 0.136, 0.47), Lj=(35, 2, 0), Lk=0, Rf=(0.02, 0.955, 0.235), Rj=(24, 0, 4), Rk=92, **belly)
    # The circle comes from the ankle alone, with the toes a little behind it.
    turn = lambda a, **k: pose(knee, Rj=(25 + 17 * np.cos(np.radians(a)), 15 * np.sin(np.radians(a)), 4 + 8 * np.sin(np.radians(a + 40))), **k)
    wave = lambda a, **k: pose(lie, Bf=(0.09, low, far), Lj=(28, 4 + 11 * a, 3 + 6 * a), Rj=(28, 4 - 11 * a, 3 - 6 * a), Lk=8 + 17 * a, Rk=8 - 17 * a,
                               **{"hd": (-8, 6 * a, 7 * a), **k})
    beat = pose(knee, Lf=(0.085, cushion + 0.150, 0.478), Lj=(43, 2, 0), Rj=(16, 2, 4))
    meet = lambda out, tip, pointed: pose(wave(0), Bj=(pointed, out, tip), Bk=8 + out * 0.5)
    clip(
        "lounge_feet",
        keyed(
            [
                (0, calm),
                (0.9, pose(calm, Lf=(0.08, cushion + 0.16, 0.60), Lj=(26, 4, 2), Rf=(0.03, cushion + 0.34, 0.60), Rj=(32, 2, 4), Rk=44)),
                (1.6, knee),
                *[(1.6 + 0.36 * k, turn(60 * k, hd=(-9 + 1.5 * np.sin(k), 6 - 2 * k, 4 - 1.5 * k))) for k in range(1, 8)],
                (4.5, knee),
                # Time is kept with the heel of the other.
                (4.75, beat),
                (5.0, knee),
                (5.25, beat),
                (5.5, knee),
                (6.2, pose(lie, Lf=(0.09, cushion + 0.13, 0.72), Lj=(28, 4, 2), Rf=(0.07, cushion + 0.32, 0.70), Rj=(34, 2, 3), Rk=18)),
                (6.9, wave(0)),
                # Wipers, left and right together, then the toes meet and part.
                (7.3, wave(1)),
                (7.75, wave(-1)),
                (8.2, wave(1)),
                (8.65, wave(-1)),
                (9.1, meet(-13, -4, 30)),
                (9.4, meet(17, 8, 24)),
                (9.7, meet(-13, -4, 30)),
                (10.3, pose(lie, Lf=(0.06, low, far), Rf=(0.05, cushion + 0.27, 0.79), Rj=(33, 2, 4), Rk=13)),
                (11.0, calm),
            ],
            lag={"n": 0.09},
            hands="root",
        ),
    )
    # Hands behind the head, watching the clouds.
    sky = pose(calm, hr=(0, -47, 0), sp=(-7, 0, 0), hd=(-38, 10, 0),
               Lh=(0.100, 1.045, -0.560), Rh=(0.100, 1.045, -0.560), Be=(1, 0.15, 0.25), Bg=(-0.75, 0.25, -0.62, 0.1, 0.8, 0.6), Ls=(8, 0), Rs=(8, 0))
    lift = pose(calm, Lh=(0.42, 1.10, -0.10), Rh=(0.40, 1.10, -0.10), Be=(1, -0.3, -0.2), hd=(-24, 4, 0))
    clip(
        "lounge_sky",
        keyed(
            [
                (0, calm),
                (0.8, lift),
                (1.6, sky),
                (3.2, toes(20, 5, base=sky, hd=(-37, -12, -5))),
                (4.4, toes(39, -2, base=sky, hd=(-36, -14, -5))),
                (5.6, toes(21, 4, base=sky, hd=(-34, 6, 3))),
                (7.2, pose(sky, hd=(-33, 14, 5))),
                (8.0, lift),
                (8.9, calm),
            ],
            lag={"n": 0.10},
            hands="root",
        ),
    )
    # A long stretch from the fingers to the toes, a yawn, and she sinks back.
    up = pose(lie, hip=(0, -0.425, 0.02), hr=(0, -48, 0), sp=(-12, 0, 0), hd=(-48, 0, 0), Lh=(0.055, 1.20, -0.98), Rh=(0.055, 1.20, -0.98),
              Be=(1, 0.3, 0), Bg=(0, 0.45, -0.85, 0, 0.8, 0.5), Bf=(0.05, low - 0.004, 0.835), Bj=(44, 1, 3), Bk=5)
    open_ = pose(lift, Lf=(0.06, low, far), Rf=(0.05, low + 0.01, far), Bj=(28, 3, 4), Bk=9)
    yawn = pose(lie, hr=(0, -46, 0), hd=(-30, 8, 5), sp=(-1, 0, 0), **left, Rh=(-0.005, 1.035, -0.275), Re=(1, -0.6, 0.1), Rg=(-0.62, 0.66, -0.35, 0, -0.45, -0.85))
    clip(
        "lounge_stretch",
        keyed(
            [
                (0, calm),
                (0.7, open_),
                (1.6, up),
                (2.1, pose(up, hr=(0, -48, 4), sp=(-10, 0, 5))),
                # Toes up at the end of it, as everybody does.
                (2.7, pose(up, hr=(0, -48, -4), sp=(-10, 0, -5), Bj=(8, 2, 3))),
                (3.5, open_),
                (4.2, yawn),
                (5.4, pose(yawn, hd=(-31, 8, 6))),
                (6.4, calm),
            ],
            lag={"n": 0.08},
            hands="root",
        ),
    )
    # Down: a look over the shoulder, she sits on the edge, swings her legs up and slides back.
    stand = pose(hip=(0.74, -0.012, 0.72), hr=(90, 4, 0), hd=(0, 90, 0), Lf=(0.75, 0, 0.655, 0, 84), Rf=(-0.75, 0, 0.785, 0, -84), Ba=(2, 11, 12, 16),
                 Lk=-46, Rk=46)
    glance = pose(stand, hip=(0.72, -0.03, 0.72), hd=(16, 42, 0), sp=(2, -16, 0), Ba=(-8, 16, 8, 24))
    half = pose(stand, hip=(0.50, -0.27, 0.72), hr=(90, 38, 0), sp=(6, 0, 0), hd=(14, 80, 0), Lh=(0.28, 0.54, 0.46), Rh=(-0.28, 0.54, 0.98),
                Le=(-0.8, 0.2, -1), Re=(0.8, 0.2, 1), Lg=(1, -0.5, -0.2, 0, -1, 0), Rg=(-1, -0.5, 0.2, 0, -1, 0))
    seated = pose(half, hip=(0.20, -0.430, 0.72), hr=(90, -6, 0), sp=(5, 0, 0), hd=(4, 84, 0), Lh=(0.20, 0.50, 0.44), Rh=(-0.20, 0.50, 1.00),
                  Lf=(0.64, 0, 0.655, 0, 88), Rf=(-0.64, 0, 0.785, 0, -88))
    swing = pose(seated, hip=(0.08, -0.425, 0.50), hr=(46, -26, 0), sp=(12, 0, 0), hd=(0, 30, 0), Lf=(0.44, 0.50, 0.93), Lj=(30, 2, 3),
                 Rf=(0.16, 0.66, 0.99), Rj=(33, 2, 3), Lh=(0.30, 0.55, 0.22), Le=(0.5, 0.2, -1), Lg=(0.9, -0.3, -0.4, 0, -1, 0),
                 Rh=(0.10, 0.52, 0.66), Re=(0.8, 0.2, -0.4), Rg=(0.5, -0.2, 0.9, 0, -1, 0))
    slide = pose(lie, hip=(0.02, -0.415, 0.18), hr=(10, -34, 0), sp=(16, 0, 0), hd=(0, 6, 0), Lf=(0.17, cushion + 0.16, 0.87), Lj=(32, 4, 4),
                 Rf=(0.06, low + 0.01, 0.89), Rj=(30, 4, 4))
    clip(
        "recline",
        keyed(
            [(0, stand), (0.4, glance), (0.95, half), (1.3, seated), (1.95, swing), (2.5, slide), (3.1, pose(lie, hr=(0, -47, 0), hd=(-28, 0, 0))), (3.5, lie)],
            lag={"n": 0.05},
            hands="root",
        ),
    )
    push = pose(seated, hip=(0.34, -0.38, 0.72), hr=(90, 34, 0), sp=(10, 0, 0), hd=(10, 90, 0))
    clip(
        "rise",
        keyed([(0, lie), (0.55, slide), (1.05, swing), (1.5, seated), (1.8, push), (2.1, pose(half, hip=(0.60, -0.19, 0.72), hr=(90, 28, 0), Ba=(4, 20, 8, 26))), (2.55, stand)],
              lag={"n": 0.04}, hands="root"),
    )
    beside(LOUNGING, (0.74, 0, 0.72))


# Every clip in which she lies on something.
LOUNGING = ["recline", "lounge", "lounge_feet", "lounge_sky", "lounge_stretch", "rise"]


def beside(names, stand):
    """The game leaves her root where she stands beside it, so that nothing jumps when she gets on or off."""
    back = ry(-90.0)
    for name in names:
        c = CLIPS[name]
        c["hips"] = qrot(back, REST[0] + c["hips"] - np.array(stand)) - REST[0]
        c["rot"] = np.concatenate([qmul(back, c["rot"][:, :1]), c["rot"][:, 1:]], 1)


# The bed in `home/bed.rs`: the top of its mattress, the line she lies on from the middle, and where she stands beside it.
MATTRESS, BERTH, BEDSIDE = 0.53, 0.36, (1.19, 0, 0.20)  # The game adds 0.1 to the last one: see `player::bed::BESIDE`.


def bedding():
    """The root is the bed, seen from the line she lies on: the near edge at +0.46, pillows from -0.97 to -0.58, feet towards +Z, and
    her plush fox on the far pillow. She comes from her left. Hands are in root space, the head turns with the chest."""
    top = MATTRESS
    key = lambda keys, loop=False, lag=None: keyed(keys, loop, lag={"n": 0.10, **(lag or {})}, head="chest", hands="root")
    # --- On her back ---
    low = top + 0.112
    flat = dict(Lh=(0.25, top + 0.022, -0.05), Le=(0.9, -0.1, -0.3), Lg=(0.30, -0.05, 1, 0, -1, 0))
    belly = dict(Rh=(0.02, top + 0.215, -0.395), Re=(1, -0.5, -0.1), Rg=(-0.95, -0.05, 0.25, 0, -0.95, -0.3))
    back = pose(hip=(0, top + 0.116 - 0.983, -0.27), hr=(0, -87, 0), sp=(7, 0, 0), hd=(13, 4, 3),
                Lf=(0.085, low, 0.548), Rf=(0.055, low, 0.553), Lj=(30, 7, 5), Rj=(27, 5, 4), Lk=14, Rk=10, **flat, **belly)
    feet = lambda a, b, base=back, **k: pose(base, Lj=(30 + a, 7, 5), Rj=(27 + b, 5, 4), **k)
    clip(
        "bed_back",
        key(
            [
                (0, back),
                (1.3, feet(-10, 9, sp=(8, 0, 0))),
                (2.6, feet(10, -9, hd=(12, 9, 4))),
                (3.9, feet(-9, 8, sp=(8, 0, 0), hd=(11, 12, 5))),
                (5.6, pose(back, hd=(12, 6, 3))),
                (7.4, pose(back, hd=(13, -8, -3), sp=(8, 0, 0))),
                (9.0, back),
            ],
            True,
        ),
        True,
    )
    # A hand under her head. The other one draws on the ceiling, and she looks at her fingers against the light.
    under = dict(Lh=(0.085, top + 0.145, -0.86), Le=(1, -0.1, 0.35), Lg=(-0.85, 0.10, -0.35, 0, 0.9, 0.3), Ls=(8, 0))
    point = lambda x, z, y=0.62, n=(-0.2, -0.1, 1), **k: pose(back, **{**under, "Rh": (x, top + y, z), "Re": (0.7, -0.7, 0.3), "Rg": (-0.1, 1, 0.1, *n), "hd": (8, -6, -2), **k})
    clip(
        "bed_ceiling",
        key(
            [
                (0, back),
                (0.9, pose(back, Lh=(0.30, top + 0.42, -0.62), Le=(1, -0.3, 0.2), Lg=(-0.5, 0.5, -0.7, 0, 0.3, 1), Rh=(0.20, top + 0.36, -0.36), Re=(0.9, -0.4, 0.2), Rg=(-0.2, 0.8, 0.5, 0, -0.5, 0.8))),
                (1.9, point(0.16, -0.44)),
                (2.5, point(0.04, -0.36)),
                (3.1, point(0.20, -0.30, hd=(9, -9, -3))),
                (3.7, point(0.30, -0.44, hd=(8, -12, -4))),
                (4.3, point(0.18, -0.52, hd=(6, -8, -3))),
                (5.0, point(0.14, -0.42, 0.56, (-0.9, 0.1, 0.4))),
                (5.7, point(0.14, -0.42, 0.57, (0.6, -0.1, 0.8))),
                (6.4, point(0.14, -0.42, 0.56, (-0.9, 0.1, 0.4), hd=(9, -2, 0))),
                (7.3, pose(back, Lh=(0.30, top + 0.42, -0.62), Le=(1, -0.3, 0.2), Lg=(-0.5, 0.5, -0.7, 0, 0.3, 1), Rh=(0.14, top + 0.33, -0.38), Re=(0.9, -0.4, 0.2), Rg=(-0.5, 0.5, 0.5, 0, -0.7, 0.6))),
                (8.3, back),
            ]
        ),
    )
    # A long stretch: fingers laced towards the headboard, a little bridge, toes pointed, and everything lets go.
    long = pose(back, hip=(0, top + 0.128 - 0.983, -0.27), sp=(-2, 0, 0), hd=(6, 0, 0), Bh=(0.035, top + 0.50, -0.90), Be=(1, 0.3, 0.3), Bg=(0, 0.75, -0.65, 0, 0.6, 0.75),
                Bf=(0.05, low - 0.002, 0.556), Bj=(44, 2, 3), Bk=6, Bs=(6, 0))
    reach = pose(back, Bh=(0.24, top + 0.50, -0.50), Be=(1, -0.2, 0.3), Bg=(-0.3, 0.9, -0.1, 0, -0.1, 1), Bf=(0.07, low, 0.55), Bj=(26, 5, 4), Bk=12)
    clip(
        "bed_stretch",
        key(
            [
                (0, back),
                (0.9, reach),
                (1.8, long),
                (2.4, pose(long, hr=(0, -87, 4), sp=(-2, 0, 7))),
                (3.1, pose(long, hr=(0, -87, -4), sp=(-2, 0, -7), Bj=(7, 3, 3))),
                (3.9, pose(reach, hd=(10, 8, 5))),
                (4.9, pose(back, hd=(13, 12, 6), sp=(9, 0, 0))),
                (5.8, back),
            ]
        ),
    )
    # The little cushion from beside her: into her arms, a squeeze, and she rocks with it.
    hug = pose(back, hd=(20, 0, 0), sp=(10, 0, 0), Lh=(-0.085, top + 0.335, -0.45), Rh=(-0.055, top + 0.345, -0.36), Be=(1, -0.75, 0.25),
               Lg=(-0.95, 0.10, -0.1, 0, -0.9, -0.25), Rg=(-0.95, 0.05, 0.15, 0, -0.9, -0.25))
    sway = lambda a, **k: pose(hug, hr=(0, -87, 0), hl=5 * a, sp=(10, 2 * a, 2 * a), **{"hd": (22, -4 * a, 9 * a), **k})
    fetch = pose(back, Rh=(0.30, top + 0.20, -0.72), Re=(0.9, -0.2, 0.3), Rg=(0.35, 0.1, -0.9, 0.9, -0.1, 0.4), hd=(10, -40, -4), sp=(7, -6, 0))
    knees = dict(Lf=(0.065, low + 0.008, 0.36), Rf=(0.045, low + 0.010, 0.43), Lj=(32, 2, 3), Rj=(34, 2, 3), Bk=-5)
    clip(
        "bed_cuddle",
        key(
            [
                (0, back),
                (0.8, fetch),
                (1.1, fetch),
                (2.0, hug),
                (2.6, pose(hug, sp=(13, 0, 0), hd=(26, 0, 0), **knees)),
                (3.4, sway(1, **knees)),
                (4.3, sway(-1, **knees)),
                (5.2, sway(1, **knees)),
                (6.1, sway(-0.6, **knees)),
                (7.2, hug),
                (8.1, fetch),
                (8.35, fetch),
                (9.2, back),
            ]
        ),
    )
    # One knee up, the other leg hooked over it: the foot swings, draws a circle and keeps time with a tune in her head.
    knee = pose(back, hd=(15, 3, 3), Lf=(0.08, top + 0.136, 0.155), Lj=(30, 1, 0), Lk=-4, Rq=(63, -13, 10, 66), Rj=(26, 2, 4), **under)
    swing = lambda a, pointed=26, out=2, **k: pose(knee, Rq=(63 + a * 0.06, -13, 10, 66 - a), Rj=(pointed, out, 4), **k)
    rise = pose(back, Lf=(0.085, low + 0.03, 0.36), Lj=(26, 4, 2), Lk=5, Rq=(34, -2, 8, 52), Rj=(30, 4, 4))
    clip(
        "bed_knee",
        key(
            [
                (0, back),
                (0.8, rise),
                (1.6, knee),
                (2.2, swing(20, 14)),
                (2.8, swing(-10, 36)),
                (3.4, swing(20, 14, hd=(14, 8, 5))),
                (4.0, swing(-10, 36, hd=(14, 10, 6))),
                (4.6, swing(20, 16, hd=(14, 6, 4))),
                (5.1, swing(4, 8, 2)),
                (5.45, swing(4, 24, 14)),
                (5.8, swing(4, 40, 2)),
                (6.15, swing(4, 24, -12)),
                (6.5, swing(4, 8, 2)),
                (6.85, swing(4, 24, 14)),
                (7.2, swing(4, 40, 2)),
                (7.7, knee),
                (8.5, rise),
                (9.3, back),
            ]
        ),
    )
    # A strand of hair round and round her finger, while she thinks of something far away.
    curl = lambda a, r=0.022, **k: pose(
        back, **{"hd": (13, 17, 6), "Lh": (0.20 + r * np.cos(np.radians(a)), top + 0.33 + r * np.sin(np.radians(a)), -0.66), "Le": (1, -0.6, 0.35),
                 "Lg": (-0.45, 0.35 + 0.15 * np.sin(np.radians(a)), -0.75, -0.7, -0.3 + 0.3 * np.cos(np.radians(a)), 0.2), **k})
    clip(
        "bed_hair",
        key(
            [
                (0, back),
                (0.9, curl(0, hd=(13, 12, 5))),
                *[(0.9 + 0.3 * k, curl(85 * k, hd=(13 - 2 * np.sin(k * 0.5), 15 + 4 * np.sin(k * 0.4), 5 + 2 * np.sin(k * 0.3)))) for k in range(1, 15)],
                # It slips off her finger.
                (5.7, curl(90, 0.0, Lh=(0.27, top + 0.44, -0.50), Lg=(0.1, 0.9, 0.1, -0.5, -0.1, 0.9), hd=(12, 14, 5))),
                (6.9, back),
            ]
        ),
    )

    # --- On her front ---
    # She has rolled over her right side, towards the middle. Up on her elbows with her chin in her hands.
    air = lambda a, b, cross=0, **k: {**dict(Lq=(-4, 2 - cross, 0, a), Rq=(-4, 2 - cross, 0, b), Lj=(34, 2, 3), Rj=(34, 2, 3)), **k}
    chin = dict(Bh=(-0.072, top + 0.238, -0.452), Be=(-0.7, -0.9, 0.15), Bg=(0.10, 0.97, 0.16, 0.80, -0.15, 0.50))
    front = pose(hip=(0, top + 0.108 - 0.983, 0.05), hr=(0, -86, 0), hl=-180, sp=(-44, 0, 0), hd=(-27, 0, 0), **chin, **air(84, 62))
    # Each shin has its own time, and where they meet the ankles cross.
    paddle = lambda a, b, cross=0, p=34, **k: pose(front, **{**air(a, b, cross, Lj=(p, 2, 3), Rj=(68 - p, 2, 3)), **k})
    clip(
        "bed_front",
        key(
            [
                (0, front),
                (0.9, paddle(66, 86, p=26, hd=(-27, 3, 2))),
                (1.8, paddle(88, 64, p=40, hd=(-26, 6, 4))),
                (2.7, paddle(68, 88, p=27, hd=(-26, 7, 5))),
                (3.7, paddle(82, 92, 7, 38, hd=(-27, 3, 2))),
                (4.9, paddle(74, 84, 7, 28, hd=(-28, -4, -3))),
                (6.1, paddle(86, 96, 7, 40, hd=(-27, -8, -5))),
                (7.2, paddle(90, 74, 1, 30, hd=(-26, -5, -3))),
                (8.4, front),
            ],
            True,
        ),
        True,
    )
    # A quick flutter, soles together, toes that greet each other, and her head rocks along.
    clap = lambda out, p, **k: pose(front, Bq=(-4, 4, 0, 88), Bj=(p, out, 6), **k)
    clip(
        "bed_kick",
        key(
            [
                (0, front),
                *[(0.35 + 0.27 * k, paddle(*((58, 94) if k % 2 else (94, 58)), p=40 if k % 2 else 26, hd=(-28, 0, 6 if k % 4 < 2 else -6))) for k in range(8)],
                (2.9, clap(2, 30, hd=(-26, 5, 7))),
                (3.3, clap(-12, 40, hd=(-26, 6, 8))),
                (3.6, clap(15, 22)),
                (3.9, clap(-12, 40, hd=(-26, -4, -7))),
                (4.2, clap(15, 22)),
                (4.6, clap(-8, 32, hd=(-27, -4, -6))),
                (5.1, paddle(104, 104, 6, 42)),
                (5.8, paddle(70, 80, 7, 30)),
                (6.6, front),
            ]
        ),
    )
    # The book lies open against the pillow. She reads with a finger on the line, turns a page, laughs, turns another one.
    held = dict(Lh=(-0.145, top + 0.055, -0.495), Rh=(-0.145, top + 0.055, -0.495), Be=(-0.9, -0.3, 0.3), Bg=(0.40, 0.30, -0.85, -0.1, -0.95, -0.15))
    read = pose(front, hip=(0, top + 0.108 - 0.983, 0.06), sp=(-40, 0, 0), hd=(-3, 0, 0), **held, **air(78, 60))
    pages = lambda a, b, cross=0, **k: pose(read, **{**air(a, b, cross), **k})
    lifts = dict(Rh=(-0.085, top + 0.105, -0.535), Rg=(0.75, 0.25, -0.5, -0.3, -0.9, 0.1))
    over = dict(Rh=(0.045, top + 0.125, -0.535), Rg=(0.9, 0.15, -0.3, 0.1, -0.9, -0.3))
    take = pose(front, Lh=(-0.33, top + 0.075, -0.47), Le=(-0.5, 0.3, 0.6), Lg=(-0.85, 0.05, -0.4, 0.1, -0.95, 0.1), Rh=(-0.10, top + 0.05, -0.45),
                Re=(-0.8, -0.4, 0.3), Rg=(0.35, 0.25, -0.9, 0, -1, 0), sp=(-41, 4, 0), hd=(-8, 24, 2))
    clip(
        "bed_book",
        key(
            [
                (0, front),
                (0.9, take),
                (1.7, pages(74, 66)),
                (2.5, pages(60, 82, hd=(-2, 5, 2))),
                (3.3, pages(80, 64, hd=(-3, -5, -2))),
                (3.8, pages(74, 72, **lifts)),
                (4.2, pages(70, 78, **over)),
                (4.7, pages(64, 82, hd=(-3, 5, 2))),
                (5.6, pages(82, 90, 7, hd=(-2, 0, 0))),
                # Something makes her laugh.
                (6.1, pages(92, 98, 7, hd=(-12, 0, 6), sp=(-43, 0, 0))),
                (6.4, pages(86, 92, 7, hd=(-9, 0, 7), sp=(-40, 0, 0))),
                (6.7, pages(92, 98, 7, hd=(-12, 0, 6), sp=(-43, 0, 0))),
                (7.4, pages(80, 88, 7, hd=(-2, -4, -2))),
                (8.3, pages(76, 80, 2, **lifts)),
                (8.7, pages(70, 78, **over)),
                (9.3, pages(62, 82, hd=(-3, 4, 2))),
                (10.3, pages(80, 64, hd=(-2, -4, -2))),
                (11.2, take),
                (12.1, front),
            ]
        ),
    )
    # Her cheek on her folded arms, eyes closed, and one foot that goes on dreaming in circles.
    fold = pose(front, hip=(0, top + 0.106 - 0.983, 0.0), sp=(-17, 0, 0), hd=(-6, 62, 8), Lh=(0.075, top + 0.085, -0.585), Rh=(0.055, top + 0.055, -0.525),
                Be=(-1, 0.1, -0.35), Bg=(0.95, 0.12, -0.15, 0, -1, 0), Lq=(-2, 5, 4, 14), Lj=(40, 4, 3), Rq=(-3, 1, 0, 80), Rj=(28, 2, 3))
    dream = lambda a, **k: pose(fold, Rq=(-3, 1 + 2 * np.sin(np.radians(a)), 0, 80 + 7 * np.cos(np.radians(a))), Rj=(27 + 14 * np.cos(np.radians(a + 50)), 2 + 13 * np.sin(np.radians(a + 50)), 4), **k)
    clip(
        "bed_cheek",
        key(
            [
                (0, front),
                (0.9, pose(front, Bh=(-0.02, top + 0.14, -0.53), sp=(-32, 0, 0), hd=(-16, 25, 4), Be=(-0.8, -0.5, 0), Bg=(0.6, 0.3, -0.5, 0.2, -0.9, 0), **air(50, 76))),
                (1.8, fold),
                *[(1.8 + 0.5 * k, dream(60 * k, sp=(-17 - 1.5 * (k % 2), 0, 0))) for k in range(1, 9)],
                (6.6, pose(fold, Rq=(-3, 1, 0, 90))),
                (7.5, pose(front, Bh=(-0.02, top + 0.14, -0.53), sp=(-32, 0, 0), hd=(-16, 25, 4), Be=(-0.8, -0.5, 0), Bg=(0.6, 0.3, -0.5, 0.2, -0.9, 0), **air(66, 84))),
                (8.5, front),
            ]
        ),
    )

    # --- From one side to the other ---
    # Knee first, then the shoulder, and the legs float round behind her.
    lean = pose(back, hip=(0, top + 0.122 - 0.983, -0.26), hl=-24, sp=(8, -14, 0), hd=(10, -26, 0), Lq=(38, -6, 0, 52), Rq=(13, 3, 4, 13), Lj=(32, 3, 3), Rj=(30, 4, 3),
                Lh=(-0.02, top + 0.34, -0.42), Le=(0.9, -0.5, 0.2), Lg=(-0.9, 0.1, -0.3, 0, -0.9, -0.3),
                Rh=(0.13, top + 0.06, -0.60), Re=(0.9, -0.3, 0.6), Rg=(-0.2, 0.1, -0.95, 0.4, 0.8, 0))
    side = pose(lean, hip=(-0.03, top + 0.160 - 0.983, -0.17), hl=-92, sp=(4, -10, 0), hd=(2, -14, -6), Lq=(30, -4, 0, 62), Rq=(4, 0, 0, 34),
                Lh=(-0.23, top + 0.03, -0.38), Le=(-0.3, 0.9, 0.3), Lg=(-0.5, 0, -0.85, 0, -1, 0), Rh=(0.21, top + 0.075, -0.70), Re=(0.3, 0.7, 0.6), Rg=(0.75, 0.15, -0.65, -0.1, -0.95, 0))
    prone = pose(front, hip=(-0.02, top + 0.125 - 0.983, -0.04), hl=-152, sp=(-20, -6, 0), hd=(-16, -4, 0), Lh=(-0.19, top + 0.06, -0.48), Le=(-0.9, 0.5, 0.5),
                 Lg=(0.1, 0.25, -1, 0, -1, 0), Rh=(-0.06, top + 0.08, -0.50), Re=(-0.5, 0.3, 0.7), Rg=(0.2, 0.3, -1, 0, -1, 0), Lq=(8, 3, 0, 74), Rq=(0, 2, 0, 52))
    clip("bed_over", key([(0, back), (0.7, lean), (1.35, side), (1.95, prone), (2.35, pose(front, hip=(0, top + 0.112 - 0.983, 0.02), sp=(-36, 0, 0), hd=(-20, 0, 0), **air(92, 78))), (2.9, front)]))
    clip("bed_round", key([(0, front), (0.55, pose(prone, hl=-160, sp=(-28, 4, 0))), (1.15, pose(side, hd=(2, 10, 4), sp=(4, 8, 0))), (1.8, pose(lean, hd=(10, 12, 2), sp=(8, 6, 0))), (2.6, back)]))

    # --- Asleep ---
    # On her side with the fox in her arms, knees drawn up.
    nest = pose(hip=(-0.04, top + 0.158 - 0.983, -0.33), hr=(0, -89, 2), hl=-94, sp=(22, 0, -4), hd=(16, 0, -5), Lq=(62, -7, 0, 84), Rq=(44, 2, 0, 74), Lj=(34, 2, 4), Rj=(30, 2, 2),
                Lh=(-0.30, top + 0.20, -0.52), Le=(0.2, 0.6, 0.9), Lg=(-0.5, -0.65, -0.5, 0.75, -0.6, 0.1), Rh=(0.235, top + 0.125, -0.63), Re=(0.3, -0.2, 1), Rg=(-0.35, 0.12, -0.93, 0.1, -0.98, 0))
    breath = pose(nest, sp=(19, 0, -4), hd=(15, 0, -5), Lh=(-0.305, top + 0.212, -0.525))
    grab = pose(nest, hip=(-0.03, top + 0.160 - 0.983, -0.30), hl=-86, sp=(8, -10, 0), hd=(4, -8, -3), Lh=(-0.30, top + 0.20, -0.74), Le=(0.1, 0.9, 0.4), Lg=(-0.85, -0.4, -0.3, 0.3, -0.9, 0),
                Lq=(36, -6, 0, 56), Rq=(20, 2, 0, 44))
    clip("bed_curl", key([(0, back), (0.7, lean), (1.45, grab), (1.75, grab), (2.6, pose(nest, Lq=(56, -7, 0, 78))), (3.3, nest)]))
    clip("bed_sleep", key([(0, nest), (1.9, breath), (4.4, nest)], True), True)
    yawn = pose(back, Rh=(-0.005, top + 0.33, -0.63), Re=(1, -0.7, 0.2), Rg=(-0.55, 0.45, -0.7, 0, -0.75, -0.65), Lh=(0.34, top + 0.44, -0.72), Le=(0.9, 0.1, 0.5), Lg=(0.35, 0.85, -0.35, -0.5, 0, 0.85),
                hd=(6, 5, 5), sp=(2, 0, 0))
    clip(
        "bed_wake",
        key(
            [
                (0, nest),
                (0.75, pose(nest, hd=(8, 6, -3), sp=(15, 4, -2))),
                # The fox goes back to its place.
                (1.5, grab),
                (2.2, pose(lean, hl=-30, hd=(8, 6, 2))),
                (3.0, pose(yawn, **knees)),
                (3.9, yawn),
                (4.7, long),
                (5.3, pose(long, hr=(0, -87, 4), sp=(-2, 0, 7))),
                (6.0, pose(reach, hd=(10, 8, 5))),
                (7.1, back),
            ]
        ),
    )

    # --- On and off ---
    stand = pose(hip=(0.83, -0.012, 0.20), hr=(90, 4, 0), hd=(0, 0, 0), Lf=(0.84, 0, 0.135, 0, 84), Rf=(-0.84, 0, 0.265, 0, -84), Ba=(2, 11, 12, 16), Lk=-46, Rk=46)
    glance = pose(stand, hip=(0.81, -0.03, 0.20), hd=(12, -40, 0), sp=(2, -14, 0), Ba=(-8, 16, 8, 24))
    half = pose(stand, hip=(0.60, -0.20, 0.20), hr=(90, 34, 0), sp=(6, 0, 0), hd=(-14, 0, 0), Lh=(0.36, top + 0.10, -0.04), Rh=(-0.36, top + 0.10, 0.44),
                Le=(-0.8, 0.2, -1), Re=(0.8, 0.2, 1), Lg=(1, -0.5, -0.2, 0, -1, 0), Rg=(-1, -0.5, 0.2, 0, -1, 0))
    seated = pose(half, hip=(0.30, top + 0.113 - 0.983, 0.20), hr=(90, -5, 0), sp=(6, 0, 0), hd=(4, 0, 0), Lh=(0.26, top + 0.045, -0.10), Rh=(-0.26, top + 0.045, 0.50),
                  Lf=(0.73, 0, 0.135, 0, 88), Rf=(-0.73, 0, 0.265, 0, -88))
    swing = pose(seated, hip=(0.14, top + 0.118 - 0.983, 0.02), hr=(44, -27, 0), sp=(13, 0, 0), hd=(8, -6, 0), Lf=(0.42, top + 0.15, 0.48), Lj=(32, 2, 3), Rf=(-0.25, top + 0.21, 0.52), Rj=(35, 2, 3),
                 Lk=0, Rk=0, Lh=(0.36, top + 0.045, -0.28), Le=(0.5, 0.2, -1), Lg=(0.9, -0.3, -0.4, 0, -1, 0), Rh=(0.08, top + 0.035, 0.05), Re=(0.8, 0.2, -0.4), Rg=(0.3, -0.1, 0.9, 0, -1, 0))
    # The feet come up past the edge before they go over it.
    lift = pose(seated, hip=(0.20, top + 0.118 - 0.983, 0.10), hr=(66, -22, 0), sp=(14, 0, 0), hd=(6, -6, 0), Lf=(0.66, top + 0.10, 0.37), Lj=(34, 2, 3), Rf=(-0.60, top + 0.19, 0.40), Rj=(38, 2, 3),
                Lk=-10, Rk=10, Lh=(0.33, top + 0.045, -0.20), Le=(0.2, 0.2, -1), Lg=(0.95, -0.35, -0.3, 0, -1, 0), Rh=(-0.08, top + 0.04, 0.30), Re=(0.9, 0.2, 0.5), Rg=(-0.4, -0.2, 0.9, 0, -1, 0))
    settle = pose(back, hip=(0.02, top + 0.116 - 0.983, -0.20), hr=(8, -46, 0), sp=(20, 0, 0), hd=(10, 0, 0), Lf=(0.10, low + 0.02, 0.52), Rf=(0.03, low + 0.01, 0.545), Lk=8, Rk=6,
                  Lh=(0.24, top + 0.035, -0.40), Le=(0.7, 0.2, -1), Lg=(0.5, 0, 0.85, 0, -1, 0), Rh=(0.24, top + 0.035, -0.40), Re=(0.7, 0.2, -1), Rg=(0.5, 0, 0.85, 0, -1, 0))
    clip("bed_in", key([(0, stand), (0.45, glance), (1.05, half), (1.4, seated), (1.8, pose(seated, sp=(3, 0, 0), hd=(2, -12, 0))), (2.25, lift), (2.7, swing), (3.3, settle), (4.0, pose(back, hd=(11, 0, 0))), (4.5, back)],
                       lag={"n": 0.05}))
    push = pose(seated, hip=(0.44, -0.31, 0.20), hr=(90, 32, 0), sp=(10, 0, 0), hd=(-12, 0, 0))
    up = [(0, push), (0.3, pose(half, hip=(0.68, -0.14, 0.20), hr=(90, 25, 0), Ba=(4, 20, 8, 26))), (0.75, stand)]
    clip("bed_out", key([(0, back), (0.6, settle), (1.05, swing), (1.4, lift), (1.8, seated), *[(2.1 + t, p) for t, p in up]], lag={"n": 0.04}))
    # From her front over her left side, feet first over the edge. One more turn about her long axis brings her back to where she began.
    drop = pose(front, hip=(0.10, top + 0.165 - 0.983, 0.06), hr=(4, -74, 0), hl=-262, sp=(6, 6, 6), hd=(4, 4, 4), Lf=(0.52, top + 0.08, 0.50), Rf=(-0.50, top + 0.19, 0.44), Lj=(30, 2, 3), Rj=(32, 2, 3),
                Lh=(0.34, top + 0.03, -0.50), Le=(0.6, -0.2, -0.8), Lg=(0.5, 0, -0.85, 0, -1, 0), Rh=(-0.34, top + 0.04, -0.34), Re=(-0.3, 0.9, 0.3), Rg=(-0.7, 0, -0.6, 0, -1, 0))
    perch = pose(seated, hip=(0.27, top + 0.122 - 0.983, 0.14), hr=(70, -24, -10), hl=-352, sp=(10, 0, 8), Lq=(74, 2, 0, 70), Rq=(78, 2, 0, 74), Bj=(30, 3, 3), Lh=(0.30, top + 0.04, -0.26))
    clip("bed_off", key([(0, front), (0.5, pose(prone, hl=-205, hip=(0.02, top + 0.135 - 0.983, 0.06))), (0.8, pose(drop, hl=-232, hip=(0.06, top + 0.158 - 0.983, 0.06), Lq=(16, 2, 0, 66), Rq=(30, 2, 0, 80), sp=(-6, 2, 2))), (1.02, pose(drop, hl=-248, Lf=(0.44, top + 0.20, 0.54), Rf=(-0.42, top + 0.28, 0.50))), (1.25, drop), (1.75, perch), (2.15, pose(seated, hl=-360)), *[(2.45 + t, pose(p, hl=-360)) for t, p in up]],
                        lag={"n": 0.04}))
    beside(RESTS, (BEDSIDE[0] - BERTH, 0, BEDSIDE[2]))


RESTS = ["bed_in", "bed_back", "bed_ceiling", "bed_stretch", "bed_cuddle", "bed_knee", "bed_hair", "bed_over", "bed_front", "bed_kick", "bed_book", "bed_cheek",
         "bed_round", "bed_curl", "bed_sleep", "bed_wake", "bed_out", "bed_off"]


def fighting():
    g = pose(**GUARD, hip=(0, -0.05, 0), hr=(-16, 6, 0), sp=(4, 10, 0), hd=(0, 0, 0), Lf=(0.07, 0, 0.14, 0, 6), Rf=(0.07, 0, -0.15, 14, 20))
    # 1: chamber to the outside and extend from the knee. Keep the bent
    # thigh clear of the rib cage on the way up and on the recoil.
    chamber = pose(
        g,
        hip=(0.03, -0.03, 0.02),
        hr=(4, -4, -3),
        sp=(10, 2, 2),
        Rf=(0.135, 0.47, 0.24, 8, 0),
        Rk=18,
        Lf=(0.03, 0, 0.10, 0, 10),
        La=(40, 24, 20, 95),
        Ra=(-20, 28, 0, 70),
    )
    snap = pose(
        chamber,
        hip=(0.03, -0.01, 0.06),
        hr=(14, -20, -3),
        sp=(14, -6, 2),
        hd=(6, 0, 0),
        Rf=(0.07, 0.96, 0.85, -30, 0),
        Rk=6,
        Lf=(0.03, 0, 0.10, 8, 14),
        La=(30, 34, 10, 80),
        Ra=(-42, 34, 0, 40),
    )
    clip(
        "kick_1",
        keyed(
            [
                (0, g),
                (0.045, pose(g, hip=(0.01, -0.07, 0.03), Lf=(0.05, 0.06, 0.20, 0, 8), Rf=(0.07, 0.01, -0.24, 46, 14))),
                (0.11, chamber),
                (0.18, snap),
                (0.24, pose(snap, hip=(0.03, -0.012, 0.055))),
                (0.33, chamber),
                (0.44, pose(g, hip=(0.02, -0.045, 0), hr=(-8, 4, -1), Rf=(0.07, 0.06, -0.10, 36, 16), Lf=(0.05, 0, 0.10, 0, 8))),
                (0.54, pose(g, Lf=(0.05, 0, 0.10, 0, 8))),
            ],
            lag={"n": 0.02, "a": 0.02},
            over={"Lfz": stepping(times(0.54), 0.14, 0.09, 0.10)},
        ),
    )
    # 2: the right foot comes down in front, and she pivots on it for a left roundhouse at head height.
    m = pose(g, hr=(12, 6, 0), sp=(4, -8, 0), Rf=(0.07, 0.10, 0.30, 0, 6), Lf=(0.07, 0, 0.04, 30, 20), Ra=GUARD["La"], La=GUARD["Ra"])
    knee = pose(
        m,
        hip=(-0.05, -0.02, 0.04),
        hr=(-30, -4, 14),
        sp=(4, 4, -4),
        hd=(0, 0, 0),
        Lf=(0.30, 0.72, 0.02, 30, 0),
        Lk=30,
        Rf=(0.03, 0, 0.10, 6, 50),
        La=(-10, 40, 0, 60),
    )
    round_ = pose(
        knee,
        hip=(-0.09, 0.0, 0.07),
        hr=(-78, -8, 34),
        sp=(4, 34, -14),
        hd=(2, 0, 4),
        Lf=(-0.05, 1.18, 0.66, 42, -40),
        Lk=30,
        Rf=(0.03, 0, 0.10, 14, 92),
        La=(-46, 46, 0, 25),
        Ra=(44, 24, 30, 105),
    )
    c = on_ball(
        keyed(
            [
                (0, m),
                (0.07, pose(knee, hr=(-6, 2, 6), Lf=(0.16, 0.30, 0.02, 40, 6), Rf=(0.04, 0, 0.10, 4, 22))),
                (0.13, knee),
                (0.23, round_),
                (0.29, pose(round_, hr=(-92, -8, 32), Lf=(-0.14, 1.12, 0.60, 42, -40))),
                (0.40, pose(knee, hr=(-70, 0, 8), Lf=(0.12, 0.50, 0.20, 30, 0), Rf=(0.03, 0, 0.10, 0, 70))),
                (0.62, pose(m, hr=(4, 6, 0), sp=(4, -2, 0), Rf=(0.03, 0, 0.10, 0, 20), Lf=(0.09, 0, -0.16, 14, 16))),
            ],
            lag={"n": 0.02, "a": 0.02},
        ),
        "R",
        0.05,
        stepping(times(0.62), 0.18, 0.07, 0.10),
    )
    clip("kick_2", c)
    # 3: spinning hook kick with the right heel: the left foot steps ahead, and she turns away over her right shoulder on the ball of it
    # while the leg sweeps across the front.
    dur, hitting = 0.86, 0.40
    wind = pose(
        g,
        hip=(0, -0.12, 0),
        sp=(8, -20, 0),
        hd=(0, 0, 0),
        Lf=(0.06, 0, 0.21, 0, 0),
        Rf=(0.05, 0, -0.17, 34, 10),
        La=(50, 26, 40, 90),
        Ra=(20, 40, 30, 80),
    )
    # The torso leans away from the kicking leg.
    tilt = np.interp(times(dur), [0, 0.22, hitting, 0.54, dur], [0, 0, 1, 0, 0])
    turn = spin([(0, -16), (0.08, -4), (hitting, -266), (0.56, -362), (0.66, -376), (dur, -376)], dur)
    c = keyed(
        [
            (0, pose(g, Lf=(0.08, 0.10, 0.02, 20, 10), Rf=(0.05, 0, 0.10, 6, 20))),
            (0.12, wind),
            (
                0.26,
                pose(
                    wind,
                    hip=(0.02, -0.06, 0),
                    sp=(6, -14, 0),
                    Bff=1,
                    Lf=(0.05, 0.0, 0, 18, 0),
                    Rf=(0.07, 0.30, -0.10, 30, 0),
                    La=(20, 60, 0, 30),
                    Ra=(0, 60, 0, 30),
                ),
            ),
            (
                hitting,
                pose(
                    g,
                    hip=(0.05, -0.02, 0),
                    hr=(0, 0, 0),
                    sp=(6, 0, 0),
                    Bff=1,
                    Lf=(0.05, 0.0, 0, 24, 0),
                    Rf=(0.62, 0.86, 0.10, -10, 40),
                    La=(10, 75, 0, 20),
                    Ra=(-10, 60, 0, 20),
                ),
            ),
            (
                0.54,
                pose(
                    wind,
                    hip=(0.02, -0.05, 0),
                    Bff=1,
                    sp=(6, 10, 0),
                    Lf=(0.05, 0, 0, 14, 0),
                    Rf=(0.20, 0.40, 0.05, 20, 10),
                    La=(20, 50, 0, 50),
                    Ra=(10, 50, 0, 50),
                ),
            ),
            (0.68, pose(g, hip=(0, -0.12, 0), sp=(10, 10, 0), hd=(0, 6, 0))),
            (dur, pose(g, hd=(0, 6, 0))),
        ],
        over={"hyaw": turn, "hroll": -24 * tilt},
        head="chest",
    )
    clip("kick_3", pivot(c, "left", (0.07, stepping(times(dur), 0.02, 0.12, 0.14) + TOES[2]), 0.21, 0.61, 0.17))

    hit = pose(
        g,
        hip=(0, -0.08, -0.10),
        hr=(14, -10, 4),
        sp=(-10, 16, -6),
        hd=(-14, 14, -8),
        La=(30, 60, 0, 35),
        Ra=(-24, 52, 0, 45),
        Lf=(0.08, 0, 0.10, -10, 8),
        Rf=(0.09, 0, -0.26, 24, 16),
        Bw=(-20, 0, 0),
    )
    fold = pose(
        hit, hip=(0, -0.13, -0.09), hr=(6, 16, 2), sp=(20, 6, 0), hd=(20, 6, 0), La=(34, 18, 50, 100), Ra=(10, 40, 10, 60), Lf=(0.08, 0, 0.10, 0, 8)
    )
    clip(
        "hurt",
        keyed(
            [
                (0, pose(hit, hip=(0, -0.03, -0.03), sp=(-2, 6, 0))),
                (0.07, hit),
                (0.22, fold),
                (0.45, pose(relaxed(), Lf=(0.08, 0, 0.09, 0, 10), Rf=(0.07, 0, -0.08, 6, 12))),
            ],
            lag={"n": 0.03, "a": 0.03, "w": 0.05},
        ),
    )

    # Staggers, drops to her knees and falls onto her right side.
    knees = pose(
        hip=(0, -0.44, -0.02),
        hr=(4, 4, 0),
        sp=(12, 0, 0),
        hd=(26, 4, 4),
        Bf=(0.08, 0.085, -0.40, 82, 4),
        Bk=4,
        La=(6, 14, 20, 30),
        Ra=(4, 14, 20, 24),
    )
    topple = pose(
        knees,
        hip=(-0.20, -0.62, 0.02),
        hr=(8, 6, 48),
        sp=(10, -6, -6),
        hd=(20, 10, 30),
        Bf=(0.05, 0.08, -0.42, 84, 0),
        Ra=(52, 34, 0, 40),
        Rw=(-25, 0, 0),
        La=(30, 20, 30, 50),
    )
    lying = pose(
        topple,
        hip=(-0.42, -0.84, 0.02),
        hr=(6, 2, 86),
        sp=(16, -12, -2),
        hd=(18, 16, 84),
        Lf=(-0.10, 0.10, -0.30, 80, 10),
        Rf=(0.22, 0.05, -0.20, 80, 0),
        Ra=(84, 2, 0, 38),
        Rw=(0, 0, 0),
        La=(52, -6, 30, 62),
        Lk=-10,
    )
    c = keyed(
        [
            (0, pose(hit, hip=(0, -0.05, -0.05))),
            (0.12, hit),
            (0.40, pose(fold, hip=(0, -0.20, -0.06))),
            (0.72, knees),
            (0.98, pose(knees, hip=(-0.03, -0.45, 0), hr=(5, 5, 8), hd=(30, 6, 14))),
            (1.32, topple),
            (1.62, lying),
            (1.72, pose(lying, hip=(-0.42, -0.83, 0.02))),
            (1.85, lying),
        ],
        lag={"n": 0.05},
        hands="root",
    )
    clip("death", settle(c, 1.2, 1.9, 0.3))

    r = relaxed(-1)
    lift = pose(
        r,
        hd=(-14, -6, 4),
        sp=(-9, -6, -7),
        Rh=(0.17, 1.80, 0.13),
        Re=(1, -0.4, 0.2),
        Rg=(-0.1, 1, 0.2, -0.2, -0.1, 1),
        Lh=(0.175, 1.00, 0.03),
        Le=(1, 0.1, -0.9),
        Lw=(30, 0, 0),
    )
    crouch = pose(
        r,
        hip=(0.02, -0.13, 0),
        hr=(4, 14, 3),
        sp=(8, 0, 0),
        hd=(10, 0, 0),
        Rh=(0.12, 1.12, 0.27),
        Re=(1, -0.7, -0.2),
        Rg=(-0.6, 0.6, 0.8, -0.6, 0.2, -0.6),
        Lh=(0.175, 1.00, 0.03),
        Le=(1, 0.1, -0.9),
        Lw=(30, 0, 0),
    )
    hug = pose(
        r,
        hd=(12, -10, -8),
        sp=(-3, 0, 4),
        Rh=(0.05, 1.23, 0.22),
        Re=(1, -0.9, -0.2),
        Rg=(-1, 0.45, 0.2, -0.1, 0.2, -1),
        Lh=(0.03, 1.16, 0.23),
        Le=(1, -0.9, -0.2),
        Lg=(-1, 0.45, 0.15, -0.1, 0.2, -1),
    )
    clip(
        "victory",
        keyed(
            [
                (0, r),
                (0.45, crouch),
                (0.85, pose(lift, hip=(0.045, 0.006, 0), Rh=(0.16, 1.83, 0.11))),
                (1.05, lift),
                (2.4, pose(lift, hd=(-16, -2, 3))),
                (3.1, hug),
                (3.5, pose(hug, hd=(14, -12, -9))),
            ],
            lag={"n": 0.06},
        ),
    )


BACK = 3.4  # speed with which she stumbles back when it gives way, and her brake: see `combat::rip` and `Player::haul`
BACK_BRAKE = 8.0


def hauling():
    """Pulling at something with the hook: it flies from her left wrist, and then both hands are on the rope. Right foot and right hand
    in front, the left one at the hip where the rope comes out of the launcher."""
    grip = dict(hands="root")
    front = dict(Re=(0.9, -0.7, -0.3), Rg=(-0.35, -0.25, 0.9, -0.8, 0.35, -0.3))
    rear = dict(Le=(0.9, 0.1, -0.9), Lg=(-0.45, -0.15, 0.88, -0.75, -0.5, -0.35))
    feet = dict(Rf=(0.10, 0, 0.27, 0, 10), Lf=(0.13, 0, -0.30, 10, 50))
    # The hook leaves: the whole left side goes along with it.
    swing = pose(hip=(0.01, -0.06, -0.04), hr=(26, 2, 0), sp=(2, 10, 0), hd=(2, -14, 0), Lh=(0.20, 1.20, 0.02), Le=(0.8, -0.2, -0.8), Rh=(0.20, 1.10, 0.30),
                 Re=(0.9, -0.7, -0.3), **feet)
    throw = pose(hip=(0, -0.09, 0.10), hr=(-20, 14, 0), sp=(6, -8, 0), hd=(0, 6, 0), Lh=(0.02, 1.42, 0.60), Le=(0.7, -0.8, 0), Lg=(-0.05, 0.1, 1, 0, -1, 0),
                 Rh=(0.24, 1.10, 0.06), Re=(0.8, -0.3, -0.8), **feet)
    take = pose(hip=(0.01, -0.13, 0.03), hr=(10, 8, 0), sp=(6, 0, 0), hd=(2, 0, 0), Rh=(-0.02, 1.27, 0.50), Lh=(0.08, 1.16, 0.30), **front, **rear, **feet)
    taut = pose(hip=(0.02, -0.19, -0.10), hr=(30, -6, 0), sp=(2, 2, 0), hd=(6, -8, 0), Rh=(-0.02, 1.16, 0.42), Lh=(0.17, 0.98, -0.02), **front, **rear, **feet)
    clip(
        "haul_throw",
        keyed([(0, swing), (0.07, throw), (0.15, pose(throw, hip=(0, -0.10, 0.11), Rh=(0.17, 1.17, 0.22), Re=(0.85, -0.5, -0.5))), (0.25, take), (0.34, taut), (0.60, pose(taut, hip=(0.02, -0.20, -0.11)))], lag={"n": 0.02}, **grip),
        quick=True,
    )
    # A pull: she reaches along the rope and sinks in, and then legs, back and arms go at once, one after the other.
    reach = pose(taut, hip=(0.01, -0.20, 0.03), hr=(22, 16, 0), sp=(10, -4, 0), hd=(8, 0, 0), Rh=(-0.03, 1.20, 0.56), Lh=(0.12, 1.06, 0.16))
    legs = pose(taut, hip=(0.03, -0.24, -0.18), hr=(32, -12, 0), sp=(8, -4, 0), hd=(6, -6, 0), Rh=(-0.02, 1.12, 0.40), Lh=(0.17, 0.96, 0.02), Rf=(0.10, 0, 0.27, -10, 10))
    lean = pose(taut, hip=(0.05, -0.27, -0.38), hr=(42, -30, -4), sp=(-8, 8, 0), hd=(-4, -18, 6), Rh=(0.02, 1.02, 0.14), Lh=(0.27, 0.92, -0.30), Rf=(0.10, 0, 0.27, -20, 10),
                Lf=(0.13, 0, -0.30, 0, 56))
    rest = pose(taut, hip=(0.03, -0.22, -0.16), hr=(32, -10, 0))
    times_ = (0.07, 0.13, 0.22, 0.32, 0.62)
    clip("haul_1", keyed([(0, taut), *zip(times_, (reach, legs, lean, pose(lean, hip=(0.05, -0.26, -0.36)), rest))], lag={"n": 0.02, "a": 0.015}, **grip), quick=True)
    # The next one comes from further below, with her face turned away from the strain.
    low = pose(lean, hip=(0.06, -0.36, -0.44), hr=(54, -36, -8), sp=(-10, 12, 4), hd=(6, 26, 10), Rh=(0.02, 0.94, 0.06), Lh=(0.30, 0.84, -0.40), Lf=(0.14, 0, -0.34, 0, 62))
    clip("haul_2", keyed([(0, rest), *zip(times_, (pose(reach, hip=(0.01, -0.25, 0.0)), pose(legs, hip=(0.03, -0.31, -0.20)), low, pose(low, hip=(0.06, -0.35, -0.42)), rest))],
                         lag={"n": 0.02, "a": 0.015}, **grip), quick=True)
    # It gives way: her weight has nothing to hang on to any more. Two steps back, arms out, and she stands.
    T = times(0.62)
    stop = BACK / BACK_BRAKE
    way = BACK * np.minimum(T, stop) - 0.5 * BACK_BRAKE * np.minimum(T, stop) ** 2
    whole = BACK * stop / 2
    ease = lambda a, b: (lambda e: e * e * (3 - 2 * e))(np.clip((T - a) / (b - a), 0, 1))
    planted = lambda z: z - (whole - way)
    # The front foot goes back first and takes her weight, and the other one steps behind it.
    right = (0.27 + way) * (1 - ease(0.02, 0.17)) + planted(-0.24) * ease(0.02, 0.17)
    left = (-0.30 + way) * (1 - ease(0.17, 0.34)) + planted(0.13) * ease(0.17, 0.34)
    lift = lambda a, b, h: h * np.sin(np.pi * np.clip((T - a) / (b - a), 0, 1))
    fly = pose(hip=(0.04, -0.13, -0.30), hr=(34, -26, -2), sp=(-10, 6, 0), hd=(14, -14, 0), Rh=(0.24, 1.52, 0.30), Re=(1, -0.3, -0.4), Lh=(0.42, 1.24, -0.22), Le=(0.6, 0.2, -1))
    catch = pose(hip=(-0.02, -0.22, -0.16), hr=(8, 4, 2), sp=(10, 4, 0), hd=(0, -4, 0), Rh=(0.42, 1.28, 0.16), Re=(0.7, -0.5, -0.6), Lh=(0.40, 1.12, 0.14), Le=(0.7, -0.4, -0.7))
    stand = pose(hip=(-0.01, -0.06, -0.02), hr=(-6, 5, 0), sp=(2, 4, 0), Rh=(0.24, 0.98, 0.14), Re=(0.5, -0.5, -0.8), Lh=(0.25, 0.97, 0.16), Le=(0.5, -0.5, -0.8))
    over = {"Rfz": right, "Lfz": left, "Rfy": lift(0.02, 0.17, 0.12), "Lfy": lift(0.17, 0.34, 0.10), "Rfx": 0.10 - 0.03 * ease(0.02, 0.17), "Lfx": 0.14 - 0.06 * ease(0.17, 0.34),
            "Rfp": 22 * lift(0.02, 0.17, 1) + 12 * ease(0.17, 0.30), "Lfp": 30 * lift(0.17, 0.34, 1), "Rfw": 10 + 8 * ease(0.02, 0.17), "Lfw": 50 - 42 * ease(0.17, 0.34)}
    clip("haul_release", keyed([(0, low), (0.07, fly), (0.16, pose(fly, hip=(0.01, -0.13, -0.28), Rh=(0.38, 1.56, 0.20), Lh=(0.48, 1.34, -0.10))), (0.30, catch), (0.46, pose(catch, hip=(-0.01, -0.13, -0.08))), (0.62, stand)],
                               lag={"n": 0.03}, over=over, **grip), quick=True)


def main():
    check_rig()
    build()
    check_ankles()
    OUT.mkdir(parents=True, exist_ok=True)
    size = pack(OUT / "clips.bin")
    print(f"{len(CLIPS)} clips, {sum(len(c['hips']) for c in CLIPS.values()) / FPS:.1f} s, {size} bytes")


def check_rig():
    """The clips only fit a body with these proportions: warn when the character has changed."""
    path = ROOT / "assets/kaia/kaia.bin"
    if not path.exists():
        return
    data = path.read_bytes()
    count = struct.unpack_from("<8I", data, 4)[1]
    at = 36
    for _ in range(count):
        n = data[at]
        name = data[at + 1 : at + 1 + n].decode()
        pos = struct.unpack_from("<3f", data, at + 3 + n)
        at += 15 + n
        if name in B and np.abs(REST[B[name]] - pos).max() > 0.003:
            print(f"warning: {name} rests at {np.round(pos, 4)}, clips expect {REST[B[name]]}")


def build():
    standing()
    locomotion()
    airborne()
    hanging()
    climbing()
    swinging()
    working()
    fighting()
    agility()
    brawl()
    lounging()
    hauling()
    bedding()


def pack(path):
    """'RDA1', u32 header size, JSON header, then i16 frames: hips (1/8000 m) and 22 quaternions (1/32767)."""
    head = dict(
        fps=FPS,
        ledge=HANG,
        offset=OFFSET.round(5).tolist(),
        hull=[h.round(4).tolist() for h in HULL],
        clips=[dict(name=n, frames=len(c["hips"]), looped=c["loop"], speed=c["speed"], duty=c["duty"]) for n, c in CLIPS.items()],
    )
    text = json.dumps(head, separators=(",", ":")).encode()
    text += b" " * (-len(text) % 4)
    body = b""
    for c in CLIPS.values():
        hips = np.clip(c["hips"] * 8000, -32767, 32767).round()
        rot = (c["rot"].reshape(len(hips), -1) * 32767).round()
        body += np.concatenate([hips, rot], 1).astype("<i2").tobytes()
    data = b"RDA1" + struct.pack("<I", len(text)) + text + body
    path.write_bytes(data)
    return len(data)


if __name__ == "__main__":
    main()
