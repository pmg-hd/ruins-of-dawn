//! Each stream ends at the first obstruction. There is no fixed image
//! of the solution. Turning one handle also moves a neighbouring row.
use super::*;
use puzzle::Rack;
use sculpture::{blade, oval};
use works::{Solid, solid_model};
const DX: f32 = 1.824;
const DY: f32 = 1.719;
fn at(p: Vec3) -> Vec3 {
    p + vec3(0., 5.168, 10.507)
}
fn level(i: usize, n: usize) -> f32 {
    DY * (0.5 * (n - 1) as f32 - i as f32)
}
fn height(n: usize) -> f32 {
    n as f32 * 0.5 * DY + 0.831
}
pub(super) const HUB: Vec3 = vec3(126., 11.418, 15.112);
#[derive(Default)]
pub(super) struct Water {
    wheel: Solid,
    stone: usize,
    slot: usize,
    drop: usize,
    lengths: [usize; 5],
    marker: usize,
    cupped: usize,
}
fn lath(b: &mut Builder, open: bool) -> usize {
    let mut panel = Model::new();
    if open {
        for s in [-1., 1.] {
            box_at(
                &mut panel,
                Mat::Tiles,
                X * s * 0.671,
                vec3(0.194, 0.454, 0.487),
                MINT,
            );
            box_at(
                &mut panel,
                Mat::Gold,
                X * s * 0.584 - Z * 0.443,
                vec3(0.077, 0.421, 0.137),
                LIME,
            );
        }
        let span: Vec<Vec3> = (0..=10)
            .map(|i| {
                let a = PI * i as f32 / 10.;
                vec3(0.606 * a.cos(), -0.425 + 0.211 * a.sin(), 0.021)
            })
            .collect();
        part(&mut panel, Mat::Gold, BRASS).tube(&span, 0.088, 0.084, 8);
    } else {
        box_at(
            &mut panel,
            Mat::Marble,
            Vec3::ZERO,
            vec3(0.862, 0.453, 0.496),
            LIME,
        );
        box_at(
            &mut panel,
            Mat::Trim,
            -Z * 0.513,
            vec3(0.792, 0.382, 0.059),
            INK,
        );
        let center = -Z * 0.581;
        let brass = part(&mut panel, Mat::Gold, BRASS);
        for s in [-1., 1.] {
            blade(brass, center, center + X * s * 0.696, -Z, 0.256, 0.139)
        }
        oval(brass, center, vec3(0.133, 0.207, 0.17), Quat::IDENTITY, 9);
    }
    b.model(panel)
}
fn housing(b: &mut Builder, p: Vec3, n: usize) {
    let q = at(p);
    let h = height(n);
    solid(
        b,
        Mat::StoneDeep,
        q + Z * 1.068,
        vec3(6.494, h + 1.632, 0.513),
        INK,
    );
    let mut edge = Buf {
        tint: BRASS,
        ..Default::default()
    };
    for sign in [-1., 1.] {
        let base = q + X * sign * 5.932;
        let toe = base.with_y(p.y);
        let lip = base + Y * (h + 0.461);
        tube(b, toe - Y * 0.271, lip, 0.834, Mat::Stone, LIME);
        solid(
            b,
            Mat::StoneDeep,
            base - Z * 0.904,
            vec3(1.182, h + 0.043, 0.326),
            INK,
        );
        for (i, v) in [0.319, h + 4.712, h + 5.787].into_iter().enumerate() {
            let k = toe + Y * v;
            let size = 1.298 - i as f32 * 0.136;
            solid(b, Mat::Stone, k, vec3(size, 0.313, size), LIME)
        }
        let pos = q + X * sign * DX;
        let top = pos + Y * (h + 0.864);
        let mut pipe = Buf {
            tint: vec3(0.113, 0.461, 0.397),
            ..Default::default()
        };
        pipe.tube(
            &[
                top + Z * 4.76 - Y * 2.738,
                top + Z * 4.761,
                top + Z * 3.824,
                top + Z * 0.421,
                top - Y * 0.367,
                top - Y * 0.859,
            ],
            0.564,
            0.378,
            12,
        );
        cast(b, Mat::Trim, top, &pipe);
        let mouth = pos + Y * (h + 0.073);
        ring(&mut edge, mouth, Y, 0.451, 0.083, 16);
        ring(&mut edge, pos - Y * h, Y, 0.628, 0.151, 16);
        let basin = pos - Y * h;
        let mut bowl = Buf {
            tint: MOSS,
            ..Default::default()
        };
        bowl.lathe(
            Frame3::at(basin),
            &[
                (0., -0.491),
                (0.441, -0.441),
                (0.738, -0.188),
                (0.673, 0.026),
                (0.616, -0.084),
                (0.423, -0.287),
                (0., -0.331),
            ],
            18,
            true,
        );
        cast(b, Mat::Marble, basin, &bowl);
        tube(
            b,
            basin.with_y(p.y - 0.164),
            basin - Y * 0.361,
            0.337,
            Mat::Trim,
            BRASS,
        );
        lamp(b, mouth - Z * 0.814, vec3(0.123, 1.713, 2.379), 4.317);
    }
    for j in 0..n {
        let line = q + Y * level(j, n);
        for s in [-1., 1.] {
            let a = line + X * 5.801 * s - Z * 1.373;
            tube(
                b,
                a + Z * 0.259,
                a - Z * 0.231,
                0.649,
                Mat::Cloth,
                controls::COLOURS[j],
            );
            ring(&mut edge, a - Z * 0.209, Z, 0.644, 0.064, 14);
            for k in 0..=j {
                let v = a + X * (k as f32 - j as f32 * 0.5) * 0.168 - Z * 0.303;
                edge.tube(&[v - Y * 0.22, v + Y * 0.22], 0.059, 0.046, 7);
            }
        }
        for v in [-0.41, 0.39] {
            let p = line + Y * v + Z * 0.366;
            tube(b, p - X * 5.471, p + X * 5.471, 0.091, Mat::Trim, BRASS)
        }
    }
    let left = q + X * 7.087;
    let upper = left + Y * level(0, n);
    let lower = left + Y * level(n - 1, n);
    for p in [upper, lower] {
        ring(&mut edge, p, Z, 0.731, 0.183, 18);
        tube(b, p - X * 1.391, p, 0.22, Mat::Trim, INK);
    }
    for s in [-1., 1.] {
        let w = X * s * 0.652;
        edge.tube(&[upper + w, lower + w], 0.097, 0.092, 7)
    }
    cast(b, Mat::Gold, q, &edge);
}
fn waterwheel(b: &mut Builder, w: &mut Water) {
    let mut m = Model::new();
    for z in [-0.897, 0.897] {
        let q = Z * z;
        let rim = part(&mut m, Mat::Wood, vec3(0.898, 0.682, 0.412));
        ring(rim, q, Z, 4.716, 0.294, 44);
        ring(rim, q, Z, 1.768, 0.269, 30);
        for j in 0..12 {
            let a = j as f32 * TAU / 12.;
            let d = vec3(a.sin(), a.cos(), 0.);
            rim.tube(&[q + d * 0.84, q + d * 4.871], 0.284, 0.153, 8);
        }
        ring(
            part(&mut m, Mat::Trim, BRASS),
            q + Z * z * 0.183,
            Z,
            4.729,
            0.171,
            44,
        );
    }
    for j in 0..12 {
        let a = TAU * j as f32 / 12.;
        let v = vec3(a.sin(), a.cos(), 0.);
        let q = v * 5.227;
        let r = Quat::from_rotation_z(-a);
        let cup = if j == 0 {
            part(&mut m, Mat::Glow, MINT)
        } else {
            part(&mut m, Mat::Trim, vec3(0.774, 0.449, 0.258))
        };
        cup.bevel_box(Frame3 { at: q, rot: r }, vec3(0.721, 0.123, 1.209), 0.074);
        for s in [-1., 1.] {
            cup.bevel_box(
                Frame3 {
                    at: q + r * vec3(0.69 * s, 0.308, 0.),
                    rot: r,
                },
                vec3(0.113, 0.364, 1.133),
                0.065,
            );
        }
        if j == 0 {
            ring(
                part(&mut m, Mat::Gold, BRASS),
                q - Z * 1.271,
                Z,
                0.818,
                0.127,
                14,
            );
        }
    }
    let hub = part(&mut m, Mat::Gold, BRASS);
    // The barrel of the wheel is capped at both bearings. A tube
    // alone leaves a crawl space inside the rotating axle.
    hub.lathe(
        Frame3 {
            at: Vec3::ZERO,
            rot: Quat::from_rotation_arc(Y, Z),
        },
        &[
            (0., -1.679),
            (1.062, -1.679),
            (1.117, -1.614),
            (1.144, 1.662),
            (1.093, 1.721),
            (0., 1.721),
        ],
        16,
        false,
    );
    oval(
        hub,
        -Z * 1.431,
        vec3(1.074, 1.143, 0.661),
        Quat::IDENTITY,
        18,
    );
    w.wheel = solid_model(b, m);
    let head = HUB + Y * 7.413;
    for s in [-1., 1.] {
        let p = HUB + X * s * 7.372;
        let low = p.with_y(C.y);
        tube(b, low - Y * 0.183, p + Y * 9.716, 0.837, Mat::Stone, MOSS);
        tube(b, low, p + Y * 0.49, 1.17, Mat::Stone, LIME);
        girder(
            b,
            p + Y * 6.661,
            p - X * s * 3.117 + Y * 8.803,
            0.311,
            0.362,
            Mat::Wood,
            LIME,
        )
    }
    girder(
        b,
        head - X * 8.581 + Y * 1.341,
        head + X * 8.581 + Y * 1.341,
        0.834,
        0.773,
        Mat::Wood,
        LIME,
    );
    for s in [-1., 1.] {
        let a = head + X * s * 5.298;
        let c = a - X * 4.866 * s;
        tube(b, a + Y * 0.162, c + Y * 0.161, 0.41, Mat::Trim, MOSS)
    }
    let mut trough = Buf {
        tint: BRASS,
        ..Default::default()
    };
    trough.tube(
        &[
            head + Y * 0.182 + Z * 10.312,
            head + Y * 0.182 + Z * 0.52,
            head - Y * 0.428,
            head - Y * 0.78,
        ],
        0.692,
        0.467,
        12,
    );
    cast(b, Mat::Gold, head, &trough);
    lamp(
        b,
        HUB + vec3(3.771, 2.974, -2.41),
        vec3(3.152, 1.791, 0.426),
        8.295,
    );
    let mut spot = Model::new();
    ring(
        part(&mut spot, Mat::Glow, MINT),
        Vec3::ZERO,
        Z,
        0.848,
        0.147,
        15,
    );
    w.cupped = b.model(spot)
}
impl Water {
    pub fn physical(&self, c: &City, _t: f32, f: &Keys, put: &mut impl FnMut(Solid, Vec3, Quat)) {
        let angle = if f.contains(&FlourGate) {
            city::mill_angle(c.clutch)
        } else {
            PI * 0.841
        };
        put(self.wheel, HUB, Quat::from_rotation_z(angle))
    }
    pub fn draw(&self, c: &City, t: f32, f: &Keys, put: &mut impl FnMut(usize, Vec3, Quat)) {
        let id = Quat::IDENTITY;
        if f.contains(&FlourGate) {
            let top = HUB + Y * 6.534;
            put(self.lengths[0], top, id);
            if city::aligned(c.clutch) && !f.contains(&Mill) {
                put(self.cupped, top - Z * 1.466, id)
            }
            if f.contains(&Mill) {
                put(self.marker, C + vec3(0., 1.31, 4.881), id)
            }
        }
        for (p, n, key) in [(J, 3, CanalPaddle), (M, 4, WheelPath)] {
            let q = at(p);
            let rack = Rack::read(f, n == 4);
            for j in 0..n {
                let mut left = 0.;
                if let Some((k, i, u)) = c.start
                    && key == k
                {
                    let r = 1. - city::ease(u / 0.671);
                    if i == j {
                        left = -r;
                    }
                    if (i + 1) % n == j {
                        left = if j == 0 { -r } else { r }
                    }
                }
                for x in 0..5 {
                    let a = (x as f32 + 0.5 + left).rem_euclid(5.) - 2.5;
                    let base = q + vec3(a * DX, level(j, n), 0.);
                    let back = (a.abs() - 2.).max(0.) * 1.36;
                    put(
                        if rack.slit(j, x) {
                            self.slot
                        } else {
                            self.stone
                        },
                        base + Z * back,
                        id,
                    )
                }
            }
            for col in [1, 3] {
                let a = q + X * ((col as f32 - 2.) * DX);
                let head = a + Y * height(n);
                let count = rack.falls(col, n);
                let full = count == n;
                let length = if full {
                    height(n) * 2.
                } else {
                    height(n) - level(count, n) - 0.437
                };
                if full {
                    put(self.marker, a - Y * height(n), id);
                }
                let steps = (length / 1.193).floor() as usize;
                put(self.lengths[count], head, id);
                for j in 0..=steps {
                    let v = (j as f32 + 0.5 + (t * 2.746).fract()) / (steps as f32 + 1.44);
                    put(self.drop, head - Y * length * v - Z * 0.177, id);
                }
            }
        }
    }
}
pub(super) fn build(b: &mut Builder, w: &mut Water) {
    for (p, n) in [(J, 3), (M, 4)] {
        housing(b, p, n)
    }
    w.stone = lath(b, false);
    w.slot = lath(b, true);
    for (i, m) in w.lengths.iter_mut().enumerate() {
        let mut seg = Model::new();
        part(&mut seg, Mat::Glow, MINT).tube(
            &[Vec3::ZERO, -Y * (1.25 + DY * i as f32)],
            0.139,
            0.133,
            9,
        );
        *m = b.model(seg)
    }
    let mut drop = Model::new();
    oval(
        part(&mut drop, Mat::Marble, MINT),
        Vec3::ZERO,
        vec3(0.104, 0.181, 0.099),
        Quat::IDENTITY,
        7,
    );
    w.drop = b.model(drop);
    let mut splash = Model::new();
    let g = part(&mut splash, Mat::Glow, MINT);
    ring(g, Y * 0.029, Y, 0.399, 0.087, 14);
    for j in 0..7 {
        let q = Quat::from_rotation_y(TAU * j as f32 / 7.);
        let p = q * (Y * 0.238 + X * 0.227);
        oval(
            g,
            p,
            vec3(0.118, 0.382, 0.106),
            q * Quat::from_rotation_z(-0.592),
            6,
        )
    }
    w.marker = b.model(splash);
    waterwheel(b, w);
}
