//! Two independent, counterweighted lifts with level approaches. Walking
//! to the lip recalls an empty car. Standing on its centre plate takes
//! one trip. It remains docked until the passenger steps off.
use super::*;
use smith::*;
const RISE: f32 = 11.;
const BOARD: f32 = 0.301;

pub(crate) struct Cage {
    pub model: usize,
    pub col: usize,
    pub rails: usize,
    low: Vec3,
}

#[derive(Default, Clone, Copy, Debug)]
pub(super) struct Lift {
    u: f32,
    up: bool,
    passenger: bool,
}
impl Lift {
    fn station(&self) -> bool {
        if self.up { self.u == 1. } else { self.u == 0. }
    }
    fn call(&mut self, base: Vec3, feet: Vec3) {
        let offset = feet - base;
        let x = offset.x.abs();
        let z = offset.z.abs();
        if x > 2.86 || z > 2.831 {
            self.passenger = false;
        }
        if self.passenger || !self.station() {
            return;
        }
        if x < 1.584 && z < 1.37 && (offset.y - self.u * RISE).abs() < 0.264 {
            self.passenger = true;
            self.up = !self.up;
        } else if x < 3.41 && z < 11.75 && z > 2.262 {
            if offset.z > 0. && (offset.y - RISE).abs() < 0.817 {
                self.up = true;
            }
            if offset.z < 0. && offset.y.abs() < 0.883 {
                self.up = false;
            }
        }
    }
}

impl Traffic {
    pub(crate) fn hoist(&mut self, stock: &Stock, player: Vec3, dt: f32, ev: &mut Vec<Event>) {
        for (lift, cage) in self.lifts.iter_mut().zip(&stock.cages) {
            lift.call(cage.low, player);
            if lift.station() {
                continue;
            }
            lift.u = (lift.u + dt * if lift.up { 0.201 } else { -0.201 }).clamp(0., 1.);
            if lift.station() {
                ev.push(Event::Sfx(Sfx::Lever, cage.low + Y * lift.u * RISE));
            }
        }
    }
    pub(crate) fn platform(&self, cage: &Cage, i: usize) -> Vec3 {
        let u = self.lifts[i].u;
        cage.low + Y * (RISE * u * u * (3. - 2. * u) - BOARD)
    }
}

fn build(b: &mut Builder, from: Vec3, shade: Vec3) -> Cage {
    let to = from + Y * RISE;
    let half = vec3(2.64, BOARD, 2.644);
    let mut cage = Model::new();
    box_at(&mut cage, Mat::Wood, Vec3::ZERO, half, WHITE);
    let rim = part(&mut cage, Mat::Trim, shade);
    for x in [-2.418, 2.418] {
        for z in [-2.38, 2.38] {
            let q = vec3(x, 0., z);
            rim.tube(&[q - Y * 0.23, q + Y * 1.861], 0.169, 0.161, 9);
            tube(
                b,
                from + q - Y * 6.,
                to + q + Y * 9.15,
                0.095,
                Mat::Trim,
                IRON,
            );
        }
        for n in [0.84, 1.52] {
            let q = vec3(x, n, 0.);
            rim.tube(&[q - Z * 2.411, q + Z * 2.411], 0.113, 0.13, 7);
        }
    }
    let rails = b.mesh_hull(rim, Surface::Stone);
    ring(
        part(&mut cage, Mat::Gold, WHITE),
        Y * 0.32,
        Y,
        1.296,
        0.041,
        28,
    );
    for i in [-1., 1.] {
        box_at(
            &mut cage,
            Mat::Gold,
            Y * 0.253 + Z * 2.49 * i,
            vec3(2., 0.086, 0.117),
            WHITE,
        );
        let q = from + X * i * 3.37;
        girder(
            b,
            q.with_y(-14.),
            q.with_y(to.y + 11.),
            0.392,
            0.404,
            Mat::Trim,
            IRON,
        );
        lamp_housing(b, q + Y * (RISE + 1.77) - Z * 0.719, true);
        lamp_housing(b, q + Y * 1.74 + Z * 0.731, false);
    }
    girder(
        b,
        to - X * 4.4 + Y * 9.1,
        to + X * 4.4 + Y * 9.1,
        0.619,
        0.381,
        Mat::Trim,
        IRON,
    );
    let model = b.model(cage);
    let col = b.hull_at(Frame3::at(from - Y * BOARD), half, Surface::Wood);
    // When the car is away the pit is only one step below the lip.
    // Its bed extends underneath the tread on the approach side.
    slab(b, from - Y * 0.764, 2.75, 2.835, 0.617, Mat::Wood);
    platforms::ladder(b, from - Z * 2.698, Z, 0.764, 1.754);
    pit::cradle(b, from - Y * 0.757, Z, 5.46);
    b.leg(Move::Ride, from, to);
    Cage {
        low: from,
        col,
        rails,
        model,
    }
}
pub(super) fn pair(b: &mut Builder) -> [Cage; 2] {
    let first = G + vec3(9., 0., 15.65);
    let upper = G + vec3(9., RISE, 28.56);
    let to = upper + Y * RISE;
    pier(
        b,
        first + Y * RISE + Z * 2.673,
        upper - Z * 2.68,
        5.26,
        None,
    );
    pit::cradle(b, (first + Y * RISE + upper) * 0.5, Z, 5.26);
    pier(b, to + Z * 2.687, O + X * 9. - Z * 13., 5.16, None);
    for z in [5., 17., 23.] {
        pit::cradle(b, to + Z * z, Z, 5.16);
    }
    for s in [1., -1.] {
        let cross = first + Y * (9.1 + RISE) + X * 1.71 * s;
        let last = to + Y * 9.111 + X * 1.711 * s;
        tube(b, cross, last, 0.103, Mat::Gold, WHITE);
        tube(b, last - X * 0.34, last + X * 0.31, 0.517, Mat::Trim, RED);
    }
    [build(b, first, TARNISH), build(b, upper, RED)]
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn cars_do_not_repeat_the_trip_and_recall_from_either_bank() {
        let mut h = Lift::default();
        let a = Vec3::ZERO;
        let c = a + Y * RISE;
        h.call(a, a);
        assert!(h.up && h.passenger);
        h.u = 1.;
        h.call(a, c);
        assert!(h.up && h.passenger);
        h.call(a, c + Z * 3.8);
        assert!(h.up && !h.passenger);
        h.call(a, a - Z * 3.);
        assert!(!h.up && !h.passenger);
        h.u = 0.;
        h.call(a, c + Z * 4.);
        assert!(h.up && !h.passenger);
        h.u = 1.;
        h.call(a, c);
        assert!(!h.up && h.passenger);
    }
}
