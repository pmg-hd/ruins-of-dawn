#!/usr/bin/env python3
"""Builds Kaia (assets/kaia) out of two CC0 VRoid models.

  build_kaia.py --src DIR [--out assets/kaia]     DIR holds Vita.vrm and Sendagaya_Shino.vrm

Vita gives the face, body and boots; Sendagaya Shino gives the long hair. VRM 0 models face -Z and have no joint rotations, so
the rig is a list of joint positions and turning it to +Z is a sign flip. The runtime side is src/character/model.rs.
"""
import argparse, io, json, pathlib, struct
from dataclasses import dataclass, field
import numpy as np
from PIL import Image

FORMAT_VERSION = 2

# ---------------------------------------------------------------- source files

class Vrm:
    COMPONENT = {5120: 'i1', 5121: 'u1', 5122: '<i2', 5123: '<u2', 5125: '<u4', 5126: '<f4'}
    WIDTH = {'SCALAR': 1, 'VEC2': 2, 'VEC3': 3, 'VEC4': 4, 'MAT4': 16}

    def __init__(self, path):
        data = pathlib.Path(path).read_bytes()
        size, = struct.unpack_from('<I', data, 12)
        self.json = json.loads(data[20:20 + size])
        self.blob = memoryview(data)[28 + size:]
        self.nodes = self.json['nodes']
        self.parent = {c: i for i, n in enumerate(self.nodes) for c in n.get('children', [])}
        self.world = [self._world(i) for i in range(len(self.nodes))]
        self.names = [n['name'] for n in self.nodes]
        for h in self.json['extensions']['VRM']['humanoid']['humanBones']: self.names[h['node']] = h['bone']

    def _world(self, i):
        p = np.zeros(3)
        while i is not None:
            p += self.nodes[i].get('translation', (0, 0, 0))
            i = self.parent.get(i)
        return p * (-1, 1, -1)

    def accessor(self, i):
        a = self.json['accessors'][i]
        view = self.json['bufferViews'][a['bufferView']]
        n = self.WIDTH[a['type']]
        start = view.get('byteOffset', 0) + a.get('byteOffset', 0)
        return np.frombuffer(self.blob, self.COMPONENT[a['componentType']], a['count'] * n, start).reshape(-1, n).astype(np.float64)

    def image(self, name):
        for im in self.json['images']:
            if im['name'] == name:
                view = self.json['bufferViews'][im['bufferView']]
                start = view.get('byteOffset', 0)
                return Image.open(io.BytesIO(self.blob[start:start + view['byteLength']])).convert('RGBA')
        raise KeyError(name)

    def rig_joint(self, node, rig, joint_name):
        """Joints the rig does not have lend their weight to the closest ancestor it has."""
        while node is not None:
            if (name := joint_name(self.names[node])) in rig.index: return rig.index[name]
            node = self.parent.get(node)
        return 0

    def mesh(self, mesh, material, rig, joint_name=lambda n: n, offset=0.0):
        """All primitives of `mesh` whose material name contains `material`, with joints remapped to `rig`."""
        m = next(m for m in self.json['meshes'] if m['name'] == mesh)
        prims = [p for p in m['primitives'] if material in self.json['materials'][p['material']]['name']]
        a = prims[0]['attributes']
        skin = next(self.json['skins'][n['skin']] for n in self.nodes if 'mesh' in n and self.json['meshes'][n['mesh']] is m)
        lut = np.array([self.rig_joint(j, rig, joint_name) for j in skin['joints']])
        flip = np.array((-1, 1, -1))
        out = Mesh(self.accessor(a['POSITION']) * flip + offset, self.accessor(a['NORMAL']) * flip, self.accessor(a['TEXCOORD_0']),
                   lut[self.accessor(a['JOINTS_0']).astype(int)], self.accessor(a['WEIGHTS_0']),
                   np.concatenate([self.accessor(p['indices']).astype(int).reshape(-1, 3) for p in prims]))
        for name, t in zip(m['primitives'][0].get('extras', {}).get('targetNames', []), prims[0].get('targets', [])):
            out.morphs[name.split('Fcl_')[-1]] = (self.accessor(t['POSITION']) * flip, self.accessor(t['NORMAL']) * flip)
        return out.compact()

# ---------------------------------------------------------------- rig and mesh

class Rig:
    def __init__(self):
        self.names, self.parent, self.pos, self.index = [], [], [], {}
        self.chains, self.colliders = [], []

    def add(self, name, parent, pos):
        self.index[name] = len(self.names)
        self.names.append(name)
        self.parent.append(self.index[parent] if parent else -1)
        self.pos.append(np.array(pos, float))
        return name

    def at(self, name):
        return self.pos[self.index[name]]

@dataclass
class Chain:
    """Spring strand; see `Chain` in src/character/model.rs for the units."""
    joints: list
    tip: np.ndarray
    stiffness: float
    damping: float
    gravity: float
    radius: float
    air: float
    limit: float

@dataclass
class Mesh:
    pos: np.ndarray
    nrm: np.ndarray
    uv: np.ndarray
    joints: np.ndarray
    weights: np.ndarray
    tri: np.ndarray
    morphs: dict = field(default_factory=dict)
    width: np.ndarray = None    # outline width 0..1
    outline: np.ndarray = None  # smoothed normals

    def compact(self):
        """Drops the vertices no triangle uses."""
        used, tri = np.unique(self.tri, return_inverse=True)
        pick = lambda a: None if a is None else a[used]
        return Mesh(self.pos[used], self.nrm[used], self.uv[used], self.joints[used], self.weights[used], tri.reshape(-1, 3),
                    {k: (p[used], n[used]) for k, (p, n) in self.morphs.items()}, pick(self.width), pick(self.outline))

    def keep(self, faces):
        self.tri = self.tri[faces]
        return self.compact()

    def finish(self, width):
        """Outline normals averaged over coincident vertices, so hard edges and UV seams do not split the hull."""
        self.width = np.broadcast_to(np.asarray(width, float), len(self.pos)).copy()
        a, b, c = (self.pos[self.tri[:, k]] for k in range(3))
        _, group = np.unique(np.round(self.pos, 5), axis=0, return_inverse=True)
        group = group.ravel()
        total = np.zeros((group.max() + 1, 3))
        for p, q, r, k in ((a, b, c, 0), (b, c, a, 1), (c, a, b, 2)):
            u, v = unit(q - p), unit(r - p)
            angle = np.arccos(np.clip((u * v).sum(1), -1, 1))[:, None]
            np.add.at(total, group[self.tri[:, k]], unit(np.cross(u, v)) * angle)
        smooth = total[group]
        flat = np.linalg.norm(smooth, axis=1) < 1e-6
        smooth[flat] = self.nrm[flat]
        self.outline = unit(smooth)
        return self

def unit(v):
    return v / np.maximum(np.linalg.norm(v, axis=-1, keepdims=True), 1e-9)

# ---------------------------------------------------------------- output

MORPHS = {'blink': 'EYE_Close', 'blink_l': 'EYE_Close_L', 'blink_r': 'EYE_Close_R', 'joy': 'ALL_Joy', 'angry': 'ALL_Angry',
          'sorrow': 'ALL_Sorrow', 'surprised': 'ALL_Surprised', 'fun': 'ALL_Fun', 'mouth_a': 'MTH_A', 'mouth_o': 'MTH_O'}

def text(s):
    b = s.encode()
    return struct.pack('<B', len(b)) + b

def snorm(a):
    return np.round(np.clip(a, -1, 1) * 32767).astype('<i2')

def write_model(path, rig, parts):
    base, tris, table = 0, [], []
    for name, m in parts:
        table.append((name, sum(len(t) for t in tris) * 3, len(m.tri) * 3))
        tris.append(m.tri + base)
        base += len(m.pos)
    cat = lambda f: np.concatenate([f(m) for _, m in parts])
    weights = cat(lambda m: m.weights)
    weights /= weights.sum(1, keepdims=True)
    rows = np.zeros(base, np.dtype([('pos', '<f4', 3), ('nrm', '<i2', 3), ('uv', '<f4', 2), ('joints', 'u1', 4), ('weights', '<u2', 4),
                                    ('outline', '<i2', 3), ('width', '<u2')]))
    rows['pos'], rows['nrm'], rows['uv'] = cat(lambda m: m.pos), snorm(unit(cat(lambda m: m.nrm))), cat(lambda m: m.uv)
    rows['joints'], rows['weights'] = cat(lambda m: m.joints), np.round(weights * 65535)
    rows['outline'], rows['width'] = snorm(cat(lambda m: m.outline)), np.round(cat(lambda m: m.width).clip(0, 1) * 65535)

    out = [b'KAIA', struct.pack('<8I', FORMAT_VERSION, len(rig.names), base, sum(len(t) for t in tris) * 3, len(parts), len(MORPHS),
                                len(rig.chains), len(rig.colliders))]
    for n, p, x in zip(rig.names, rig.parent, rig.pos):
        out += [text(n), struct.pack('<h3f', p, *x)]
    out += [rows.tobytes(), np.concatenate(tris).astype('<u4').tobytes()]
    for name, start, count in table:
        out += [text(name), struct.pack('<2I', start, count)]
    for name, source in MORPHS.items():
        out += [text(name), sparse_morph(parts, source)]
    for c in rig.chains:
        ids = [rig.index[j] for j in c.joints]
        out.append(struct.pack(f'<B{len(ids)}B3f6f', len(ids), *ids, *c.tip, c.stiffness, c.damping, c.gravity, c.radius, c.air, c.limit))
    for joint, a, b, radius in rig.colliders:
        out.append(struct.pack('<B7f', rig.index[joint], *a, *b, radius))
    path.write_bytes(b''.join(out))
    print(f'{path}: {base} vertices, {sum(len(t) for t in tris)} triangles, {len(rig.names)} joints')

def sparse_morph(parts, source):
    row = np.dtype([('i', '<u4'), ('pos', '<f4', 3), ('nrm', '<f4', 3)])
    rows, base = [], 0
    for _, m in parts:
        if source in m.morphs:
            p, n = m.morphs[source]
            hit = np.nonzero((np.abs(p) > 1e-6).any(1))[0]
            r = np.zeros(len(hit), row)
            r['i'], r['pos'], r['nrm'] = hit + base, p[hit], n[hit]
            rows.append(r)
        base += len(m.pos)
    rows = np.concatenate(rows)
    return struct.pack('<I', len(rows)) + rows.tobytes()

# ---------------------------------------------------------------- assembly

def body_rig(vita):
    """Humanoid joints and eyes, parents first."""
    rig = Rig()
    wanted = {h['bone'] for h in vita.json['extensions']['VRM']['humanoid']['humanBones']}
    def walk(i, parent):
        name = vita.names[i]
        if name in wanted: parent = rig.add(name, parent, vita.world[i])
        for c in vita.nodes[i].get('children', []): walk(c, parent)
    walk(vita.names.index('hips'), None)
    return rig

def add_hair_joints(rig, shino):
    """Shino's hair chains, moved by the distance between both heads. Returns {old name: new name} and the offset."""
    head = shino.names.index('head')
    offset = rig.at('head') - shino.world[head]
    renamed = {}
    for k, node in enumerate(c for c in shino.nodes[head]['children'] if shino.names[c].startswith('HairJoint')):
        joints, parent = [], 'head'
        while True:
            parent = rig.add(f'hair{k:02d}_{len(joints)}', parent, shino.world[node] + offset)
            renamed[shino.names[node]] = parent
            joints.append(parent)
            if not shino.nodes[node].get('children'): break
            node, = shino.nodes[node]['children']
        rig.chains.append(hair_chain(rig, joints))
    return renamed, offset

def hair_chain(rig, joints):
    points = [rig.at(j) for j in joints]
    tip = points[-1] + unit(points[-1] - points[-2]) * 0.05
    fringe = points[-1][1] > rig.at('head')[1] + 0.02
    if fringe: return Chain(joints, tip, stiffness=420, damping=9, gravity=2, radius=0.01, air=0.5, limit=0.25)
    return Chain(joints, tip, stiffness=70, damping=3.5, gravity=7, radius=0.018, air=1.2, limit=0.8)

def add_colliders(rig):
    at = rig.at
    def capsule(joint, a, b, radius): rig.colliders.append((joint, np.array(a), np.array(b), radius))
    head, chest, hips = at('head'), at('upperChest'), at('hips')
    capsule('head', head + (0, 0.085, 0.02), head + (0, 0.13, -0.005), 0.092)
    capsule('neck', at('neck'), at('neck') + (0, 0.07, 0), 0.05)
    capsule('upperChest', chest + (-0.075, 0.055, -0.005), chest + (0.075, 0.055, -0.005), 0.062)
    capsule('chest', at('chest') + (-0.045, 0.06, 0.015), at('chest') + (0.045, 0.06, 0.015), 0.095)
    capsule('spine', at('spine') + (-0.045, 0.02, 0.01), at('spine') + (0.045, 0.02, 0.01), 0.09)
    capsule('hips', hips + (-0.06, -0.03, -0.01), hips + (0.06, -0.03, -0.01), 0.115)
    for side in ('left', 'right'):
        hip, knee = at(side + 'UpperLeg'), at(side + 'LowerLeg')
        capsule(side + 'UpperLeg', hip, hip + (knee - hip) * 0.85, 0.082)
        shoulder, elbow = at(side + 'UpperArm'), at(side + 'LowerArm')
        capsule(side + 'UpperArm', shoulder, elbow, 0.045)
        capsule(side + 'LowerArm', elbow, at(side + 'Hand'), 0.036)

def build(src, out):
    vita, shino = Vrm(src / 'Vita.vrm'), Vrm(src / 'Sendagaya_Shino.vrm')
    rig = body_rig(vita)
    hair_names, offset = add_hair_joints(rig, shino)
    add_colliders(rig)
    rename = lambda n: hair_names.get(n, n)
    face = lambda part: vita.mesh('Face.baked', part, rig)
    parts = [
        ('skin', vita.mesh('Body.baked', '_Body_', rig).finish(0.6)),
        ('face', face('_Face_').finish(0.3)),
        ('mouth', face('_FaceMouth_').finish(0)),
        ('eye_white', face('_EyeWhite_').finish(0)),
        ('iris', face('_EyeIris_').finish(0)),
        ('scalp', shino.mesh('Body.baked', '_HairBack_', rig, rename, offset).finish(0)),
        ('hair', shino.mesh('Hair001.baked', '_HAIR_01', rig, rename, offset).finish(0.6)),
        ('suit', vita.mesh('Body.baked', '_Tops_', rig).finish(0.8)),
        ('boots', vita.mesh('Body.baked', '_Shoes_', rig).finish(1.0)),
        ('eye_light', face('_EyeHighlight_').finish(0)),
        ('eyeline', face('_FaceEyeline_').finish(0)),
        ('lash', face('_FaceEyelash_').finish(0)),
        ('brow', face('_FaceBrow_').finish(0)),
    ]
    out.mkdir(parents=True, exist_ok=True)
    write_model(out / 'kaia.bin', rig, parts)

if __name__ == '__main__':
    args = argparse.ArgumentParser(description=__doc__)
    args.add_argument('--src', type=pathlib.Path, required=True)
    args.add_argument('--out', type=pathlib.Path, default=pathlib.Path(__file__).parent.parent / 'assets/kaia')
    args = args.parse_args()
    build(args.src, args.out)
