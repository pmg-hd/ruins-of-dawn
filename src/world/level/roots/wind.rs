//! The wind quarter: three terraces up the western wall, the tower of the winds on top of them, and the ball court far below.
//!
//! Mouths of stone in the walls blow in turns. Two sails caught the wind for the tower once; she pulls them open again with her hook.
//! In the tower shelves of bronze come out of the walls in the lee and are pushed in where the wind stands on them, and the wind goes
//! round. On its head three shutters of the horn have to show what the banners that still move show. From there a rope runs down to the
//! court, where the players of stone wait.
use super::*;
use crate::world::{
    UseKind,
    marks::{How, Mark},
};
use kit::*;
use terrain::smooth;

mod court;
mod life;
mod terraces;
mod tower;

/// Floors of the square at the foot, of the three terraces and of the court.
const SQUARE: f32 = 17.;
const LOW: f32 = 23.;
const MIDDLE: f32 = 29.;
const HIGH: f32 = 34.;
const COURT: f32 = 14.;
/// Edges of the three terraces, and the wall behind the last one.
const LOW_X: f32 = -70.5;
const MIDDLE_X: f32 = -80.;
const HIGH_X: f32 = -88.;
const BACK_X: f32 = -106.4;
const BAY_X: f32 = -110.5;
/// Both ends of the terraces.
const NORTH: f32 = -47.;
const SOUTH: f32 = 19.;
/// Where the tower stands, and the floor of its head.
const TOWER: Vec2 = vec2(-99., 5.);
const HEAD: f32 = 58.;

/// Seconds from one gust of a mouth to the next, and how long it blows.
const CYCLE: f32 = 7.2;
const BLOWS: f32 = 3.1;
/// 0..1: half a second to grow, and a little more to die down.
fn breath(t: f32) -> f32 {
    let u = t.rem_euclid(CYCLE);
    smooth(0., 0.55, u) * smooth(BLOWS, BLOWS - 0.7, u)
}
/// A mouth in a wall that looks east, and blows across the terrace in front of it.
struct Mouth {
    at: Vec3,
    /// It reaches so far, and so far to each side.
    long: f32,
    half: f32,
    phase: f32,
    since: Option<Flag>,
}
const MOUTHS: [Mouth; 5] = [
    Mouth { at: vec3(MIDDLE_X, LOW + 1.6, -28.), long: 11., half: 3.2, phase: 0., since: None },
    Mouth { at: vec3(MIDDLE_X, LOW + 1.6, -12.), long: 11., half: 3.2, phase: 3.4, since: None },
    Mouth { at: vec3(MIDDLE_X, LOW + 1.6, 4.), long: 11., half: 3.2, phase: 0.8, since: None },
    Mouth { at: vec3(BACK_X, HIGH + 2., -27.), long: 21., half: 3., phase: 1.6, since: Some(Duct) },
    Mouth { at: vec3(BACK_X, HIGH + 2., -17.), long: 21., half: 3., phase: 5.2, since: Some(Duct) },
];
impl Mouth {
    fn open(&self, f: &Keys) -> bool {
        self.since.is_none_or(|k| f.contains(&k))
    }
    /// How much of it is felt at a place while it blows with all its strength.
    fn felt(&self, p: Vec3) -> f32 {
        let d = p - self.at;
        if d.y < -2.6 || d.y > 3. {
            return 0.;
        }
        smooth(self.half, self.half - 0.9, d.z.abs()) * smooth(self.long, self.long - 2., d.x) * smooth(-0.6, 0., d.x)
    }
}

/// How hard the wind pushes her there.
pub(super) fn gale(p: Vec3, t: f32, f: &Keys) -> Vec3 {
    if p.x > -60. || p.z < -50. || p.z > 30. {
        return Vec3::ZERO;
    }
    let mouths: Vec3 = MOUTHS.iter().filter(|m| m.open(f)).map(|m| X * (m.felt(p) * breath(t + m.phase) * 15.)).sum();
    mouths + tower::gale(p, t, f)
}
/// What moves cloth and leaves there: also where she stands safely.
pub(super) fn gust(p: Vec3, t: f32, f: &Keys) -> Vec3 {
    gale(p, t, f) + tower::gust(p, t, f)
}
/// The gust that is nearest has just died down, or the shelves of the wall she stands at have just come out.
#[cfg(test)]
pub(super) fn lull(p: Vec3, t: f32, f: &Keys) -> bool {
    if vec2(p.x, p.z).distance(TOWER) < tower::RADII[0] + 2.5 {
        return tower::lull(p, t);
    }
    let near = MOUTHS.iter().filter(|m| m.open(f) && (m.at.y - p.y).abs() < 4.4).min_by(|a, b| a.at.distance(p).total_cmp(&b.at.distance(p)));
    near.is_some_and(|m| breath(t + m.phase) == 0. && breath(t + m.phase - 0.3) > 0.)
}

#[derive(Default, Clone, Debug)]
pub(super) struct Wind {
    /// How far each sail has opened.
    sails: [f32; 2],
    /// How far the shelves of the tower have been let go.
    loose: f32,
    shutters: tower::Shutters,
    slide: court::Slide,
    /// What has been done when she was last here, to show what comes of it.
    known: [bool; 3],
    /// Which gust was the last to be heard.
    heard: [i32; 6],
}

#[derive(Default)]
pub(super) struct Works {
    terraces: terraces::Works,
    tower: tower::Works,
    court: court::Works,
}

impl Part for Wind {
    type Works = Works;
    const GROUND: Quarter = Quarter {
        pads: &[
            plot(-98.1, -13.9, 9.9, 30.9, 0., HIGH, 0.3, Grass),
            plot(-106., 2.2, 6.1, 14.8, 0., HIGH, 0.3, Grass),
            plot(-86.1, -38.2, 3.9, 6.9, 0., HIGH, 0.3, Floor),
            plot(-84., -8.3, 6.2, 25.4, 0., MIDDLE, 0.3, Floor),
            // Below the stair through the bastion, the bay where the second terrace has slipped, and the one in the third.
            plot(-84.3, -38., 3.9, 6.5, 0., MIDDLE, 0.3, Floor),
            plot(-98.7, -22., 9.9, 10.2, 0., MIDDLE, 0.3, Earth),
            plot(-77.45, -13.9, 4.75, 30.9, 0., LOW, 0.3, Floor),
            plot(-85.6, -1.2, 4.6, 7.4, 0., 24.5, 0.3, Earth),
            plot(-64.9, -14.75, 7.8, 32.75, 0., SQUARE, 1., Floor),
            // A shelf of rock behind the court, the court, and the place in front of its gate.
            plot(-77.34, 72.31, 11., 11., 0.25, 20.5, 3., Grass),
            plot(court::AT.x, court::AT.y, 18.2, 12.2, court::YAW, COURT, 0.3, Floor),
            plot(-43.4, 64.6, 6., 12., court::YAW, COURT, 1.5, Earth),
        ],
        roads: &[
            // Foot of the terraces, and on to the court.
            Road { pts: &[vec3(-63., 17., -52.), vec3(-63., 17., 14.), vec3(-64.5, 16.2, 30.), vec3(-64.5, 15.4, 44.), vec3(-60., 14.6, 54.), vec3(-48., 14., 54.)], half: 5., soft: 4., cover: Earth },
            // Ravines north and south of them, and the one behind the court.
            Road { pts: &[vec3(-62., 16., -54.5), vec3(-82., 17.2, -54.), vec3(-94., 21.5, -54.), vec3(-113., 28., -54.5)], half: 7.4, soft: 2.2, cover: Earth },
            Road { pts: &[vec3(-62., 16.3, 25.), vec3(-82., 17.4, 24.6), vec3(-94., 22., 24.6), vec3(-115., 28.7, 24.6)], half: 7.4, soft: 2.2, cover: Earth },
            Road { pts: &[vec3(-37., 14.2, 78.), vec3(-50., 14.8, 84.6), vec3(-64., 15.2, 89.4), vec3(-74., 15.2, 92.5), vec3(-82., 17.5, 96.), vec3(-93., 26., 98.)], half: 4.2, soft: 2.6, cover: Earth },
        ],
        cuts: &[],
        holes: &[],
        mouths: &[],
        clear: &[Shape2::Box(vec2(-89., -14.), vec2(20., 34.), 0.), Shape2::Box(vec2(-70., 52.), vec2(5., 12.), 0.4)],
    };
    const KEYS: &'static [Flag] = &[Fan, WindPath];
    fn build(b: &mut Builder) -> Works {
        b.area = Area::Highlands;
        b.level.rules.joins.push((vec![Inlet, Outlet], Duct));
        tally(b, "before");
        let t = terraces::build(b);
        tally(b, "terraces");
        let tower = tower::build(b);
        tally(b, "tower");
        let court = court::build(b);
        tally(b, "court");
        let w = Works { terraces: t, tower, court };
        life::build(b);
        tally(b, "life");
        route(b);
        b.area = Area::Highlands;
        w
    }
    fn reset(&mut self, f: &Keys) {
        let on = |k| f32::from(u8::from(f.contains(&k)));
        self.sails = [on(Inlet), on(Outlet)];
        self.loose = on(Duct);
        self.known = [Inlet, Outlet, Duct].map(|k| f.contains(&k));
        self.shutters.reset(f.contains(&WindPath));
    }
    fn ready(&self, key: Flag, at: Vec3, _f: &Keys) -> bool {
        key != WindPath || self.shutters.free(at)
    }
    fn operate(&mut self, a: &mut Act) -> bool {
        match a.key {
            WindPath => self.shutters.turn(a),
            _ => {
                a.look.show(vec3(-90.5, 63.5, 13.), vec3(-99.2, 63.6, 4.6), 2.6);
                a.done()
            }
        }
    }
    fn tick(&mut self, now: &mut Now) {
        for (k, key) in [Inlet, Outlet].into_iter().enumerate() {
            if now.flags.contains(&key) {
                self.sails[k] = (self.sails[k] + now.dt / 1.7).min(1.);
            }
        }
        for (k, key) in [Inlet, Outlet, Duct].into_iter().enumerate() {
            if now.flags.contains(&key) && !self.known[k] {
                self.known[k] = true;
                terraces::reveal(k, now);
            }
        }
        if now.flags.contains(&Duct) {
            self.loose = (self.loose + now.dt / 1.4).min(1.);
        }
        self.call(now);
        self.shutters.tick(now);
        self.slide.tick(now);
    }
    fn pose(&self, w: &Works, time: f32, _f: &Keys, put: &mut dyn FnMut(Piece, Vec3, Quat)) {
        w.terraces.pose(&self.sails, time, put);
        w.tower.pose(self.loose, &self.shutters, time, put);
        w.court.pose(&self.slide, put);
    }
    fn bars(&self, w: &Works, put: &mut dyn FnMut(usize, Pole)) {
        put(w.court.bar, self.slide.bar());
    }
    fn objective(f: &Keys) -> Option<&'static str> {
        [(Duct, "objective.roots_sails"),
            (Fan, "objective.roots_fan"),
            (WindPath, "objective.roots_horn"),
            (CourtWon, "objective.roots_court")]
            .into_iter()
            .find(|(key, _)| !f.contains(key))
            .map(|(_, text)| text)
    }
    fn air(&self, frame: &mut Frame, f: &Keys) {
        terraces::air(frame, f);
    }
}
impl Wind {
    /// Chimes ring a moment before each gust, wherever she can hear them.
    fn call(&mut self, now: &mut Now) {
        for (k, m) in MOUTHS.iter().enumerate() {
            let n = ((now.time + m.phase + 0.9) / CYCLE).floor() as i32;
            if n != self.heard[k] {
                self.heard[k] = n;
                if m.open(now.flags) && m.at.distance(now.player) < 24. {
                    now.ev.push(Event::Sfx(Sfx::Chime, m.at + X * 2.));
                }
            }
        }
        let n = ((now.time + 0.9) / tower::TURN).floor() as i32;
        if n != self.heard[5] {
            self.heard[5] = n;
            if self.loose > 0. && vec2(now.player.x, now.player.z).distance(TOWER) < 16. {
                now.ev.push(Event::Sfx(Sfx::Chime, now.player + Y * 3.));
            }
        }
    }
}

fn tally(b: &Builder, name: &str) {
    if std::env::var_os("TALLY").is_some() {
        let [m, c] = b.weight();
        println!("{name}: models {m} cells {c}");
    }
}
/// The way through the quarter, by the quick of its lines.
fn route(b: &mut Builder) {
    use Move::*;
    let on = |x: f32, y: f32, z: f32| vec3(x, y, z);
    b.start_route(on(-56.5, SQUARE, -23.));
    // Over the bars to the roof, and from there to the first terrace.
    let roof = SQUARE + 3.6;
    b.go(Walk, on(-57.2, SQUARE, -19.8));
    b.go(Walk, on(-66., SQUARE, -19.4));
    b.go(Walk, on(-68.45, SQUARE, -18.3));
    for k in 0..3 {
        b.go(Pole, on(-68.45, SQUARE + 2.6 + 0.85 * k as f32, [-20.6, -24.6, -28.8][k]));
    }
    b.go(Pole, on(-68.45, roof, -33.75));
    b.go(Walk, on(-69.5, roof, -34.5));
    b.go(Grab, on(-71.7, LOW, -34.5));
    for z in [-32.6, -23.6, -7.4, -1.2] {
        b.go(Walk, on(-72., LOW, z));
    }
    // The first sail, the lift, and back to the north above it.
    for (x, z) in [(-73.1, 1.), (-73.1, 9.4), (-76.4, 11.9), (-76.45, 14.)] {
        b.go(Walk, on(x, LOW, z));
    }
    b.go(Ride, on(LOW_X - 7.85, MIDDLE, 14.));
    b.start_route(on(-81.4, MIDDLE, 14.));
    for (x, z) in [(-85.5, 13.2), (-85.3, 9.), (-83.65, 6.2)] {
        b.go(Walk, on(x, MIDDLE, z));
    }
    for k in 0..3 {
        b.go(Pole, on(-83.65, MIDDLE + 2.65 + 0.12 * k as f32, [2., -1.6, -5.][k]));
    }
    b.go(Pole, on(-83.65, MIDDLE, -9.2));
    for (x, z) in [(-85., -13.4), (-84.2, -20.), (-84.3, -32.)] {
        b.go(Walk, on(x, MIDDLE, z));
    }
    b.go(Walk, on(-84.3, HIGH, -44.6));
    for (x, z) in [(-90., -41.), (-96.4, -33.8), (-96.4, -31.2)] {
        b.go(Walk, on(x, HIGH, z));
    }
    // From stump to stump.
    for (x, z) in [(-96.4, -27.5), (-97.1, -23.9), (-96.3, -20.5), (-96.8, -17.)] {
        b.go(Jump, on(x, HIGH, z));
    }
    b.go(Jump, on(-96.7, HIGH, -13.5));
    // Up the northern side of the tower, whenever the wind lets its shelves go.
    b.start_route(on(TOWER.x, HIGH, TOWER.y - tower::RADII[0] - 0.9));
    for (d, r) in tower::RADII.into_iter().enumerate() {
        let (y, z) = (HIGH + 8. * d as f32, TOWER.y - r);
        if d > 0 {
            b.go(Walk, on(TOWER.x, y, z - 0.45));
        }
        b.go(Grab, on(TOWER.x, y + 2.7, z - 0.2));
        b.go(Hop, on(TOWER.x, y + 4.5, z - 0.2));
        b.go(Hop, on(TOWER.x, y + 6.3, z - 0.2));
        b.go(Hop, on(TOWER.x, y + 8., z - 0.1));
        b.go(Mantle, on(TOWER.x, y + 8., z + 0.55));
    }
    // Around the head, and down the rope into the court.
    for a in [-0.79f32, -1.57, -2.36, -3., -3.62] {
        b.go(Walk, vec3(TOWER.x, HEAD, TOWER.y) + tower::bearing(a) * 3.75);
    }
    let [top, low] = court::ends();
    b.go(Pole, top - Y * 0.3);
    b.go(Ride, low - Y * 0.3);
    b.go(Drop, low.with_y(COURT));
    for (u, v) in [(3., 4.4), (11., 0.5), (22., 0.)] {
        b.go(Walk, court::at(u, COURT, v));
    }
}

/// Box of masonry that belongs to no wall: it is drawn and solid.
fn stone(b: &mut Builder, f: Frame3, half: Vec3, tint: Vec3) {
    let g = b.buf(Mat::Plaster, f.at);
    g.tint = tint;
    g.bevel_box(f, half, 0.035);
    g.tint = Vec3::ONE;
    b.hull_at(f, half, Surface::Stone);
}
/// Beam of dark wood between two points.
fn beam(b: &mut Builder, a: Vec3, c: Vec3, half: f32) {
    let d = c - a;
    let f = Frame3 { at: (a + c) * 0.5, rot: Quat::from_rotation_arc(Z, d.normalize()) };
    b.show_at(Mat::Wood, f, vec3(half, half, d.length() * 0.5), vec3(0.72, 0.56, 0.46));
    b.hull_at(f, vec3(half, half, d.length() * 0.5), Surface::Wood);
}
/// Bar to swing on between two posts that stand at `y`.
fn bar(b: &mut Builder, a: Vec3, c: Vec3, y: f32) {
    b.pole(a, c);
    let d = (c - a).normalize();
    for (p, s) in [(a, -1.), (c, 1.)] {
        let q = p + d * s * 0.16;
        beam(b, q.with_y(y - 0.3), q + Y * 0.55, 0.13);
    }
}
