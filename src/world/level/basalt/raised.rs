//! Route of the iron rib above the broken rack. The inspection
//! cradle on the inside cable can be called from either landing.
use super::*;
use apparatus::{Solid, moving};
use design::*;
#[derive(Default)]
pub(super) struct Line {
    pub rib: Solid,
    bend: usize,
    flow: usize,
    bearing: usize,
}
const TRACK: [Vec3; 3] = [
    vec3(141., 45.412, 7.665),
    vec3(141., 45.412, 72.),
    vec3(102.97, 45.412, 72.),
];
pub(super) fn cradle(k: &Kiln, f: &Keys) -> Vec3 {
    let u = cycles::ease(k.feed);
    let p = if u < 0.62 {
        TRACK[0].lerp(TRACK[1], u / 0.62)
    } else {
        TRACK[1].lerp(TRACK[2], (u - 0.62) / 0.38)
    };
    let y = if f.contains(&RibSocket) {
        4.91
    } else {
        (k.wrong * PI / 2.18).sin() * 2.24
    };
    p - Y * y
}
fn tile(j: usize) -> Vec3 {
    M + vec3(
        [-1.871, -1.871, 1.871, 1.871][j],
        [6.582, 3.029, 3.029, 6.582][j],
        9.087,
    )
}
impl Line {
    pub fn draw(&self, k: &Kiln, t: f32, f: &Keys, put: &mut impl FnMut(usize, Vec3, Quat)) {
        let n = crooks(f);
        let open = connected(n);
        for j in 0..4 {
            let delta = match k.turned {
                Some((RibSocket, h, u)) if h == j => 1. - cycles::ease(u / 0.77),
                _ => 0.,
            };
            let q = Quat::from_rotation_z((notch(n, j) as f32 - delta) * FRAC_PI_2);
            let p = tile(j);
            put(self.bend, p, q);
            if j < open {
                put(self.flow, p - Z * 0.213, q);
                let u = (t * 0.923).fract();
                let v = if j == 1 || j == 2 { 1. - u } else { u };
                put(
                    self.bearing,
                    p + q * (X * (1. - v).powi(2) * 1.747 + Y * v.powi(2) * 1.747) - Z * 0.344,
                    q,
                );
            }
        }
    }
}
fn forks(b: &mut Builder, w: &mut Molds) {
    gauges::frame(b, M, 7.037, 9.743);
    for (j, c) in controls::DYES[..4].iter().copied().enumerate() {
        let p = tile(j);
        let mut g = Buf {
            tint: c,
            ..Default::default()
        };
        g.lathe(
            Frame3 {
                at: p,
                rot: Quat::from_rotation_x(FRAC_PI_2),
            },
            &[(0., -0.11), (1.656, -0.104), (1.746, 0.061), (1.746, 0.331)],
            20,
            false,
        );
        cast(b, Mat::Cloth, p, &g);
        let mut guides = Buf {
            tint: BRASS,
            ..Default::default()
        };
        ring(&mut guides, p + Z * 0.052, Z, 1.69, 0.067, 31);
        for n in 0..12 {
            let a = (n as f32 + 0.5) * PI / 6.;
            let d = vec3(a.cos(), a.sin(), 0.);
            rivet(&mut guides, p + d * 1.451 - Z * 0.119, -Z, 0.073);
        }
        cast(b, Mat::Trim, p, &guides);
        let side = if j < 2 { -1. } else { 1. };
        let r = p + X * side * 2.632 - Y * 0.619;
        for i in 0..=j {
            let u = r + X * ((i as f32 - j as f32 * 0.5) * 0.283);
            tube(b, u - Y * 0.293, u + Y * 0.293, 0.102, Mat::Gold, SALT);
        }
    }
    for j in [0, 3] {
        let d = if j == 0 { -X } else { X };
        let p = tile(j);
        tube(b, p + d * 1.766, p + d * 4.434, 0.303, Mat::Trim, BRASS);
        tube(
            b,
            p + d * 2.845,
            p + d * 4.041,
            0.346,
            if j == 0 { Mat::Glow } else { Mat::Marble },
            SALT,
        );
    }
    let mut piece = Model::new();
    let mut live = Model::new();
    let pts: Vec<_> = (0..=13)
        .map(|j| {
            let u = j as f32 / 13.;
            X * (1. - u).powi(2) * 1.76 + Y * u.powi(2) * 1.76 - Z * 0.237
        })
        .collect();
    part(&mut piece, Mat::Trim, INK).tube(&pts, 0.366, 0.366, 9);
    part(&mut live, Mat::Glow, JADE).tube(&pts, 0.191, 0.191, 9);
    w.raised.bend = b.model(piece);
    w.raised.flow = b.model(live);
    w.raised.bearing = gauges::marker(b, Mat::Marble, Vec3::splat(0.165), SALT);
}
const LOW: Vec3 = vec3(78.97, 23., 17.);
const HIGH: Vec3 = vec3(78.97, 38., 55.);
impl Kiln {
    pub(crate) fn platform(&self, m: &Mover) -> Vec3 {
        m.a.lerp(m.b, cycles::ease(self.ride))
    }
    pub(super) fn recall(&mut self, p: Vec3, dt: f32, ev: &mut Vec<Event>) {
        let goal = if self.down { 0. } else { 1. };
        if self.ride != goal {
            self.ride += (goal - self.ride).clamp(-dt / 6.27, dt / 6.27);
            if self.ride == goal {
                ev.push(Event::Sfx(Sfx::Bell, if self.down { LOW } else { HIGH }));
            }
            return;
        }
        for (stop, dir, low) in [(LOW, -Z, true), (HIGH, Z, false)] {
            let q = p - stop;
            if q.x.abs() > 2.93 || q.y.abs() > 0.573 {
                continue;
            }
            if (3.02..10.91).contains(&q.dot(dir)) {
                self.down = low;
                self.riding = false;
            } else if !self.riding && low == self.down && q.z.abs() < 1.26 && q.x.abs() < 1.98 {
                self.riding = true;
                self.down = !low;
                ev.push(Event::Sfx(Sfx::Lever, p));
            }
        }
    }
}

// The rigger's deck is too low to reach the upper quay or the unpowered
// carriage. A gate on the quay still controls all transport across the
// ravine. The ladder sits outside the whole sweep of a returning car.
fn inspection(b: &mut Builder) {
    use super::super::craft::sling;
    let base = LOW - Z * 3.147 - Y * 6.783;
    // Split the rescue run at a bedrock step. A dropped passenger
    // can descend to the ladder. Climbing up from the mill must not
    // grant access to the upper cable before the rib is seated.
    let toe = base + Z * 11.728;
    let foot = toe + Y * 5.247;
    sling(b, base, toe + Z * 0.094, 3.486);
    let mid = foot.with_y(-15.967).lerp(foot, 0.5);
    // A heel can land exactly on the outer corner of this buttress.
    // Keep the visible chamfer inside the inset of the collision box.
    let core = mid + Z * 0.737 - Y * 0.137;
    let half = vec3(3.848, (foot.y - mid.y) - 0.083, 0.739);
    painted(b, Mat::Rock, core, half, FLINT, 0.039);
    b.hull_at(Frame3::at(core), half - Vec3::splat(0.024), Surface::Stone);
    let stripe = toe + Y * 2.534 - Z * 0.093;
    for i in -1..=1 {
        let edge = stripe + X * i as f32 * 1.743;
        for s in [-1., 1.] {
            rod(
                b,
                Mat::Gold,
                edge + X * 0.666 + Y * s * 0.853,
                edge - X * 0.581,
                0.106,
                BRASS,
            )
        }
    }
    lamp(
        b,
        stripe - X * 1.757 - Z * 0.568,
        vec3(1.689, 1.318, 0.683),
        4.913,
    );
    let head = HIGH + Z * 3.139 - Y * 7.264;
    sling(b, foot, head, 3.547);
    let lip = LOW - Z * 2.938 - X * 5.646;
    let side = base + Z * 1.912 + Y * 0.049;
    sling(b, side - X * 3.377, side - X * 7.595, 1.886);
    shelf::ladder(b, lip, Z, lip.y - side.y);
    b.leg(Move::Walk, side - X * 4.023, side - X * 6.574);
    // Carry the net on paired basalt piles and copper suspension eyes.
    for s in [-1., 1.] {
        let low = foot + X * s * 3.314;
        let high = head + X * s * 3.314;
        let mut wire = Buf {
            tint: BRASS,
            ..Default::default()
        };
        for (i, u) in [0.166, 0.414, 0.683, 0.873].into_iter().enumerate() {
            let joint = low.lerp(high, u);
            let stem = joint - Y * 0.389;
            tube(b, stem.with_y(-15.954), stem, 0.479, Mat::Rock, FLINT);
            tube(
                b,
                stem - Y * 0.413,
                stem + Y * 0.304,
                0.641,
                Mat::Trim,
                OXIDE,
            );
            let end = joint + Y * 1.027;
            tube(b, joint - Y * 0.249, end, 0.108, Mat::Trim, BRASS);
            ring(&mut wire, end, X, 0.19, 0.052, 10);
            if i == 0 {
                ball(b.buf(Mat::Glow, end), end + Y * 0.207, 0.131);
                lamp(b, end + Y, vec3(1.39, 0.873, 0.228), 4.931)
            }
        }
        tube(
            b,
            low.lerp(high, 0.166) + Y,
            low.lerp(high, 0.873) + Y,
            0.068,
            Mat::Trim,
            OXIDE,
        );
        cast(b, Mat::Gold, foot, &wire);
    }
}

fn return_line(b: &mut Builder) {
    let mut m = Model::new();
    let mut shape = Buf::default();
    let o = Vec3::ZERO;
    box_at(
        &mut m,
        Mat::Wood,
        -Y * 0.236,
        vec3(2.591, 0.236, 2.981),
        SALT,
    );
    shape.bevel_box(Frame3::at(-Y * 0.236), vec3(2.535, 0.236, 2.937), 0.);
    for k in [-1., 1.] {
        let side = X * 2.424 * k;
        let top = side + Y * 4.844;
        part(&mut m, Mat::Trim, OXIDE).tube(
            &[
                side - Z * 2.797 - Y * 0.261,
                top,
                side + Z * 2.797 - Y * 0.261,
            ],
            0.134,
            0.131,
            9,
        );
        box_at(
            &mut m,
            Mat::Trim,
            side + Y * 0.71,
            vec3(0.111, 0.82, 2.784),
            FLINT,
        );
        shape.bevel_box(Frame3::at(side + Y * 0.71), vec3(0.104, 0.795, 2.751), 0.);
        let wire = top - Y * 0.413;
        tube(
            b,
            LOW + wire - Z * 1.673,
            HIGH + wire + Z * 1.673,
            0.073,
            Mat::Gold,
            BRASS,
        );
        for (end, d) in [(LOW, -Z), (HIGH, Z)] {
            let a = end + wire + d * 2.151;
            tube(
                b,
                a.with_y(end.y - 9.871),
                a + Y * 0.87,
                0.207,
                Mat::Trim,
                INK,
            );
            tube(b, a - d * 1.137, a + d * 0.473, 0.284, Mat::Trim, BRASS);
        }
        let gear = part(&mut m, Mat::Trim, BRASS);
        gear.tube(&[top - X * 0.181, top + X * 0.181], 0.497, 0.497, 16);
    }
    box_at(
        &mut m,
        Mat::Trim,
        Y * 4.25,
        vec3(2.649, 0.147, 0.198),
        OXIDE,
    );
    ring(
        part(&mut m, Mat::Gold, BRASS),
        o - Y * 0.023,
        Y,
        1.621,
        0.055,
        24,
    );
    let col = b.mesh_hull(&shape, Surface::Wood);
    let model = b.model(m);
    b.level.movers.push(Mover {
        requires: Some(RibSocket),
        model,
        col,
        a: LOW,
        b: HIGH,
        period: 12.54,
        phase: 0.,
    });
    b.leg(Move::Ride, HIGH, LOW);
    inspection(b);
}

pub(super) fn build(b: &mut Builder, w: &mut Molds) {
    forks(b, w);
    return_line(b);
    let mut m = Model::new();
    box_at(
        &mut m,
        Mat::Trim,
        Vec3::ZERO,
        vec3(1.64, 0.273, 2.047),
        OXIDE,
    );
    for j in -3..=3 {
        let p = Y * 0.214 + Z * j as f32 * 0.49;
        part(&mut m, Mat::Trim, SHALE).tube(&[p - X * 1.941, p + X * 1.941], 0.237, 0.232, 9);
    }
    for s in [-1., 1.] {
        let p = X * 1.263 * s;
        part(&mut m, Mat::Trim, BRASS).tube(
            &[p - Z * 1.394, p + Y * 1.817, p + Z * 1.394],
            0.179,
            0.173,
            8,
        );
        let pivot = p + Y * 1.893;
        part(&mut m, Mat::Wood, SALT).tube(&[pivot - X * 0.3, pivot + X * 0.3], 0.401, 0.403, 13);
        let rail = p + Y * 1.521;
        tube(
            b,
            TRACK[0] + rail - Z * 1.266,
            TRACK[1] + rail + Z * 1.335,
            0.187,
            Mat::Trim,
            BRASS,
        );
        tube(
            b,
            TRACK[1] + rail + Z * s * 1.263,
            TRACK[2] + Y * 1.521 + Z * s * 1.263 - X * 0.908,
            0.185,
            Mat::Trim,
            BRASS,
        );
    }
    for p in [
        TRACK[0],
        TRACK[1],
        TRACK[2],
        TRACK[0].lerp(TRACK[1], 0.47),
        TRACK[1].lerp(TRACK[2], 0.54),
    ] {
        let side = if p == TRACK[2] || p.x < 140. { Z } else { X };
        let q = p + Y * 2.743;
        for s in [-1., 1.] {
            let a = q + side * s * 2.927;
            let base = if p == TRACK[2] || p == TRACK[0] || p == TRACK[1] {
                a.with_y(37.63)
            } else {
                a.with_y(-15.61)
            };
            tube(b, base, a + Y * 0.217, 0.291, Mat::Trim, FLINT);
            tube(
                b,
                q + side * s * 1.263,
                q + side * s * 1.263 - Y * 1.267,
                0.127,
                Mat::Gold,
                BRASS,
            );
        }
        girder(
            b,
            q - side * 3.29,
            q + side * 3.29,
            0.31,
            0.251,
            Mat::Trim,
            OXIDE,
        );
    }
    solid(
        b,
        Mat::Trim,
        TRACK[2].with_y(38.974),
        vec3(1.751, 1.245, 2.482),
        FLINT,
    );
    w.raised.rib = moving(b, m);
}
