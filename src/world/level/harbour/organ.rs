//! The works and two mouths of one wind chest. The little striped telltales go past
//! the lip only on the exhaust side. The bellows latch on successive
//! strokes and push the regulator round to the next duct. No timing
//! window and no reliance on sound or on the colour of the lamps.
use super::super::{craft::fixtures::*, shapes::Buf};
use super::*;
use Flag::*;
use bells::{BRASS, IVORY, Motion, TEAL, WINE, moving};
use carver::{HONEY, INK, MINT};
use std::collections::BTreeSet;

type Flags = BTreeSet<Flag>;
const Y: Vec3 = Vec3::Y;
const X: [f32; 2] = [70., 77.512];
const CHEST: Vec3 = vec3(73.756, 0., 117.784);
const OUTPUT: [usize; 4] = [2, 1, 1, 0];
const SEALS: [Flag; 3] = [LungOne, LungTwo, LungThree];

fn pressure(flags: &Flags) -> usize {
    if flags.contains(&ChoirOpen) {
        4
    } else {
        SEALS.iter().take_while(|key| flags.contains(*key)).count()
    }
}
#[derive(Clone, Debug, Default)]
pub(super) struct Breath {
    draft: [f32; 3],
    angle: [f32; 3],
    stops: [f32; 4],
    stroke: [f32; 3],
    vent: f32,
}
impl Breath {
    pub fn reset(&mut self, f: &Flags) {
        *self = Self::default();
        self.tick(f, 5.);
    }
    pub fn tick(&mut self, f: &Flags, dt: f32) {
        let h = pressure(f);
        for (i, s) in self.stops.iter_mut().enumerate() {
            *s += ((i < h) as u8 as f32 - *s).clamp(-dt * 2.11, dt * 1.67);
        }
        for i in 0..3 {
            let goal = if h == 4 {
                0.
            } else if OUTPUT[h] == i {
                1.
            } else {
                -1.
            };
            self.draft[i] += (goal - self.draft[i]).clamp(-dt * 3.19, dt * 3.19);
            self.angle[i] = (self.angle[i] + dt * 3.7 * self.draft[i]) % (PI * 2.);
            self.stroke[i] = (self.stroke[i] - dt * 2.35).max(0.);
        }
        self.vent = (self.vent - dt * 0.94).max(0.)
    }
    pub fn pump(&mut self, f: &mut Flags, i: usize, p: Vec3, ev: &mut Vec<Event>) {
        let h = pressure(f);
        if h == 4 || i > 2 || (h > 0 && i == 2) {
            return;
        }
        self.stroke[i] = 1.;
        if OUTPUT[h] != i {
            // A backwash cannot raise the works bridge under a traveller.
            // Only the last stroke of the street organ can be vented.
            for flag in SEALS.iter().skip(h.saturating_sub(1).max(1)) {
                f.remove(flag);
            }
            self.vent = 1.;
            ev.push(Event::Sfx(Sfx::BlockPush, p));
            for d in [E, W] {
                ev.push(Event::Burst(
                    Burst::Drip,
                    p + d * 0.481 + S * 0.156,
                    Y * 1.97,
                ));
            }
            return;
        }
        if h < 3 {
            f.insert(SEALS[h]);
            ev.push(Event::Sfx(Sfx::Lever, p));
        } else {
            f.insert(ChoirOpen);
            ev.push(Event::Sfx(Sfx::Bell, p))
        }
    }
    pub fn pose(&self, k: Reed, time: f32, at: &mut Vec3, q: &mut Quat) {
        match k {
            Reed::Ring(i) => at.y -= (self.stroke[i] * PI).sin() * 0.528,
            Reed::Tell(i, j) => {
                let draft = self.draft[i];
                let flutter = (time * 7.7 + j as f32 * 0.871).sin() * 0.137;
                let outward = draft.max(0.);
                let side = if i == 0 { 1. } else { -1. };
                *q = Quat::from_rotation_y(side * outward * (-0.759 + j as f32 * 0.083))
                    * Quat::from_rotation_x(draft * (1.167 + flutter));
            }
            Reed::Fan(i) => {
                *q = Quat::from_rotation_z(self.angle[i]);
                *at += S * (self.draft[i] + 1.) * 0.273;
            }
            Reed::Pop(i) => at.y += self.stops[i] * 2.405,
            Reed::Spit(i) => {
                let age = (1. - self.vent) * 1.4;
                let speed = 3.248 + (i as f32 * 1.691).sin() * 1.034;
                if self.vent == 0. {
                    at.y -= 2.
                } else {
                    at.y += age * (speed - 5.289 * age)
                }
            }
        }
    }
}
#[derive(Clone, Copy)]
pub(super) enum Reed {
    Ring(usize),
    Tell(usize, usize),
    Pop(usize),
    Spit(usize),
    Fan(usize),
}
pub(super) fn mouth(b: &mut Builder, i: usize, p: Vec3) {
    let lip = p + Y * 3.761;
    let rot = Quat::from_rotation_arc(Y, S);
    let mut g = Buf {
        tint: INK,
        ..Default::default()
    };
    g.lathe(
        Frame3 { at: lip, rot },
        &[
            (0., -0.833),
            (0.873, -0.77),
            (0.898, 0.417),
            (0.817, 0.473),
            (0.724, 0.322),
            (0.707, -0.57),
            (0., -0.58),
        ],
        20,
        false,
    );
    cast(b, Mat::Wood, p, &g);
    let mut gilt = Buf {
        tint: BRASS,
        ..Default::default()
    };
    for (d, r, w) in [
        (0.47, 0.897, 0.092),
        (0.21, 0.963, 0.077),
        (-0.456, 1.091, 0.121),
    ] {
        ring(&mut gilt, lip + S * d, N, r, w, 19)
    }
    for j in 0..10 {
        let a = j as f32 * PI * 0.2;
        let n = Y * a.cos() + E * a.sin();
        let q = lip + S * 0.29 + n * 0.888;
        gilt.tube(&[q, q + n * 0.478 + N * 0.196], 0.138, 0.039, 7)
    }
    cast(b, Mat::Gold, p, &gilt);
    let mut fan = Model::new();
    let g = part(&mut fan, Mat::Trim, MINT);
    for j in 0..8 {
        let a = Quat::from_rotation_z(PI * j as f32 * 0.25);
        g.bevel_box(
            Frame3 {
                at: a * Y * 0.379,
                rot: a * Quat::from_rotation_y(0.404),
            },
            vec3(0.122, 0.337, 0.036),
            0.027,
        )
    }
    ball(part(&mut fan, Mat::Gold, BRASS), Vec3::ZERO, 0.26);
    moving(b, lip + N * 0.229, Motion::Reed(Reed::Fan(i)), fan);
    for j in 0usize..3 {
        let mut m = Model::new();
        let len = 2.27 - j.abs_diff(1) as f32 * 0.339;
        for k in 0..5 {
            let tone = if k % 2 == 0 { WINE } else { IVORY };
            let g = part(&mut m, Mat::Cloth, tone);
            g.surface(3, 4, |u, v| {
                let t = (k as f32 + v) * 0.2;
                vec3(
                    (u - 0.5) * 0.277 * (1.239 - t * 0.69),
                    -len * t,
                    0.161 * (t * 10. + u * 0.711).sin() * t,
                )
            })
        }
        let a = lip + E * ((j as f32 - 1.) * 0.324) + S * 0.684;
        moving(b, a, Motion::Reed(Reed::Tell(i, j)), m)
    }
    let q = p + S * 1.483;
    let mut handle = Model::new();
    let g = part(&mut handle, Mat::Gold, BRASS);
    ring(g, Vec3::ZERO, N, 0.396, 0.073, 18);
    g.tube(
        &[Y * 0.435, N * 0.164 + Y * 1.448, N * 0.976 + Y * 1.782],
        0.068,
        0.082,
        9,
    );
    moving(b, q + Y * 1.475, Motion::Reed(Reed::Ring(i)), handle);
    b.usable(UseKind::Port(Control::Vent(i)), q, S, true);
    // The scarlet slots feed the little fountains on a backwash.
    for s in [-1., 1.] {
        let c = q + E * s * 0.8;
        let mut g = Buf {
            tint: TEAL,
            ..Default::default()
        };
        ring(&mut g, c + Y * 0.065, Y, 0.314, 0.093, 14);
        cast(b, Mat::Trim, c, &g);
        for k in 0..5 {
            let mut m = Model::new();
            let at = c + Y * 0.074 + E * (k as f32 * 0.137 - 0.27);
            ball(part(&mut m, Mat::Glow, IVORY), Vec3::ZERO, 0.096);
            moving(b, at, Motion::Reed(Reed::Spit(k)), m)
        }
    }
    if i < 2 {
        sconce_side(b, p, if i == 0 { E } else { W });
    }
}
fn sconce_side(b: &mut Builder, p: Vec3, d: Vec3) {
    let a = p + d * 2.247 + N * 0.98;
    carver::block(b, Mat::Stone, a + Y * 5.17, vec3(0.471, 5.434, 0.63), IVORY);
    carver::sconce(b, a + Y * 4.207 + S * 0.57, S, 1.12);
    carver::planter(b, a + S * 1.367, 0.657, if d.x < 0. { 1 } else { 3 })
}

// Carved shutters frame the streamers from below as well as from the
// high landing. The same brass curls recur in all three cabinets.
pub(super) fn casework(b: &mut Builder, p: Vec3) {
    let face = p + N * 0.329;
    solid(
        b,
        Mat::Wood,
        face + Y * 2.585,
        vec3(2.061, 2.616, 0.109),
        INK,
    );
    for k in [-1., 1.] {
        let board = face + E * k * 1.448 + Y * 2.598;
        painted(b, Mat::Wood, board, vec3(0.529, 2.517, 0.087), TEAL, 0.034);
        for j in -2..=2 {
            let q = board + E * j as f32 * 0.184 + S * 0.061;
            rod(b, Mat::Trim, q - Y * 2.398, q + Y * 2.399, 0.041, MINT);
        }
        for y in [0.275, 1.791, 4.942] {
            let q = board.with_y(p.y + y) + S * 0.146;
            painted(b, Mat::Trim, q, vec3(0.571, 0.063, 0.052), BRASS, 0.016);
        }
        for j in 0..3 {
            let q = board + S * 0.179 - Y * (2.105 - j as f32 * 0.439);
            ring(b.buf(Mat::Gold, q), q, N, 0.181, 0.036, 15);
        }
        let center = board + S * 0.162 + Y * 0.284;
        let mut claw = Buf {
            tint: BRASS,
            ..Default::default()
        };
        let curve = (0..=24)
            .map(|j| {
                let t = j as f32 / 24.;
                let a = t * PI * 3.26;
                center
                    + W * k * a.cos() * (0.437 - t * 0.324)
                    + Y * (a.sin() * (0.74 - 0.578 * t) - t * 0.257)
            })
            .collect::<Vec<_>>();
        claw.tube(&curve, 0.057, 0.036, 6);
        b.buf(Mat::Trim, center).append(&claw, Mat4::IDENTITY);
    }
    let base = face + Y * 0.373;
    for i in 0..6 {
        let h = 0.914 + (2.5 - i as f32).abs() * 0.33;
        let q = base + E * (i as f32 - 2.5) * 0.279;
        rod(b, Mat::Trim, q - S * 0.027, q + Y * h, 0.119, MINT);
        ring(b.buf(Mat::Gold, q), q + Y * h, Y, 0.133, 0.032, 11);
    }
    lamp(
        b,
        p + S * 1.263 + Y * 2.973,
        vec3(0.627, 0.354, 0.17),
        4.711,
    );
}

fn chest(b: &mut Builder) {
    let c = CHEST;
    carver::block(b, Mat::Wood, c + Y * 4.928, vec3(7.126, 5.153, 0.532), INK);
    carver::block(
        b,
        Mat::Marble,
        c + Y * 5.529,
        vec3(7.316, 0.213, 0.935),
        HONEY,
    );
    carver::block(
        b,
        Mat::Tiles,
        c + Y * 10.164,
        vec3(7.574, 0.229, 1.218),
        MINT,
    );
    let mut pipes = Buf {
        tint: MINT,
        ..Default::default()
    };
    let mut lips = Buf {
        tint: BRASS,
        ..Default::default()
    };
    for j in -9i32..=9 {
        let d = j.unsigned_abs() as f32;
        let r = 0.313;
        let h = 4.361 - 0.44 * d + 1.078 * (d * 0.792).cos() + d * 0.386;
        let a = c + Y * 5.682 + E * j as f32 * 0.728 + S * 0.734;
        let shape = [
            (0., -0.137),
            (0.121, -0.093),
            (r, 0.615),
            (r * 0.902, h - 0.618),
            (r * 0.94, h),
            (r * 0.843, h),
            (r * 0.765, h - 0.345),
            (0., h - 0.411),
        ];
        pipes.lathe(Frame3::at(a), &shape, 11, false);
        for y in [0.826, h - 0.163] {
            ring(&mut lips, a + Y * y, Y, r * 1.018, 0.039, 12);
        }
        let q = a + S * 0.315 + Y * 1.342;
        lips.tube(&[q - Y * 0.071, q + Y * 0.038], 0.168, 0.151, 7)
    }
    cast(b, Mat::Trim, c, &pipes);
    cast(b, Mat::Gold, c, &lips);
    let sill = c + S * 1.156 + Y * 1.301;
    carver::block(
        b,
        Mat::StoneDeep,
        sill - Y * 0.746,
        vec3(1.583, 0.839, 0.839),
        IVORY,
    );
    for j in 0..4 {
        let p = sill + E * ((j as f32 - 1.5) * 0.754);
        tube(b, p - Y * 0.069, p + Y * 2.879, 0.162, Mat::Trim, TEAL);
        let mut key = Model::new();
        let g = part(&mut key, Mat::Gold, BRASS);
        g.lathe(
            Frame3::at(Vec3::ZERO),
            &[
                (0., -0.151),
                (0.317, -0.127),
                (0.296, 0.242),
                (0.327, 0.413),
                (0., 0.524),
            ],
            12,
            false,
        );
        ring(
            part(&mut key, Mat::Glow, IVORY),
            Y * 0.224,
            Y,
            0.301,
            0.056,
            14,
        );
        moving(b, p + Y * 0.296, Motion::Reed(Reed::Pop(j)), key);
    }
    for s in [-1., 1.] {
        let p = c + E * s * 5.841 + S * 0.77;
        let mut duct = Buf {
            tint: BRASS,
            ..Default::default()
        };
        duct.lathe(
            Frame3::at(p),
            &[
                (0., -0.427),
                (0.641, -0.224),
                (0.494, 0.718),
                (0.398, 0.828),
                (0.367, 5.064),
                (0.492, 5.283),
                (0., 5.406),
            ],
            14,
            false,
        );
        cast(b, Mat::Trim, p, &duct);
        b.banner(p + Y * 5.178 + S * 0.432, S, 1.193, 3.145)
    }
    for (i, x) in X.into_iter().enumerate() {
        let p = vec3(x, 0., 116.618);
        casework(b, p + N * 0.174);
        mouth(b, i, p)
    }
}

pub(super) fn build(b: &mut Builder) {
    // Block the old empty perimeter behind the pipes and the bell tower
    // with the organ maker's house and its dye yard.
    wall(
        b,
        Mat::Plaster,
        PAINT[3],
        vec3(66.254, -1.373, 118.278),
        vec3(85.63, 12.918, 122.361),
        &[],
    );
    roof(
        b,
        vec2(66.254, 118.278),
        vec2(85.63, 122.361),
        12.918,
        0.174,
        0.637,
    );
    wall(
        b,
        Mat::Plaster,
        PAINT[1],
        vec3(85.31, -1.103, 99.676),
        vec3(98.145, 17.637, 122.517),
        &[],
    );
    roof(
        b,
        vec2(85.31, 99.676),
        vec2(98.145, 122.517),
        17.637,
        0.28,
        0.472,
    );
    for z in [102.64, 108.219, 114.493, 119.69] {
        carver::light(b, vec3(85.31, 7.117, z), W, 1.427, 3.051, z < 110.);
        awning(
            b,
            vec3(85.312, 4.759, z),
            W,
            3.736,
            if z > 110. { 0 } else { 2 },
        )
    }
    for (z, k) in [(102.474, 47), (111.6, 83), (116.441, 92)] {
        carver::planter(b, vec3(84.214, 0., z), 1.424, k);
    }
    chest(b);
    // A pneumatic sleeve running above the choir arch disappears
    // into the tower, where the second end lifts the bronze portcullis.
    let p = vec3(70.037, 8.642, 117.286);
    let corner = p.with_z(102.173);
    let mut air = Buf {
        tint: MINT,
        ..Default::default()
    };
    air.tube(
        &[
            p,
            corner + N * 1.837,
            corner + N * 0.653 + E * 0.528,
            corner + E * 1.687,
            corner + E * 3.524,
        ],
        0.462,
        0.453,
        14,
    );
    for z in [104.658, 108.663, 112.67, 116.411] {
        ring(&mut air, p.with_z(z), N, 0.512, 0.107, 16)
    }
    cast(b, Mat::Trim, p, &air);
    for z in [104.658, 112.67] {
        carver::block(
            b,
            Mat::Wood,
            vec3(70.03, 4.324, z),
            vec3(0.238, 4.515, 0.241),
            INK,
        );
        carver::sconce(b, vec3(69.817, 3.394, z), W, 0.946)
    }
    wooden_gate(
        b,
        vec3(78., 0., 97.472),
        3.516,
        4.062,
        false,
        Y * 4.307,
        ChoirOpen,
    );
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn valve_in_the_works_latches_before_the_two_street_mouths_take_over() {
        let mut f = Flags::from([TowerChain]);
        let mut b = Breath::default();
        let mut ev = Vec::new();
        b.reset(&f);
        for (n, side) in OUTPUT.into_iter().enumerate() {
            if n <= 1 {
                b.pump(&mut f, 0, CHEST, &mut ev);
                assert_eq!(pressure(&f), n);
                if n == 1 {
                    b.pump(&mut f, 2, CHEST, &mut ev);
                    assert_eq!(pressure(&f), 1);
                }
                b.reset(&f);
            } else {
                b.pump(&mut f, 1 - side, CHEST, &mut ev);
                assert_eq!(pressure(&f), n - 1);
                b.pump(&mut f, OUTPUT[n - 1], CHEST, &mut ev);
                b.reset(&f);
            }
            for (i, draft) in b.draft.into_iter().enumerate() {
                assert!(if i == side {
                    draft > 0.99
                } else {
                    draft < -0.99
                });
            }
            assert_eq!(Control::Vent(2).ready(&f), n == 0);
            b.pump(&mut f, side, CHEST, &mut ev);
            assert_eq!(pressure(&f), n + 1);
            b.reset(&f)
        }
        assert!(f.contains(&ChoirOpen));
        assert_eq!(b.stops, [1.; 4])
    }
}
