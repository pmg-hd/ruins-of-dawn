//! Counterweighted seed baskets. Stand on the woven centre to commit
//! to a crossing. The opposite shore calls an empty basket. It never
//! departs solely because a world clock has reached the end of a cycle.
use super::*;

#[derive(Clone, Copy)]
struct Line {
    key: Flag,
    from: Vec3,
    to: Vec3,
    entry: Vec3,
    secs: f32,
}
const LINES: [Line; 3] = [
    Line {
        key: Trunk,
        from: vec3(-79., 19., 98.),
        to: vec3(-24., 10.4, 13.),
        entry: X,
        secs: 11.2,
    },
    Line {
        key: ForkSet,
        from: vec3(18., 24., 187.),
        to: vec3(18., 16., 11.),
        entry: Vec3::NEG_Z,
        secs: 14.,
    },
    Line {
        key: BronzeSeed,
        from: vec3(82.75, 49., 155.),
        to: vec3(15.1, 24., 205.),
        entry: Vec3::NEG_X,
        secs: 6.4,
    },
];

#[derive(Clone, Copy, Default, Debug)]
pub(super) struct Basket {
    phase: f32,
    far: bool,
    onboard: bool,
    rest: f32,
}
impl Basket {
    fn at(&self, l: Line) -> Vec3 {
        l.from.lerp(l.to, terrain::smooth(0., 1., self.phase))
    }
    fn tick(&mut self, l: Line, p: Vec3, dt: f32, ev: &mut Vec<Event>) {
        let dock = if self.far { 1. } else { 0. };
        if self.phase == dock {
            let d = (self.at(l) - p).abs();
            let opposite = if self.far {
                l.from - l.entry * 4.45
            } else {
                l.to + l.entry * 4.45
            };
            if d.max_element() > 3.15 {
                self.onboard = false;
            }
            let here = d.cmplt(vec3(1.27, 0.71, 1.27)).all();
            if here && !self.onboard {
                self.rest += dt;
            } else {
                self.rest = 0.;
            }
            let summon = (p - opposite).abs().cmplt(vec3(1.91, 1.14, 1.91)).all();
            if self.rest > 0.48 || summon {
                self.onboard = here;
                self.rest = 0.;
                self.far = !self.far;
                ev.push(Event::Sfx(Sfx::Lever, self.at(l)));
            }
        } else {
            self.phase =
                (self.phase + if self.far { dt / l.secs } else { -dt / l.secs }).clamp(0., 1.);
            if self.phase == dock {
                ev.push(Event::Sfx(Sfx::PlateDown, self.at(l)));
            }
        }
    }
}

impl Rain {
    pub(crate) fn position(&self, m: &Mover) -> Option<Vec3> {
        LINES
            .iter()
            .zip(self.baskets)
            .find(|(l, _)| Some(l.key) == m.requires)
            .map(|(l, basket)| basket.at(*l) - Y * 0.265)
    }
    pub(super) fn update_baskets(
        &mut self,
        dt: f32,
        player: Vec3,
        keys: &BTreeSet<Flag>,
        ev: &mut Vec<Event>,
    ) {
        for (l, basket) in LINES.into_iter().zip(&mut self.baskets) {
            if keys.contains(&l.key) {
                basket.tick(l, player, dt, ev);
            }
        }
    }
}

pub(super) fn build(b: &mut Builder) {
    for l in LINES {
        let mut m = Model::new();
        let half = vec3(2.54, 0.265, 2.54);
        let base = Frame3::at(Vec3::ZERO);
        let mut shadow = Buf::default();
        shadow.bevel_box(base, half - X * 0.055 - Z * 0.055, 0.);
        buf(&mut m, Mat::Wood).bevel_box(base, half, 0.063);
        buf(&mut m, Mat::Gold).lathe(
            base,
            &[(1.35, 0.237), (1.24, 0.287), (1.03, 0.29), (0.95, 0.18)],
            24,
            false,
        );
        let side = Y.cross(l.entry);
        let span = (l.to - l.from) / (l.to - l.from).with_y(0.).length();
        for k in [-1., 1.] {
            let x = side * k * 2.24;
            let lift = if l.key == BronzeSeed { 6.71 } else { 3.45 };
            let head = x + Y * lift;
            for j in [-1., 1.] {
                let foot = x + l.entry * j * 2.;
                buf(&mut m, Mat::Wood).tube(&[foot, head], 0.091, 0.068, 7);
                shadow.tube(&[foot, head], 0.089, 0.067, 7);
            }
            buf(&mut m, Mat::Trim).tube(&[head - span * 0.35, head + span * 0.35], 0.19, 0.19, 8);
            b.buf(Mat::Wood, l.from).tube(
                &[
                    l.from + head - span * 3. - Y * 0.27,
                    l.to + head + span * 3. - Y * 0.27,
                ],
                0.073,
                0.073,
                7,
            );
        }
        let model = b.model(m);
        let col = b.mesh_hull(&shadow, Surface::Wood);
        b.level.movers.push(Mover {
            requires: Some(l.key),
            model,
            col,
            a: l.from - Y * half.y,
            b: l.to - Y * half.y,
            phase: 0.,
            period: 2. * l.secs,
        });
        for (p, d) in [(l.from, -l.entry), (l.to, l.entry)] {
            let at = p + d * 5.42 - Y * 0.085;
            slab(b, at, 2.91, 2.91, 0.93, Mat::Wood);
            for k in [-1., 1.] {
                let q = p + d * 3.38 + side * k * 3.91;
                let rise = if l.key == BronzeSeed { 6.71 } else { 3.52 };
                let head = q + Y * rise;
                trunk(
                    b,
                    &[q.with_y(-14.), q - Y * 1.72, q + Y * (rise + 0.78)],
                    0.76,
                    0.38,
                    BARK,
                );
                let arm = q - Y * 2.81;
                let tail = at - Y * 0.78 + side * k * 1.65;
                trunk(b, &[arm, tail], 0.27, 0.21, BARK);
                b.buf(Mat::Gold, q).tube(
                    &[head, head - side * k * 1.72 - Y * 0.48],
                    0.15,
                    0.092,
                    9,
                );
            }
        }
    }
    // Real docks extend the land only as far as the stationary deck.
    slab(b, vec3(-16.4, 10.26, 12.9), 2.2, 2.2, 1.54, Mat::Rock);
    slab(b, vec3(-84.2, 18.84, 97.98), 2.9, 2.26, 1.42, Mat::Wood);
    // The return channel is reached from the lip, above the east race.
    pier(
        b,
        E + X * 18. - Y * 0.154,
        vec3(18., 23.846, 194.),
        3.28,
        None,
    );
    // Two short flights take the passenger back to the broken crown.
    stair(
        b,
        vec3(8.4, 10., -2.34),
        vec3(15.76, 16., -2.34),
        4.72,
        Mat::Wood,
    );
    slab(b, vec3(18.3, 15.923, -2.34), 2.75, 2.52, 1.48, Mat::Wood);
    slab(b, vec3(18., 16., 1.41), 2.31, 2.38, 1.09, Mat::Wood);
}
