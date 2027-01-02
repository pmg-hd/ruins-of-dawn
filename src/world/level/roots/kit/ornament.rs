//! Sculpture and furniture: jaguars, hands, panels, paintings, fires, fountains, and what has fallen down.
use super::{bond::*, figures::*, floors::weed, jungle::flow, stones::*, *};

/// Keeps grass out of something that stands at `at`.
pub(super) fn guard(b: &mut Builder, at: Vec3, half: Vec2, yaw: f32) {
    b.footprints.push(Footprint { center: flat(at), half, yaw, y: at.y });
}
/// Closed oval in the space of a frame.
pub(super) fn oval(g: &mut Buf, f: Frame3, at: Vec3, half: Vec3, turn: Quat, n: usize) {
    // Small ones get by with fewer sides.
    let n = ((n as f32 * (half.max_element() * 2.6).sqrt().clamp(0.45, 1.0)) as usize).max(5);
    g.surface(n, (n * 5 / 9).max(5), |u, v| {
        let (a, r) = (TAU * u, (v - 0.5) * PI);
        f.p(at + turn * (half * vec3(a.sin() * r.cos(), r.sin(), a.cos() * r.cos())))
    });
}
/// Paints everything since `first` by place, over the colour it has.
pub(super) fn aged(g: &mut Buf, first: usize, age: Age) {
    for v in &mut g.verts[first..] {
        let c = vec3(v.color[0] as f32, v.color[1] as f32, v.color[2] as f32) / 255.0;
        v.color = crate::world::level::shapes::rgba(age.on(v.pos.into(), c), 0.0);
    }
}
pub(super) fn pedestal(w: &mut Work, at: Vec3, yaw: f32, half: f32, high: f32, age: Age) {
    let f = |y: f32| Frame3::yaw(at + Vec3::Y * y, yaw);
    let t = |y: f32| age.on(at + Vec3::Y * y, vec3(0.97, 0.94, 0.87));
    cube(w, MASON, f(-0.1), vec3(half * 1.12, 0.28, half * 1.12), 0.035, t(0.1));
    cube(w, MASON, f((high - 0.1) * 0.5 + 0.08), vec3(half, (high - 0.28) * 0.5, half), 0.03, t(high * 0.5));
    cube(w, MASON, f(high - 0.08), vec3(half * 1.14, 0.08, half * 1.14), 0.03, t(high));
}
/// Roll of stone that ends a ramp: a drum on its side with a spiral on both faces. It looks along the Z of `f`.
pub(super) fn volute(w: &mut Work, f: Frame3, r: f32, wide: f32, age: Age) {
    let lying = Frame3 { at: f.p(vec3(wide * 0.5, 0.0, 0.0)), rot: f.rot * Quat::from_rotation_z(FRAC_PI_2) };
    let p = [(0.0, 0.0), (r - 0.03, 0.0), (r, 0.03), (r, wide - 0.03), (r - 0.03, wide), (0.0, wide)];
    let g = w.tinted(MASON, vec3(0.99, 0.95, 0.87));
    let first = g.verts.len();
    g.lathe(lying, &p, 36, false);
    g.tint = Vec3::ONE;
    aged(g, first, age);
    w.hull.lathe(lying, &p, 24, false);
    for s in [-1.0, 1.0f32] {
        let map = |u: f32, v: f32, l: f32| f.p(vec3(s * (wide * 0.5 + l), v, u));
        ridge(w.buf(MASON), &map, &spiral(Vec2::ZERO, r * 0.84, 1.9, PI, -1.0), r * 0.2, 0.045, &|p| age.on(p, vec3(1.0, 0.92, 0.78)));
    }
}

/// Head of a jaguar that looks along the Z of `f`, from -1 to 1 times `s` in every direction. Returns the middle of its open mouth.
pub(super) fn jaguar(w: &mut Work, f: Frame3, s: f32, age: Age) -> Vec3 {
    let at = |x: f32, y: f32, z: f32| vec3(x, y, z) * s;
    let half = |x: f32, y: f32, z: f32| vec3(x, y, z) * s;
    let none = Quat::IDENTITY;
    // Large heads are seen from near by: they get more sides.
    let fine = (s * 2.6).clamp(0.8, 1.35);
    let oval = |g: &mut Buf, f: Frame3, p: Vec3, d: Vec3, q: Quat, n: usize| oval(g, f, p, d, q, (n as f32 * fine) as usize);
    let bar = |g: &mut Buf, p: &[(Vec3, f32)]| limb(g, &flow(&p.iter().map(|(p, r)| (f.p(*p * s), r * s)).collect::<Vec<_>>(), if s > 0.4 { 4 } else { 2 }), (9.0 * fine) as usize, 0.0, &|_| Vec3::ONE);
    let lime = vec3(1.0, 0.94, 0.82);
    let g = w.tinted(MASON, lime);
    let first = g.verts.len();
    let skull = [(at(0.0, 0.14, -0.1), half(0.78, 0.68, 0.74), none, 22), (at(0.0, -0.06, 0.58), half(0.44, 0.27, 0.43), none, 18), (at(0.0, -0.62, 0.36), half(0.36, 0.15, 0.46), none, 14)];
    for (p, d, q, n) in skull {
        oval(g, f, p, d, q, n);
    }
    for x in [-1.0, 1.0f32] {
        oval(g, f, at(x * 0.47, -0.24, 0.26), half(0.33, 0.36, 0.36), none, 14);
        oval(g, f, at(x * 0.24, -0.16, 0.78), half(0.24, 0.19, 0.24), none, 18);
        oval(g, f, at(x * 0.56, 0.72, -0.1), half(0.23, 0.27, 0.13), Quat::from_rotation_z(-x * 0.35), 19);
        bar(g, &[(vec3(x * 0.08, 0.3, 0.72), 0.085), (vec3(x * 0.26, 0.47, 0.62), 0.095), (vec3(x * 0.52, 0.5, 0.42), 0.085), (vec3(x * 0.72, 0.26, 0.2), 0.05)]);
    }
    bar(g, &[(vec3(0.0, 0.66, 0.36), 0.08), (vec3(0.0, 0.36, 0.67), 0.115), (vec3(0.0, 0.14, 0.92), 0.13)]);
    aged(g, first, age);
    // Collar of the stone it grows from.
    let back = Frame3 { at: f.p(at(0.0, 0.0, -0.86)), rot: f.rot * Quat::from_rotation_x(FRAC_PI_2) };
    let ring = [(0.0, 0.0), (0.98 * s, 0.0), (1.0 * s, 0.05 * s), (1.0 * s, 0.3 * s), (0.9 * s, 0.38 * s), (0.0, 0.42 * s)];
    turned(w, MASON, back, &ring, 32, false, vec3(0.93, 0.86, 0.74));
    let behind = |u: f32, v: f32, l: f32| f.p(vec3(u, v, -0.86 * s - l));
    ridge(w.buf(MASON), &behind, &spiral(Vec2::ZERO, 0.7 * s, 2.2, 0.0, 1.0), 0.13 * s, 0.035, &|p| age.on(p, lime));
    for k in 0..14 {
        let a = k as f32 * TAU / 14.0;
        let p = vec3(a.sin() * 0.94 * s, a.cos() * 0.94 * s, -0.46 * s);
        let g = w.tinted(MASON, if k % 2 == 0 { TERRACOTTA } else { TURQUOISE });
        oval(g, f, p, half(0.11, 0.11, 0.05), none, 15);
    }
    let dark = vec3(0.3, 0.16, 0.14);
    let g = w.tinted(MASON, dark);
    oval(g, f, at(0.0, -0.4, 0.5), half(0.33, 0.17, 0.42), none, 14);
    for x in [-1.0, 1.0f32] {
        oval(g, f, at(x * 0.58, 0.7, 0.0), half(0.13, 0.16, 0.06), Quat::from_rotation_z(-x * 0.35), 18);
    }
    g.tint = vec3(0.72, 0.34, 0.27);
    oval(g, f, at(0.0, 0.08, 0.99), half(0.19, 0.11, 0.09), none, 20);
    oval(g, f, at(0.0, -0.5, 0.6), half(0.17, 0.05, 0.36), none, 10);
    g.tint = vec3(0.74, 0.44, 0.28);
    // Rosettes of its coat.
    for (x, y, z, r) in [(0.3, 0.72, 0.3, 0.1), (0.62, 0.34, 0.2, 0.09), (0.7, 0.0, 0.16, 0.1), (0.0, 0.84, -0.04, 0.11), (0.4, 0.84, -0.3, 0.1), (0.74, 0.4, -0.24, 0.1), (0.76, -0.1, -0.26, 0.1)] {
        for m in if x == 0.0 { vec![1.0] } else { vec![-1.0, 1.0f32] } {
            let c = vec3(x * m, y, z);
            let n = (c - vec3(0.0, 0.14, -0.1)) / vec3(0.78, 0.68, 0.74);
            let p = vec3(0.0, 0.14, -0.1) + n.normalize() * vec3(0.78, 0.68, 0.74);
            let q = Quat::from_rotation_arc(Vec3::Z, (n / vec3(0.78, 0.68, 0.74)).normalize());
            for k in 0..4 {
                let a = k as f32 * FRAC_PI_2 + 0.4;
                oval(g, f, (p + q * vec3(a.cos() * r, a.sin() * r, 0.0)) * s, half(0.036, 0.036, 0.018), q, 11);
            }
        }
    }
    for x in [-1.0, 1.0f32] {
        let look = Quat::from_rotation_y(x * 0.45) * Quat::from_rotation_z(x * 0.22);
        let g = w.tinted(Mat::Tiles, vec3(0.75, 1.0, 0.95));
        oval(g, f, at(x * 0.37, 0.24, 0.53), half(0.17, 0.12, 0.1), look, 22);
        g.tint = Vec3::ONE;
        let g = w.tinted(Mat::Gold, vec3(1.0, 0.85, 0.5));
        oval(g, f, at(x * 0.385, 0.235, 0.6), half(0.07, 0.085, 0.03), look, 20);
        g.tint = Vec3::ONE;
        let g = w.tinted(MASON, BONE);
        for (y, z, long, r) in [(-0.24, 0.86, -0.3, 0.07), (-0.55, 0.76, 0.2, 0.055)] {
            let tip = vec3(x * 0.19, y + long, z + 0.03);
            bar(g, &[(vec3(x * 0.22, y, z), r), (vec3(x * 0.215, y + long * 0.5, z + 0.035), r * 0.7), (tip, 0.01)]);
        }
    }
    w.buf(MASON).tint = Vec3::ONE;
    for (p, d, q, _) in skull {
        super::ornament::oval(&mut w.hull, f, p, d, q, 12);
    }
    for x in [-1.0, 1.0f32] {
        super::ornament::oval(&mut w.hull, f, at(x * 0.47, -0.24, 0.26), half(0.33, 0.36, 0.36), none, 9);
        super::ornament::oval(&mut w.hull, f, at(x * 0.56, 0.72, -0.1), half(0.23, 0.27, 0.13), Quat::from_rotation_z(-x * 0.35), 8);
        super::ornament::oval(&mut w.hull, f, at(x * 0.24, -0.16, 0.78), half(0.24, 0.19, 0.24), none, 10);
        bar(&mut w.hull, &[(vec3(x * 0.08, 0.3, 0.72), 0.085), (vec3(x * 0.26, 0.47, 0.62), 0.095), (vec3(x * 0.52, 0.5, 0.42), 0.085), (vec3(x * 0.72, 0.26, 0.2), 0.05)]);
    }
    bar(&mut w.hull, &[(vec3(0.0, 0.66, 0.36), 0.08), (vec3(0.0, 0.36, 0.67), 0.115), (vec3(0.0, 0.14, 0.92), 0.13)]);
    super::ornament::oval(&mut w.hull, f, at(0.0, 0.08, 0.99), half(0.19, 0.11, 0.09), none, 9);
    f.p(at(0.0, -0.38, 0.92))
}
/// Head of a jaguar that grows out of a wall: bracket or spout. `at` is its middle on the face of the wall, `yaw` looks out of it, `size`
/// is half of its height. Returns the middle of its mouth, for a jet of water or a flame.
pub(in crate::world::level) fn jaguar_head(b: &mut Builder, at: Vec3, yaw: f32, size: f32) -> Vec3 {
    let mut w = Work::default();
    let mouth = jaguar(&mut w, Frame3::yaw(at + yaw_dir(yaw) * size * 0.8, yaw), size, Age { soil: at.y - size * 2.5, moss: 0.8 });
    w.done(b);
    mouth
}

/// Open hand of stone with a spiral in its palm, `high` metres tall, on a round base.
pub(in crate::world::level) fn open_hand(b: &mut Builder, at: Vec3, yaw: f32, high: f32) {
    let mut w = Work::default();
    let s = high / 2.5;
    let age = Age { soil: at.y, moss: 1.0 };
    let f = Frame3::yaw(at, yaw);
    let p = |x: f32, y: f32, z: f32| f.p(vec3(x, y, z) * s);
    let lime = vec3(1.0, 0.95, 0.84);
    turned(&mut w, MASON, f, &[(0.0, -0.3), (1.0 * s, -0.3), (1.0 * s, 0.16 * s), (0.9 * s, 0.22 * s), (0.72 * s, 0.22 * s), (0.7 * s, 0.4 * s), (0.0, 0.4 * s)], 36, false, vec3(0.93, 0.9, 0.82));
    let mut g = Buf { tint: lime, ..Default::default() };
    let white = |_: Vec3| Vec3::ONE;
    limb(&mut g, &[(p(0.0, 0.2, 0.0), 0.44 * s), (p(0.0, 0.62, 0.0), 0.36 * s), (p(0.0, 0.95, 0.0), 0.4 * s)], 18, 0.0, &white);
    oval(&mut g, f, vec3(0.0, 1.24, -0.03) * s, vec3(0.56, 0.56, 0.24) * s, Quat::IDENTITY, 22);
    for (x, tx, ty, r) in [(-0.4, -0.58, 2.1, 0.115), (-0.14, -0.2, 2.42, 0.13), (0.14, 0.17, 2.46, 0.13), (0.4, 0.52, 2.26, 0.12)] {
        let q = [(x, 1.42, -0.02), (x + (tx - x) * 0.35, 1.42 + (ty - 1.42) * 0.38, 0.03), (x + (tx - x) * 0.72, 1.42 + (ty - 1.42) * 0.74, 0.06), (tx, ty, 0.1)];
        let ring: Vec<_> = q.iter().enumerate().map(|(k, (x, y, z))| (p(*x, *y, *z), r * s * [1.14, 1.04, 0.95, 0.8][k])).collect();
        limb(&mut g, &ring, 14, 0.0, &white);
        oval(&mut g, f, vec3(tx, ty, 0.1) * s, Vec3::splat(r * 0.82 * s), Quat::IDENTITY, 12);
    }
    let thumb: Vec<_> = [(0.4, 1.0, 0.04, 0.17), (0.66, 1.2, 0.12, 0.155), (0.86, 1.48, 0.17, 0.135), (0.95, 1.74, 0.17, 0.11)].iter().map(|(x, y, z, r)| (p(*x, *y, *z), r * s)).collect();
    limb(&mut g, &thumb, 14, 0.0, &white);
    oval(&mut g, f, vec3(0.95, 1.74, 0.17) * s, Vec3::splat(0.112 * s), Quat::IDENTITY, 12);
    w.hull.append(&g, Mat4::IDENTITY);
    let map = |u: f32, v: f32, l: f32| {
        let x = (1.0 - (u * u + (v - 1.24) * (v - 1.24)) / 0.3136).max(0.0).sqrt();
        f.p(vec3(u, v, -0.03 + 0.24 * x + l / s) * s)
    };
    let mut carved = Buf::default();
    ridge(&mut carved, &map, &spiral(vec2(0.0, 1.22), 0.34, 2.0, 0.4, 1.0), 0.085, 0.05, &|_| TURQUOISE);
    // `ridge` measures in units of the map.
    aged(&mut g, 0, age);
    aged(&mut carved, 0, age);
    w.buf(MASON).append(&g, Mat4::IDENTITY);
    w.buf(MASON).append(&carved, Mat4::IDENTITY);
    for y in [0.7, 0.84] {
        w.buf(Mat::Gold).lathe(Frame3::yaw(p(0.0, y, 0.0), yaw), &[(0.34 * s, 0.0), (0.45 * s, 0.02 * s), (0.45 * s, 0.08 * s), (0.34 * s, 0.1 * s)], 28, true);
        w.hull.lathe(Frame3::yaw(p(0.0, y, 0.0), yaw), &[(0.34 * s, 0.0), (0.45 * s, 0.02 * s), (0.45 * s, 0.08 * s), (0.34 * s, 0.1 * s)], 18, false);
    }
    guard(b, at, Vec2::splat(0.8 * s), yaw);
    w.done(b);
}

/// Carved panel on a wall: a frame, a painted ground and a figure in relief. `at` is the middle of its back on the wall, `yaw` looks out of
/// it; `half` is half of its width and height. It stands 0.16 m out.
pub(in crate::world::level) fn panel(b: &mut Builder, at: Vec3, yaw: f32, half: Vec2, sign: Motif, ground: Vec3) {
    let mut w = Work::default();
    panel_into(&mut w, Frame3::yaw(at, yaw), half, sign, ground, Age { soil: at.y - half.y - 0.6, moss: 0.8 });
    w.done(b);
}
pub(super) fn panel_into(w: &mut Work, f: Frame3, half: Vec2, sign: Motif, ground: Vec3, age: Age) {
    let edge = (half.min_element() * 0.16).clamp(0.08, 0.2);
    let (x, y) = (half.x, half.y);
    let lime = vec3(1.0, 0.96, 0.87);
    for s in [-1.0, 1.0f32] {
        let (a, c) = (s * x, s * (x - edge));
        block(w, MASON, f, &[vec2(a.min(c), -y), vec2(a.max(c), -y), vec2(a.max(c), y), vec2(a.min(c), y)], [-0.03, 0.16], 0.025, &|p| age.on(p, lime));
        let (a, c) = (s * y, s * (y - edge));
        block(w, MASON, f, &[vec2(-x + edge, a.min(c)), vec2(x - edge, a.min(c)), vec2(x - edge, a.max(c)), vec2(-x + edge, a.max(c))], [-0.03, 0.15], 0.025, &|p| age.on(p, lime));
    }
    let map = |u: f32, v: f32, l: f32| f.p(vec3(u, v, 0.05 + l));
    let inner = vec2(x - edge, y - edge);
    sheet(w.buf(MASON), &map, [-inner.x, inner.x, -inner.y, inner.y], [5, 5], 0.0, &|p| age.on(p, ground) * (0.9 + 0.12 * terrain::noise(p * 3.1)));
    sheet(&mut w.hull, &map, [-inner.x, inner.x, -inner.y, inner.y], [1, 1], 0.06, &|_| Vec3::ONE);
    let r = inner.min_element() * 0.86;
    // Wide panels repeat the figure.
    let n = (inner.x / inner.y).round().max(1.0) as i32;
    for k in 0..n {
        let u = -inner.x + inner.x * 2.0 * (k as f32 + 0.5) / n as f32;
        relief(w, &map, sign, vec2(u, 0.0), r, 0.085, &|p| age.on(p, vec3(1.0, 0.94, 0.82)));
    }
}
/// Painting on a wall: plaster with torn edges, and figures between two bands. `left` (0..1) is how much of it is still there. Sizes as in
/// `panel`; it is only 2 cm thick.
pub(in crate::world::level) fn mural(b: &mut Builder, at: Vec3, yaw: f32, half: Vec2, sign: Motif, paint: [Vec3; 3], left: f32) {
    let mut w = Work::default();
    let f = Frame3::yaw(at, yaw);
    let map = |u: f32, v: f32, l: f32| f.p(vec3(u, v, l));
    let age = Age { soil: at.y - half.y - 0.9, moss: 0.7 };
    let work = Paintwork { left, ..Paintwork::RED };
    let mask = |u: f32, v: f32| work.mask(map(u, v, 0.0), 2.0).min((half.x - u.abs()) * 1.6).min((half.y - v.abs()) * 1.6);
    let [ground, figure, line] = paint;
    let e = half.y * 0.13;
    let hue = |_: f32, v: f32| if v.abs() > half.y - e { line } else if v.abs() > half.y - e * 1.5 { BONE } else { ground };
    plaster(&mut w, &map, &grid(-half.x, half.x, 0.3, &[]), &grid(-half.y, half.y, 0.3, &[half.y - e, half.y - e * 1.5, -half.y + e, -half.y + e * 1.5]), &mask, 0.018, &hue, age);
    let r = half.y * 0.72;
    let n = (half.x / (r * 1.15)).floor().max(1.0) as i32;
    for k in 0..n {
        let u = -half.x + half.x * 2.0 * (k as f32 + 0.5) / n as f32;
        let tint = age.on(map(u, 0.0, 0.0), figure);
        for (p, width) in strokes(sign) {
            let p: Vec<Vec2> = p.iter().map(|p| vec2(u, 0.0) + *p * r).collect();
            for p in p.windows(2).filter(|p| p.iter().all(|p| mask(p.x, p.y) > 0.06)) {
                let d = (p[1] - p[0]).normalize_or(Vec2::X);
                let (a, c, s) = (p[0] - d * width * r * 0.2, p[1] + d * width * r * 0.2, d.perp() * width * r * 0.5);
                let q = [a - s, c - s, c + s, a + s].map(|p| map(p.x, p.y, 0.034));
                let g = w.tinted(MASON, tint);
                quad(g, q, f.rot * Vec3::Z);
                g.tint = Vec3::ONE;
            }
        }
    }
    w.done(b);
}
/// Band of running water spirals along a wall, from `a` to `c` on its face; the face looks to the right of that way. `high` is its height;
/// it stands 0.1 m out.
pub(in crate::world::level) fn frieze(b: &mut Builder, a: Vec3, c: Vec3, high: f32, ground: Vec3, seed: i32) {
    let mut w = Work::default();
    let d = (c - a).with_y(0.0).normalize_or(Vec3::X);
    let out = vec3(-d.z, 0.0, d.x);
    let (long, half) = (a.distance(c), high * 0.5);
    let f = Frame3::yaw(a.lerp(c, 0.5), dir_yaw(out));
    let age = Age { soil: a.y - 2.5, moss: 0.7 };
    let map = |u: f32, v: f32, l: f32| f.p(vec3(u, v, 0.05 + l));
    let x = long * 0.5;
    sheet(w.buf(MASON), &map, [-x, x, -half, half], [(long / 1.2).ceil() as usize, 1], 0.0, &|p| age.on(p, ground));
    for s in [-1.0, 1.0f32] {
        let n = (long / 1.3).round().max(1.0) as i32;
        for k in 0..n {
            let (u0, u1) = (-x + long * k as f32 / n as f32 + 0.006, -x + long * (k + 1) as f32 / n as f32 - 0.006);
            let (v0, v1) = ((s * half).min(s * half * 0.72), (s * half).max(s * half * 0.72));
            block(&mut w, MASON, f, &[vec2(u0, v0), vec2(u1, v0), vec2(u1, v1), vec2(u0, v1)], [-0.03, 0.1], 0.02, &|p| age.on(p, stone_tone(h(k, seed, 3), 0.5)));
        }
    }
    sheet(&mut w.hull, &map, [-x, x, -half, half], [1, 1], 0.035, &|_| Vec3::ONE);
    scroll(&mut w, &map, [-x, x], 0.0, half * 0.62, 0.05, &|p| age.on(p, BONE), seed);
    w.done(b);
}

/// Bowl of fire on a carved stone, `high` metres tall. It burns and casts light.
pub(in crate::world::level) fn brazier(b: &mut Builder, at: Vec3, high: f32) {
    let mut w = Work::default();
    let age = Age { soil: at.y, moss: 0.8 };
    let s = high / 1.3;
    let foot = [(0.0, -0.2), (0.44 * s, -0.2), (0.44 * s, 0.12 * s), (0.38 * s, 0.17 * s), (0.24 * s, 0.24 * s), (0.2 * s, 0.5 * s), (0.27 * s, 0.76 * s), (0.34 * s, 0.84 * s), (0.34 * s, 0.9 * s), (0.0, 0.9 * s)];
    let first = w.buf(MASON).verts.len();
    turned(&mut w, MASON, Frame3::at(at), &foot, 28, false, vec3(0.97, 0.92, 0.82));
    aged(w.buf(MASON), first, age);
    let bowl = [(0.1 * s, 0.88 * s), (0.36 * s, 0.96 * s), (0.54 * s, 1.14 * s), (0.58 * s, 1.3 * s), (0.5 * s, 1.3 * s), (0.44 * s, 1.18 * s), (0.0, 1.14 * s)];
    w.tinted(Mat::Gold, vec3(0.82, 0.62, 0.38)).lathe(Frame3::at(at), &bowl, 32, true);
    w.hull.lathe(Frame3::at(at), &[(0.1 * s, 0.88 * s), (0.36 * s, 0.96 * s), (0.54 * s, 1.14 * s), (0.58 * s, 1.3 * s), (0.0, 1.3 * s)], 20, false);
    for k in 0..4 {
        let d = yaw_dir(k as f32 * FRAC_PI_2);
        let c = at + d * 0.58 * s + Vec3::Y * 1.16 * s;
        ring(w.buf(Mat::Gold), c + d * 0.03 * s, d, 0.1 * s, 0.02 * s);
    }
    w.buf(Mat::Gold).tint = Vec3::ONE;
    w.buf(Mat::Ember).lathe(Frame3::at(at), &[(0.45 * s, 1.2 * s), (0.26 * s, 1.3 * s), (0.0, 1.35 * s)], 16, true);
    for k in 0..6 {
        let a = k as f32 * 1.1;
        let d = yaw_dir(a) * 0.3 * s;
        let g = w.tinted(Mat::Wood, vec3(0.34, 0.25, 0.22));
        g.tube(&[at + d + Vec3::Y * 1.2 * s, at - d * 0.3 + Vec3::Y * (1.4 + 0.04 * k as f32) * s], 0.05 * s, 0.035 * s, 6);
        g.tint = Vec3::ONE;
    }
    guard(b, at, Vec2::splat(0.38 * s), 0.0);
    w.done(b);
    b.level.fires.push(Fire { pos: at + Vec3::Y * (high + 0.05), size: s, color: vec3(1.0, 0.62, 0.28), light: 1.1 });
}
/// Ring of metal around `n`.
pub(super) fn ring(g: &mut Buf, c: Vec3, n: Vec3, r: f32, thick: f32) {
    let (x, y) = n.any_orthonormal_pair();
    let p: Vec<Vec3> = (0..=18).map(|k| c + (x * (k as f32 * TAU / 18.0).cos() + y * (k as f32 * TAU / 18.0).sin()) * r).collect();
    g.tube(&p, thick, thick, 7);
}
/// Stone lantern, 1.5 m tall, with a warm light that does not flicker.
pub(in crate::world::level) fn lantern(b: &mut Builder, at: Vec3, yaw: f32) {
    let mut w = Work::default();
    let age = Age { soil: at.y, moss: 1.0 };
    let f = Frame3::yaw(at, yaw);
    let first = w.buf(MASON).verts.len();
    turned(&mut w, MASON, f, &[(0.0, -0.2), (0.32, -0.2), (0.32, 0.1), (0.17, 0.2), (0.14, 0.62), (0.28, 0.78), (0.3, 0.86), (0.0, 0.86)], 24, false, LIMEWASH);
    turned(&mut w, MASON, f, &[(0.0, 1.22), (0.26, 1.22), (0.38, 1.26), (0.3, 1.38), (0.12, 1.5), (0.06, 1.6), (0.0, 1.62)], 24, true, vec3(0.94, 0.9, 0.8));
    aged(w.buf(MASON), first, age);
    for k in 0..4 {
        let d = yaw_dir(yaw + (k as f32 + 0.5) * FRAC_PI_2) * 0.23;
        cube(&mut w, MASON, Frame3::yaw(at + d + Vec3::Y * 1.04, yaw + (k as f32 + 0.5) * FRAC_PI_2), vec3(0.05, 0.19, 0.05), 0.015, LIMEWASH);
    }
    w.buf(Mat::Ember).lathe(f, &[(0.0, 0.88), (0.13, 0.9), (0.15, 1.04), (0.11, 1.17), (0.0, 1.2)], 14, true);
    guard(b, at, Vec2::splat(0.26), yaw);
    w.done(b);
    b.level.lamps.push(PointLight { pos: at + Vec3::Y * 1.05, color: vec3(0.95, 0.6, 0.3), radius: 6.5 });
}

/// Fountain with a basin of radius `r` (`lobes` 0: round; 4 to 8: like a flower), a mosaic floor, 0.34 m of water, and a stem with two bowls
/// over which jaguars look out. The rim is 0.62 m high. Returns their mouths.
pub(in crate::world::level) fn fountain(b: &mut Builder, at: Vec3, r: f32, lobes: u32, seed: i32) -> Vec<Vec3> {
    let mut w = Work::default();
    let c = flat(at);
    let line = if lobes == 0 {
        Line::ring(c, r)
    } else {
        // Arcs that meet in notches.
        let n = lobes as i32;
        let p: Vec<Vec2> = (0..n * 8)
            .map(|k| {
                let t = (k % 8) as f32 / 8.0;
                let a = (k as f32 / 8.0) * TAU / n as f32;
                Vec2::from_angle(a) * r * (0.84 + 0.16 * (t * PI).sin().powf(0.7))
            })
            .map(|d| c + d)
            .collect();
        Line::new(&p, 0.3, true)
    };
    let y = at.y;
    let age = Age { soil: y, moss: 1.0 };
    let band = |y: [f32; 2], f: [f32; 2], k: [f32; 2], course: f32, tint: Vec3| Band { y, front: f, back: k, course, long: 0.95, tint, rough: 0.6 };
    let bands = [
        band([y - 0.4, y + 0.14], [0.1, 0.08], [0.34; 2], 0.3, vec3(0.96, 0.94, 0.9)),
        band([y + 0.14, y + 0.46], [0.0; 2], [0.3; 2], 0.32, Vec3::ONE),
        band([y + 0.46, y + 0.62], [0.08, 0.1], [0.38; 2], 0.16, vec3(1.0, 0.98, 0.94)),
    ];
    Bond { line: &line, bands: &bands, top: None, holes: &[], blind: false, cover: [None, None], age, seed }.build(&mut w);
    let map = |u: f32, v: f32, l: f32| {
        let (p, n) = line.eval(u);
        up(p + n * l, v)
    };
    scroll(&mut w, &map, [0.0, line.len()], y + 0.3, 0.13, 0.03, &|p| age.on(p, TURQUOISE), seed);
    // Floor and water reach into the wall.
    let knots = line.knots(0.0, line.len());
    let edge: Vec<Vec2> = knots[..knots.len() - 1].iter().map(|u| {
        line.shift(*u, -0.25)
    }).collect();
    let mut level = |high: f32, mat: Option<Mat>, tint: Vec3, uv: [f32; 2]| {
        let g = match mat {
            Some(m) => w.buf(m),
            None => &mut w.hull,
        };
        let m = g.vert(up(c, high), Vec3::Y, uv, tint, 0.0);
        let i: Vec<u32> = edge.iter().map(|p| g.vert(up(*p, high), Vec3::Y, uv, tint, 0.0)).collect();
        for k in 0..i.len() {
            g.idx.extend([m, i[k], i[(k + 1) % i.len()]]);
        }
    };
    level(y + 0.04, None, Vec3::ONE, [0.0; 2]);
    level(y + 0.018, Some(MASON), vec3(0.3, 0.5, 0.5), [0.0; 2]);
    level(y + 0.4, Some(Mat::Water), Vec3::ONE, [0.36, 0.0]);
    for k in 0..(r * 4.0) as i32 {
        let a = k as f32 * TAU / (r * 4.0).floor();
        let p = vec2(a.sin(), a.cos()) * r * 0.62;
        let on = |u: f32, v: f32, l: f32| up(c + p + vec2(u, v), y + 0.04 + l);
        inlay(w.buf(MASON), &on, &spiral(Vec2::ZERO, 0.3, 1.4, a, 1.0), 0.09, &|_| if k % 2 == 0 { BONE } else { OCHRE });
    }
    let f = Frame3::at(at);
    let s = (r / 2.6).clamp(0.6, 1.5);
    let first = w.buf(MASON).verts.len();
    let stem = [(0.0, -0.1), (0.5, -0.1), (0.5, 0.5), (0.36, 0.58), (0.3, 1.0), (0.4, 1.12), (1.15, 1.34), (1.24, 1.5), (1.14, 1.5), (0.4, 1.36), (0.24, 1.42), (0.2, 1.9), (0.28, 2.0), (0.62, 2.14), (0.66, 2.26), (0.58, 2.26), (0.0, 2.16)].map(|(x, y)| (x * s, y * s));
    turned(&mut w, MASON, f, &stem, 36, false, vec3(0.99, 0.95, 0.86));
    aged(w.buf(MASON), first, age);
    for (x, y) in [(1.16, 1.455), (0.6, 2.225)] {
        w.buf(Mat::Water).lathe(f, &[(x * s, y * s), (0.0, y * s)], 32, false);
        let n = w.buf(Mat::Water).verts.len();
        for v in &mut w.buf(Mat::Water).verts[n - 66..] {
            v.uv = [0.1, 0.0];
        }
    }
    let mouths = (0..4)
        .map(|k| {
            let d = yaw_dir(k as f32 * FRAC_PI_2);
            jaguar(&mut w, Frame3::yaw(at + d * 0.56 * s + Vec3::Y * 0.84 * s, k as f32 * FRAC_PI_2), 0.24 * s, age)
        })
        .collect();
    for k in 0..4 {
        guard(b, at, vec2(r, r * 0.45), k as f32 * PI / 4.0);
    }
    w.done(b);
    mouths
}

// ---------- What has fallen ----------
/// Broken stones in a heap of radius `r`, higher in the middle. She can climb over it.
pub(in crate::world::level) fn rubble(b: &mut Builder, at: Vec3, r: f32, seed: i32) {
    let mut w = Work::default();
    rubble_into(&mut w, at, r, seed);
    w.done(b);
}
pub(super) fn rubble_into(w: &mut Work, at: Vec3, r: f32, seed: i32) {
    let age = Age { soil: at.y, moss: 1.0 };
    let n = (r * r * 5.0 + r * 9.0) as i32;
    for k in 0..n {
        let roll = |s: i32| h(k, seed * 13 + 5, s);
        let a = k as f32 * 2.39996 + roll(1);
        let d = (k as f32 / n as f32).sqrt() * r;
        // Large ones in the middle of the heap, splinters around it.
        let size = (0.17 + 0.3 * roll(2) * (1.0 - 0.6 * d / r)) * r.min(1.6).max(0.7);
        let y = at.y + (1.0 - d / r) * r * 0.34 * (0.4 + 0.6 * roll(3)) + size * 0.25;
        let rot = Quat::from_rotation_y(roll(4) * TAU) * Quat::from_rotation_x((roll(5) - 0.5) * 1.1) * Quat::from_rotation_z((roll(6) - 0.5) * 0.9);
        let f = Frame3 { at: at.with_y(y) + yaw_dir(a) * d, rot };
        let sides = 4 + (roll(7) * 2.4) as i32;
        let mut poly: Vec<Vec2> = (0..sides).map(|i| Vec2::from_angle((i as f32 + (h(i, k, seed + 3) - 0.5) * 0.5) * TAU / sides as f32) * size * vec2(1.35, 0.85) * (0.8 + 0.35 * h(i, k, seed + 4))).collect();
        if area(&poly) < 0.0 {
            poly.reverse();
        }
        let t = size * (0.5 + 0.4 * roll(8));
        let painted = roll(9);
        let tone = if painted < 0.07 { TERRACOTTA } else if painted < 0.11 { TURQUOISE } else { stone_tone(roll(10), 1.0) * 0.95 };
        block(w, MASON, f, &poly, [-t, t], size * 0.14, &|p| age.on(p, tone));
    }
    for k in 0..(r * 3.0) as i32 {
        let a = k as f32 * 2.1 + h(k, seed, 41);
        weed(w, at + yaw_dir(a) * r * (0.7 + 0.35 * h(k, seed, 42)), 0.22 + 0.2 * h(k, seed, 43), k + seed * 7);
    }
}
/// Pillar that has fallen along `yaw` and broken into `drums`. `at` is the middle of its foot on the ground.
pub(in crate::world::level) fn fallen_pillar(b: &mut Builder, at: Vec3, yaw: f32, r: f32, drums: i32, seed: i32) {
    let mut w = Work::default();
    let age = Age { soil: at.y, moss: 1.0 };
    let (on, side) = (yaw_dir(yaw), yaw_dir(yaw + FRAC_PI_2));
    let mut x = 0.0;
    for k in 0..drums {
        let roll = |s: i32| h(k, seed * 3, s);
        let (long, r) = (r * (1.5 + 0.5 * roll(1)), r * (1.0 - 0.018 * k as f32));
        x += long * 0.5 + 0.06 + 0.3 * roll(2) * (k > 0) as i32 as f32;
        let sunk = r * (0.08 + 0.12 * roll(3));
        let c = at + on * x + side * (roll(4) - 0.5) * r * 0.5 + Vec3::Y * (r - sunk);
        let turn = Quat::from_rotation_y(yaw + (roll(5) - 0.5) * 0.3) * Quat::from_rotation_x(FRAC_PI_2);
        let n = 0.03;
        let h2 = long * 0.5;
        let p = [(0.0, -h2), (r - n, -h2), (r, -h2 + n), (r, h2 - n), (r - n, h2), (0.0, h2)];
        let g = w.tinted(MASON, stone_tone(roll(6), 0.8));
        let first = g.verts.len();
        g.lathe(Frame3 { at: c, rot: turn }, &p, 28, false);
        g.tint = Vec3::ONE;
        aged(g, first, age);
        w.hull.lathe(Frame3 { at: c, rot: turn }, &p, 24, false);
        weed(&mut w, c - Vec3::Y * (r - sunk) + side * r * 0.9, 0.3, k + seed);
        x += long * 0.5;
    }
    w.done(b);
}
/// Great slab that has tilted or slid: `half` is half its size, `tilt` its slope around its local X and Z.
pub(in crate::world::level) fn tilted_slab(b: &mut Builder, at: Vec3, yaw: f32, half: Vec3, tilt: Vec2, seed: i32) {
    let mut w = Work::default();
    let rot = Quat::from_rotation_y(yaw) * Quat::from_rotation_x(tilt.x) * Quat::from_rotation_z(tilt.y) * Quat::from_rotation_x(-FRAC_PI_2);
    let (x, z) = (half.x, half.z);
    let c = |s: i32| 0.12 + 0.3 * h(seed, s, 9) * x.min(z);
    let poly = [vec2(-x + c(1), -z), vec2(x - c(2), -z), vec2(x, -z + c(2)), vec2(x, z), vec2(-x + c(3), z), vec2(-x, z - c(3)), vec2(-x, -z + c(1))];
    let age = Age { soil: at.y - half.y, moss: 1.0 };
    let tone = stone_tone(h(seed, 5, 5), 0.8);
    block(&mut w, MASON, Frame3 { at, rot }, &poly, [-half.y, half.y], 0.05, &|p| age.on(p, tone));
    guard(b, at, vec2(half.x, half.z) * 0.8, yaw);
    w.done(b);
}
