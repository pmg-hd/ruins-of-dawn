//! Guardians of the buried city: dancers of painted clay in quilted cotton, with the mask of a jaguar or of an eagle, a club set with
//! teeth of obsidian and a round shield of feathers.
use super::{jaguar::*, *};
use crate::enemies::{
    cat::SIDES,
    pack::warrior::*,
    rig::Joint,
    sculpt::{Clay, Statue, curve, oval},
};

const SKIN: Vec3 = Vec3::new(0.62, 0.33, 0.22);
const COTTON: Vec3 = Vec3::new(0.96, 0.90, 0.76);
const TEAL: Vec3 = Vec3::new(0.08, 0.60, 0.60);
const SCARLET: Vec3 = Vec3::new(0.88, 0.18, 0.13);
const QUETZAL: Vec3 = Vec3::new(0.12, 0.62, 0.34);
const AZURE: Vec3 = Vec3::new(0.12, 0.42, 0.78);
const AMBER: Vec3 = Vec3::new(0.99, 0.60, 0.16);
const SNOW: Vec3 = Vec3::new(0.99, 0.97, 0.92);
const SEPIA: Vec3 = Vec3::new(0.40, 0.25, 0.18);

/// The jaguar and the eagle share the body, not what they wear.
pub const ORDERS: usize = 2;

struct Loom {
    p: Palette,
    cell: f32,
}

impl Loom {
    fn lump(&self, s: &mut Statue, mat: MatId, color: Vec3, build: impl Fn(&mut Clay)) -> Clay {
        let mut c = Clay::default();
        build(&mut c);
        s.skin(&c, self.cell, 0.6, |_, n| (mat, color * (0.92 + 0.10 * n.y)));
        c
    }
    fn hoop(&self, s: &mut Statue, c: &Clay, at: Vec3, axis: Vec3, width: f32, mat: MatId, color: Vec3) {
        s.girdle(c, at, axis, 22, width, width * 0.45, mat, color);
    }
    /// A feather with its quill: starts at the joint and runs along its Z.
    fn feather(&self, s: &mut Statue, at: Joint, long: f32, wide: f32, curl: f32, color: Vec3, tip: Vec3) {
        s.petal(at, long, wide, curl, 0.15, self.p.plant, |u, v| {
            let barb = 1.0 - 0.10 * ((u * 9.0 + v.abs() * 1.6).fract() - 0.5);
            if v.abs() < 0.2 && u < 0.85 { color * 0.72 } else if u > 0.74 { tip } else { color * barb }
        });
    }

    fn torso(&self, eagle: bool) -> Statue {
        let (p, mut s) = (self.p, Statue::default());
        // Quilted cotton over a broad chest, with the arms free.
        let mut c = Clay::default();
        c.melt(0.10).ball(vec3(0.0, 0.08, 0.0), vec3(0.205, 0.225, 0.135)).ball(vec3(0.0, -0.18, 0.0), vec3(0.155, 0.17, 0.115)).both(|c, x| {
            c.ball(vec3(0.085 * x, 0.11, 0.065), vec3(0.11, 0.09, 0.085));
            c.ball(vec3(0.155 * x, 0.20, -0.005), vec3(0.085, 0.075, 0.085));
        });
        s.skin(&c, self.cell, 0.6, |q, n| {
            // Seams of the quilt, painted as diamonds.
            let (a, b) = ((q.x * 0.9 + q.y) * 13.0, (q.x * 0.9 - q.y) * 13.0);
            let seam = (a - a.round()).abs().min((b - b.round()).abs());
            let hem = q.y < -0.24;
            (p.stone, if hem { TEAL } else { COTTON * if seam < 0.10 { 0.80 } else { 1.0 } } * (0.94 + 0.08 * n.y))
        });
        // Neck.
        self.lump(&mut s, p.stone, SKIN, |c| {
            c.bone(vec3(0.0, 0.20, 0.0), vec3(0.0, 0.40, 0.035), 0.085, 0.062);
        });
        // Collar of jade and gold in three rows, with a sun that glows.
        let collar = |k: f32| -> Vec<Vec3> {
            (0..26).map(|n| {
                let a = n as f32 / 26.0 * TAU;
                c.cast(vec3(0.0, 0.235 - 0.055 * k - 0.030 * k * a.cos().max(0.0), 0.0), vec3(a.sin(), 0.42 - 0.24 * k, a.cos()))
            }).collect()
        };
        for (k, (mat, color)) in [(p.gold, GILT), (p.enamel, TEAL), (p.enamel, if eagle { AZURE } else { SCARLET }), (p.gold, GILT)].into_iter().enumerate() {
            s.ridge(&c, &collar(k as f32 * 0.72), 0.046, 0.020, true, mat, color);
        }
        for k in 0..9 {
            let a = (k as f32 - 4.0) * 0.34;
            let at = c.cast(vec3(0.0, 0.055, 0.0), vec3(a.sin(), 0.02, a.cos()));
            s.stud(&c, at, Vec3::Y, &oval(0.014, 0.024, 8, 0.0, k), 0.014, p.gold, GILT);
        }
        let mut f = Forge::default();
        let boss = at(0.0, 0.015, c.cast(vec3(0.0, 0.015, 0.0), Vec3::Z).z) * turn(90.0, 0.0, 0.0);
        f.lit(Solid::gem(14, 0.060, 0.022, 0.02), boss, 0.006, Paint::new(GILT.x, GILT.y, GILT.z).clean());
        f.glow(Solid::gem(10, 0.036, 0.040, 0.01), boss, 0.005);
        s.add(&f.build(p.stone, p.glow[0]));
        // Belt with a tied knot.
        self.hoop(&mut s, &c, vec3(0.0, -0.235, 0.0), Vec3::Y, 0.070, p.enamel, if eagle { AZURE } else { SCARLET });
        self.hoop(&mut s, &c, vec3(0.0, -0.285, 0.0), Vec3::Y, 0.030, p.gold, GILT);
        s
    }

    fn hips(&self, eagle: bool) -> Statue {
        let (p, mut s) = (self.p, Statue::default());
        self.lump(&mut s, p.stone, SKIN * 0.9, |c| {
            c.melt(0.08).ball(vec3(0.0, 0.03, 0.0), vec3(0.155, 0.13, 0.115)).both(|c, x| {
                c.ball(vec3(0.085 * x, -0.05, 0.0), vec3(0.085, 0.11, 0.095));
            });
        });
        // Kilt of leather tongues over cotton, each with a bell.
        for row in 0..2 {
            let count = 13;
            for k in 0..count {
                let a = (k as f32 + 0.5 * row as f32) / count as f32 * TAU;
                let out = vec3(a.sin() * 1.18, 0.0, a.cos());
                let long = 0.30 - 0.06 * row as f32 + 0.03 * (a.cos()).abs();
                let root = Joint::new(vec3(0.0, 0.055, 0.0) + out * (0.118 + 0.012 * row as f32), crate::enemies::rig::basis(out, Vec3::NEG_Y));
                let (color, tip) = match (row, eagle) {
                    (0, _) => (COTTON * 0.94, TEAL),
                    (_, false) => (AMBER, SEPIA),
                    (_, true) => (SNOW, SEPIA),
                };
                s.petal(root, long, 0.052, 0.30, 0.2, p.stone, |u, _| if u > 0.72 { tip } else { color * (1.0 - 0.18 * u) });
            }
        }
        // Long loincloth before and behind, with a stepped border.
        for face in SIDES {
            let out = Vec3::Z * face;
            let at = Joint::new(vec3(0.0, 0.05, 0.145 * face), crate::enemies::rig::basis(out, Vec3::NEG_Y));
            s.petal(at, 0.50, 0.105, 0.16, 0.05, p.stone, |u, v| {
                let step = ((v * 2.5).abs().fract() * 0.06 + u) * 9.0;
                if u > 0.80 { GILT } else if step.fract() < 0.28 { TEAL } else if v.abs() > 0.75 { GILT } else if eagle { AZURE } else { SCARLET }
            });
        }
        s
    }

    fn cat_mask(&self) -> Statue {
        let (p, mut s) = (self.p, Statue::default());
        self.face(&mut s);
        // The jaws of the cat frame the face of the one who wears it.
        let mut c = Clay::default();
        c.melt(0.05).ball(vec3(0.0, 0.245, -0.01), vec3(0.168, 0.155, 0.175)).ball(vec3(0.0, 0.245, 0.155), vec3(0.105, 0.070, 0.115)).both(|c, x| {
            c.ball(vec3(0.045 * x, 0.222, 0.235), vec3(0.055, 0.042, 0.050));
            c.ball(vec3(0.120 * x, 0.190, 0.065), vec3(0.060, 0.085, 0.085));
            // Cheek pieces down to the chin.
            c.bone(vec3(0.142 * x, 0.17, 0.045), vec3(0.120 * x, 0.015, 0.075), 0.042, 0.026);
            c.bone(vec3(0.040 * x, 0.318, 0.105), vec3(0.115 * x, 0.300, 0.060), 0.030, 0.034);
        });
        c.melt(0.02).both(|c, x| {
            c.egg(vec3(0.120 * x, 0.385, -0.030), Quat::from_rotation_z(-0.45 * x), vec3(0.055, 0.066, 0.030));
        });
        c.both(|c, x| {
            c.dig(vec3(0.126 * x, 0.392, 0.004), Quat::from_rotation_z(-0.45 * x), vec3(0.032, 0.042, 0.026));
        });
        c.melt(0.02).dig(vec3(0.0, 0.11, 0.17), Quat::IDENTITY, vec3(0.105, 0.105, 0.18));
        s.skin(&c, self.cell * 0.72, 0.5, |q, n| {
            if n.y < -0.35 && q.z > 0.02 && q.x.abs() < 0.11 { return (p.stone, vec3(0.62, 0.14, 0.15)) }
            let muzzle = q.z - 0.165 - 0.5 * (q.y - 0.24).max(0.0);
            (p.stone, if muzzle > 0.0 || q.y < 0.10 { SNOW } else { AMBER })
        });
        s.stud(&c, vec3(0.0, 0.262, 0.285), Vec3::Y, &[vec2(-0.030, 0.014), vec2(0.0, 0.020), vec2(0.030, 0.014), vec2(0.012, -0.018), vec2(-0.012, -0.018)], 0.014, p.jet, JET);
        for x in SIDES {
            for (k, (a, y, z, r)) in [(0.15, 0.30, -0.05, 0.030), (0.16, 0.20, -0.06, 0.027), (0.10, 0.37, -0.07, 0.026), (0.15, 0.245, 0.035, 0.022), (0.05, 0.40, -0.02, 0.022), (0.08, 0.30, -0.15, 0.030), (0.11, 0.16, -0.13, 0.026)].into_iter().enumerate() {
                let at = vec3(a * x, y, z);
                s.stud(&c, at, Vec3::Y, &oval(r, r * 0.85, 10, 0.0, k as u32), 0.008, p.jet, JET);
                s.stud(&c, at, Vec3::Y, &oval(r * 0.45, r * 0.40, 8, 0.0, k as u32 + 9), 0.014, p.enamel, ENAMEL);
            }
            let brow = curve(&[vec3(0.020, 0.295, 0.17), vec3(0.060, 0.330, 0.125), vec3(0.120, 0.320, 0.075), vec3(0.150, 0.270, 0.055)].map(|v| c.land(vec3(v.x * x, v.y, v.z))), 4, false);
            s.ridge(&c, &brow, 0.024, 0.012, false, p.gold, GILT);
            let edge = curve(&[vec3(0.100, 0.175, 0.175), vec3(0.112, 0.120, 0.110), vec3(0.098, 0.030, 0.095)].map(|v| c.land(vec3(v.x * x, v.y, v.z))), 4, false);
            s.ridge(&c, &edge, 0.020, 0.010, false, p.gold, GILT);
        }
        self.eyes(&mut s, vec3(0.078, 0.272, 0.128), 0.55);
        let mut f = Forge::default();
        f.pair(fang(0.085, 0.016), at(0.052, 0.200, 0.235) * turn(185.0, 0.0, -4.0), 0.002, tooth());
        for k in 0..3 {
            f.pair(fang(0.030, 0.010), at(0.080 + 0.006 * k as f32, 0.185, 0.19 - 0.036 * k as f32) * turn(180.0, 0.0, 0.0), 0.001, tooth());
        }
        for x in [-0.018, 0.018] {
            f.lit(fang(0.026, 0.009), at(x, 0.192, 0.262) * turn(180.0, 0.0, 0.0), 0.001, tooth());
        }
        s.add(&f.build(p.stone, p.glow[0]));
        s
    }

    fn bird_mask(&self) -> Statue {
        let (p, mut s) = (self.p, Statue::default());
        self.face(&mut s);
        let mut c = Clay::default();
        c.melt(0.05).ball(vec3(0.0, 0.245, -0.01), vec3(0.160, 0.155, 0.180)).ball(vec3(0.0, 0.25, 0.10), vec3(0.100, 0.085, 0.100)).both(|c, x| {
            c.ball(vec3(0.085 * x, 0.285, 0.095), vec3(0.055, 0.045, 0.060));
            c.bone(vec3(0.140 * x, 0.18, 0.035), vec3(0.118 * x, 0.030, 0.060), 0.040, 0.024);
        });
        c.melt(0.02).dig(vec3(0.0, 0.10, 0.17), Quat::IDENTITY, vec3(0.105, 0.105, 0.16));
        s.skin(&c, self.cell * 0.72, 0.5, |q, _| (p.stone, if q.z < -0.03 || q.y > 0.36 { SEPIA.lerp(SNOW, ((q.y - 0.36) * 6.0).clamp(0.0, 1.0)) } else { SNOW }));
        // The beak: a strong hook of amber, with a lower half.
        let mut beak = Clay::default();
        beak.melt(0.03).bone(vec3(0.0, 0.265, 0.155), vec3(0.0, 0.245, 0.285), 0.062, 0.043).bone(vec3(0.0, 0.250, 0.275), vec3(0.0, 0.150, 0.330), 0.043, 0.009);
        s.skin(&beak, self.cell * 0.66, 0.5, |q, n| (p.enamel, AMBER.lerp(SEPIA, ((0.20 - q.y) * 9.0).clamp(0.0, 0.8)) * (0.94 + 0.12 * n.y)));
        self.lump(&mut s, p.enamel, AMBER * 0.86, |c| {
            c.bone(vec3(0.0, 0.085, 0.125), vec3(0.0, 0.095, 0.215), 0.042, 0.012);
        });
        for x in SIDES {
            let brow = curve(&[vec3(0.030, 0.290, 0.19), vec3(0.075, 0.325, 0.145), vec3(0.135, 0.330, 0.070), vec3(0.170, 0.345, 0.0)].map(|v| c.land(vec3(v.x * x, v.y, v.z))), 4, false);
            s.ridge(&c, &brow, 0.032, 0.020, false, p.gold, GILT);
            // Ruff of feathers that lie back from the face.
            for k in 0..9 {
                let u = k as f32 / 8.0;
                let root = c.land(vec3(x * (0.150 - 0.03 * u), 0.335 - 0.30 * u, 0.02 - 0.03 * u));
                let dir = vec3(x * (0.62 + 0.3 * u), 0.55 - 1.15 * u, -0.95);
                let rot = Joint::new(root, crate::enemies::rig::basis(vec3(x, 0.35, 0.1), dir));
                self.feather(&mut s, rot, 0.17 + 0.05 * (1.0 - u), 0.030, 0.35, if k % 2 == 0 { SNOW } else { SEPIA * 1.25 }, if k % 2 == 0 { SEPIA } else { AMBER });
            }
        }
        self.eyes(&mut s, vec3(0.090, 0.282, 0.142), 0.75);
        s
    }

    /// Clay face in the shade of the mask, painted across the eyes.
    fn face(&self, s: &mut Statue) {
        let p = self.p;
        let mut c = Clay::default();
        c.melt(0.04).ball(vec3(0.0, 0.125, 0.030), vec3(0.092, 0.120, 0.100)).ball(vec3(0.0, 0.055, 0.080), vec3(0.050, 0.040, 0.045)).bone(vec3(0.0, 0.155, 0.120), vec3(0.0, 0.105, 0.145), 0.014, 0.022);
        s.skin(&c, self.cell * 0.75, 0.5, |q, _| (p.stone, if (0.128..0.172).contains(&q.y) { vec3(0.11, 0.16, 0.20) } else { SKIN * 1.06 }));
        // Jade spools in the ears and a plug of gold in the lip.
        let mut f = Forge::default();
        f.pair(Solid::gem(10, 0.034, 0.018, 0.018), at(0.118, 0.095, 0.055) * turn(0.0, 0.0, 90.0), 0.004, Paint::new(0.12, 0.66, 0.55).clean());
        f.lit(Solid::gem(8, 0.012, 0.016, 0.006), at(0.0, 0.045, 0.122) * turn(90.0, 0.0, 0.0), 0.002, Paint::new(GILT.x, GILT.y, GILT.z).clean());
        // Its own eyes are two sparks in the paint.
        f.pair(Solid::gem(8, 0.013, 0.008, 0.008), at(0.036, 0.150, 0.118) * turn(90.0, 12.0, 0.0), 0.002, tooth());
        s.add(&f.build(p.stone, p.glow[0]));
    }
    fn eyes(&self, s: &mut Statue, at_: Vec3, yaw: f32) {
        let mut f = Forge::default();
        for x in SIDES {
            let m = Mat4::from_rotation_translation(Quat::from_rotation_y(yaw * x) * Quat::from_rotation_x(-0.15), at_ * vec3(x, 1.0, 1.0));
            f.lit(Solid::gem(12, 0.038, 0.006, 0.01), m * turn(90.0, 0.0, 0.0), 0.003, Paint::new(0.07, 0.09, 0.13).clean());
            f.glow(Solid::gem(10, 0.027, 0.016, 0.01), m * Mat4::from_scale(vec3(1.0, 0.82, 1.0)) * turn(90.0, 0.0, 0.0), 0.004);
            f.lit(Solid::gem(6, 0.006, 0.020, 0.02), m * at(0.0, 0.0, 0.016), 0.001, Paint::new(0.05, 0.07, 0.10).clean());
        }
        s.add(&f.build(self.p.stone, self.p.glow[0]));
    }

    /// A fan of long feathers over the head.
    fn crest(&self, eagle: bool) -> Statue {
        let mut s = Statue::default();
        let p = self.p;
        let band = self.lump(&mut s, p.gold, GILT, |c| {
            c.bone(vec3(-0.085, 0.365, -0.085), vec3(0.085, 0.365, -0.085), 0.028, 0.028);
        });
        for k in 0..5 {
            s.stud(&band, vec3((k as f32 - 2.0) * 0.040, 0.370, -0.05), Vec3::Y, &oval(0.014, 0.014, 8, 0.0, k), 0.012, p.enamel, if k % 2 == 0 { TEAL } else { SCARLET });
        }
        for (row, (count, long, wide, lean, color, tip)) in [
            (9usize, if eagle { 0.40 } else { 0.56 }, 0.036, -0.62, if eagle { SNOW } else { QUETZAL }, if eagle { SEPIA } else { AZURE }),
            (8, 0.30, 0.032, -0.42, if eagle { SEPIA * 1.3 } else { SCARLET }, if eagle { AMBER } else { GILT }),
            (7, 0.17, 0.028, -0.20, if eagle { AZURE } else { TEAL }, SNOW),
        ].into_iter().enumerate() {
            for k in 0..count {
                let u = (k as f32 + 0.5) / count as f32 * 2.0 - 1.0;
                let a = u * 1.05;
                let dir = vec3(a.sin(), a.cos(), lean - 0.20 * (1.0 - u.abs()));
                let root = vec3(u * 0.085, 0.375, -0.100 + 0.012 * row as f32);
                let length = long * (1.0 - 0.22 * u.abs());
                self.feather(&mut s, Joint::new(root, crate::enemies::rig::basis(vec3(0.0, 0.5, -1.0), dir)), length, wide, 0.55, color, tip);
            }
        }
        s
    }

    fn cape(&self, eagle: bool) -> Statue {
        let mut s = Statue::default();
        let p = self.p;
        // A short cloak: rows of feathers for the eagle, a spotted pelt for the jaguar.
        for row in (0..6).rev() {
            let v = row as f32 / 5.0;
            let count = 7 + row % 2;
            for k in 0..count {
                let u = (k as f32 + 0.5) / count as f32 * 2.0 - 1.0;
                let wide = 0.165 + 0.07 * v;
                let root = vec3(u * wide, 0.015 - 0.56 * v, -0.015 - 0.075 * (1.0 - u * u) - 0.05 * v);
                let dir = vec3(u * 0.22, -1.0, -0.12);
                let (color, tip) = if eagle {
                    if row % 2 == 0 { (SNOW, SEPIA) } else { (SEPIA * 1.3, AMBER) }
                } else if (row * 3 + k * 2) % 5 < 2 { (SEPIA * 0.6, AMBER) } else { (AMBER, AMBER * 0.92) };
                self.feather(&mut s, Joint::new(root, crate::enemies::rig::basis(vec3(u * 0.3, 0.10, -1.0), dir)), 0.19, 0.046, 0.22, color, tip);
            }
        }
        self.lump(&mut s, p.gold, GILT, |c| {
            c.bone(vec3(-0.150, 0.035, 0.005), vec3(0.150, 0.035, 0.005), 0.022, 0.022);
        });
        s
    }

    fn upper(&self, side: f32) -> Statue {
        let (p, mut s) = (self.p, Statue::default());
        let c = self.lump(&mut s, p.stone, SKIN, |c| {
            c.melt(0.05).bone(vec3(0.0, 0.140, 0.0), vec3(0.0, -0.140, 0.0), 0.066, 0.046).egg(vec3(0.014 * side, 0.085, 0.0), Quat::IDENTITY, vec3(0.070, 0.085, 0.074)).ball(vec3(0.0, -0.01, 0.026), vec3(0.045, 0.085, 0.044));
        });
        self.hoop(&mut s, &c, vec3(0.0, 0.005, 0.0), Vec3::Y, 0.040, p.gold, GILT);
        self.hoop(&mut s, &c, vec3(0.0, -0.030, 0.0), Vec3::Y, 0.022, p.enamel, TEAL);
        for k in 0..4 {
            let a = (k as f32 - 1.5) * 0.5;
            let out = vec3(a.cos() * side, 0.0, a.sin());
            let root = Joint::new(c.cast(Vec3::Y * 0.005, out), crate::enemies::rig::basis(out, vec3(out.x * 0.35, -1.0, out.z * 0.35)));
            self.feather(&mut s, root, 0.15, 0.024, 0.4, if k % 2 == 0 { SCARLET } else { QUETZAL }, GILT);
        }
        s
    }
    fn fore(&self, side: f32) -> Statue {
        let (p, mut s) = (self.p, Statue::default());
        let c = self.lump(&mut s, p.stone, SKIN, |c| {
            c.melt(0.04).bone(vec3(0.0, 0.145, 0.0), vec3(0.0, -0.115, 0.0), 0.048, 0.033).ball(vec3(0.008 * side, 0.070, -0.006), vec3(0.050, 0.075, 0.052));
            // Fist.
            c.ball(vec3(0.0, -0.160, 0.008), vec3(0.042, 0.050, 0.048)).ball(vec3(-0.018 * side, -0.160, 0.036), vec3(0.022, 0.040, 0.022));
        });
        for (y, mat, color) in [(-0.020, p.gold, GILT), (-0.052, p.enamel, TEAL), (-0.084, p.gold, GILT)] {
            self.hoop(&mut s, &c, vec3(0.0, y, 0.0), Vec3::Y, 0.034, mat, color);
        }
        s
    }
    fn thigh(&self, side: f32) -> Statue {
        let (p, mut s) = (self.p, Statue::default());
        self.lump(&mut s, p.stone, SKIN, |c| {
            c.melt(0.06).bone(vec3(0.0, 0.20, 0.0), vec3(0.0, -0.21, 0.0), 0.088, 0.056).egg(vec3(0.012 * side, 0.06, 0.018), Quat::IDENTITY, vec3(0.080, 0.155, 0.082)).ball(vec3(0.0, -0.205, 0.012), vec3(0.058, 0.052, 0.058));
        });
        s
    }
    fn shin(&self, eagle: bool) -> Statue {
        let (p, mut s) = (self.p, Statue::default());
        let c = self.lump(&mut s, p.stone, SKIN, |c| {
            c.melt(0.05).bone(vec3(0.0, 0.20, 0.0), vec3(0.0, -0.20, 0.0), 0.054, 0.036).egg(vec3(0.0, 0.090, -0.030), Quat::IDENTITY, vec3(0.052, 0.110, 0.054));
        });
        // Greave, garter with bells and a tuft.
        let mut g = Clay::default();
        g.melt(0.03).egg(vec3(0.0, 0.02, 0.022), Quat::IDENTITY, vec3(0.058, 0.165, 0.050));
        s.skin(&g, self.cell, 0.5, |q, _| (p.stone, if (q.y * 11.0).rem_euclid(1.0) < 0.3 { TEAL } else if eagle { SNOW } else { AMBER }));
        self.hoop(&mut s, &c, vec3(0.0, 0.165, 0.0), Vec3::Y, 0.042, p.enamel, SCARLET);
        for k in 0..7 {
            let a = k as f32 / 7.0 * TAU;
            let out = vec3(a.sin(), 0.0, a.cos());
            let root = Joint::new(c.cast(Vec3::Y * 0.155, out), crate::enemies::rig::basis(out, out * 0.35 - Vec3::Y));
            self.feather(&mut s, root, 0.085, 0.020, 0.3, if k % 2 == 0 { GILT } else { SNOW }, SCARLET);
        }
        self.hoop(&mut s, &c, vec3(0.0, -0.175, 0.0), Vec3::Y, 0.030, p.gold, GILT);
        s
    }
    fn foot(&self, side: f32) -> Statue {
        let (p, mut s) = (self.p, Statue::default());
        let c = self.lump(&mut s, p.stone, SKIN, |c| {
            c.melt(0.04).ball(vec3(0.0, -0.030, -0.018), vec3(0.042, 0.050, 0.055)).bone(vec3(0.0, -0.040, 0.0), vec3(0.0, -0.058, 0.120), 0.040, 0.030);
            for k in 0..4 {
                c.ball(vec3((k as f32 - 1.5) * 0.019 * side, -0.062, 0.158 - 0.008 * k as f32), vec3(0.013, 0.014, 0.022));
            }
        });
        self.lump(&mut s, p.stone, SEPIA, |c| {
            c.melt(0.02).ball(vec3(0.0, -0.079, 0.060), vec3(0.055, 0.010, 0.135));
        });
        self.hoop(&mut s, &c, vec3(0.0, -0.045, 0.095), vec3(0.0, 0.25, 1.0), 0.020, p.stone, SCARLET);
        s
    }

    /// A broad paddle of dark wood with teeth of obsidian in both edges. Grip at the origin, along +Y; edges on ±Z.
    fn club(&self) -> Statue {
        let (p, mut s) = (self.p, Statue::default());
        let wood = vec3(0.46, 0.27, 0.17);
        let mut c = Clay::default();
        c.melt(0.05).bone(vec3(0.0, -0.14, 0.0), vec3(0.0, 0.24, 0.0), 0.020, 0.024).ball(vec3(0.0, -0.155, 0.0), vec3(0.030, 0.030, 0.030));
        for k in 0..4 {
            let y = 0.33 + 0.12 * k as f32;
            c.ball(vec3(0.0, y, 0.0), vec3(0.021, 0.110, 0.070 + 0.006 * k as f32));
        }
        s.skin(&c, self.cell * 0.62, 0.4, |q, n| {
            let glyph = q.y > 0.27 && ((q.y * 7.0).fract() - 0.5).abs() < 0.13 && q.z.abs() < 0.04 && n.x.abs() > 0.7;
            (p.stone, if glyph { AMBER } else { wood * (0.94 + 0.12 * (q.y * 47.0).sin().abs()) })
        });
        for y in [-0.09, -0.04, 0.01, 0.06, 0.20] {
            self.hoop(&mut s, &c, vec3(0.0, y, 0.0), Vec3::Y, 0.030, if y > 0.1 { p.gold } else { p.stone }, if y > 0.1 { GILT } else { SCARLET });
        }
        for edge in SIDES {
            for k in 0..6 {
                let y = 0.285 + 0.082 * k as f32;
                let at_ = c.cast(vec3(0.0, y, 0.0), Vec3::Z * edge);
                let tooth: Vec<Vec3> = [(-0.036, 0.0), (0.036, 0.0), (0.020, 0.052), (-0.012, 0.060)].iter().map(|(a, o)| vec3(0.0, *a, *o)).collect();
                let mut f = Forge::default();
                let ring = |x: f32, k: f32| tooth.iter().map(|q| vec3(x, q.y * k, if q.z > 0.0 { q.z * k } else { -0.02 })).collect::<Vec<_>>();
                f.lit(Solid::tube(&[ring(-0.009, 0.7), ring(0.0, 1.0), ring(0.009, 0.7)], false), Mat4::from_rotation_translation(Quat::from_rotation_y(if edge > 0.0 { 0.0 } else { PI }), at_ - Vec3::Z * edge * 0.006), 0.002, Paint::new(JET.x, JET.y, JET.z).clean());
                s.add(&f.build(p.glass, p.glow[0]));
            }
        }
        // Tassel at the pommel.
        for k in 0..5 {
            let a = k as f32 / 5.0 * TAU;
            let out = vec3(a.sin(), 0.0, a.cos());
            let root = Joint::new(vec3(0.0, -0.175, 0.0) + out * 0.008, crate::enemies::rig::basis(out, out * 0.3 - Vec3::Y));
            self.feather(&mut s, root, 0.13, 0.018, 0.25, if k % 2 == 0 { QUETZAL } else { SCARLET }, GILT);
        }
        s
    }

    /// Round shield, facing +Z, with a skirt of feathers.
    fn shield(&self, eagle: bool) -> Statue {
        let (p, mut s) = (self.p, Statue::default());
        const R: f32 = 0.37;
        let mut c = Clay::default();
        c.melt(0.03).ball(vec3(0.0, 0.0, -0.045), vec3(R, R, 0.085));
        let (ground, mark) = if eagle { (AZURE, SNOW) } else { (SCARLET, AMBER) };
        s.skin(&c, self.cell * 0.9, 0.6, |q, n| {
            if n.z < 0.05 { return (p.stone, SEPIA) }
            let r = q.truncate().length() / R;
            let a = q.x.atan2(q.y);
            // Sun steps around the boss, then plain rings.
            let ray = (a * 8.0 / TAU).rem_euclid(1.0);
            let color = if r > 0.86 { TEAL } else if r > 0.78 { COTTON } else if r > 0.36 + 0.34 * (1.0 - (ray * 2.0 - 1.0).abs()) { ground } else { mark };
            (p.stone, color)
        });
        for (r, w, mat, color) in [(0.95, 0.040, p.gold, GILT), (0.80, 0.018, p.gold, GILT), (0.33, 0.030, p.gold, GILT)] {
            let ring: Vec<Vec3> = (0..36).map(|k| {
                let a = k as f32 / 36.0 * TAU;
                c.cast(vec3(a.sin() * R * r, a.cos() * R * r, -0.10), Vec3::Z)
            }).collect();
            s.ridge(&c, &ring, w, w * 0.5, true, mat, color);
        }
        for k in 0..16 {
            let a = k as f32 / 16.0 * TAU;
            let at = c.cast(vec3(a.sin() * R * 0.875, a.cos() * R * 0.875, -0.10), Vec3::Z);
            s.stud(&c, at, Vec3::Y, &oval(0.016, 0.016, 8, 0.0, k), 0.012, p.gold, GILT);
        }
        let mut f = Forge::default();
        f.lit(Solid::gem(16, 0.105, 0.040, 0.01), at(0.0, 0.0, 0.034) * turn(90.0, 0.0, 0.0), 0.010, Paint::new(GILT.x, GILT.y, GILT.z).clean());
        f.glow(Solid::gem(12, 0.060, 0.062, 0.01), at(0.0, 0.0, 0.036) * turn(90.0, 0.0, 0.0), 0.008);
        s.add(&f.build(p.stone, p.glow[0]));
        for row in 0..2 {
            let count = 15 - row;
            for k in 0..count {
                let u = (k as f32 + 0.5) / count as f32 * 2.0 - 1.0;
                let a = u * 1.30;
                let root = vec3(a.sin() * R * 0.94, -a.cos() * R * 0.94, -0.055 + 0.022 * row as f32);
                let dir = vec3(a.sin() * 0.45, -1.0, 0.05);
                let (color, tip) = if row == 0 { (if eagle { SNOW } else { QUETZAL }, if eagle { SEPIA } else { AZURE }) } else { (if eagle { AMBER } else { GILT }, SCARLET) };
                self.feather(&mut s, Joint::new(root, crate::enemies::rig::basis(Vec3::Z, dir)), if row == 0 { 0.27 } else { 0.15 }, 0.030, 0.15, color, tip);
            }
        }
        s
    }
}

/// What its hand still holds when the shield is gone: the grip, and splinters of the wood around it.
pub(super) fn stub(gpu: &Gpu, r: &mut Renderer, p: &Palette, eagle: bool) -> Option<Piece> {
    fire(gpu, r, p, |p, _| {
        let mut s = Statue::default();
        let mut f = Forge::default();
        let wood = Paint::new(SEPIA.x, SEPIA.y, SEPIA.z);
        f.lit(Solid::block(vec3(0.025, 0.12, 0.018), Vec2::ONE), at(0.0, 0.0, -0.075), 0.006, wood);
        let ground = if eagle { AZURE } else { SCARLET };
        let face = Paint::new(ground.x, ground.y, ground.z).clean();
        for k in 0..7u32 {
            let a = k as f32 / 7.0 * 360.0 + 20.0 * hash(k + 3);
            let long = 0.09 + 0.10 * hash(k * 5 + 1);
            let shard = Solid::blade(&[(0.0, -0.045, 0.045, 0.020), (long * 0.6, -0.030, 0.020, 0.018), (long, -0.008, 0.004, 0.006)]);
            f.lit(shard, turn(0.0, 0.0, a) * at(0.0, 0.03, -0.045) * turn(8.0 * hash(k + 11), 90.0, 0.0), 0.004, if k % 2 == 0 { face } else { wood });
        }
        f.lit(Solid::gem(12, 0.060, 0.022, 0.01), at(0.0, 0.0, -0.030) * turn(90.0, 0.0, 0.0), 0.006, Paint::new(GILT.x, GILT.y, GILT.z).clean());
        s.add(&f.build(p.stone, p.glow[0]));
        s
    })
}

pub(super) fn warriors(gpu: &Gpu, r: &mut Renderer, p: &Palette) -> [Parts; ORDERS] {
    let (fine, plain) = (Loom { p: *p, cell: 0.030 }, Loom { p: *p, cell: 0.042 });
    let loom = |rich: bool| if rich { &fine } else { &plain };
    let mut shared: Parts = vec![None; COUNT];
    for (k, x) in SIDES.into_iter().enumerate() {
        shared[UPPER + k] = fire(gpu, r, p, |_, rich| loom(rich).upper(x));
        shared[FORE + k] = fire(gpu, r, p, |_, rich| loom(rich).fore(x));
        shared[THIGH + k] = fire(gpu, r, p, |_, rich| loom(rich).thigh(x));
        shared[FOOT + k] = fire(gpu, r, p, |_, rich| loom(rich).foot(x));
    }
    shared[CLUB] = fire(gpu, r, p, |_, rich| loom(rich).club());
    [false, true].map(|eagle| {
        let mut v = shared.clone();
        v[TORSO] = fire(gpu, r, p, |_, rich| loom(rich).torso(eagle));
        v[HIPS] = fire(gpu, r, p, |_, rich| loom(rich).hips(eagle));
        v[HEAD] = fire(gpu, r, p, |_, rich| { let l = loom(rich); if eagle { l.bird_mask() } else { l.cat_mask() } });
        v[CREST] = fire(gpu, r, p, |_, rich| loom(rich).crest(eagle));
        v[CAPE] = fire(gpu, r, p, |_, rich| loom(rich).cape(eagle));
        v[SHIELD] = fire(gpu, r, p, |_, rich| loom(rich).shield(eagle));
        let shin = fire(gpu, r, p, |_, rich| loom(rich).shin(eagle));
        (v[SHIN], v[SHIN + 1]) = (shin, shin);
        v
    })
}
