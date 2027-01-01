//! Counterweighted, reversible observatory funicular. The traveller can
//! disembark at either end, call it from a bank after a fall, or ride back.
use super::*;

const LOWER: Vec3 = vec3(52., 54., 85.28);
const UPPER_STOP: Vec3 = vec3(52., 60., 70.72);
const TRIP: f32 = 4.8;
const BRAKE: Vec3 = vec3(1., 0., 0.);
pub(crate) const PROMPT: &str = "prompt.sky_brake";

#[derive(Clone, Copy, Default, Debug)]
pub(crate) struct Car {
    phase: f32,
    high: bool,
}
impl Car {
    pub(crate) fn position(&self) -> Vec3 {
        LOWER.lerp(UPPER_STOP, terrain::smooth(0., 1., self.phase))
    }
    pub(crate) fn docked(&self) -> bool {
        self.phase == if self.high { 1. } else { 0. }
    }
    pub(crate) fn switch(&self) -> Vec3 {
        self.position() + BRAKE - X * 0.17 + Y * 0.3
    }
    pub(super) fn release(&mut self, ev: &mut Vec<Event>) {
        if self.docked() {
            self.high = !self.high;
            ev.push(Event::Sfx(Sfx::Lever, self.switch()));
            ev.push(Event::Rumble(0.25, 0.28));
        }
    }
    pub(crate) fn step(&mut self, dt: f32, player: Vec3, ev: &mut Vec<Event>) {
        if self.docked() {
            // Call only from dry land. An arriving passenger must be able to
            // leave the deck before it is dispatched to the opposite bank.
            let other = if self.high {
                LOWER + Z * 4.31
            } else {
                UPPER_STOP - Z * 4.31
            };
            if (player - other).abs().cmplt(vec3(3.2, 1.43, 1.67)).all() {
                self.release(ev);
            }
            return;
        }
        self.phase = (self.phase + if self.high { dt / TRIP } else { -dt / TRIP }).clamp(0., 1.);
        if self.docked() {
            ev.push(Event::Sfx(Sfx::PlateDown, self.position()));
            ev.push(Event::Rumble(0.15, 0.23));
        }
    }
}
pub(super) fn build(b: &mut Builder) {
    let mut car = Model::new();
    let mut collider = Buf::default();
    let center = Frame3::at(-Y * 0.24);
    let half = vec3(2.75, 0.24, 2.73);
    buf(&mut car, Mat::Wood).bevel_box(center, half, 0.033);
    collider.bevel_box(center, half - vec3(0.018, 0., 0.018), 0.);
    let axis = UPPER_STOP - LOWER;
    for s in [-1., 1.] {
        let side = X * s * 2.54;
        let id = Frame3::at(side + Y * 0.51);
        collider.bevel_box(id, vec3(0.127, 0.61, 2.54), 0.);
        buf(&mut car, Mat::Tiles).bevel_box(id, vec3(0.139, 0.51, 2.66), 0.04);
        buf(&mut car, Mat::Gold).tube(
            &[side + Y * 1.09 - Z * 2.74, side + Y * 1.09 + Z * 2.74],
            0.116,
            0.116,
            10,
        );
        let hook = side + Y * 4.6;
        for k in [-1., 1.] {
            let foot = side + Z * 2.36 * k;
            let joint = foot + Y * 3.31;
            collider.bevel_box(Frame3::at(foot + Y * 1.67), vec3(0.145, 1.71, 0.143), 0.);
            buf(&mut car, Mat::Wood).tube(&[foot - Y * 0.31, joint, hook], 0.172, 0.145, 9);
            buf(&mut car, Mat::Gold).tube(
                &[foot + Y * 2.45, joint - Z * 1.28 * k],
                0.076,
                0.074,
                8,
            );
            if s > 0. {
                let edge = Z * k * 2.62 + Y * 0.053;
                buf(&mut car, Mat::Gold).tube(&[edge - X * 2.37, edge + X * 2.37], 0.055, 0.05, 8);
            }
        }
        let wheel = Frame3 {
            at: hook + Y * 0.33 - X * 0.12,
            rot: Quat::from_rotation_arc(Y, X),
        };
        buf(&mut car, Mat::Gold).cylinder(wheel, 0.41, 0.41, 0.25, 16);
        buf(&mut car, Mat::PavingDeep).tube(
            &[wheel.at - X * 0.13, wheel.at + X * 0.38],
            0.16,
            0.16,
            10,
        );
        let rail = LOWER + hook;
        b.buf(Mat::Trim, rail)
            .tube(&[rail - axis * 0.21, rail + axis * 1.21], 0.111, 0.111, 9);
    }
    buf(&mut car, Mat::Wood).tube(&[-X * 2.75 + Y * 4.58, X * 2.75 + Y * 4.58], 0.15, 0.15, 9);
    // Brake handle and brass tread strips follow the car in local coordinates.
    buf(&mut car, Mat::Gold).lathe(
        Frame3::at(BRAKE),
        &[
            (0.44, -0.02),
            (0.44, 0.15),
            (0.21, 0.23),
            (0.14, 0.76),
            (0.29, 0.87),
            (0., 0.87),
        ],
        12,
        false,
    );
    collider.bevel_box(Frame3::at(BRAKE + Y * 0.419), vec3(0.18, 0.422, 0.18), 0.);
    buf(&mut car, Mat::Gold).tube(
        &[BRAKE + Y * 0.77, BRAKE - X * 0.17 + Y * 1.2],
        0.087,
        0.08,
        8,
    );
    buf(&mut car, Mat::Ember).tube(
        &[
            BRAKE - X * 0.17 + Y * 1.2 - Z * 0.26,
            BRAKE - X * 0.17 + Y * 1.2 + Z * 0.26,
        ],
        0.106,
        0.106,
        9,
    );
    let col = b.mesh_hull(&collider, Surface::Wood);
    let model = b.model(car);
    b.level.movers.push(Mover {
        requires: Some(TrackShoe),
        model,
        col,
        a: LOWER,
        b: UPPER_STOP,
        period: TRIP * 2.,
        phase: 0.,
    });
    b.usable(
        UseKind::Device(Device {
            prompt: PROMPT,
            needs: Some(TrackShoe),
            sets: None,
        }),
        Car::default().switch(),
        -X,
        false,
    );
    b.leg(Move::Ride, LOWER, UPPER_STOP);
    let toe = vec3(52., 49.42, 88.);
    // Keep the entire inspection run below reach of the car and the
    // upper sill, including the crown of a sprint jump while unpowered.
    let end = vec3(52., 51.88, 68.28);
    net::sling(b, toe, end, 2.58);
    // An offset ladder stays clear of the returning car.
    net::sling(
        b,
        vec3(54.49, 49.35, 86.25),
        vec3(59.86, 49.35, 86.25),
        1.71,
    );
    let lip = vec3(58.21, 53.93, 87.92);
    let dock = Frame3::at(lip - X * 1.07 + Z * 2.63 - Y * 0.47);
    b.show_at(Mat::Wood, dock, vec3(2.83, 0.47, 2.59), Vec3::ONE);
    b.hull_at(dock, vec3(2.76, 0.47, 2.53), Surface::Wood);
    net::climb(b, lip, -Z, lip.y - 49.35);
    b.leg(
        Move::Walk,
        vec3(55.29, 49.35, 86.25),
        vec3(56.53, 49.35, 86.25),
    );
    for k in [-1., 1.] {
        for p in [toe, end] {
            let foot = p + X * 2.59 * k;
            let upper = if p == toe {
                LOWER + Z * 3.
            } else {
                UPPER_STOP - Z * 3.
            };
            b.buf(Mat::Wood, p).tube(
                &[
                    foot,
                    foot + X * k * 0.61 + if p == toe { Z } else { -Z } * 0.63,
                    upper + X * 4.16 * k + Y * 1.58,
                ],
                0.132,
                0.087,
                9,
            );
        }
    }
    for (station, s) in [(LOWER, 1.), (UPPER_STOP, -1.)] {
        let edge = station + Z * s * 3.;
        let rail = edge + Y * (4.6 - s * 3. * 6. / 14.56);
        b.show_at(
            Mat::Wood,
            Frame3::at(rail),
            vec3(4.64, 0.29, 0.34),
            Vec3::ONE,
        );
        for k in [-1., 1.] {
            let q = edge + X * 4.16 * k;
            let height = rail.y - edge.y;
            b.solid_at(
                Mat::PavingDeep,
                Frame3::at(q + Y * (height / 2. - 2.)),
                vec3(0.326, height / 2. + 2.46, 0.44),
            );
            b.buf(Mat::Wood, q).tube(
                &[q - Y * 3.76, edge + Z * s * 5.48 - Y * 6.71],
                0.34,
                0.41,
                8,
            );
            if s < 0. || k < 0. {
                let hook = rail + X * 3.49 * k;
                architecture::lantern(b, hook, 1.8, false);
            }
            b.buf(Mat::Gold, q).lathe(
                Frame3::at(q + Y * height),
                &[
                    (0.43, 0.28),
                    (0.47, 0.63),
                    (0.31, 0.71),
                    (0.19, 1.24),
                    (0., 1.41),
                ],
                8,
                false,
            );
        }
    }
}

#[cfg(test)]
#[test]
fn both_banks_recall_the_car_but_it_never_reverses_under_a_passenger() {
    let mut car = Car::default();
    let mut events = Vec::new();
    for (i, bank) in [UPPER_STOP - Z * 4.8, LOWER + Z * 4.8]
        .into_iter()
        .enumerate()
    {
        car.step(0.1, bank, &mut events);
        assert!(!car.docked());
        for _ in 0..360 {
            car.step(1. / 60., car.position(), &mut events);
        }
        assert!(car.docked());
        assert_eq!(car.position(), if i == 0 { UPPER_STOP } else { LOWER });
    }
}
