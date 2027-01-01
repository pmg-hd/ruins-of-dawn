//! A single set of models serves the glass workshop and all the dives.
use super::*;
use stone::*;
pub(crate) struct Port {
    fish: [usize; 2],
    school: [usize; 2],
    tray: usize,
    pearl: usize,
    iris: [usize; 3],
    beam: usize,
    light: usize,
    bead: usize,
    amber: usize,
    cetacean: whale::Orca,
}
fn sphere(b: &mut Builder, mat: Mat, size: f32, shade: Vec3) -> usize {
    let mut m = Model::new();
    let g = buf(&mut m, mat);
    g.tint = shade;
    ball(g, Vec3::ZERO, size);
    b.model(m)
}
pub(super) fn build(b: &mut Builder) -> Port {
    let fish = [
        b.model(market::fish(1.13, RED, true)),
        b.model(market::fish(1.13, SEA, false)),
    ];
    let school = [
        b.model(market::fish(0.67, vec3(1., 0.67, 0.18), false)),
        b.model(market::fish(0.51, BLUE, true)),
    ];
    let iris = std::array::from_fn(|i| beacon::wheel(b, i));
    let tray = lock::tray(b);
    let beam = beacon::ray(b);
    let pearl = sphere(b, Mat::Marble, 0.327, WHITE);
    let light = sphere(b, Mat::Ember, 0.191, WHITE);
    let bead = sphere(b, Mat::Glow, 0.081, WHITE);
    let amber = sphere(b, Mat::Ember, 0.296, RED);
    Port {
        fish,
        school,
        iris,
        beam,
        tray,
        pearl,
        light,
        bead,
        amber,
        cetacean: whale::build(b),
    }
}
impl Port {
    pub(crate) fn draw(&self, s: &Tide, t: f32, f: &Keys, mut put: impl FnMut(usize, Vec3, Quat)) {
        const Q: Quat = Quat::IDENTITY;
        for (i, x) in s.x.iter().enumerate() {
            let j = if i < 3 { 0 } else { 1 };
            let mut p = market::SIGN + X * ((*x - 3.) * 1.69);
            let target = s
                .fish
                .iter()
                .position(|&v| v == [1, 2, 3, -1, -2, -3][i])
                .unwrap() as f32;
            if (target - *x).abs() > 0.02 {
                let arc = (*x - target).abs().min(1.) * 1.32;
                p += Y * arc * 0.71 - Z * arc;
            }
            put(self.fish[j], p, Quat::from_rotation_y(j as f32 * PI));
        }
        if s.amber > 0. && s.drop.is_none() {
            if f.contains(&TailPin) {
                put(self.amber, G + vec3(0., 0.91, 9.32), Q);
            } else {
                put(self.amber, market::SIGN - Y * 1.84, Q);
            }
        }
        for i in 0..s.lesson {
            put(self.light, market::note(i) - Y * 1.65, Q);
        }
        if s.school_lamp > 0. {
            let at = tide::here(E, s.last, 3) + Z * 0.93 + Y * 2.14;
            put(if s.spill { self.amber } else { self.light }, at, Q);
        }
        for (i, on) in [
            !f.contains(&VentClosed),
            !f.contains(&MarketClosed),
            f.contains(&ArchFeed),
        ]
        .into_iter()
        .enumerate()
        {
            if on {
                for n in 0..8 {
                    let u = (t * 0.42 + n as f32 / 8.).fract();
                    let p = glass::vent(i);
                    put(self.bead, p + Y * (u * 4.81), Q);
                    if i == 0 && u > 0.66 {
                        put(self.bead, p + Y * 4.81 + (Y + X) * (u - 0.66) * 5., Q);
                    }
                }
            }
        }
        for (i, h) in s.plates.iter().enumerate() {
            put(
                self.tray,
                lock::pivot(i),
                Quat::from_rotation_z((0.5 - h) * 0.49),
            );
        }
        put(self.pearl, lock::pearl(s, f), Q);
        for (i, a) in s.angles.iter().enumerate() {
            put(
                self.iris[i],
                beacon::LENS,
                Quat::from_rotation_z(a * PI * 0.5),
            );
        }
        if f.contains(&BeaconLatch) {
            put(self.beam, beacon::LIGHT, Q);
        }
        for (i, r) in diving::DISTRICTS.into_iter().enumerate() {
            let side = r.side();
            let pivot = r.p(r.len * 0.5, if i == 2 { 2.67 } else { 0. });
            for j in 0..7 {
                let a = t * 0.664 + j as f32 * 0.257 + i as f32 * 0.94;
                let d = side * (-5.23 * a.sin()) + r.d * (1.61 * a.cos());
                let depth = if i == 3 { 4.63 } else { 1.82 };
                let at =
                    pivot + side * (5.23 * a.cos()) + r.d * ((1.61 + j as f32 * 0.18) * a.sin())
                        - Y * (depth + j as f32 * 0.31 + (a * 1.6).sin() * 0.21);
                put(
                    self.school[j % 2],
                    at,
                    Quat::from_rotation_y(dir_yaw(d) - PI * 0.5),
                );
            }
            for j in 0..9 {
                let h = (j as f32 / 9. + t * 0.26).fract();
                let air = if i == 3 && f.contains(&AirLock) {
                    4.81
                } else {
                    r.bank.y - 0.52
                };
                let q = pivot.with_y(r.bed + (air - r.bed) * h)
                    + side * (2.8 + (t + h * 8.).sin() * 0.23)
                    + r.d * 0.61;
                put(self.bead, q, Q);
            }
        }
        self.cetacean.draw(s, t, put);
    }
}
