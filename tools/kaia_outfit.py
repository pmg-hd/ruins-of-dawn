"""Retopologise the dressed Meshy sculpt and fit it to Kaia's animation skeleton.

Only the offline builder uses SciPy, PyMeshLab and xatlas. Nothing from
the 8K source atlas, the sculpt's head or its fused fingers goes to the engine
directly. Source space is metres along +Y, facing +Z, with the origin at the waist.
"""
import io
import json
import struct

import numpy as np
import pymeshlab
from PIL import Image
from scipy import ndimage, sparse
from scipy.spatial import cKDTree
import xatlas

SOURCE = 'meshy-f3aea7be.glb'
BODY_TRIANGLES = 18400
SIZE = 2048


def read_sculpt(path):
    """Read the single indexed primitive of the textured export (no node transforms)."""
    data = path.read_bytes()
    magic, version, _, length = struct.unpack_from('<4s3I', data)
    if magic != b'glTF' or version != 2:
        raise ValueError('Expected the GLB 2.0 export of ' + SOURCE)
    doc = json.loads(data[20:20 + length])
    blob = memoryview(data)[28 + length:]

    def buffer(index):
        view = doc['bufferViews'][index]
        start = view.get('byteOffset', 0)
        return blob[start:start + view['byteLength']]

    def accessor(index):
        a = doc['accessors'][index]
        dtype = {5126: '<f4', 5125: '<u4', 5123: '<u2'}[a['componentType']]
        return np.frombuffer(buffer(a['bufferView']), dtype, offset=a.get('byteOffset', 0)).reshape(a['count'], -1)

    prim = doc['meshes'][0]['primitives'][0]
    pos, uv = [accessor(prim['attributes'][key]) for key in ('POSITION', 'TEXCOORD_0')]
    tri = accessor(prim['indices']).reshape(-1, 3)
    if len(tri) != 1281844 or len(pos) != 720164:
        raise ValueError('Use the original high-detail Meshy GLB, task 01a2cb76-2b25-70b3-ad25-e281f3aea7be')
    pbr = doc['materials'][prim['material']]['pbrMetallicRoughness']
    source = doc['textures'][pbr['baseColorTexture']['index']]['source']
    image = Image.open(io.BytesIO(buffer(doc['images'][source]['bufferView'])))
    return pos, uv, tri, np.asarray(image.convert('RGB'))


def components(size, tri):
    edges = sparse.coo_matrix((np.ones(tri.size, 'u1'), (tri.ravel(), tri[:, [1, 2, 0]].ravel())), (size, size))
    return sparse.csgraph.connected_components(edges, directed=False)[1]


def body(pos, uv, tri):
    # Cut through the choker and both cuffs. The back locks pass very close
    # to the shoulders. Connectivity, rather than colour, separates them cleanly.
    x, y = np.abs(pos[:, 0]), pos[:, 1]
    wrist = (x > .197) & (y > -.012) & (y < .052 + .30 * (x - .24))
    tri = tri[((y < .584) & ~wrist)[tri].all(1)]
    # Weld the many UV seams for simplification. Keep per-corner UVs for baking.
    xyz, indices = np.unique(pos, axis=0, return_inverse=True)
    faces = indices.ravel()[tri]
    label = components(len(xyz), faces)
    keep = label[faces[:, 0]] == np.bincount(label).argmax()
    used, ids = np.unique(faces[keep], return_inverse=True)
    return xyz[used], ids.reshape(-1, 3), uv[tri[keep]]


def simplify(pos, tri):
    # Preserve the tunnels in the boots and the openings at the collar and
    # cuffs. In particular, avoid welding the elbows to nearby leather pouches.
    meshes = pymeshlab.MeshSet()
    meshes.add_mesh(pymeshlab.Mesh(vertex_matrix=pos.astype(float), face_matrix=tri.astype('i4')))
    meshes.meshing_decimation_quadric_edge_collapse(
        targetfacenum=BODY_TRIANGLES, preservetopology=True, preservenormal=True, qualitythr=.24,
        optimalplacement=True, autoclean=True, preserveboundary=False, planarquadric=False)
    topology = meshes.get_topological_measures()
    if (not topology['is_mesh_two_manifold'] or topology['connected_components_number'] != 1
            or topology['number_holes'] != 3 or topology['faces_number'] > BODY_TRIANGLES):
        raise ValueError(f'Invalid garment reduction: {topology}')
    xyz = meshes.current_mesh().vertex_matrix().astype('f4')
    faces = meshes.current_mesh().face_matrix().astype('u4')
    atlas = xatlas.Atlas()
    atlas.add_mesh(xyz, faces)
    packing = xatlas.PackOptions()
    packing.resolution = SIZE
    packing.padding = 6
    charts = xatlas.ChartOptions()
    charts.max_iterations = 2
    atlas.generate(chart_options=charts, pack_options=packing)
    remap, faces, uv = atlas[0]
    return xyz[remap], faces, uv


def project(points, tree, corners, texcoords, image):
    """Find the nearest source triangle and sample *its* UV chart, even at a seam."""
    dot = lambda a, b: np.einsum('...i,...i->...', a, b)
    candidates = tree.query(points, k=8, workers=4)[1]
    a, b, c = np.moveaxis(corners[candidates], 2, 0)
    e, f, d = b - a, c - a, points[:, None] - a
    ee, ef, ff, de, df = dot(e, e), dot(e, f), dot(f, f), dot(d, e), dot(d, f)
    det = np.maximum(ee * ff - ef * ef, 1e-24)
    u = np.clip((ff * de - ef * df) / det, 0, 1)
    v = np.clip((ee * df - ef * de) / det, 0, 1)
    scale = np.maximum(u + v, 1)
    u, v = u / scale, v / scale
    gap = d - e * u[..., None] - f * v[..., None]
    best = np.arange(len(points)), dot(gap, gap).argmin(1)
    u, v = u[best], v[best]
    weights = np.stack([1 - u - v, u, v], 1)
    uv = np.einsum('ij,ijk->ik', weights, texcoords[candidates[best]])
    xy = (uv * image.shape[1::-1] - .5).T[::-1]
    return np.stack([ndimage.map_coordinates(image[..., k], xy, order=1, mode='nearest') for k in range(3)], 1)


def transfer(pos, tri, uv, image, samples):
    """Bake the sculpt in small batches so the tool also works on modest machines."""
    corners = pos[tri]
    tree = cKDTree(corners.mean(1))
    out = np.empty((len(samples), 3), dtype='u1')
    for i in range(0, len(samples), 32768):
        batch = slice(i, i + 32768)
        out[batch] = project(samples[batch], tree, corners, uv, image)
    return out


def bake_sculpt(path, raster):
    xyz, uv, faces, image = read_sculpt(path)
    source = body(xyz, uv, faces)
    pos, tri, uv = simplify(*source[:2])
    # Bake the arm mask as an extra coordinate. In the original A-pose the
    # inside of each arm lies millimetres from the side seam of the top.
    samples, seen = raster(np.column_stack([pos, arm_mask(pos, tri)]), tri, uv, SIZE)
    samples = samples.astype('f4')
    texels = transfer(*source, image, samples[seen, :3])
    return pos, tri, uv, samples, seen, texels


def tailoring(p, arm, colours):
    """Repair painted-through details in the sculpt, in metres rather than UV.
    The right armband, collar and compass are fitted separately in real relief."""
    x, y, z = p.T
    ax = np.abs(x)
    c = colours.astype('f4')
    peach = np.array((254, 204, 180))
    # Remove the remains of the painted armband and the grey elbow creases.
    upper = (arm > .21) & (y > .214) & (y < .552)
    neck = (y > .565) & (ax < .052)
    pendant = (y > .504) & (ax < .024) & (z > .02)
    c[upper | neck | pendant] = peach
    c[(arm > .9) & (y < .074)] = (48, 42, 40)
    c[(arm > .9) & (y >= .074) & (y < .130)] = peach
    # Carry the hem around the ribcage without painting across the armpit.
    side = (y > .343) & (y < .47) & (ax > .074) & (z < .086) & (arm < .4)
    edge = profile(z, (-.024, .391), (.0, .389), (.046, .385), (.070, .395), (.086, .414))
    edge -= .054 * arm
    fold = (.98 - .33 * smooth(.005, .001, np.abs(y - edge)) + .07 * smooth(.006, .0, np.abs(y - edge + .006)))
    dyed = np.array((103, 99, 79)) * fold[:, None]
    patch = peach + (dyed - peach) * smooth(edge + .001, edge - .001, y)[:, None]
    blend = smooth(.074, .086, ax) * smooth(.086, .067, z) * smooth(.343, .367, y)
    c[side] += (patch[side] - c[side]) * blend[side, None]
    # A dark line of leather, a softened highlight along the centre and a rolled hem.
    def strap(distance, half, zone, tone):
        d = np.abs(distance)
        t = smooth(half + .0008, half - .0008, d)
        shade = .60 + .40 * smooth(half, half - .0038, d)
        shade += .12 * smooth(.0015, 0, np.abs(d - half + .0035))
        c[zone] += ((np.array(tone) * shade[zone, None] - c[zone]) * t[zone, None])
    # Cross over the shoulder blades. The crossing sits just below the collar.
    back = (z < .006) & (y > .382) & (y < .58) & (ax < .1)
    c[back & (y > .394)] = peach
    for side in (1, -1):
        strap(x + side * (.531 - y) * .57, .013, back, (91, 86, 65))
    # Front straps follow the sculpted ridges, ending in the existing buckles.
    path = profile(y, (.511, .084), (.535, .071), (.557, .059), (.583, .041))
    path += np.sign(x) * .0025
    front = (z > .017) & (y > .515) & (ax < .105)
    c[front] = peach
    strap(ax - path, .011, front, (77, 66, 52))
    # Clean the stray duplicate of the holster on the inside of her right thigh.
    inside = (x < 0) & (x > -.057) & (y > -.15) & (y < -.028)
    c[inside] = peach
    strap(y + .112 - .22 * ax - .013 * smooth(-.015, .087, z), .015, inside, (58, 46, 42))
    # Remove the two painted strap shadows at the side seams. Continue
    # the rolled hem around the hip, just below the utility pouches.
    shorts = (arm < .1) & (ax > .142) & (z > .019) & (z < .085) & (y > .026) & (y < .138)
    shorts &= (z < .069) | (y < .074) | (c[:, 0] > 78)
    hem = .041 + .016 * smooth(.006, .056, z)
    repaired = np.array((98, 94, 74)) * (1 + .06 * smooth(hem, hem - .006, y))[:, None]
    cover = smooth(.019, .034, z) * smooth(.085, .073, z) * smooth(.138, .119, y) * smooth(hem - .012, hem - .004, y)
    c[shorts] += (repaired[shorts] - c[shorts]) * cover[shorts, None]
    strap(z - .052 + .075 * (y - .034), .0028, shorts & (y > .033), (89, 84, 68))
    strap(y - hem, .0019, shorts, (90, 84, 69))
    c[(x < -.127) & (x > -.185) & (y < -.107) & (y > -.159) & (z > .031) & (z < .059)] = peach
    # No bare skin in the leather around the tops of the boots.
    c[(y < -.674) & (y > -.749) & (c[:, 0] - c[:, 2] > 47) & (c[:, 0] > 183)] = (92, 69, 52)
    return c


def fabric(samples, seen, texels):
    """Albedo and a material index in alpha. The shader uses it for the dry
    shading ramp and for the different response of cotton, leather and steel."""
    p, arm = samples[seen, :3], samples[seen, 3]
    x, y, z = p.T
    c = tailoring(p, arm, texels)
    r, g, b = c.T
    skin = smooth(154, 220, r) * smooth(18, 35, r - b)
    olive = smooth(13, 4, r - g) * smooth(3, 16, g - b) * smooth(58, 90, g)
    cotton = olive * ((y > .27) | ((y > -.035) & (y < .17)))
    steel = smooth(112, 166, b) * smooth(48, 17, r - b)
    # Warm reflected light at the knee, elbow and ankle. Preserve painted seams,
    # buckles and laces instead of baking the lighting of the capture.
    blush = np.exp(-((y + .34) / .052) ** 2) * smooth(.02, .09, z)
    blush += np.exp(-((y - .303) / .048) ** 2) * smooth(.11, .158, np.abs(x))
    flesh = c * [1, 1.067, 1.106] - blush[:, None] * [1, 13, 10]
    leather = c * [1.11, 1.11, 1.15] + [3, 3, 5]
    cloth = c * [1.12, 1.17, 1.08]
    cloth += (1.35 * np.sin(1250 * (x + z)) * np.sin(1420 * y))[:, None]
    dyed = leather + (cloth - leather) * cotton[:, None]
    dyed += (flesh - dyed) * skin[:, None]
    dyed += (c * [1.02, 1.06, 1.11] - dyed) * steel[:, None]
    # Discrete mask levels, with enough space between them for mipmap filtering.
    index = np.select([skin > .52, steel > .5, cotton > .38], [255, 12, 170], default=85)
    pixels = np.zeros((*seen.shape, 4), dtype='u1')
    pixels[seen, :3] = dyed.clip(0, 255).round().astype('u1')
    pixels[seen, 3] = index
    # Gutter around each chart. A single nearest texel lookup also covers corners.
    distance, nearest = ndimage.distance_transform_edt(~seen, return_indices=True)
    margin = (~seen) & (distance <= 10)
    pixels[margin] = pixels[nearest[0, margin], nearest[1, margin]]
    return indexed_atlas(pixels)


def indexed_atlas(pixels):
    """Allocate colours per material so small silver details survive palette
    reduction. The PNG decoder expands the palette to sRGB plus the exact mask."""
    rgb = np.zeros((256, 3), dtype='u1')
    alpha = np.zeros(256, dtype='u1')
    ids = np.zeros(pixels.shape[:2], dtype='u1')
    base = 1
    for material, count in [(12, 28), (85, 94), (170, 60), (255, 73)]:
        where = pixels[..., 3] == material
        samples = pixels[where, :3]
        # Pack rows only for the offline colour search.
        pad = -len(samples) % 1024
        grid = np.pad(samples, ((0, pad), (0, 0)), mode='edge').reshape(-1, 1024, 3)
        pal = Image.fromarray(grid).quantize(colors=count, dither=Image.Dither.NONE)
        rgb[base:base + count] = np.asarray(pal.getpalette()).reshape(-1, 3)[:count]
        alpha[base:base + count] = material
        ids[where] = np.asarray(pal).ravel()[:len(samples)] + base
        base += count
    atlas = Image.fromarray(ids)
    atlas.putpalette(rgb.tobytes())
    atlas.info['transparency'] = alpha.tobytes()
    return atlas


def smooth(lo, hi, x):
    t = np.clip((x - lo) / (hi - lo), 0, 1)
    return t * t * (3 - 2 * t)


def profile(y, *stops):
    return np.interp(y, *np.array(stops).T)


def arm_mask(p, tri):
    """The arm almost touches the ribs. Spread the deltoid weights along
    the welded surface, never across the air gap below the armpit."""
    xyz, inv = np.unique(p, axis=0, return_inverse=True)
    inv = inv.ravel()
    faces = inv[tri]
    x, y, z = xyz.T
    x = np.abs(x)
    low = faces[(y[faces] < .382).all(1)]
    labels = components(len(x), low)
    arm = np.isin(labels, labels[[xyz[:, 0].argmin(), xyz[:, 0].argmax()]])
    inside = (x < .079) | (z > .068) | (y > .553)
    outside = (x > .156) & (y < .485)
    fixed = (y < .378) | inside | outside
    w = np.where(y < .378, arm, np.where(fixed, outside & ~inside, smooth(.094, .163, x))).astype(float)
    a, b = faces.ravel(), faces[:, [1, 2, 0]].ravel()
    edges = sparse.csr_matrix((1 / np.maximum(.004, np.linalg.norm(xyz[a] - xyz[b], axis=1)), (a, b)), shape=(len(x), len(x)))
    edges = edges + edges.T
    total = np.maximum(1.e-6, edges @ np.ones(len(x)))
    for _ in range(45):
        w = np.where(fixed, w, (edges @ w) / total)
    return smooth(.07, .94, w[inv])


def shoulders(p, q, tri, arm):
    """Round the armpit after opening the arms, keeping the straps in place.
    This is done on welded positions to keep neighbouring UV islands together."""
    xyz, first, inv = np.unique(p, axis=0, return_index=True, return_inverse=True)
    inv = inv.ravel()
    rest = q[first].copy()
    x, y, z = xyz.T
    a = np.abs(rest[:, 0])
    blend = smooth(.08, .118, np.abs(x)) * smooth(.30, .372, y) * smooth(.56, .487, y) * smooth(.095, .043, z)
    rest[:, 1] += np.maximum(1.307 - rest[:, 1], 0) * smooth(.088, .141, a) * blend
    i, j = inv[tri].ravel(), inv[tri[:, [1, 2, 0]]].ravel()
    adj = sparse.csr_matrix((np.ones(len(i)), (i, j)), shape=(len(x), len(x)))
    adj = adj + adj.T
    degree = np.maximum(1, adj @ np.ones(len(x)))[:, None]
    for _ in range(7):
        rest += (adj @ rest / degree - rest) * (.54 * blend[:, None])
    q[:] = rest[inv]
    arm[:] = arm + (smooth(.088, .174, np.abs(q[:, 0])) - arm) * blend[inv]


def fit(rig, p, tri):
    """Fit the sculpt to the bind pose used by the clips, grip IK and foot locks.
    Measurements below are source landmarks, before straightening the limbs."""
    x, y, z = p.astype(float).T
    ax, sign = np.abs(x), np.sign(x)
    arm = arm_mask(p, tri)
    # Keep each boot under its ankle, rather than scaling the wide sculpt stance.
    floor = rig.at('leftFoot')
    knee = rig.at('leftLowerLeg')
    thigh = rig.at('leftUpperLeg')
    hip = rig.at('hips')
    h = profile(y, (-.95, 0), (-.79, floor[1]), (-.65, .254), (-.344, knee[1]),
                (-.015, .866), (.075, thigh[1]), (.12, hip[1]), (.23, 1.085),
                (.319, 1.172), (.412, 1.255), (.519, 1.35), (.584, 1.406))
    h = np.maximum(h, 0)
    shift = profile(y, (-.95, floor[0] - .143 * .84), (-.65, -.069), (-.45, -.058),
                    (-.344, knee[0] - .104 * .84), (-.16, -.016), (-.04, -.004), (.025, 0))
    scale = profile(y, (-.6, .84), (-.22, .86), (.08, .88), (.22, .94), (.32, .89), (.52, .85))
    # The leather holster on the right is part of the sculpt. Avoid a centre seam
    # at the inseam while drawing the legs in.
    u = (ax * scale + shift * smooth(.0, .07, ax)) * sign + hip[0]
    d = profile(y, (-.95, -.043), (-.67, -.051), (-.49, -.052), (-.34, -.043),
                (-.08, -.050), (.04, -.044), (.25, -.032), (.45, -.043), (.575, -.029))
    d += .025 * smooth(.33, .5, y) * smooth(.067, .14, ax)
    depth = z * .886 + d
    # A slightly crowned tread. A flat scanned sole catches on an outside
    # corner when the dancer pivots. Roll over the ball and leave the arch.
    across = (np.abs(u - hip[0]) - floor[0]) / .045
    tread = .0038 * np.minimum(across ** 2, 1.0)
    tread += .007 * smooth(.086, .139, depth) + .002 * smooth(-.06, -.094, depth)
    h += smooth(.032, .004, h) * (tread - np.minimum(h, .0015))
    # Straighten both segments around the elbow. The normal to the original
    # arm axis becomes +Y. The glove seam ends inside the leather cuff.
    shoulder, elbow, hand = (rig.at('left' + k) for k in ('UpperArm', 'LowerArm', 'Hand'))
    a, b, c = np.array([[.134, .514, .008], [.158, .297, -.002], [.242, .049, .036]])
    def segment(start, end, j, k):
        dx, dy, dz = end - start
        at = ((ax - start[0]) * dx + (y - start[1]) * dy) / (dx * dx + dy * dy)
        side = (dx * (y - start[1]) - dy * (ax - start[0])) / np.hypot(dx, dy)
        return np.stack([sign * (j[0] - hip[0] + at * (k[0] - j[0])) + hip[0],
                         j[1] + at * (k[1] - j[1]) + side * .89,
                         j[2] + at * (k[2] - j[2]) + (z - start[2] - at * dz) * .87], 1)
    upper, lower = segment(a, b, shoulder, elbow), segment(b, c, elbow, hand)
    bent = smooth(.353, .238, y)
    straight = upper + (lower - upper) * bent[:, None]
    trunk = np.stack([u, h, depth], 1)
    q = trunk + (straight - trunk) * arm[:, None]
    # The scan has a small built-in pouch. Narrow it into a backing pad
    # under the rigid case so its edges do not stick out during a kick.
    pad = smooth(-.009, -.025, y) * smooth(-.17, -.144, y) * smooth(.032, .061, z)
    q[:, 0] += pad * np.maximum(-x - .177, 0) * .45
    q[:, 2] += pad * smooth(.151, .185, -x) * (.101 + .08 * (y + .05) - z) * .32
    # Compensate for the narrowing of a linear blend midway around the shoulder.
    pivot = np.stack([sign * (shoulder[0] - hip[0]) + hip[0], np.full_like(y, shoulder[1])], 1)
    q[:, :2] += (q[:, :2] - pivot) * (1.55 * arm * (1 - arm))[:, None]
    shoulders(p, q, tri, arm)
    # Smooth out the fused buckle before replacing it with the working strap.
    centre = np.array([1.344, -.004])
    band = smooth(.182, .212, -q[:, 0]) * smooth(.276, .248, -q[:, 0]) * arm
    offset = q[:, 1:] - centre
    radius = np.linalg.norm(offset, axis=1).clip(.001)
    q[:, 1:] += offset * (band * (.034 / radius - 1))[:, None]

    # Smooth envelopes in anatomical coordinates. Keep the buckles and the
    # holster rigid, and bind the halter and the skin under it together.
    weights = np.zeros((len(q), len(rig.names)))
    def add(name, amount):
        weights[:, rig.index[name]] += amount
    body = 1 - arm
    leg = smooth(.093, -.043, y - .039 * smooth(.10, .162, ax))
    # The upper pouches follow the belt. The lower case rotates with her thigh.
    leg *= 1 - smooth(.126, .173, ax) * smooth(.019, .055, y)
    case = smooth(.141, .169, -x) * smooth(.015, -.017, y) * smooth(-.22, -.14, y)
    leg += (1 - leg) * case
    shin = smooth(knee[1] + .071, knee[1] - .066, h + .14 * q[:, 2])
    foot = smooth(.19, .088, h - .34 * (q[:, 2] - floor[2]))
    toes = smooth(.048, .121, q[:, 2]) * smooth(.147, .081, h)
    spine = smooth(.114, .222, y)
    chest = smooth(.187, .325, y)
    ribs = smooth(.289, .404, y)
    neck = smooth(.532, .586, y) * smooth(.106, .045, ax)
    collar = smooth(.413, .54, y) * smooth(.047, .126, ax) * smooth(.10, .039, z)
    bust = (smooth(.075, .165, z) * smooth(.314, .385, y) * smooth(.518, .448, y)
            * smooth(.15, .096, ax) * .92)
    add('hips', body * (1 - leg) * (1 - spine))
    add('spine', body * spine * (1 - chest))
    add('chest', body * chest * (1 - ribs) * (1 - bust))
    add('upperChest', body * ribs * (1 - neck) * (1 - collar) * (1 - bust))
    add('neck', body * neck)
    for name, side in [('left', 1), ('right', -1)]:
        own = (sign == side).astype(float)
        part = own * body
        add(name + 'UpperLeg', part * leg * (1 - shin))
        add(name + 'LowerLeg', part * shin * (1 - foot))
        add(name + 'Foot', part * foot * (1 - toes))
        add(name + 'Toes', part * foot * toes)
        add(name + 'Shoulder', part * collar * (1 - neck))
        add(name + 'UpperArm', own * arm * (1 - bent))
        add(name + 'LowerArm', own * arm * bent)
        add(name + 'Bust', body * bust * smooth(-.024, .024, x * side))
    # Mouths of the two cases. The off hand reaches behind the belt,
    # leaving the left leg clear as in the turnaround.
    rig.add('rightHolster', 'rightUpperLeg', np.array([-.168, .889, .049]))
    rig.add('leftHolster', 'hips', np.array([.068, 1.016, -.128]))
    ids = np.argsort(-weights, axis=1, kind='stable')[:, :4]
    share = np.take_along_axis(weights, ids, axis=1)
    assert np.all(share.sum(1) > .85)
    return q, ids, share / share.sum(1, keepdims=True)
