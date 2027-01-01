//! The market, tower, nursery and lift of names each own a separate
//! travelling cage. A free sheave at either landing calls it back. A
//! passenger must step off the deck before it can set out again.
use super::*;
#[derive(Clone, Copy)]
pub(super) struct Line {
    pub key: Flag,
    pub a: Vec3,
    pub c: Vec3,
    pub d: Vec3,
    secs: f32,
    pub dye: Vec3,
}
pub(super) const LINES: [Line; 4] = [
    Line {
        key: Mill,
        a: vec3(24., 20., 4.39),
        c: vec3(108., 5., 4.39),
        d: X,
        secs: 8.9,
        dye: SKY,
    },
    Line {
        key: Fan,
        a: vec3(-24., 20., 4.39),
        c: vec3(-108., 39., 4.39),
        d: Vec3::NEG_X,
        secs: 8.9,
        dye: COPPER,
    },
    Line {
        key: GardenRoot,
        a: vec3(-29., 20., 24.),
        c: vec3(-29., 44., 115.),
        d: Z,
        secs: 9.23,
        dye: MOSS,
    },
    Line {
        key: NamesLift,
        a: vec3(37., 20., 24.),
        c: vec3(37., 66., 242.),
        d: Z,
        secs: 18.483,
        dye: BRASS,
    },
];
#[derive(Clone, Copy, Debug)]
pub(super) struct Ride {
    progress: f32,
    outward: bool,
    occupied: bool,
}
impl Default for Ride {
    fn default() -> Self {
        Self {
            progress: 1.,
            outward: true,
            occupied: false,
        }
    }
}
impl Line {
    // The long line clears the two nursery swings on a high limestone
    // saddle. The carriage, its collision mesh and rails use the same path.
    fn point(self, u: f32) -> Vec3 {
        if self.key != NamesLift {
            return self.a.lerp(self.c, u);
        }
        let top = rigging::HIGH;
        let turn = rigging::TURN;
        if u < turn {
            self.a.lerp(top, u / turn)
        } else {
            top.lerp(self.c, (u - turn) / (1. - turn))
        }
    }
}
impl Ride {
    fn tick(&mut self, line: Line, p: Vec3, dt: f32, ev: &mut Vec<Event>) {
        let end = if self.outward { 1. } else { 0. };
        if self.progress != end {
            let step = dt / line.secs;
            self.progress += (end - self.progress).clamp(-step, step);
            if self.progress == end {
                ev.push(Event::Sfx(
                    Sfx::Bell,
                    if self.outward { line.c } else { line.a },
                ))
            }
            return;
        }
        for (stop, dir, far) in [(line.c, line.d, true), (line.a, -line.d, false)] {
            let q = p - stop;
            let side = q.dot(Y.cross(dir)).abs();
            if side > 2.82 || q.y.abs() > 0.548 {
                continue;
            }
            if (3.02..11.127).contains(&q.dot(dir)) {
                self.outward = far;
                self.occupied = false;
            } else if self.outward == far
                && !self.occupied
                && q.dot(dir).abs() < 1.243
                && side < 1.823
            {
                self.occupied = true;
                self.outward = !far;
                ev.push(Event::Sfx(Sfx::Lever, p));
            }
        }
    }
}
impl City {
    pub(crate) fn position(&self, m: &Mover) -> Option<Vec3> {
        let key = m.requires?;
        let i = match key {
            Mill => 0,
            Fan => 1,
            GardenRoot => 2,
            NamesLift => 3,
            _ => return None,
        };
        Some(LINES[i].point(city::ease(self.rides[i].progress)))
    }
    pub(super) fn lifts(&mut self, p: Vec3, dt: f32, f: &Keys, ev: &mut Vec<Event>) {
        for (ride, line) in self.rides.iter_mut().zip(LINES) {
            if f.contains(&line.key) {
                ride.tick(line, p, dt, ev)
            }
        }
    }
}
fn station(b: &mut Builder, at: Vec3, d: Vec3, dye: Vec3) {
    let side = Y.cross(d);
    for s in [-1., 1.] {
        let foot = at + d * 3.837 + side * s * 3.223;
        let crown = foot + Y * 6.394;
        tube(b, foot - Y * 0.623, crown, 0.374, Mat::Wood, SHADE);
        for h in [0.58, 4.873, 5.937] {
            let p = foot + Y * h;
            tube(b, p - Y * 0.226, p + Y * 0.183, 0.484, Mat::Trim, BRASS);
        }
        let q = foot - d * 0.481 + Y * 3.782;
        let mut shield = Buf {
            tint: dye,
            ..Default::default()
        };
        shield.lathe(
            Frame3 {
                at: q,
                rot: Quat::from_rotation_arc(Y, d),
            },
            &[
                (0., -0.196),
                (0.712, -0.086),
                (0.791, 0.117),
                (0.719, 0.218),
                (0., 0.223),
            ],
            10,
            false,
        );
        cast(b, Mat::Cloth, q, &shield);
        let mut rim = Buf {
            tint: BRASS,
            ..Default::default()
        };
        for dir in [-1., 1.] {
            ring(&mut rim, q + d * dir * 0.181, d, 0.661, 0.099, 13)
        }
        cast(b, Mat::Gold, q, &rim);
        tube(
            b,
            crown - Y * 0.618,
            crown - d * 3.321 - Y * 0.674,
            0.182,
            Mat::Trim,
            INK,
        );
        tube(
            b,
            crown - Y * 1.811,
            crown - d * 2.585 - Y * 0.698,
            0.164,
            Mat::Trim,
            dye,
        );
        lamp(b, q + side * (-s) * 0.632, vec3(1.726, 1.158, 0.582), 4.639);
    }
    let q = at + d * 3.821 + Y * 6.217;
    girder(
        b,
        q - side * 3.872,
        q + side * 3.872,
        0.561,
        0.236,
        Mat::Wood,
        LIME,
    );
}
pub(super) fn build(b: &mut Builder) {
    for l in LINES {
        let mut m = Model::new();
        let mut body = Buf::default();
        let d = l.d;
        let side = Y.cross(d);
        let half = side.abs() * 2.656 + Y * 0.243 + d.abs() * 2.973;
        box_at(&mut m, Mat::Wood, -Y * 0.243, half, LIME);
        body.bevel_box(Frame3::at(-Y * 0.243), half - vec3(0.04, 0., 0.04), 0.);
        for s in [-1., 1.] {
            let a = side * s * 2.417;
            let top = a + Y * 5.077;
            let mside = side.abs() * 0.125 + Y * 0.781 + d.abs() * 2.814;
            let q = a + Y * 0.739;
            box_at(&mut m, Mat::Wood, q, mside, l.dye);
            body.bevel_box(Frame3::at(q), mside - Vec3::splat(0.028), 0.);
            for x in [-1., 1.] {
                let toe = a + d * x * 2.559;
                let curve = [toe - Y * 0.176, toe + Y * 2.141, top + d * x * 1.184, top];
                part(&mut m, Mat::Trim, BRASS).tube(&curve, 0.172, 0.156, 9);
                let pin = top + d * x * 0.714;
                let pulley = part(&mut m, Mat::Trim, INK);
                pulley.tube(&[pin - side * 0.166, pin + side * 0.166], 0.472, 0.466, 13);
                ring(
                    part(&mut m, Mat::Gold, BRASS),
                    pin + side * s * 0.184,
                    side,
                    0.386,
                    0.082,
                    12,
                );
            }
            let anchor = top - Y * 0.406;
            if l.key == NamesLift {
                let saddle = l.point(rigging::TURN) + anchor;
                let post = saddle + side * 1.933 * s;
                tube(
                    b,
                    post.with_y(-32.137),
                    post + Y,
                    0.756,
                    Mat::StoneDeep,
                    SHADE,
                );
                for y in [0., -1.324, -5.137, -29.01] {
                    let q = post + Y * y;
                    tube(b, q - Y * 0.363, q + Y * 0.32, 1.102, Mat::Trim, BRASS);
                }
                tube(
                    b,
                    post - Y * 2.873,
                    post + Y * 2.101,
                    0.212,
                    Mat::Trim,
                    MOSS,
                );
                tube(
                    b,
                    post + Y * 2.076,
                    saddle - side * 0.387 * s + Y * 2.146,
                    0.176,
                    Mat::Trim,
                    BRASS,
                );
                tube(
                    b,
                    saddle + side * 0.861 * s + Y * 1.994,
                    post - Y * 2.911,
                    0.168,
                    Mat::Trim,
                    MOSS,
                );
                let mut wire = Buf {
                    tint: SHADE,
                    ..Default::default()
                };
                wire.tube(
                    &[l.a + anchor - d * 3.319, saddle, l.c + anchor + d * 3.319],
                    0.081,
                    0.081,
                    8,
                );
                cast(b, Mat::Trim, saddle, &wire);
                let q = saddle + Y * 0.461 + side * 0.392 * s;
                tube(b, q - side * 0.169, q + side * 0.167, 0.491, Mat::Trim, INK);
                tube(
                    b,
                    q + side * s * 0.144,
                    q + side * s * 0.145 + Y * 1.649,
                    0.082,
                    Mat::Trim,
                    BRASS,
                );
            } else {
                tube(
                    b,
                    l.a + anchor - d * 3.319,
                    l.c + anchor + d * 3.319,
                    0.081,
                    Mat::Trim,
                    SHADE,
                );
            }
            box_at(
                &mut m,
                Mat::Gold,
                q + Y * 0.721,
                mside - Y * 0.674 + side.abs() * 0.062 + d.abs() * 0.066,
                BRASS,
            );
        }
        box_at(
            &mut m,
            Mat::Wood,
            Y * 4.456,
            side.abs() * 2.646 + d.abs() * 0.947 + Y * 0.153,
            l.dye,
        );
        ring(
            part(&mut m, Mat::Gold, BRASS),
            Vec3::ZERO,
            Y,
            1.821,
            0.071,
            24,
        );
        ring(
            part(&mut m, Mat::Trim, l.dye),
            Vec3::ZERO,
            Y,
            1.468,
            0.051,
            22,
        );
        let col = b.mesh_hull(&body, Surface::Wood);
        let model = b.model(m);
        b.level.movers.push(Mover {
            requires: Some(l.key),
            model,
            col,
            a: l.a,
            b: l.c,
            period: 2. * l.secs,
            phase: 0.,
        });
        rigging::inspection(b, l);
        station(b, l.c, d, l.dye);
        station(b, l.a, -d, l.dye);
    }
}
