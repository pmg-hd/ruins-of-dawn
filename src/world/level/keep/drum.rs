//! A turning oak drawbridge on bronze rollers. The bridge turns through
//! north, never through the south abutment. The handwheel rides with it.
use super::*;
pub struct Drum {
    model: usize,
    deck: usize,
    rails: usize,
    bench: usize,
    seat: usize,
    racks: [armory::Rack; 3],
    pub wheel: u32,
    games: board::Games,
    houses: heraldry::Houses,
    bells: procession::Bells,
    lantern: crown::Lantern,
}
pub(crate) fn bearing(f: &Keys) -> f32 {
    if f.contains(&DeckNorth) && f.contains(&BothWings) {
        0.
    } else if f.contains(&DeckEast) {
        FRAC_PI_2
    } else {
        -FRAC_PI_2
    }
}
pub(crate) fn turn(yaw: f32, f: &Keys, dt: f32) -> f32 {
    yaw + (bearing(f) - yaw).clamp(-dt * 0.575, dt * 0.575)
}
pub(crate) fn deck(yaw: f32) -> Frame3 {
    let rot = Quat::from_rotation_y(yaw);
    Frame3 {
        rot,
        at: B + rot * Z * 21.5 - Y * 0.36,
    }
}
const CRANK: Vec3 = vec3(2.37, 0.36, 0.);
impl Drum {
    pub(crate) fn control(&self, yaw: f32) -> Vec3 {
        let f = deck(yaw);
        f.at + f.rot * (CRANK - X * 0.97)
    }
    pub(crate) fn collision(&self, c: &Clock, yaw: f32, mut set: impl FnMut(usize, Vec3, Quat)) {
        let f = deck(yaw);
        set(self.deck, f.at, f.rot);
        set(self.rails, f.at, f.rot);
        set(self.seat, c.trolley(), Quat::IDENTITY);
        for (i, r) in self.racks.iter().enumerate() {
            let p = armory::pose(i, c.turns[3][i]);
            set(r.col, p, Quat::IDENTITY);
            set(r.rail, p, Quat::IDENTITY);
        }
    }
    pub(crate) fn draw(
        &self,
        c: &Clock,
        yaw: f32,
        f: &Keys,
        t: f32,
        mut put: impl FnMut(usize, Vec3, Quat),
    ) {
        let frame = deck(yaw);
        put(self.model, frame.at, frame.rot);
        put(self.bench, c.trolley(), Quat::IDENTITY);
        for (i, r) in self.racks.iter().enumerate() {
            let p = armory::pose(i, c.turns[3][i]);
            put(r.model, p, Quat::IDENTITY);
            if (c.turns[3][i] - i as f32).abs() < 0.015 {
                put(r.lit, p, Quat::IDENTITY);
            }
        }
        self.games.draw(c, f, &mut put);
        self.houses.draw(c, &mut put);
        self.bells.draw(c, f, &mut put);
        self.lantern.draw(c, f, t, &mut put);
    }
}
fn wheel(m: &mut Model) {
    let p = CRANK + Y * 1.27;
    box_at(
        m,
        Mat::Wood,
        CRANK + Y * 0.51,
        vec3(0.287, 0.673, 0.329),
        INK,
    );
    let g = part(m, Mat::Gold, IVORY);
    ring(g, p, X, 0.629, 0.086, 19);
    for i in 0..8 {
        let a = i as f32 * PI * 0.25;
        let d = Y * a.cos() + Z * a.sin();
        g.tube(&[p, p + d * 0.793], 0.045, 0.068, 7);
    }
    ball(part(m, Mat::Glow, IVORY), p - X * 0.09, 0.159);
}
fn bridge(b: &mut Builder) -> (usize, usize, usize) {
    let mut m = Model::new();
    let mut sides = Buf::default();
    box_at(&mut m, Mat::Wood, -Y * 0.094, vec3(3.227, 0.39, 9.515), INK);
    for i in 0..29 {
        let y = i as f32 - 14.;
        let p = Z * y * 0.655;
        box_at(
            &mut m,
            Mat::Wood,
            p,
            vec3(3.257, 0.36, 0.326),
            if i % 3 == 0 {
                IVORY
            } else {
                vec3(0.82, 0.79, 0.767)
            },
        );
        for s in [-1., 1.] {
            rivet(
                part(&mut m, Mat::Gold, IVORY),
                p + X * s * 2.51 + Y * 0.36,
                Y,
                0.06,
            );
        }
    }
    for s in [-1., 1.] {
        box_at(
            &mut m,
            Mat::Wood,
            X * 2.42 * s - Y * 0.669,
            vec3(0.432, 0.331, 9.44),
            INK,
        );
        let p = X * s * 3.016;
        for i in -4..=4 {
            let q = p + Z * i as f32 * 2.226;
            box_at(
                &mut m,
                Mat::Trim,
                q + Y * 0.61,
                vec3(0.188, 0.869, 0.189),
                STORM,
            );
            ball(part(&mut m, Mat::Gold, IVORY), q + Y * 1.527, 0.189);
            if i < 4 {
                let d = q + Z * 1.113;
                for sign in [-1., 1.] {
                    let v = Y * 0.397 + Z * sign * 1.046;
                    part(&mut m, Mat::Wood, IVORY).tube(
                        &[d + Y * 0.81 - v, d + Y * 0.81 + v],
                        0.067,
                        0.064,
                        6,
                    );
                }
            }
        }
        box_at(
            &mut m,
            Mat::Wood,
            p + Y * 1.252,
            vec3(0.143, 0.103, 9.21),
            BRASS,
        );
        sides.bevel_box(Frame3::at(p + Y * 0.846), vec3(0.13, 0.479, 9.091), 0.);
    }
    wheel(&mut m);
    sides.bevel_box(Frame3::at(CRANK + Y * 0.749), vec3(0.27, 0.748, 0.52), 0.);
    (
        b.model(m),
        b.hull_at(deck(-FRAC_PI_2), vec3(3.205, 0.36, 9.463), Surface::Wood),
        b.mesh_hull(&sides, Surface::Wood),
    )
}
fn bearing_house(b: &mut Builder) {
    let mut drum = Buf::default();
    drum.lathe(
        Frame3::at(B),
        &[
            (14.81, -39.),
            (12.1, -8.),
            (11.07, -6.26),
            (10.64, -3.42),
            (11.76, -1.37),
            (12.13, -0.639),
            (12.13, -0.096),
            (11.796, -0.031),
            (0., -0.031),
        ],
        48,
        false,
    );
    cast(b, Mat::Paving, B, &drum);
    for (y, r, w) in [
        (-2.21, 11.64, 0.25),
        (-0.82, 12.091, 0.162),
        (0.026, 9.68, 0.068),
        (0.024, 3.7, 0.082),
    ] {
        ring(b.buf(Mat::Gold, B), B + Y * y, Y, r, w, 56);
    }
    for i in 0..40 {
        let a = i as f32 * TAU / 40.;
        let d = vec3(a.sin(), 0., a.cos());
        let f = Frame3::yaw(B + d * 11.452 - Y * 1.597, a);
        b.show_at(Mat::Trim, f, vec3(0.482, 0.4, 0.742), IVORY);
    }
    // The old well is a recoverable drop. A ladder beside the south
    // abutment reaches the stone road even while the bridge is turning.
    let p = B - Y * 6.4;
    masonry::plinth(b, p, 31.16, 31.12, Mat::PavingDeep);
    for k in [-1., 1.] {
        masonry::ladder(b, p + vec3(k * 4.11, 6.4, -16.64), k * X, 6.4, 1.81);
        ring(
            b.buf(Mat::Stone, p),
            p + Y * 0.141,
            Y,
            20.2 + 2.26 * k,
            0.138,
            53,
        );
        for i in [-1., 1.] {
            let q = p + vec3(k * 25.6, 0., i * 25.76);
            let base = Frame3::at(q + Y * 1.46);
            b.show_at(Mat::Stone, base, vec3(5.32, 1.53, 5.313), STORM);
            b.hull_at(base, vec3(5.226, 1.506, 5.219), Surface::Stone);
            let r = q + Y * 3.;
            // The new north-east pier carries the covered walk under the breach.
            let height = if k > 0. && i < 0. { 5.41 } else { 7.94 };
            tube(b, r, r + Y * height, 2.63, Mat::StoneDeep, IVORY);
        }
    }
}
pub(super) fn build(b: &mut Builder) -> Drum {
    bearing_house(b);
    let (model, deck, rails) = bridge(b);
    let mut m = Model::new();
    box_at(&mut m, Mat::Wood, Vec3::ZERO, vec3(0.99, 0.48, 1.45), IVORY);
    for k in [-1., 1.] {
        for j in [-1., 1.] {
            let p = X * k * 0.99 + Z * j * 0.97;
            part(&mut m, Mat::Trim, STORM).tube(&[p - X * 0.087, p + X * 0.087], 0.43, 0.43, 15);
            ring(
                part(&mut m, Mat::Gold, IVORY),
                p + X * k * 0.118,
                X,
                0.316,
                0.085,
                13,
            );
        }
    }
    box_at(&mut m, Mat::Trim, Y * 0.53, vec3(0.906, 0.063, 1.38), WINE);
    let bench = b.model(m);
    let seat = b.hull_at(
        Frame3::at(Clock::default().trolley()),
        vec3(1., 0.591, 1.429),
        Surface::Wood,
    );
    let wheel = b.usable(
        UseKind::Device(Device {
            prompt: clock::WHEEL,
            needs: Some(GuardSeat),
            sets: None,
        }),
        B,
        -X,
        false,
    );
    Drum {
        model,
        deck,
        rails,
        bench,
        seat,
        wheel,
        racks: std::array::from_fn(|i| armory::rack(b, i)),
        games: board::build(b),
        houses: heraldry::build(b),
        bells: procession::build(b),
        lantern: crown::build(b),
    }
}
