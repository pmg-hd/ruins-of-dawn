//! Three dies, three casts. Select any unfinished one. The brass
//! bosses above it count the bells. A second row lights on each
//! actual stroke so the mechanism remains playable without sound.
use super::*;
use apparatus::{Solid, moving};
use design::*;
#[derive(Default)]
pub(super) struct Glass {
    pub chute: Solid,
    point: usize,
    mark: usize,
    broken: usize,
    stream: usize,
    done: usize,
    up: usize,
}
fn outlet(slot: usize) -> Vec3 {
    E + vec3((slot as f32 - 1.) * 4.181, 1.56, 8.192)
}
pub(super) fn spout(k: &Kiln, f: &Keys) -> Vec3 {
    let p = outlet(nozzle(f)) + Y * 2.917;
    if let Some((MiddleSpout, src, u)) = k.turned {
        return (outlet(src) + Y * 2.917).lerp(p, cycles::ease(u / 0.78));
    }
    p
}
fn mark(slot: usize, i: usize) -> Vec3 {
    outlet(slot) + vec3((i as f32 - 1.) * 0.846, 4.742, -0.552)
}
fn low_mark(slot: usize, i: usize) -> Vec3 {
    outlet(slot) + vec3((i as f32 - 1.) * 0.78, 0.897, -1.47)
}
fn pin(slot: usize, i: usize) -> Vec3 {
    mark(slot, i) + Y * 0.913
}
impl Glass {
    pub fn draw(&self, k: &Kiln, t: f32, f: &Keys, put: &mut impl FnMut(usize, Vec3, Quat)) {
        let id = Quat::IDENTITY;
        let slot = nozzle(f);
        let p = outlet(slot);
        for (j, &key) in BRIDGES.iter().enumerate() {
            let base = outlet(SPOUT[j]);
            if f.contains(&key) {
                put(self.done, base + Y * 0.479, id);
                for i in 0..BELLS[j] {
                    put(self.up, mark(SPOUT[j], i), id)
                }
            }
            if let Some((r, u)) = k.poured
                && j == r
            {
                let lift = cycles::ease(u / 1.45) * 11.51;
                for m in 0..13 {
                    let shift = (m as f32 * 2.836 + t * 2.17).sin();
                    put(
                        self.point,
                        PLATES[r]
                            + vec3(
                                shift * 3.361,
                                lift - 11.189 + u * 0.845,
                                (m as f32 - 6.) * 0.861,
                            ),
                        id,
                    );
                }
            }
        }
        if k.casting.is_some() {
            put(self.stream, p + Y * 1.576, id);
            for i in 0..k.chimes() {
                put(self.mark, mark(slot, i), id);
                put(self.mark, low_mark(slot, i) - Z * 0.137, id)
            }
            for j in 0..4 {
                put(
                    self.point,
                    p + vec3(
                        (t * 4.77 + j as f32).sin(),
                        0.667,
                        0.471 * (t * 2.632 + j as f32).cos(),
                    ),
                    id,
                );
            }
        }
        if k.spoiled {
            for j in -2..=2 {
                let n = j as f32;
                put(
                    self.broken,
                    p + vec3(n * 0.446, 0.558, n.sin() * 0.186),
                    Quat::from_rotation_z(n * 0.381),
                );
            }
        }
    }
}
pub(super) fn build(b: &mut Builder, w: &mut Molds) {
    gauges::frame(b, E, 7.57, 8.173);
    for (j, &slot) in SPOUT.iter().enumerate() {
        let p = outlet(slot);
        let mut die = Buf {
            tint: INK,
            ..Default::default()
        };
        die.lathe(
            Frame3::yaw(p, 0.178),
            &[
                (1.731, -1.718),
                (1.288, -1.156),
                (1.178, -0.538),
                (1.693, 0.047),
                (1.761, 0.414),
                (1.476, 0.498),
                (1.218, 0.061),
                (0., 0.011),
            ],
            12,
            false,
        );
        cast(b, Mat::StoneDeep, p, &die);
        let mut rim = Buf {
            tint: BRASS,
            ..Default::default()
        };
        ring(&mut rim, p + Y * 0.361, Y, 1.743, 0.094, 16);
        ring(&mut rim, p - Y * 0.785, Y, 1.264, 0.108, 16);
        cast(b, Mat::Gold, p, &rim);
        let holder = p + Y * 5.173 + Z * 0.634;
        solid(b, Mat::Trim, holder, vec3(1.774, 1.104, 1.017), INK);
        for i in 0..3 {
            let q = pin(slot, i);
            let low = low_mark(slot, i);
            tube(b, low - Y * 1.24, low, 0.102, Mat::Trim, INK);
            tube(b, low + Z * 0.115, low - Z * 0.099, 0.358, Mat::Trim, FLINT);
            let mut trim = Buf {
                tint: if i < BELLS[j] { BRASS } else { INK },
                ..Default::default()
            };
            ring(&mut trim, low - Z * 0.124, Z, 0.299, 0.062, 13);
            cast(b, Mat::Trim, low, &trim);
            let r = mark(slot, i);
            if i < BELLS[j] {
                let mut line = Buf {
                    tint: BRASS,
                    ..Default::default()
                };
                line.lathe(
                    Frame3::at(q),
                    &[
                        (0.372, -0.241),
                        (0.261, -0.117),
                        (0.204, 0.157),
                        (0.079, 0.287),
                        (0., 0.287),
                    ],
                    11,
                    false,
                );
                ball(&mut line, q - Y * 0.271, 0.114);
                cast(b, Mat::Gold, q, &line);
            }
            tube(b, r + Z * 0.13, r - Z * 0.131, 0.333, Mat::Trim, FLINT);
            let mut seal = Buf {
                tint: SALT,
                ..Default::default()
            };
            ring(&mut seal, r - Z * 0.134, Z, 0.296, 0.046, 14);
            cast(b, Mat::Gold, r, &seal);
        }
        let peak = p + Y * 3.101;
        for sign in [-1., 1.] {
            let a = peak + X * sign * 1.467 + Z * 0.751;
            tube(b, a - Y * 2.12, a + Y * 0.52, 0.101, Mat::Trim, BRASS);
        }
        lamp(
            b,
            p + Y * 1.549 - Z * 1.077,
            vec3(4.661, 1.082, 0.173),
            4.512,
        );
        let heel = p - Z * 1.53 - Y * 1.571;
        for i in 0..=j {
            ring(
                b.buf(Mat::Trim, heel),
                heel + X * (i as f32 - 0.5 * j as f32) * 0.503,
                Y,
                0.181,
                0.053,
                12,
            );
        }
    }
    let rail = E + vec3(0., 5.181, 8.972);
    tube(
        b,
        rail - X * 6.794,
        rail + X * 6.794,
        0.235,
        Mat::Trim,
        BRASS,
    );
    let mut nozzle = Model::new();
    let mut spigot = Buf {
        tint: OXIDE,
        ..Default::default()
    };
    spigot.lathe(
        Frame3::at(Vec3::ZERO),
        &[
            (0.314, -0.921),
            (0.557, -0.733),
            (0.691, 0.71),
            (0.896, 0.761),
            (0.849, 0.943),
            (0., 0.94),
        ],
        9,
        false,
    );
    part(&mut nozzle, Mat::Trim, SALT).append(&spigot, Mat4::IDENTITY);
    ring(
        part(&mut nozzle, Mat::Gold, BRASS),
        Y * 0.351,
        Y,
        0.709,
        0.117,
        16,
    );
    box_at(
        &mut nozzle,
        Mat::Trim,
        vec3(0., 0.536, 0.699),
        vec3(0.83, 0.414, 0.336),
        BRASS,
    );
    let g = &mut w.glass;
    g.chute = moving(b, nozzle);
    g.point = gauges::marker(b, Mat::Ember, Vec3::splat(0.089), SALT);
    g.stream = gauges::marker(b, Mat::Ember, vec3(0.184, 1.503, 0.191), FLAME);
    g.broken = gauges::marker(b, Mat::Rock, vec3(0.27, 0.17, 0.459), OXIDE);
    g.done = gauges::marker(b, Mat::Pane, vec3(1.019, 0.131, 0.962), JADE);
    let circle = |b: &mut Builder, mat, c| {
        let mut m = Model::new();
        part(&mut m, mat, c).tube(&[-Z * 0.224, Z * 0.142], 0.224, 0.224, 12);
        box_at(&mut m, mat, -Z * 0.232, vec3(0.144, 0.144, 0.013), c);
        b.model(m)
    };
    g.mark = circle(b, Mat::Ember, FLAME);
    g.up = circle(b, Mat::Glow, JADE);
}
