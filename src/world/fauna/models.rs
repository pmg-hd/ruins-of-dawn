//! Meshes of the animals, painted with vertex colours. Every part faces +Z and has its joint at the origin; wings grow along +X and are mirrored
//! for the other side.
use crate::{
    gpu::Gpu,
    render::Renderer,
    types::*,
    world::level::shapes::{Buf, rgba},
};
use std::f32::consts::{PI, TAU};

/// Birds and butterflies come in several colours.
pub const BIRDS: usize = 4;
/// Plumages that show on pale stone, and among leaves and dark rock.
pub const ON_STONE: [usize; 2] = [0, 1];
pub const ON_GREEN: [usize; 2] = [2, 3];
pub const BUTTERFLIES: usize = 3;

#[derive(Default)]
pub struct Meshes {
    pub birds: [Bird; BIRDS],
    pub legs: MeshId,
    pub glider: Glider,
    pub butterflies: [Flier; BUTTERFLIES],
    pub moth: Flier,
    pub dragonfly: Flier,
    pub bee: Flier,
    pub lizard: Lizard,
    pub rabbit: Rabbit,
}
#[derive(Clone, Copy, Default)]
pub struct Bird {
    pub body: MeshId,
    /// Body with folded wings.
    pub perched: MeshId,
    pub head: MeshId,
    pub wing: MeshId,
}
#[derive(Default)]
pub struct Glider {
    pub body: MeshId,
    pub arm: MeshId,
    pub hand: MeshId,
}
#[derive(Clone, Copy, Default)]
pub struct Flier {
    pub body: MeshId,
    pub wing: MeshId,
}
#[derive(Default)]
pub struct Lizard {
    pub chest: MeshId,
    pub hips: MeshId,
    pub tail: MeshId,
}
#[derive(Default)]
pub struct Rabbit {
    pub body: MeshId,
    pub head: MeshId,
    pub ear: MeshId,
    pub paws: MeshId,
    pub feet: MeshId,
}

pub fn upload(gpu: &Gpu, r: &mut Renderer) -> Meshes {
    let shade = vec3(0.66, 0.68, 0.86);
    let coat = r.add_material(gpu, &Material { shade, ..Default::default() });
    let feather = r.add_material(gpu, &Material { shade, double_sided: true, ..Default::default() });
    let petal = r.add_material(gpu, &Material { shade: vec3(0.78, 0.76, 0.9), emissive: Vec3::splat(0.04), double_sided: true, ..Default::default() });
    let gauze = Material { color: vec4(0.86, 0.97, 1.0, 0.5), shading: Shading::Unlit, alpha: Alpha::Blend, double_sided: true, ..Default::default() };
    let gauze = r.add_material(gpu, &gauze);
    let light = r.add_material(gpu, &Material { emissive: vec3(0.12, 0.3, 0.34), shading: Shading::Unlit, double_sided: true, ..Default::default() });
    let mut add = |mat: MatId, draw: &dyn Fn(&mut Buf)| {
        let mut g = Buf::default();
        draw(&mut g);
        let parts = vec![Part { start: 0, count: g.idx.len() as u32, mat }];
        r.add_mesh(gpu, &MeshData { verts: g.verts, indices: g.idx, parts })
    };
    Meshes {
        birds: std::array::from_fn(|k| {
            let c = &PLUMAGE[k];
            let perched = |g: &mut Buf| {
                bird_body(g, c);
                folded_wings(g, c);
            };
            Bird { body: add(feather, &|g| bird_body(g, c)), perched: add(feather, &perched), head: add(coat, &|g| bird_head(g, c)), wing: add(feather, &|g| bird_wing(g, c)) }
        }),
        legs: add(coat, &bird_legs),
        glider: Glider { body: add(feather, &glider_body), arm: add(feather, &glider_arm), hand: add(feather, &glider_hand) },
        butterflies: std::array::from_fn(|k| Flier {
            body: add(coat, &|g| butterfly_body(g, vec3(0.25, 0.2, 0.26))),
            wing: add(petal, &|g| butterfly_wing(g, &PETALS[k])),
        }),
        moth: Flier { body: add(light, &|g| butterfly_body(g, vec3(0.75, 0.9, 0.9))), wing: add(light, &|g| butterfly_wing(g, &MOTH)) },
        dragonfly: Flier { body: add(coat, &dragonfly_body), wing: add(gauze, &dragonfly_wing) },
        bee: Flier { body: add(coat, &bee_body), wing: add(gauze, &bee_wing) },
        lizard: Lizard { chest: add(coat, &lizard_chest), hips: add(coat, &lizard_hips), tail: add(coat, &lizard_tail) },
        rabbit: Rabbit {
            body: add(coat, &rabbit_body),
            head: add(coat, &rabbit_head),
            ear: add(coat, &rabbit_ear),
            paws: add(coat, &rabbit_paws),
            feet: add(coat, &rabbit_feet),
        },
    }
}

// ---------- Tools ----------
/// Smooth curve through a list of points, `t` in 0..1.
fn spline<const N: usize>(p: &[[f32; N]], t: f32) -> [f32; N] {
    let x = t.clamp(0.0, 1.0) * (p.len() - 1) as f32;
    let k = (x as usize).min(p.len() - 2);
    let u = x - k as f32;
    let at = |i: isize| p[(k as isize + i).clamp(0, p.len() as isize - 1) as usize];
    let (a, b, c, d) = (at(-1), at(0), at(1), at(2));
    std::array::from_fn(|i| {
        let (m0, m1) = ((c[i] - a[i]) * 0.5, (d[i] - b[i]) * 0.5);
        let (u2, u3) = (u * u, u * u * u);
        b[i] * (2.0 * u3 - 3.0 * u2 + 1.0) + m0 * (u3 - 2.0 * u2 + u) + c[i] * (3.0 * u2 - 2.0 * u3) + m1 * (u3 - u2)
    })
}

/// Round body along +Z through rings of `[z, y, half width, half height]`. `paint` colours by place and normal.
fn loft(g: &mut Buf, rings: &[[f32; 4]], sides: usize, paint: impl Fn(Vec3, Vec3) -> Vec3) {
    let rows = (rings.len() - 1) * 4;
    let p = |u: f32, v: f32| {
        let [z, y, w, h] = spline(rings, v);
        let (s, c) = (u * TAU).sin_cos();
        vec3(s * w.max(0.0), y + c * h.max(0.0), z)
    };
    let base = g.verts.len() as u32;
    for r in 0..=rows {
        let v = r as f32 / rows as f32;
        // The tips have no width: their normals come from right beside them.
        let k = v.clamp(0.012, 0.988);
        for s in 0..=sides {
            let u = s as f32 / sides as f32;
            let n = (p(u + 0.01, k) - p(u - 0.01, k)).cross(p(u, k + 0.01) - p(u, k - 0.01)).normalize_or(Vec3::Y);
            let [z, y, ..] = spline(rings, k);
            let n = if n.dot(p(u, k) - vec3(0.0, y, z)) < 0.0 { -n } else { n };
            let at = p(u, v);
            g.vert(at, n, [0.0; 2], paint(at, n), 0.0);
        }
    }
    grid(g, base, sides as u32, rows as u32);
}

fn grid(g: &mut Buf, base: u32, cols: u32, rows: u32) {
    for r in 0..rows {
        for c in 0..cols {
            let i = base + r * (cols + 1) + c;
            g.idx.extend([i, i + 1, i + cols + 2, i, i + cols + 2, i + cols + 1]);
        }
    }
}

/// Thin sheet over u, v in 0..1, with its face up.
fn sheet(g: &mut Buf, cols: u32, rows: u32, p: impl Fn(f32, f32) -> Vec3, paint: impl Fn(f32, f32) -> Vec3) {
    let base = g.verts.len() as u32;
    for r in 0..=rows {
        for c in 0..=cols {
            let (u, v) = (c as f32 / cols as f32, r as f32 / rows as f32);
            let n = (p(u + 0.01, v) - p(u - 0.01, v)).cross(p(u, v + 0.01) - p(u, v - 0.01)).normalize_or(Vec3::Y);
            g.vert(p(u, v), if n.y < 0.0 { -n } else { n }, [0.0; 2], paint(u, v), 0.0);
        }
    }
    grid(g, base, cols, rows);
}

fn ball(g: &mut Buf, at: Vec3, r: Vec3, paint: impl Fn(Vec3, Vec3) -> Vec3) {
    let first = g.verts.len();
    loft(g, &[[-1.0, 0.0, 0.0, 0.0], [-0.82, 0.0, 0.57, 0.57], [0.0, 0.0, 1.0, 1.0], [0.82, 0.0, 0.57, 0.57], [1.0, 0.0, 0.0, 0.0]], 14, |_, _| Vec3::ONE);
    for v in &mut g.verts[first..] {
        let n = (Vec3::from(v.normal) / r).normalize_or(Vec3::Y);
        let p = at + Vec3::from(v.pos) * r;
        (v.pos, v.normal, v.color) = (p.to_array(), n.to_array(), rgba(paint(p, n), 0.0));
    }
}

/// Dark glossy eye with its spark of light.
fn eye(g: &mut Buf, at: Vec3, r: f32) {
    let out = vec3(at.x.signum(), 0.0, 0.0);
    ball(g, at, vec3(r * 0.6, r, r), |_, _| vec3(0.1, 0.08, 0.13));
    ball(g, at + out * r * 0.45 + vec3(0.0, r * 0.4, r * 0.3), Vec3::splat(r * 0.32), |_, _| Vec3::ONE);
}

fn limb(g: &mut Buf, pts: &[Vec3], r0: f32, r1: f32, color: Vec3) {
    let first = g.verts.len();
    g.tube(pts, r0, r1, 6);
    g.verts[first..].iter_mut().for_each(|v| v.color = rgba(color, 0.0));
}

fn step(a: f32, b: f32, x: f32) -> f32 {
    crate::world::terrain::smooth(a, b, x)
}

// ---------- Small birds, 18 cm ----------
struct Plumage {
    back: Vec3,
    wing: Vec3,
    tip: Vec3,
    breast: Vec3,
    belly: Vec3,
    beak: Vec3,
}
const PLUMAGE: [Plumage; BIRDS] = [
    Plumage {
        back: vec3(0.33, 0.62, 0.95),
        wing: vec3(0.24, 0.47, 0.86),
        tip: vec3(0.16, 0.24, 0.5),
        breast: vec3(1.0, 0.68, 0.45),
        belly: vec3(1.0, 0.95, 0.88),
        beak: vec3(0.32, 0.31, 0.4),
    },
    Plumage {
        back: vec3(0.95, 0.36, 0.34),
        wing: vec3(0.6, 0.2, 0.36),
        tip: vec3(0.28, 0.13, 0.28),
        breast: vec3(1.0, 0.74, 0.5),
        belly: vec3(1.0, 0.94, 0.86),
        beak: vec3(1.0, 0.72, 0.32),
    },
    Plumage {
        back: vec3(1.0, 0.82, 0.3),
        wing: vec3(0.5, 0.46, 0.5),
        tip: vec3(0.28, 0.27, 0.36),
        breast: vec3(1.0, 0.9, 0.48),
        belly: vec3(1.0, 0.97, 0.82),
        beak: vec3(0.95, 0.52, 0.34),
    },
    Plumage {
        back: vec3(0.98, 0.95, 0.9),
        wing: vec3(0.6, 0.66, 0.86),
        tip: vec3(0.32, 0.35, 0.56),
        breast: vec3(1.0, 0.56, 0.52),
        belly: vec3(1.0, 0.96, 0.92),
        beak: vec3(0.98, 0.66, 0.3),
    },
];

/// The origin is the middle of the body, `bird::LEGS` above the ground.
fn bird_body(g: &mut Buf, c: &Plumage) {
    let rings = [
        [-0.078, 0.012, 0.0, 0.0],
        [-0.06, 0.01, 0.019, 0.016],
        [-0.025, 0.002, 0.041, 0.039],
        [0.018, -0.002, 0.048, 0.047],
        [0.05, 0.008, 0.039, 0.041],
        [0.074, 0.022, 0.026, 0.028],
        [0.09, 0.03, 0.0, 0.0],
    ];
    loft(g, &rings, 16, |p, n| {
        let front = c.belly.lerp(c.breast, step(-0.012, 0.03, p.z + p.y * 0.4));
        front.lerp(c.back, step(-0.05, 0.25, n.y + p.z * 1.5))
    });
    // Tail feathers, a little forked.
    sheet(
        g,
        6,
        3,
        |u, v| {
            let x = (u - 0.5) * 2.0;
            vec3(x * (0.012 + 0.016 * v), 0.014 - 0.004 * v - x * x * 0.006, -0.055 - v * (0.068 + 0.012 * x.abs()))
        },
        |u, v| if (u - 0.5).abs() > 0.4 { c.belly } else { c.wing.lerp(c.tip, v) },
    );
}

/// The origin is the neck.
fn bird_head(g: &mut Buf, c: &Plumage) {
    let at = vec3(0.0, 0.016, 0.01);
    ball(g, at, vec3(0.034, 0.034, 0.035), |p, n| {
        let throat = c.breast.lerp(c.belly, step(0.0, 0.5, n.z * 0.5 - n.y));
        throat.lerp(c.back, step(-0.12, 0.12, p.y - at.y + 0.012 - (p.z - at.z) * 0.35).max(step(0.2, 0.6, n.y)))
    });
    let beak = [[0.036, 0.013, 0.0095, 0.009], [0.05, 0.0115, 0.0055, 0.0055], [0.063, 0.009, 0.0, 0.0]];
    loft(g, &beak, 8, |_, _| c.beak);
    for s in [-1.0, 1.0] {
        ball(g, vec3(s * 0.026, 0.009, 0.026), vec3(0.008, 0.009, 0.01), |_, _| c.breast.lerp(c.belly, 0.45));
        eye(g, vec3(s * 0.029, 0.021, 0.023), 0.0078);
    }
}

/// Both wings at rest: shells that lie on the body from the shoulder to beyond the rump.
fn folded_wings(g: &mut Buf, c: &Plumage) {
    // Body under the wing as in `bird_body`, a few millimetres wider, and the lower and upper edge as angles from the top.
    let shape = [
        [0.052, 0.007, 0.037, 0.038, 1.6, 1.25],
        [0.034, 0.002, 0.0485, 0.0475, 1.9, 0.85],
        [0.006, -0.001, 0.0525, 0.05, 1.85, 0.6],
        [-0.03, 0.002, 0.044, 0.042, 1.65, 0.42],
        [-0.066, 0.009, 0.026, 0.022, 1.45, 0.3],
        [-0.102, 0.013, 0.013, 0.01, 1.2, 0.6],
    ];
    for s in [-1.0, 1.0] {
        let first = g.verts.len();
        sheet(
            g,
            4,
            12,
            |v, u| {
                let [z, y, w, h, low, high] = spline(&shape, u);
                let (sin, cos) = (low + (high - low) * v).sin_cos();
                vec3(s * sin * w, y + cos * h, z)
            },
            |v, u| {
                let bar = step(0.34, 0.38, u) * step(0.5, 0.46, u) * step(0.9, 0.7, v);
                c.wing.lerp(c.belly, bar * 0.8).lerp(c.tip, step(0.55, 0.85, u + (0.5 - v) * 0.25))
            },
        );
        for v in g.verts[first..].iter_mut().filter(|v| v.normal[0] * s < 0.0) {
            v.normal = v.normal.map(|n| -n);
        }
    }
}

/// Open wing: the front edge looks at +Z.
fn bird_wing(g: &mut Buf, c: &Plumage) {
    let shape = [[0.0, 0.026, -0.03], [0.045, 0.036, -0.043], [0.085, 0.028, -0.05], [0.118, 0.006, -0.05], [0.136, -0.03, -0.045]];
    feathered(g, &shape, 0.006, 5.0, |u, v| {
        let base = c.back.lerp(c.wing, step(0.2, 0.34, v)).lerp(c.tip, step(0.55, 0.95, v.max(u * 0.95)));
        if (0.36..0.5).contains(&v) && u < 0.7 { base.lerp(c.belly, 0.75) } else { base }
    });
}

/// Arched wing through `[x, front z, back z]`, with `quills` notches along the rear edge.
fn feathered(g: &mut Buf, shape: &[[f32; 3]], arch: f32, quills: f32, paint: impl Fn(f32, f32) -> Vec3) {
    let depth = shape.iter().map(|s| s[1] - s[2]).fold(0.0, f32::max);
    sheet(
        g,
        (quills * 4.0) as u32,
        5,
        |u, v| {
            let [x, front, back] = spline(shape, u);
            let notch = (u * quills * PI).sin().abs().powf(0.6) * 0.12 * depth * step(0.6, 1.0, v);
            vec3(x + v * v * u * depth * 0.15, arch * (1.0 - (2.0 * v - 0.7).powi(2)), front + (back - front) * v - notch)
        },
        paint,
    );
}

/// Both legs, from the ground up.
fn bird_legs(g: &mut Buf) {
    let c = vec3(0.86, 0.55, 0.42);
    for s in [-1.0, 1.0] {
        let foot = vec3(s * 0.018, 0.003, 0.006);
        limb(g, &[vec3(s * 0.017, 0.066, -0.012), vec3(s * 0.018, 0.03, -0.006), foot], 0.0042, 0.003, c);
        for (x, z) in [(-0.009, 0.018), (0.0, 0.022), (0.009, 0.018), (0.0, -0.014)] {
            limb(g, &[foot, foot + vec3(x, -0.002, z)], 0.003, 0.0018, c);
        }
    }
}

// ---------- Great birds that glide among the islands, 2.6 m across ----------
const SNOW: Vec3 = vec3(1.0, 0.99, 0.97);
const SLATE: Vec3 = vec3(0.3, 0.35, 0.5);

fn glider_body(g: &mut Buf) {
    let rings = [
        [-0.5, 0.02, 0.0, 0.0],
        [-0.38, 0.02, 0.05, 0.04],
        [-0.12, 0.0, 0.12, 0.11],
        [0.14, 0.0, 0.125, 0.12],
        [0.32, 0.03, 0.06, 0.065],
        [0.5, 0.05, 0.042, 0.045],
        [0.62, 0.06, 0.06, 0.06],
        [0.7, 0.05, 0.04, 0.04],
        [0.73, 0.04, 0.0, 0.0],
    ];
    loft(g, &rings, 12, |p, n| SNOW.lerp(vec3(1.0, 0.84, 0.62), step(0.45, 0.62, p.z) * 0.7).lerp(vec3(0.8, 0.86, 0.96), step(0.2, 0.9, -n.y) * 0.5));
    loft(g, &[[0.7, 0.045, 0.024, 0.022], [0.8, 0.035, 0.014, 0.014], [0.88, 0.01, 0.0, 0.0]], 8, |_, _| vec3(0.98, 0.72, 0.32));
    for s in [-1.0, 1.0] {
        eye(g, vec3(s * 0.052, 0.075, 0.645), 0.013);
    }
    sheet(
        g,
        10,
        4,
        |u, v| {
            let x = (u - 0.5) * 2.0;
            vec3(x * (0.05 + 0.17 * v), 0.02, -0.36 - v * (0.34 - 0.08 * x * x))
        },
        |_, v| SNOW.lerp(SLATE, step(0.72, 0.8, v) * 0.8),
    );
}
fn glider_arm(g: &mut Buf) {
    let shape = [[0.0, 0.16, -0.2], [0.2, 0.2, -0.22], [0.42, 0.21, -0.2], [0.62, 0.17, -0.19]];
    feathered(g, &shape, 0.04, 6.0, |_, v| SNOW.lerp(vec3(0.72, 0.82, 0.95), step(0.5, 0.95, v)));
}
fn glider_hand(g: &mut Buf) {
    let shape = [[-0.01, 0.17, -0.19], [0.2, 0.15, -0.17], [0.42, 0.06, -0.16], [0.62, -0.06, -0.18], [0.74, -0.18, -0.2]];
    feathered(g, &shape, 0.03, 6.0, |u, v| SNOW.lerp(vec3(0.72, 0.82, 0.95), step(0.5, 0.95, v)).lerp(SLATE, step(0.45, 0.7, u + v * 0.12)));
}

// ---------- Butterflies, 16 cm across ----------
struct Petals {
    root: Vec3,
    middle: Vec3,
    border: Vec3,
    spot: Vec3,
}
const PETALS: [Petals; BUTTERFLIES] = [
    Petals { root: vec3(1.0, 0.99, 0.85), middle: vec3(1.0, 0.9, 0.42), border: vec3(0.96, 0.56, 0.22), spot: vec3(1.0, 0.98, 0.8) },
    Petals { root: vec3(0.75, 0.96, 1.0), middle: vec3(0.28, 0.66, 1.0), border: vec3(0.13, 0.2, 0.5), spot: vec3(0.9, 0.98, 1.0) },
    Petals { root: vec3(1.0, 0.9, 0.86), middle: vec3(1.0, 0.5, 0.56), border: vec3(0.44, 0.16, 0.36), spot: vec3(1.0, 0.9, 0.8) },
];
const MOTH: Petals = Petals { root: vec3(0.95, 1.0, 0.95), middle: vec3(0.55, 0.95, 0.95), border: vec3(0.36, 0.72, 0.95), spot: vec3(1.0, 1.0, 0.85) };

/// Front and rear wing of the right side, flat on the ground.
fn butterfly_wing(g: &mut Buf, c: &Petals) {
    // Reach of the wing by angle, measured from +X towards +Z.
    let front = [[0.03], [0.068], [0.082], [0.074], [0.056]];
    let rear = [[0.052], [0.062], [0.06], [0.05], [0.03]];
    for (reach, from, to, lift) in [(&front, 1.25, -0.12, 0.001), (&rear, 0.1, -1.3, 0.0)] {
        sheet(
            g,
            12,
            5,
            |u, v| {
                let a = from + (to - from) * u;
                let r = spline(reach, u)[0] * (1.0 + 0.035 * (u * 5.0 * TAU).cos() * v) * (0.04 + 0.96 * v);
                vec3(0.003 + a.cos() * r, lift, a.sin() * r)
            },
            |u, v| {
                let rim = step(0.66, 0.78, v + 0.1 * (u - 0.5).abs());
                let dots = rim * step(0.35, 0.8, (u * 5.0 * TAU).cos()) * step(0.12, 0.05, (v - 0.8).abs());
                c.root.lerp(c.middle, step(0.1, 0.5, v)).lerp(c.border, rim).lerp(c.spot, dots)
            },
        );
    }
}
fn butterfly_body(g: &mut Buf, c: Vec3) {
    let rings =
        [[-0.034, -0.002, 0.0, 0.0], [-0.015, 0.0, 0.0045, 0.0045], [0.004, 0.001, 0.007, 0.007], [0.017, 0.002, 0.006, 0.006], [0.026, 0.002, 0.0, 0.0]];
    loft(g, &rings, 7, |p, _| c * if p.z > 0.006 { 1.35 } else { 1.0 });
    for s in [-1.0, 1.0] {
        limb(g, &[vec3(s * 0.002, 0.006, 0.021), vec3(s * 0.01, 0.014, 0.036), vec3(s * 0.017, 0.015, 0.047)], 0.0008, 0.0014, c);
    }
}

// ---------- Dragonflies, 14 cm ----------
fn dragonfly_body(g: &mut Buf) {
    let (teal, deep, gold) = (vec3(0.2, 0.86, 0.82), vec3(0.1, 0.4, 0.62), vec3(0.95, 0.82, 0.4));
    let rings = [
        [-0.1, 0.004, 0.0, 0.0],
        [-0.09, 0.004, 0.0052, 0.005],
        [-0.05, 0.004, 0.0038, 0.004],
        [-0.012, 0.002, 0.0058, 0.006],
        [0.01, 0.0, 0.0115, 0.013],
        [0.028, 0.0, 0.007, 0.008],
        [0.036, 0.0, 0.0, 0.0],
    ];
    loft(g, &rings, 8, |p, _| {
        if p.z > -0.012 {
            teal
        } else if (p.z * 62.0).rem_euclid(1.0) < 0.3 {
            gold
        } else {
            teal.lerp(deep, step(-0.02, -0.09, p.z))
        }
    });
    for s in [-1.0, 1.0] {
        ball(g, vec3(s * 0.0065, 0.003, 0.034), Vec3::splat(0.0075), |_, n| vec3(0.86, 0.5, 0.46).lerp(Vec3::ONE, step(0.7, 1.0, n.y) * 0.7));
    }
}
fn dragonfly_wing(g: &mut Buf) {
    for (z, sweep, len) in [(0.014, 0.012, 0.088), (-0.002, -0.016, 0.082)] {
        sheet(
            g,
            8,
            2,
            |u, v| {
                let w = 0.012 * (0.35 + 0.9 * (u * PI * 0.62 + 0.25).sin()) * step(1.04, 0.86, u).max(0.12);
                vec3(0.004 + u * len, 0.006 + 0.004 * u, z + sweep * u + (0.5 - v) * 2.0 * w)
            },
            |u, v| if u > 0.8 && v < 0.6 { vec3(0.3, 0.75, 0.8) } else { Vec3::ONE },
        );
    }
}

// ---------- Bees, 3.5 cm ----------
fn bee_body(g: &mut Buf) {
    let (gold, dark) = (vec3(1.0, 0.78, 0.25), vec3(0.3, 0.2, 0.2));
    let rings = [
        [-0.02, 0.0, 0.0, 0.0],
        [-0.014, 0.0, 0.0075, 0.0075],
        [-0.004, 0.0, 0.0105, 0.0105],
        [0.006, 0.002, 0.0095, 0.0095],
        [0.014, 0.002, 0.0065, 0.0065],
        [0.019, 0.001, 0.0, 0.0],
    ];
    loft(g, &rings, 9, |p, _| if p.z > 0.011 || (p.z * 92.0 + 0.1).rem_euclid(1.0) < 0.42 { dark } else { gold });
}
fn bee_wing(g: &mut Buf) {
    sheet(g, 5, 2, |u, v| vec3(0.003 + u * 0.022, 0.011, -u * 0.007 + (0.5 - v) * 0.014 * (0.3 + (u * PI * 0.8).sin())), |_, _| Vec3::ONE);
}

// ---------- Lizards, 24 cm ----------
fn scales(p: Vec3, n: Vec3) -> Vec3 {
    let (green, lime, cream) = (vec3(0.28, 0.68, 0.5), vec3(0.72, 0.9, 0.42), vec3(0.98, 0.93, 0.74));
    let back = green.lerp(lime, step(0.0045, 0.0015, (p.x.abs() - 0.008).abs()));
    cream.lerp(back, step(-0.35, 0.05, n.y))
}
fn leg(g: &mut Buf, hip: Vec3, z: f32) {
    let c = vec3(0.32, 0.68, 0.48);
    for s in [-1.0, 1.0] {
        let side = |v: Vec3| vec3(v.x * s, v.y, v.z);
        let (knee, foot) = (hip + vec3(0.017, 0.004, z), hip + vec3(0.023, -hip.y + 0.003, z * 2.6));
        limb(g, &[side(hip), side(knee), side(foot)], 0.0055, 0.0034, c);
        for a in [-0.7, 0.0, 0.7f32] {
            limb(g, &[side(foot), side(foot + vec3(a.sin() * 0.009 + 0.003, -0.002, a.cos() * 0.01))], 0.0024, 0.0012, c);
        }
    }
}
/// Head and shoulders; the hips follow 6 cm behind.
fn lizard_chest(g: &mut Buf) {
    let rings = [
        [-0.05, 0.016, 0.012, 0.01],
        [-0.03, 0.017, 0.016, 0.0125],
        [0.0, 0.018, 0.0145, 0.012],
        [0.02, 0.022, 0.011, 0.01],
        [0.038, 0.026, 0.0155, 0.0115],
        [0.056, 0.024, 0.01, 0.008],
        [0.066, 0.022, 0.0, 0.0],
    ];
    loft(g, &rings, 10, scales);
    leg(g, vec3(0.012, 0.014, 0.002), 0.006);
    for s in [-1.0, 1.0] {
        eye(g, vec3(s * 0.013, 0.031, 0.043), 0.0042);
    }
}
fn lizard_hips(g: &mut Buf) {
    loft(g, &[[-0.022, 0.013, 0.007, 0.007], [0.0, 0.015, 0.0125, 0.011], [0.03, 0.016, 0.015, 0.012], [0.046, 0.017, 0.009, 0.008]], 10, scales);
    leg(g, vec3(0.01, 0.013, 0.0), -0.006);
}
fn lizard_tail(g: &mut Buf) {
    let blue = vec3(0.24, 0.72, 0.9);
    loft(g, &[[-0.12, 0.004, 0.0, 0.0], [-0.08, 0.006, 0.0035, 0.0035], [-0.03, 0.01, 0.0065, 0.0065], [0.004, 0.014, 0.008, 0.008]], 8, |p, n| {
        scales(p, n).lerp(blue, step(-0.01, -0.06, p.z))
    });
}

// ---------- Rabbits, 30 cm without the ears ----------
const FUR: Vec3 = vec3(0.88, 0.7, 0.5);
const PALE: Vec3 = vec3(1.0, 0.95, 0.87);
const BLUSH: Vec3 = vec3(1.0, 0.72, 0.68);

/// The origin lies on the ground under the middle.
fn rabbit_body(g: &mut Buf) {
    let rings = [
        [-0.15, 0.1, 0.0, 0.0],
        [-0.125, 0.105, 0.062, 0.066],
        [-0.055, 0.118, 0.095, 0.1],
        [0.03, 0.12, 0.082, 0.086],
        [0.09, 0.135, 0.06, 0.066],
        [0.13, 0.155, 0.036, 0.042],
        [0.145, 0.165, 0.0, 0.0],
    ];
    loft(g, &rings, 14, |p, n| PALE.lerp(FUR, step(-0.55, 0.05, n.y - (p.z - 0.08).max(0.0) * 5.0)));
    ball(g, vec3(0.0, 0.115, -0.155), vec3(0.032, 0.034, 0.03), |_, _| Vec3::splat(0.99));
}
/// The origin is the neck.
fn rabbit_head(g: &mut Buf) {
    let rings = [
        [-0.055, 0.03, 0.0, 0.0],
        [-0.035, 0.032, 0.044, 0.044],
        [0.0, 0.034, 0.058, 0.056],
        [0.04, 0.026, 0.049, 0.046],
        [0.07, 0.014, 0.032, 0.029],
        [0.086, 0.01, 0.0, 0.0],
    ];
    loft(g, &rings, 14, |p, n| {
        let muzzle = step(0.045, 0.075, p.z - (p.y - 0.01) * 0.6);
        FUR.lerp(PALE, muzzle.max(step(0.1, 0.7, -n.y)))
    });
    ball(g, vec3(0.0, 0.021, 0.084), vec3(0.009, 0.006, 0.006), |_, _| vec3(0.93, 0.5, 0.52));
    for s in [-1.0, 1.0] {
        ball(g, vec3(s * 0.04, 0.012, 0.045), vec3(0.012, 0.011, 0.014), |_, _| BLUSH.lerp(PALE, 0.35));
        eye(g, vec3(s * 0.05, 0.043, 0.032), 0.0135);
    }
}
/// Stands up along +Y with its inside towards +Z.
fn rabbit_ear(g: &mut Buf) {
    let rings = [[0.0, 0.0, 0.011, 0.01], [0.035, 0.0, 0.02, 0.011], [0.085, 0.0, 0.021, 0.009], [0.125, 0.0, 0.012, 0.007], [0.142, 0.0, 0.0, 0.0]];
    let first = g.verts.len();
    loft(g, &rings, 10, |p, n| if n.y < -0.3 && p.x.abs() < 0.014 { BLUSH } else { FUR });
    let up = Quat::from_rotation_x(-PI * 0.5);
    for v in &mut g.verts[first..] {
        (v.pos, v.normal) = ((up * Vec3::from(v.pos)).to_array(), (up * Vec3::from(v.normal)).to_array());
    }
}
/// Front paws, from the shoulders down.
fn rabbit_paws(g: &mut Buf) {
    for s in [-1.0, 1.0] {
        limb(g, &[vec3(s * 0.036, 0.0, 0.0), vec3(s * 0.034, -0.055, 0.006), vec3(s * 0.034, -0.098, 0.012)], 0.02, 0.014, FUR);
        ball(g, vec3(s * 0.034, -0.1, 0.022), vec3(0.016, 0.012, 0.024), |_, _| PALE);
    }
}
/// Thighs and long feet, from the hips down.
fn rabbit_feet(g: &mut Buf) {
    for s in [-1.0, 1.0] {
        ball(g, vec3(s * 0.066, -0.02, 0.012), vec3(0.034, 0.056, 0.064), |_, _| FUR);
        ball(g, vec3(s * 0.07, -0.073, 0.044), vec3(0.02, 0.0145, 0.055), |_, _| PALE);
    }
}
