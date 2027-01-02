"""Adjust Kaia's figure without moving a joint.

To reproduce the shipped proportions, start with the unadjusted sculpt from
docs/Kaia-wardrobe.md. Each run adds to the previous adjustments.

    python tools/kaia_body.py --source target/unadjusted.bin --bust 0.115 --waist 0.035 --seat 17 --out target/body/kaia.bin

`--bust` is the share of the projection in front of the ribs to take off,
`--waist` the width to add at the narrowest point, `--seat` how many
millimetres rounder her behind gets. Topology, UVs, weights,
skeleton and expressions stay as they are. Fit the clothes again afterwards
with tools/kaia_clothes.py --source.
"""
from pathlib import Path
import argparse

import numpy as np

from kaia_clothes import ROOT, DressForm, curve, s, smooth_normals, unit

# Height and distance from the middle of the fullest point, in millimetres.
APEX = (70., 1252.)


def reshape(p, bust, waist):
    """New positions in millimetres for the points `p` of the torso."""
    x, y, z = p.T
    q = p.copy()
    side = np.where(x < 0, -1., 1.)
    u = abs(x)
    # Line of the ribs under the bust, from the underband to the collarbone.
    ribs = curve(y, (1170, 104), (1215, 101), (1260, 92), (1310, 76), (1365, 50), (1400, 34))
    near = (s(1168, 1212, y) * s(1385, 1318, y) * s(150, 112, u) * s(-6, 26, z - ribs))
    depth = np.maximum(0, z - ribs)
    q[:, 2] -= bust * depth * near
    # Take some volume off every direction, or a shorter bust only looks flat.
    # The breastbone is no side of its own: the shift fades out towards it.
    q[:, 0] -= side * .42 * bust * (u - APEX[0]) * near * s(0, 45, u)
    q[:, 1] -= .30 * bust * (y - APEX[1]) * near
    # The ribs and the belt hold still. The flank fills in between them.
    belly = s(1044, 1108, y) * s(1222, 1150, y) * s(150, 120, u)
    q[:, 0] += waist * x * belly
    q[:, 2] += .55 * waist * (z - 42) * belly
    return q


def behind(p, full, dip, soft=5.):
    """Her behind as two round volumes, fullest at 926. No line is drawn between them: a fold is left where they
    meet, and it runs out towards the small of her back with the volumes themselves.

    `full`: how far they come out, `dip`: how deep the fold gets, `soft`: how wide the cloth spans it. Millimetres."""
    x, y, z = p.T
    u = abs(x)
    rear = s(-18, -64, z)
    tall = np.maximum(0, 1 - (abs(y-926) / np.where(y > 926, 78, 70))**2.2)**1.5
    inner = np.clip(1 - (np.sqrt(u*u + soft*soft)-soft) / 56, 0, 1)
    across = np.where(u < 56, np.maximum(0, 1 - inner**2)**.62, s(134, 56, u))
    return p - np.column_stack([0*x, 0*x, rear * tall * (full*across - dip*(1-across)*(u < 56))])


def build(source, out, bust, waist, seat=0.):
    form = DressForm(source)
    v = form.vertices.copy()
    # Everything else hangs from joints that hold still.
    for tri in (form.parts['outfit'],):
        ids, inverse = np.unique(tri, return_inverse=True)
        tri = inverse.reshape(-1, 3)
        old = v['pos'][ids].astype('f8') * 1000
        joints = np.array(list(form.ids))[v['joints'][ids, 0]]
        torso = np.isin(joints, ['hips', 'spine', 'chest', 'upperChest', 'leftBust', 'rightBust'])
        new = np.where(torso[:, None], reshape(old, bust, waist), old)
        if seat:
            trunk = form.arm[ids] < .3
            new = np.where(trunk[:, None], behind(new, seat, .4*seat), new)
        moved = np.linalg.norm(new - old, axis=1) > 1e-4
        turn = smooth_normals(new, tri) - smooth_normals(old, tri)
        v['pos'][ids] = new / 1000
        for field in ('nrm', 'outline'):
            n = unit(v[field][ids] / 32767. + turn)
            v[field][ids[moved]] = np.round(n[moved] * 32767)
        # The skin folds over itself in the armpits, where an outline only leaves dark scratches.
        x, y, z = abs(new[:, 0]), new[:, 1], new[:, 2]
        fold = s(78, 96, x) * s(165, 148, x) * s(1196, 1216, y) * s(1308, 1294, y) * s(-62, -44, z) * s(50, 30, z)
        v['width'][ids] = np.round(np.minimum(v['width'][ids], 65535 * (1 - fold)))
    data = bytearray(source.read_bytes())
    table = v.tobytes()
    data[form.vertex_table:form.vertex_table + len(table)] = table
    out.parent.mkdir(parents=True, exist_ok=True)
    out.write_bytes(data)
    d = np.linalg.norm(v['pos'] - form.vertices['pos'], axis=1) * 1000
    print(f'{out}: {(d > .01).sum()} vertices moved, {d.max():.1f} mm at most')


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--bust', type=float, default=0.)
    parser.add_argument('--waist', type=float, default=0.)
    parser.add_argument('--seat', type=float, default=0.)
    parser.add_argument('--source', type=Path, default=ROOT / 'kaia.bin')
    parser.add_argument('--out', type=Path, required=True)
    a = parser.parse_args()
    build(a.source, a.out, a.bust, a.waist, a.seat)
