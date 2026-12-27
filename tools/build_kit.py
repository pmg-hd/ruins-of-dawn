#!/usr/bin/env python3
"""Builds assets/kit from the KayKit Dungeon Remastered pack (CC0) and paints the textures of the level.

    python3 tools/build_kit.py PATH_TO/kaykit_dungeon_remastered/Assets

kit.bin: u32 count, then per piece: 32-byte name, u32 vertices, u32 indices, vertices (i16 position * 4096 x3, i8 normal x3,
one spare byte, u16 uv x2, two spare bytes) and u16 indices. Everything else is generated here from noise and simple shapes."""
import json, pathlib, struct, sys
import numpy as np
from PIL import Image, ImageDraw, ImageFilter

OUT = pathlib.Path(__file__).resolve().parent.parent / "assets/kit"
PIECES = {
    "rubble": "rubble_half", "candles": "candle_triple", "barrel": "barrel_large", "barrel_small": "barrel_small", "box": "box_large",
    "crate": "box_small", "trunk": "trunk_medium_A", "chest_gold": "chest_gold", "coins": "coin_stack_medium",
    "stool": "stool", "table": "table_small",
}


# ---------- Geometry ----------
def read_glb(path):
    """Merges every mesh of the file, applying node translations."""
    data = path.read_bytes()
    size = struct.unpack("<I", data[12:16])[0]
    doc, body = json.loads(data[20:20 + size]), data[28 + size:]
    kinds = {5121: np.uint8, 5123: np.uint16, 5125: np.uint32, 5126: np.float32}
    width = {"SCALAR": 1, "VEC2": 2, "VEC3": 3, "VEC4": 4}

    def accessor(i):
        a = doc["accessors"][i]
        view = doc["bufferViews"][a["bufferView"]]
        n, kind = width[a["type"]], np.dtype(kinds[a["componentType"]])
        start = view.get("byteOffset", 0) + a.get("byteOffset", 0)
        stride = view.get("byteStride", n * kind.itemsize)
        rows = np.lib.stride_tricks.as_strided(np.frombuffer(body, np.uint8, offset=start), (a["count"], n * kind.itemsize), (stride, 1))
        return np.frombuffer(rows.tobytes(), kind).reshape(a["count"], n)

    pos, nor, uv, idx, base = [], [], [], [], 0
    for node in doc["nodes"]:
        if "mesh" not in node:
            continue
        for prim in doc["meshes"][node["mesh"]]["primitives"]:
            p = accessor(prim["attributes"]["POSITION"]) + np.array(node.get("translation", [0, 0, 0]), np.float32)
            pos.append(p)
            nor.append(accessor(prim["attributes"]["NORMAL"]))
            uv.append(accessor(prim["attributes"]["TEXCOORD_0"]))
            idx.append(accessor(prim["indices"]).astype(np.uint32).ravel() + base)
            base += len(p)
    return np.concatenate(pos), np.concatenate(nor), np.concatenate(uv), np.concatenate(idx)


def pack_pieces(gltf):
    out = struct.pack("<I", len(PIECES))
    for name, source in sorted(PIECES.items()):
        path = next(p for p in (gltf / f"{source}.gltf.glb", gltf / f"{source}.glb") if p.exists())
        pos, nor, uv, idx = read_glb(path)
        assert len(pos) < 65536 and np.abs(pos).max() < 7.99, name
        v = np.zeros(len(pos), [("p", "<i2", 3), ("n", "i1", 3), ("pad", "u1"), ("uv", "<u2", 2), ("pad2", "<u2")])
        v["p"] = np.round(pos * 4096)
        v["n"] = np.round(nor * 127)
        v["uv"] = np.round(np.clip(uv, 0, 1) * 65535)
        assert v.dtype.itemsize == 16
        out += name.encode().ljust(32, b"\0") + struct.pack("<II", len(pos), len(idx)) + v.tobytes() + idx.astype("<u2").tobytes()
    (OUT / "kit.bin").write_bytes(out)


# ---------- Image helpers ----------
rng = np.random.default_rng(7)


def lerp(a, b, t):
    return a + (b - a) * t


def ramp(t, stops):
    """Colour ramp through evenly spaced RGB stops."""
    t = np.clip(t, 0, 1) * (len(stops) - 1)
    i = np.minimum(t.astype(int), len(stops) - 2)
    s = np.array(stops, float)
    return lerp(s[i], s[i + 1], (t - i)[..., None])


def tile_noise(n, scale, stretch=(1.0, 1.0)):
    """Seamless noise in -1..1 whose features are about `scale` pixels wide."""
    f = np.fft.fft2(rng.standard_normal((n, n)))
    ky, kx = np.meshgrid(np.fft.fftfreq(n), np.fft.fftfreq(n), indexing="ij")
    f *= np.exp(-((kx * stretch[0]) ** 2 + (ky * stretch[1]) ** 2) * (scale * 3.0) ** 2)
    v = np.fft.ifft2(f).real
    return np.clip(v / (np.abs(v).max() * 0.75 + 1e-9), -1, 1)


def save(name, rgb, quality=90):
    img = Image.fromarray((np.clip(rgb, 0, 1) * 255 + 0.5).astype(np.uint8))
    img.save(OUT / name, **({"quality": quality, "subsampling": 0} if name.endswith("jpg") else {"optimize": True}))


def masonry(n, rects, joint, warm, contrast):
    """Paints wrapped rectangles (x, y, w, h in pixels) as hand-cut stones."""
    img = np.zeros((n, n, 3)) + np.array([0.64, 0.7, 0.78])
    yy, xx = np.meshgrid(np.arange(n), np.arange(n), indexing="ij")
    wob = tile_noise(n, 26) * 2.2
    grain, strokes = tile_noise(n, 3), tile_noise(n, 9, (1.0, 0.25))
    for x, y, w, h in rects:
        dx, dy = (xx - x) % n + 0.5, (yy - y) % n + 0.5
        inside = (dx < w) & (dy < h)
        edge = np.minimum(np.minimum(dx, w - dx), np.minimum(dy, h - dy)) + wob
        value, hue = rng.normal(0.0, 0.028) * contrast, rng.uniform(-1, 1)
        body = 0.95 + value - 0.05 * (dy / h) + 0.022 * strokes + 0.014 * grain
        color = body[..., None] * (1 + hue * warm * np.array([1.0, 0.1, -1.0]))
        # Light catches the upper edge, shade gathers at the lower one.
        rim = np.exp(-np.maximum(edge - joint, 0) / 2.4)
        color += (rim * np.where(dy < h * 0.5, 0.055, -0.09))[..., None]
        solid = np.clip((edge - joint) / 1.3, 0, 1)[..., None]
        img = np.where(inside[..., None], lerp(img, color, solid), img)
    return img


def crack(img, n, count, length):
    """Thin dark lines with a light lower lip."""
    layer = Image.new("L", (n * 2, n * 2))
    d = ImageDraw.Draw(layer)
    for _ in range(count):
        p, a = rng.uniform(n * 0.5, n * 1.5, 2), rng.uniform(0, 6.28)
        for k in range(length):
            q = p + np.array([np.cos(a), np.sin(a)]) * rng.uniform(4, 10)
            d.line([tuple(p), tuple(q)], fill=255, width=3 if k < length // 2 else 2)
            p, a = q, a + rng.normal(0, 0.55)
    m = np.asarray(layer.filter(ImageFilter.GaussianBlur(0.7)), float) / 255
    m = m[:n, :n] + m[n:, :n] + m[:n, n:] + m[n:, n:]
    m = np.clip(m, 0, 1)[..., None]
    img = lerp(img, img * np.array([0.7, 0.76, 0.84]), m)
    return img + np.roll(m, (2, 1), (0, 1)) * (1 - m) * 0.05


# ---------- Textures ----------
def stone():
    n, rows, rects = 512, 5, []
    for r in range(rows):
        y0, y1 = round(r * n / rows), round((r + 1) * n / rows)
        widths = rng.uniform(0.7, 1.5, 4)
        cuts = np.round(np.cumsum(widths) / widths.sum() * n).astype(int)
        shift = int(rng.integers(0, n))
        for a, b in zip([0, *cuts[:-1]], cuts):
            rects.append((a + shift, y0, b - a, y1 - y0))
    save("stone.jpg", crack(masonry(n, rects, 1.6, 0.012, 1.0), n, 5, 12))


def paving():
    n, cells = 512, 6
    free, rects = np.ones((cells, cells), bool), []
    shapes = [(2, 2), (2, 1), (1, 2), (1, 1)]
    for y in range(cells):
        for x in range(cells):
            for w, h in [shapes[i] for i in rng.permutation(4)]:
                at = [((y + j) % cells, (x + i) % cells) for j in range(h) for i in range(w)]
                if all(free[c] for c in at):
                    for c in at:
                        free[c] = False
                    s = n / cells
                    rects.append((round(x * s), round(y * s), round(w * s), round(h * s)))
                    break
    save("paving.jpg", crack(masonry(n, rects, 1.8, 0.02, 1.35), n, 6, 10))


def worley(n, cells, squash):
    """Distances to the nearest and second nearest points of a torus, and the index of the nearest."""
    pts = rng.uniform(0, 1, (cells, 2))
    yy, xx = np.meshgrid(np.arange(n) / n, np.arange(n) / n, indexing="ij")
    xx, yy = xx + tile_noise(n, 30) * 0.02, yy + tile_noise(n, 30) * 0.02
    best, second, idx = np.full((n, n), 9.0), np.full((n, n), 9.0), np.zeros((n, n), int)
    for i, (px, py) in enumerate(pts):
        dx, dy = np.abs(xx - px) % 1, np.abs(yy - py) % 1
        d = np.hypot(np.minimum(dx, 1 - dx) * squash, np.minimum(dy, 1 - dy))
        closer = d < best
        second = np.where(closer, best, np.minimum(second, d))
        idx, best = np.where(closer, i, idx), np.where(closer, d, best)
    return best, second, idx


def rock():
    """Cliff: broad chiselled planes and a few beds, flat colours with crisp lit edges."""
    n = 512
    y = np.arange(n)[:, None] / n
    a, b, idx = worley(n, 30, 1.5)
    c, d, small = worley(n, 110, 1.5)
    plane = rng.normal(0, 0.5, 30)[idx] + a / a.max() * rng.uniform(-0.8, 0.8, 30)[idx]
    plane += 0.35 * rng.normal(0, 0.5, 120)[small]
    beds = np.sin((y + 0.03 * tile_noise(n, 40)) * 2 * np.pi * 3)
    tone = 0.62 + 0.13 * plane + 0.05 * beds + 0.05 * tile_noise(n, 6, (1.0, 0.5))
    img = ramp(tone, [(0.56, 0.57, 0.66), (0.72, 0.71, 0.73), (0.85, 0.81, 0.76), (0.94, 0.9, 0.83), (1.0, 0.97, 0.92)])
    for near, second, wide, power in ((a, b, 0.012, 0.12), (c, d, 0.006, 0.045)):
        gap = np.exp(-(((second - near) / wide) ** 2))[..., None]
        img = img * (1 - power * gap * np.array([1.0, 0.92, 0.78])) + np.roll(gap, (3, 2), (0, 1)) * (1 - gap) * power * 0.7
    save("rock.jpg", crack(img, n, 4, 14))


def ground():
    n = 512
    v = 0.92 + 0.045 * tile_noise(n, 60) + 0.035 * tile_noise(n, 16)
    dabs = tile_noise(n, 4, (1.0, 0.45))
    v += np.where(dabs > 0.32, 0.05, 0) - np.where(dabs < -0.36, 0.05, 0)
    hue = tile_noise(n, 40)[..., None] * np.array([0.04, 0.0, -0.05])
    save("ground.jpg", v[..., None] * (1 + hue))


def gold():
    n = 256
    v = 0.86 + 0.07 * tile_noise(n, 7, (0.12, 1.0)) + 0.05 * tile_noise(n, 40)
    rgb = ramp(v, [(0.6, 0.44, 0.26), (0.82, 0.66, 0.42), (0.97, 0.85, 0.6), (1.0, 0.95, 0.78)])
    save("gold.jpg", rgb)


def wood():
    n = 256
    v = 0.5 + 0.3 * tile_noise(n, 3, (1.0, 9.0)) + 0.16 * tile_noise(n, 8, (1.0, 4.0))
    save("wood.jpg", ramp(v, [(0.4, 0.3, 0.27), (0.62, 0.49, 0.42), (0.78, 0.65, 0.55)]))


def frieze():
    """Golden band: rising suns between running waves. Tiles horizontally, four times as long as tall."""
    s, w, h = 4, 512, 128
    img = Image.new("L", (w * s, h * s))
    d = ImageDraw.Draw(img)
    line = lambda pts, t: d.line([(x * s, y * s) for x, y in pts], fill=255, width=int(t * s), joint="curve")
    for y in (9, 119):
        line([(0, y), (w, y)], 4)
    for k in range(2):
        cx = 64 + k * 256
        for a in np.linspace(0, np.pi, 9):
            c, r1 = np.array([np.cos(a), -np.sin(a)]), 62 if round(a / np.pi * 8) % 2 == 0 else 52
            line([tuple(np.array([cx, 100]) + c * 36), tuple(np.array([cx, 100]) + c * r1 * 1.15)], 5)
        d.pieslice([(cx - 28) * s, 72 * s, (cx + 28) * s, 128 * s], 180, 360, fill=255)
        line([(cx - 82, 101), (cx + 82, 101)], 4)
        # Spiral waves between the suns.
        for side in (-1, 1):
            t = np.linspace(0, 4.6 * np.pi, 90)
            r = 5 + t * 1.75
            ox = cx + 128 + side * 24
            line([(ox + side * r_ * np.cos(a), 62 + r_ * np.sin(a) * 1.05) for r_, a in zip(r, t)], 4)
    m = np.asarray(img.resize((w, h), Image.LANCZOS), float) / 255
    soft = np.asarray(img.resize((w, h), Image.LANCZOS).filter(ImageFilter.GaussianBlur(2)), float) / 255
    light = np.clip(np.roll(soft, 1, 0) - np.roll(soft, -2, 0), -1, 1)
    base = np.array([0.5, 0.4, 0.32]) * (1 + 0.1 * tile_noise(512, 20)[:h, :, None])
    raised = np.array([1.0, 0.89, 0.64]) * (1 - 0.42 * light[..., None]) + np.array([0.1, 0.1, 0.12]) * np.clip(-light, 0, 1)[..., None]
    save("frieze.jpg", lerp(base * (1 - 0.35 * soft[..., None]), raised, m[..., None]))


def leaf_sheet(name, count, size, slim, dark, light, center):
    """2 x 2 sheet of leaf clusters. The colour bleeds under the transparent texels to avoid dark halos."""
    n, s = 128, 4
    sheet = np.zeros((n * 2, n * 2, 4))
    for v in range(4):
        color, mask = Image.new("RGB", (n * s, n * s), dark), Image.new("L", (n * s, n * s))
        dc, dm = ImageDraw.Draw(color), ImageDraw.Draw(mask)
        order = sorted((rng.uniform(0, 6.28), np.sqrt(rng.uniform(0, 1)) * 0.36) for _ in range(count))
        rng.shuffle(order)
        for k, (a, r) in enumerate(order):
            c = np.array([0.5 + np.cos(a) * r, 0.5 + np.sin(a) * r]) * n * s
            if center and k == 0:
                c = np.array([0.5, 0.5]) * n * s
            turn = a + rng.normal(0, 0.6)
            length = size * rng.uniform(0.75, 1.15) * n * s
            t = np.linspace(-1, 1, 15)
            half = (1 - t**2) * (1 - 0.35 * t) * slim * length
            axis, side = np.array([np.cos(turn), np.sin(turn)]), np.array([-np.sin(turn), np.cos(turn)])
            pts = [tuple(c + axis * u * length + side * w) for u, w in zip(t, half)]
            pts += [tuple(c + axis * u * length - side * w) for u, w in zip(t[::-1], half[::-1])]
            tone = tuple(int(x) for x in lerp(np.array(dark), np.array(light), rng.uniform(0.35, 1.0)))
            dc.polygon(pts, fill=tone)
            dm.polygon(pts, fill=255)
            rib = tuple(int(x * 0.86) for x in tone)
            dc.line([tuple(c - axis * length * 0.8), tuple(c + axis * length * 0.8)], fill=rib, width=s)
        soft = color.filter(ImageFilter.GaussianBlur(10 * s))
        color = Image.composite(color, soft, mask)
        y, x = (v // 2) * n, (v % 2) * n
        sheet[y:y + n, x:x + n, :3] = np.asarray(color.resize((n, n), Image.LANCZOS), float) / 255
        sheet[y:y + n, x:x + n, 3] = np.asarray(mask.resize((n, n), Image.LANCZOS), float) / 255
    save(name, sheet)


def light_shaft():
    h, w = 256, 64
    y, x = np.meshgrid(np.linspace(0, 1, h), np.linspace(-1, 1, w), indexing="ij")
    streaks = 0.75 + 0.25 * np.sin(x * 9 + 1.3) * np.sin(x * 23)
    a = np.clip(1 - x**2, 0, 1) ** 1.6 * streaks * np.clip(1 - y, 0, 1) ** 0.7 * np.clip(y * 14, 0, 1)
    save("shaft.png", np.dstack([np.ones((h, w, 3)), a]))


def mist():
    n = 256
    a = np.clip(0.55 + 0.4 * tile_noise(n, 34) + 0.16 * tile_noise(n, 12), 0, 1)
    save("mist.png", np.dstack([np.ones((n, n, 3)), a]))


def streak():
    """Falling water: soft white strand with a ragged tail."""
    h, w = 256, 64
    y, x = np.meshgrid(np.linspace(0, 1, h), np.linspace(-1, 1, w), indexing="ij")
    fine = tile_noise(256, 2, (1.0, 16.0))[:, :w]
    a = np.clip(1 - np.abs(x) ** 2.5 + fine * 0.5 - 0.25, 0, 1) * np.clip(y * 5, 0, 1) * np.clip((1 - y) * 2.2, 0, 1)
    save("streak.png", np.dstack([np.ones((h, w, 3)), a]))


def fall():
    """Sheet of water: vertical ribbons, seamless both ways."""
    n = 256
    v = 0.55 + 0.42 * tile_noise(n, 3, (1.0, 22.0)) + 0.3 * tile_noise(n, 9, (1.0, 9.0))
    v = np.clip(v, 0, 1)
    rgb = lerp(np.array([0.62, 0.86, 0.97]), np.array([1.0, 1.0, 1.0]), np.clip(v * 1.5 - 0.35, 0, 1)[..., None])
    save("fall.png", np.dstack([rgb, 0.45 + 0.55 * v]))


def banner():
    """Temple cloth: rising sun over waves, golden hem and swallow tail."""
    w, h, s = 160, 512, 3
    img, mask = Image.new("RGB", (w * s, h * s), (36, 74, 150)), Image.new("L", (w * s, h * s), 255)
    d, m = ImageDraw.Draw(img), ImageDraw.Draw(mask)
    pts = lambda *p: [(x * s, y * s) for x, y in p]
    gold_ = (244, 206, 122)
    d.rectangle([0, 0, w * s, 30 * s], fill=(24, 50, 112))
    m.polygon(pts((0, h), (0, h - 1), (w / 2, h - 66), (w, h - 1), (w, h)), fill=0)
    hem = [(8, 8), (8, h - 34), (w / 2, h - 88), (w - 8, h - 34), (w - 8, 8), (8, 8)]
    d.line(pts(*hem), fill=gold_, width=6 * s, joint="curve")
    inner = [(17, 36), (17, h - 54), (w / 2, h - 102), (w - 17, h - 54), (w - 17, 36), (17, 36)]
    d.line(pts(*inner), fill=(110, 170, 226), width=2 * s, joint="curve")
    cx, cy = w / 2, 178
    for i in range(16):
        a = i / 16 * 2 * np.pi
        c, side = np.array([np.cos(a), np.sin(a)]), np.array([-np.sin(a), np.cos(a)])
        far = 56 if i % 2 == 0 else 44
        ray = [np.array([cx, cy]) + c * 31 + side * 4, np.array([cx, cy]) + c * far, np.array([cx, cy]) + c * 31 - side * 4]
        d.polygon(pts(*[tuple(q) for q in ray]), fill=gold_)
    for r, color in ((27, gold_), (20, (36, 74, 150)), (14, (236, 250, 255))):
        d.ellipse([(cx - r) * s, (cy - r) * s, (cx + r) * s, (cy + r) * s], fill=color)
    for k, y in enumerate((272, 290, 308)):
        wave = [(x, y + np.sin((x - 24) / 112 * 4 * np.pi + k) * 5) for x in np.linspace(28, w - 28, 50)]
        d.line(pts(*wave), fill=(gold_, (150, 205, 240), (110, 170, 226))[k], width=(5 - k) * s, joint="curve")
    d.polygon(pts((cx, 336), (cx + 12, 356), (cx, 384), (cx - 12, 356)), fill=(150, 232, 240))
    rgb = np.asarray(img.resize((w, h), Image.LANCZOS), float) / 255
    a = np.asarray(mask.resize((w, h), Image.LANCZOS), float) / 255
    n = tile_noise(512, 26, (1.0, 5.0))[:, :w]
    rgb = rgb * (1 + 0.07 * n + 0.03 * tile_noise(512, 2)[:, :w])[..., None]
    save("banner.png", np.dstack([rgb, a]))


# ---------- Murals ----------
def murals():
    """Four panels of engraved light: the gift, the heartbeat, the walker and the guardian."""
    w, h, s = 384, 512, 3
    lines = Image.new("RGB", (w * 4 * s, h * s))
    d = ImageDraw.Draw(lines)
    aqua, gold_, pale = (90, 235, 235), (255, 205, 110), (200, 255, 250)
    for k, paint in enumerate((mural_gift, mural_heart, mural_walker, mural_guardian)):
        ox = k * w

        def line(pts, color, t=3.0, ox=ox):
            d.line([((ox + x) * s, y * s) for x, y in pts], fill=color, width=int(t * s), joint="curve")

        def ring(cx, cy, r, color, t=3.0, a0=0.0, a1=2 * np.pi):
            line([(cx + np.cos(a) * r, cy + np.sin(a) * r) for a in np.linspace(a0, a1, 72)], color, t)

        def fill(pts, color, ox=ox):
            d.polygon([((ox + x) * s, y * s) for x, y in pts], fill=color)

        for m, t in ((14, 4.0), (24, 1.8)):
            line([(m, m), (w - m, m), (w - m, h - m), (m, h - m), (m, m)], aqua if t < 3 else gold_, t)
        for cx in (24, w - 24):
            for cy in (24, h - 24):
                fill([(cx, cy - 13), (cx + 13, cy), (cx, cy + 13), (cx - 13, cy)], gold_)
        paint(line, ring, fill, aqua, gold_, pale, w, h)
    glow = np.asarray(lines.resize((w * 4, h), Image.LANCZOS), float) / 255
    bloom = np.asarray(lines.resize((w * 4, h), Image.LANCZOS).filter(ImageFilter.GaussianBlur(7)), float) / 255
    n = tile_noise(512, 40)
    wall = np.tile(np.array([0.15, 0.22, 0.42]) * (1 + 0.16 * n[..., None]), (1, 3, 1))
    worn = np.clip(1.15 + 0.7 * np.tile(tile_noise(512, 22), (1, 3)), 0.35, 1)[..., None]
    save("mural.png", np.clip(wall + glow * 0.45 * worn + bloom * 0.12, 0, 1))
    save("mural_glow.png", np.clip(glow * worn * 0.85 + bloom * 0.4, 0, 1))


def sun(line, ring, fill, color, cx, cy, r, rays, reach):
    ring(cx, cy, r, color, 4)
    ring(cx, cy, r * 0.62, color, 2)
    for i in range(rays):
        a = i / rays * 2 * np.pi
        c = np.array([np.cos(a), np.sin(a)])
        far = r * (reach if i % 2 == 0 else 1 + (reach - 1) * 0.6)
        line([(cx + c[0] * r * 1.18, cy + c[1] * r * 1.18), (cx + c[0] * far, cy + c[1] * far)], color, 3)


def figure(line, ring, fill, color, x, y, t, arms):
    """Robed person: `arms` are the hand positions relative to the shoulders."""
    fill([(x - 15 * t, y), (x + 15 * t, y), (x + 5 * t, y - 46 * t), (x - 5 * t, y - 46 * t)], color)
    head = [(x + np.cos(a) * 7 * t, y - 57 * t + np.sin(a) * 8 * t) for a in np.linspace(0, 6.28, 20)]
    fill(head, color)
    for hx, hy in arms:
        line([(x, y - 43 * t), (x + hx * t, y + (hy - 43) * t)], color, 4 * t)


def mural_gift(line, ring, fill, aqua, gold_, pale, w, h):
    sun(line, ring, fill, gold_, w / 2, 150, 48, 20, 2.1)
    for i, x in enumerate((78, 135, 249, 306)):
        side = 1 if x < w / 2 else -1
        figure(line, ring, fill, aqua, x, 430 - (18 if 0 < i < 3 else 0), 1.25, [(side * 16, -34), (side * 26, -22)])
    fill([(w / 2, 262), (w / 2 + 20, 292), (w / 2, 330), (w / 2 - 20, 292)], pale)
    for r in (46, 62):
        ring(w / 2, 294, r, aqua, 2)
    for y in (446, 458):
        line([(40, y), (w - 40, y)], aqua, 2)


def mural_heart(line, ring, fill, aqua, gold_, pale, w, h):
    fill([(w / 2, 338), (w / 2 + 34, 386), (w / 2, 444), (w / 2 - 34, 386)], gold_)
    for i, r in enumerate((64, 92, 124, 160)):
        ring(w / 2, 386, r, pale if i == 0 else aqua, 3.4 - i * 0.6, np.pi * 1.12, np.pi * 1.88)
    # The tree that drinks from it.
    for side in (-1, 1):
        t = np.linspace(0, 1, 24)
        for reach, low in ((26, 344), (74, 352), (124, 346)):
            line([(w / 2 + side * (9 + reach * u**1.5), 286 + (low - 286) * u) for u in t], aqua, 4)
        for reach, high in ((38, 128), (84, 168), (116, 214)):
            line([(w / 2 + side * (8 + reach * u**1.3), 262 + (high - 262) * u) for u in t], aqua, 4)
        line([(w / 2 + side * 11, 290), (w / 2 + side * 8, 210)], aqua, 5)
    line([(w / 2, 300), (w / 2, 110)], gold_, 3)
    for cx, cy, r in ((0, 92, 38), (-48, 124, 30), (48, 124, 30), (-96, 164, 27), (96, 164, 27), (-126, 210, 22), (126, 210, 22)):
        ring(w / 2 + cx, cy, r, pale, 3)
        ring(w / 2 + cx, cy, r * 0.55, aqua, 2)


def mural_walker(line, ring, fill, aqua, gold_, pale, w, h):
    for i, r in enumerate((60, 84, 112, 144)):
        ring(w / 2, 236, r, gold_, 4 - i * 0.7, np.pi, 2 * np.pi)
    for i in range(9):
        a = np.pi * (1 + i / 8)
        c = np.array([np.cos(a), np.sin(a)])
        line([(w / 2 + c[0] * 154, 236 + c[1] * 154), (w / 2 + c[0] * 180, 236 + c[1] * 180)], gold_, 3)
    line([(36, 236), (w - 36, 236)], pale, 3)
    for x0, x1 in ((-14, -130), (14, 130)):
        t = np.linspace(0, 1, 40)
        line([(w / 2 + lerp(x0, x1, u**1.6) + np.sin(u * 7) * 14 * u, 236 + u * 232) for u in t], aqua, 3)
    figure(line, ring, fill, pale, w / 2 + 6, 420, 1.7, [(17, -8), (-14, 14)])
    lx, ly = w / 2 + 6 + 17 * 1.7, 420 - 51 * 1.7
    fill([(lx, ly), (lx + 9, ly + 13), (lx, ly + 28), (lx - 9, ly + 13)], gold_)
    ring(lx, ly + 14, 25, gold_, 2)
    for i in range(7):
        x, y = 60 + (i * 97) % 270, 60 + (i * 53) % 90
        fill([(x, y - 7), (x + 3, y), (x, y + 7), (x - 3, y)], pale)


def mural_guardian(line, ring, fill, aqua, gold_, pale, w, h):
    figure(line, ring, fill, pale, w / 2, 430, 3.1, [(-9, 24), (9, 24)])
    ring(w / 2, 430 - 57 * 3.1, 40, gold_, 4)
    for side in (-1, 1):
        for i in range(7):
            a = 0.25 + i * 0.2
            r = 178 - i * 15
            x0, y0 = w / 2 + side * 16, 300
            x1, y1 = x0 + side * np.sin(a) * r, y0 - np.cos(a) * r
            mx, my = (x0 + x1) / 2 + side * np.cos(a) * 16, (y0 + y1) / 2 + np.sin(a) * 16
            t = np.linspace(0, 1, 16)
            q = [((1 - u) ** 2 * x0 + 2 * u * (1 - u) * mx + u * u * x1, (1 - u) ** 2 * y0 + 2 * u * (1 - u) * my + u * u * y1) for u in t]
            line(q, aqua, 7 - i * 0.6)
    line([(w / 2, 330), (w / 2, 446)], gold_, 6)
    line([(w / 2 - 22, 346), (w / 2 + 22, 346)], gold_, 5)
    for y in (452, 462):
        line([(48, y), (w - 48, y)], aqua, 2)


# ---------- Palettes of the packed pieces ----------
def regrade(source):
    """Greys become pale or deep stone; the coloured swatches keep their hue and join the palette."""
    img = np.asarray(Image.open(source).convert("RGB").resize((256, 256), Image.BOX), float) / 255
    lum = img @ np.array([0.3, 0.59, 0.11])
    sat = (img.max(-1) - img.min(-1)) / (img.max(-1) + 1e-6)
    grey = np.clip((0.34 - sat) / 0.12, 0, 1)[..., None]
    pale = ramp(lum * 1.25, [(0.42, 0.52, 0.62), (0.76, 0.85, 0.87), (0.95, 0.99, 0.97), (1, 1, 0.98)])
    deep = ramp(lum * 1.25, [(0.09, 0.13, 0.27), (0.24, 0.33, 0.56), (0.46, 0.6, 0.84), (0.74, 0.86, 1.0)])
    warm = lerp(lum[..., None], img, 0.8)
    save("kit_out.png", lerp(warm * 1.05, pale, grey))
    save("kit_deep.png", lerp(warm * np.array([0.72, 0.78, 1.0]), deep, grey))


def main():
    assets = pathlib.Path(sys.argv[1])
    OUT.mkdir(parents=True, exist_ok=True)
    pack_pieces(assets / "gltf")
    regrade(assets / "texture/dungeon_texture.png")
    for paint in (stone, paving, rock, ground, gold, wood, frieze, light_shaft, mist, streak, fall, banner, murals):
        paint()
    leaf_sheet("ivy.png", 9, 0.2, 0.62, (186, 200, 176), (255, 255, 244), True)
    (OUT / "CREDITS.txt").write_text(
        "Dungeon pieces (kit.bin, kit_out.png, kit_deep.png)\n"
        "  KayKit: Dungeon Remastered 1.0 by Kay Lousberg, www.kaylousberg.com\n"
        "  Licence: Creative Commons Zero (CC0 1.0). Converted, packed and recoloured.\n\n"
        "Every other texture is original and generated by tools/build_kit.py.\n")


main()
