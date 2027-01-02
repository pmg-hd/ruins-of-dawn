//! The rope from the head of the tower, and the ball court that it ends in.
use super::{super::super::{cloth::{Dye, MADDER, SAFFRON, UNDYED, VERDIGRIS}, heights, wares::Ware}, *};
use crate::world::SpawnKind;
use std::f32::consts::FRAC_PI_2;

/// Middle of the court in plan, and how its long side is turned from X.
pub(super) const AT: Vec2 = vec2(-64., 72.);
pub(super) const YAW: f32 = 0.25;
/// Half of the field between the banks, and of the whole between the walls.
const FIELD: Vec2 = vec2(15.7, 6.5);
const WALLS: Vec2 = vec2(16.5, 10.);
const CREST: f32 = 21.5;
const GATE: f32 = 22.6;
/// Middle of the rings above the field, and how far from the walls.
const RING: Vec2 = vec2(-8.3, COURT + 4.2);
/// Where the gong hangs, and the place from which the northern ring lets a shot through to it.
const GONG: Vec3 = vec3(-15.3, 20.45, -8.94);

/// Place in the court: along it to the east, height, and across it to the south.
pub(super) fn at(u: f32, y: f32, v: f32) -> Vec3 {
    vec3(AT.x, y, AT.y) + Quat::from_rotation_y(YAW) * vec3(u, 0., v)
}
fn plan(u: f32, v: f32) -> Vec2 {
    let p = at(u, 0., v);
    vec2(p.x, p.z)
}
fn frame(u: f32, y: f32, v: f32, yaw: f32) -> Frame3 {
    Frame3::yaw(at(u, y, v), YAW + yaw)
}

/// Ends of the way of the bar.
pub(super) fn ends() -> [Vec3; 2] {
    let low = at(1.2, COURT + 2.75, 4.2);
    let d = vec2(low.x, low.z) - TOWER;
    let p = TOWER + d.normalize() * 4.15;
    [vec3(p.x, HEAD + 2.95, p.y), low]
}
/// Place on the rope, which hangs through a little.
fn rope(s: f32) -> Vec3 {
    let [a, c] = ends();
    a.lerp(c, s) - Y * (4. * s * (1. - s))
}
/// The bar on the rope: how far down it is, how fast, and how long she has been hanging on it or it has been waiting.
#[derive(Clone, Debug)]
pub(super) struct Slide {
    s: f32,
    speed: f32,
    held: f32,
    wait: f32,
    down: bool,
}
impl Default for Slide {
    fn default() -> Self {
        Self { s: 1., speed: 0., held: 0., wait: 0., down: false }
    }
}
impl Slide {
    pub(super) fn bar(&self) -> Pole {
        let [a, c] = ends();
        let side = Y.cross((c - a).with_y(0.).normalize()) * 0.85;
        let p = rope(self.s) - Y * 0.3;
        Pole { a: p - side, b: p + side }
    }
    pub(super) fn tick(&mut self, now: &mut Now) {
        if !now.flags.contains(&WindPath) {
            return;
        }
        let bar = self.bar();
        let d = now.player - (bar.a + bar.b) * 0.5;
        let hangs = (d.length() - 1.95).abs() < 0.5 && d.y < -0.6;
        self.held = if hangs { self.held + now.dt } else { 0. };
        let long = ends()[0].distance(ends()[1]);
        if !self.down {
            // Comes up the rope by itself and waits for her.
            let was = self.s;
            self.s = (self.s - now.dt * 15. / long).max(0.);
            if was > 0. && self.s == 0. {
                now.ev.push(Event::Sfx(Sfx::Lever, rope(0.)));
            }
            self.speed = 0.;
            if self.s == 0. && self.held > 0.3 {
                self.down = true;
                self.wait = 0.;
                now.ev.push(Event::Sfx(Sfx::Grapple, rope(0.)));
                now.ev.push(Event::Rumble(0.3, 0.5));
            }
            return;
        }
        let left = (1. - self.s) * long;
        let goal = 14f32.min((2. * 7. * left).sqrt() + 0.3);
        self.speed += (goal - self.speed).clamp(-30. * now.dt, 6.5 * now.dt);
        self.s = (self.s + self.speed * now.dt / long).min(1.);
        if self.s >= 1. {
            self.wait += now.dt;
            if self.wait > 3. && !hangs {
                self.down = false;
            }
        }
    }
}

#[derive(Default)]
pub(super) struct Works {
    pub bar: usize,
    trolley: Piece,
}
impl Works {
    pub(super) fn pose(&self, s: &Slide, put: &mut dyn FnMut(Piece, Vec3, Quat)) {
        let [a, c] = ends();
        put(self.trolley, rope(s.s), Quat::from_rotation_y(dir_yaw((c - a).with_y(0.).normalize())));
    }
}

pub(super) fn build(b: &mut Builder) -> Works {
    walls(b);
    banks(b);
    rings(b);
    gate(b);
    treasure(b);
    fight(b);
    slide(b)
}
fn walls(b: &mut Builder) {
    let w = |seed, paint| Wall { thick: 1.6, course: 0.62, paint: Some(Paintwork { left: 0.45, dado: 3.2, ..paint }), seed, ..Wall::default() };
    let y = COURT;
    // The front of a wall is on the right of whoever walks along it: all of them look inwards.
    wall(b, plan(-WALLS.x, -WALLS.y), plan(WALLS.x + 0.8, -WALLS.y), y, CREST, &w(80, Paintwork::RED));
    wall(b, plan(WALLS.x + 0.8, WALLS.y), plan(-WALLS.x, WALLS.y), y, CREST, &w(81, Paintwork::RED));
    wall(b, plan(-WALLS.x, WALLS.y + 0.8), plan(-WALLS.x, -WALLS.y - 0.8), y, CREST + 0.6, &Wall { hollow: true, ..w(82, Paintwork::BLUE) });
    pave(b, &Plan::rect(AT, FIELD, YAW), COURT, &Paving { turn: 0., sign: Motif::Jaguar, ..Paving::new(Style::Ashlar, 0.22, Rim::Cut, 83) });
}
/// Sloping banks along both sides, of large slabs.
fn banks(b: &mut Builder) {
    let n = 9;
    let wide = 2. * FIELD.x / n as f32;
    for s in [-1f32, 1.] {
        for k in 0..n {
            let u = -FIELD.x + wide * (k as f32 + 0.5);
            let tone = 0.9 + 0.1 * terrain::hash(k, s as i32, 84);
            let (run, rise) = (WALLS.y - 0.75 - FIELD.y, 1.75f32);
            let long = vec2(run, rise).length() * 0.5;
            let tilt = rise.atan2(run) * -s;
            let p = at(u, COURT + rise * 0.5, s * (FIELD.y + run * 0.5));
            let rot = Quat::from_rotation_y(YAW) * Quat::from_rotation_x(tilt);
            let f = Frame3 { at: p - rot * (Y * 0.4), rot };
            stone(b, f, vec3(wide * 0.5 - 0.012, 0.4, long + 0.1), vec3(0.97, 0.93, 0.85) * tone);
        }
        // Curb between the bank and the field.
        stone(b, frame(0., COURT + 0.01, s * (FIELD.y - 0.14), 0.), vec3(FIELD.x, 0.05, 0.15), vec3(0.93, 0.5, 0.36));
    }
}
fn rings(b: &mut Builder) {
    for s in [-1f32, 1.] {
        let c = at(0., RING.y, RING.x.abs() * s);
        let turn = Quat::from_rotation_y(YAW);
        let g = b.buf(Mat::Plaster, c);
        let circle = |r: f32| -> Vec<Vec3> { (0..=28).map(|k| { let t = TAU * k as f32 / 28.; c + turn * vec3(0., t.sin() * r, t.cos() * r) }).collect() };
        g.tint = vec3(0.98, 0.94, 0.85);
        g.tube(&circle(0.66), 0.2, 0.2, 10);
        g.tint = Vec3::ONE;
        let g = b.buf(Mat::Gold, c);
        g.tube(&circle(0.47), 0.045, 0.045, 7);
        for k in 0..10 {
            let t = TAU * k as f32 / 10.;
            let p = c + turn * vec3(0., t.sin() * 0.66, t.cos() * 0.66);
            b.hull_at(Frame3 { at: p, rot: turn * Quat::from_rotation_x(-t) }, vec3(0.2, 0.2, 0.2), Surface::Stone);
        }
        // Bracket to the wall.
        stone(b, Frame3 { at: at(0., RING.y, (WALLS.y - 0.95) * s), rot: turn }, vec3(0.3, 0.5, 0.3), vec3(0.95, 0.9, 0.8));
    }
}
fn gate(b: &mut Builder) {
    // A plain front without a ledge on it: who wants to play comes from above.
    let u = WALLS.x + 1.9;
    wall(b, plan(u, -6.2), plan(u, 6.2), COURT, GATE, &Wall {
        thick: 2.2,
        course: 0.62,
        openings: vec![Opening { along: 6.2, width: 3.4, sill: 0., head: 4.4, shape: Head::Corbel }],
        paint: Some(Paintwork { left: 0.5, dado: 3.2, ..Paintwork::RED }),
        seed: 85,
        ..Wall::default()
    });
    pave(b, &Plan::rect(plan(u - 0.15, 0.), vec2(1.95, 1.66), YAW), COURT, &Paving::new(Style::Ashlar, 0.3, Rim::Cut, 87));
    for (s, motif) in [(-1f32, Motif::Jaguar), (1., Motif::Spiral)] {
        for v in [-3.9, 3.9] {
            panel(b, at(u + s * 1.12, COURT + 5.4, v), YAW + s * FRAC_PI_2, vec2(1., 1.), motif, VERDIGRIS);
        }
    }
    for s in [-1f32, 1.] {
        let (a, c) = (plan(WALLS.x + 1.9, s * 6.2), plan(WALLS.x + 1.9, s * (WALLS.y + 0.8)));
        let (a, c) = if s < 0. { (a, c) } else { (c, a) };
        wall(b, a, c, COURT, CREST, &Wall { thick: 1.6, course: 0.55, seed: 86, ..Wall::default() });
    }
    let mut m = Model::new();
    super::terraces::grille(&mut m, 1.68, 2.25);
    let turn = Quat::from_rotation_y(YAW + FRAC_PI_2);
    // `moving` turns the collider; the model has to come turned.
    let mut turned = Model::new();
    for (mat, g) in &m {
        buf(&mut turned, *mat).append(g, Mat4::from_quat(turn));
    }
    heights::moving(b, turned, at(u, COURT + 2.22, 0.), vec3(1.68, 2.25, 0.1), turn, Y * 4., CourtWon);
}
/// The niche that the gong opens, and the gong: only a shot through the northern ring finds it.
fn treasure(b: &mut Builder) {
    let aim = (at(0., RING.y, RING.x) - at(GONG.x, GONG.y, GONG.z)).normalize();
    let c = at(GONG.x, GONG.y, GONG.z);
    let f = Frame3 { at: c + aim * 0.5, rot: Quat::from_rotation_arc(Z, aim) };
    for (p, half) in [(vec3(0.47, 0., 0.), vec3(0.1, 0.57, 0.85)), (vec3(-0.47, 0., 0.), vec3(0.1, 0.57, 0.85)), (vec3(0., 0.47, 0.), vec3(0.37, 0.1, 0.85)), (vec3(0., -0.47, 0.), vec3(0.37, 0.1, 0.85))] {
        stone(b, Frame3 { at: f.p(p), rot: f.rot }, half, vec3(0.95, 0.9, 0.8));
    }
    let g = b.buf(Mat::Gold, c);
    g.lathe(Frame3 { at: c, rot: Quat::from_rotation_arc(Y, aim) }, &[(0., 0.06), (0.1, 0.05), (0.13, 0.), (0.26, -0.01), (0.33, -0.05), (0.33, -0.09), (0., -0.07)], 20, true);
    b.level.marks.push(Mark { pos: c, radius: 0.3, how: How::Shot, needs: None, sets: CourtRing, facing: aim, hint: None });
    // The niche stands at the foot of the wall below.
    let (u, v) = (-15.3, 2.6);
    let solid = |b: &mut Builder, du: f32, y: f32, dv: f32, half: Vec3| stone(b, frame(u + du, COURT + y, v + dv, 0.), half, vec3(0.96, 0.92, 0.83));
    for s in [-1., 1.] {
        solid(b, 0., 1.35, s * 1.25, vec3(0.85, 1.35, 0.3));
    }
    solid(b, 0., 2.9, 0., vec3(0.95, 0.22, 1.7));
    let mut m = Model::new();
    let turn = Quat::from_rotation_y(YAW);
    let g = buf(&mut m, Mat::Plaster);
    g.tint = vec3(0.9, 0.84, 0.74);
    g.bevel_box(Frame3 { at: Vec3::ZERO, rot: turn }, vec3(0.14, 1.34, 0.94), 0.03);
    g.tint = Vec3::ONE;
    let g = buf(&mut m, Mat::Gold);
    g.lathe(Frame3 { at: turn * (X * 0.14), rot: turn * Quat::from_rotation_z(-FRAC_PI_2) }, &[(0.5, 0.), (0.5, 0.03), (0.34, 0.05), (0.3, 0.02), (0.12, 0.03), (0., 0.06)], 22, true);
    heights::moving(b, m, at(u + 0.55, COURT + 1.34, v), vec3(0.14, 1.34, 0.94), turn, -Y * 2.8, CourtRing);
    b.item(Pickup::Medkit, at(u - 0.1, COURT + 0.56, v));
    for s in [-0.55, 0.55] {
        b.item(Pickup::Gem, at(u - 0.05, COURT + 0.75, v + s));
        b.item(Pickup::Gem, at(u - 0.05, COURT + 1.25, v + s));
    }
}
fn fight(b: &mut Builder) {
    for (k, (u, v, kind)) in [
        (-9., -2.5, SpawnKind::Warrior), (-10., 2.5, SpawnKind::Warrior), (11., 0., SpawnKind::Warrior),
        (-12., 0., SpawnKind::Cub), (10., -3.5, SpawnKind::Cub), (10., 3.5, SpawnKind::Cub),
        (-11., -3., SpawnKind::Warrior), (12., 2., SpawnKind::Warrior), (-12.5, 3., SpawnKind::Cub), (12.5, -3., SpawnKind::Cub),
    ].into_iter().enumerate() {
        let wave = if k < 3 { 520 } else if k < 6 { 521 } else { 522 };
        b.spawn(kind, at(u, COURT, v), YAW + if u < 0. { FRAC_PI_2 } else { -FRAC_PI_2 }, wave);
    }
    let (lo, hi) = [(-15., -8.), (15., -8.), (-15., 8.), (15., 8.)].iter().fold((Vec3::MAX, Vec3::MIN), |(lo, hi), (u, v)| (lo.min(at(*u, 13.4, *v)), hi.max(at(*u, 17.4, *v))));
    b.level.encounters.push(Encounter { zone: Aabb { lo, hi }, waves: vec![520, 521, 522], seals: Some(CourtSealed), won: CourtWon });
    for (u, v) in [(-6.5f32, -2.), (6.5, 2.)] {
        low_wall(b, plan(u, v - 1.3), plan(u, v + 1.3), COURT, 1.05, 90 + u as i32);
    }
    for (u, v, w) in [(-14.2, -5.2, Ware::Amphora(0)), (-13.4, -5.6, Ware::Jar(2)), (14.4, 5.3, Ware::Amphora(2)), (13.6, 5.6, Ware::Jar(1)), (14.6, -5.4, Ware::Crate(1)), (-14.4, 5.4, Ware::Barrel(1)), (3.5, -5.7, Ware::Amphora(3)), (-3., 5.7, Ware::Amphora(1))] {
        b.breakable(w, at(u, COURT, v), u, 1.);
    }
    b.item(Pickup::Medkit, at(13.5, COURT + 0.56, -5.));
    for s in [-1f32, 1.] {
        for u in [-9., 9.] {
            b.scroll(at(u, 20.4, s * (WALLS.y - 1.05)), Quat::from_rotation_y(YAW) * (Z * -s), 1.9, 3.2, if u < 0. { Dye::Sun(MADDER, SAFFRON) } else { Dye::Bands(SAFFRON, UNDYED) });
        }
    }
}
fn slide(b: &mut Builder) -> Works {
    let [a, c] = ends();
    let d = (c - a).with_y(0.).normalize();
    // From the mast over the edge, down to a post behind the southern wall.
    let mast = vec3(TOWER.x, HEAD + 5.2, TOWER.y) + d * 0.3;
    let foot = {
        let p = at(1.2, 0., 10.);
        let t = vec2(p.x - c.x, p.z - c.z).dot(vec2(d.x, d.z));
        (c + d * t).with_y(CREST + 0.1)
    };
    let mut line = vec![mast];
    line.extend((0..=24).map(|k| rope(k as f32 / 24.)));
    let g = b.buf(Mat::Wood, a.lerp(c, 0.5));
    g.tint = vec3(0.78, 0.62, 0.42);
    g.tube(&line, 0.035, 0.035, 6);
    g.tint = Vec3::ONE;
    let g = b.buf(Mat::Wood, c);
    g.tint = vec3(0.78, 0.62, 0.42);
    g.tube(&[rope(1.), foot + Y * 1.1], 0.035, 0.035, 6);
    g.tint = Vec3::ONE;
    beam(b, foot - Y * 0.3, foot + Y * 1.3, 0.16);
    b.level.poles.push(Slide::default().bar());
    let bar = b.level.poles.len() - 1;
    let mut m = Model::new();
    let g = buf(&mut m, Mat::Trim);
    g.tube(&[vec3(-0.85, -0.3, 0.), vec3(0.85, -0.3, 0.)], 0.05, 0.05, 10);
    let g = buf(&mut m, Mat::Gold);
    for s in [-1., 1.] {
        g.tube(&[vec3(s * 0.8, -0.3, 0.), vec3(0., 0.06, 0.)], 0.025, 0.025, 6);
    }
    g.lathe(Frame3 { at: vec3(-0.06, 0.09, 0.), rot: Quat::from_rotation_z(-FRAC_PI_2) }, &[(0., 0.), (0.13, 0.), (0.09, 0.06), (0.13, 0.12), (0., 0.12)], 16, false);
    let trolley = Piece::shown(b, m);
    Works { bar, trolley }
}
