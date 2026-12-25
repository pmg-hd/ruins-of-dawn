//! Lizards that bask on warm blocks and slip into the cracks below them when somebody comes.
use super::{Brush, Dice, Sense, habitat::Stone, models, motion::ease};
use crate::types::*;

/// The joints: distances behind the shoulders, the neck before them.
const NECK: f32 = 0.045;
const WAIST: f32 = 0.037;
const HIPS: f32 = 0.07;
const TAIL: f32 = 0.095;
const LENGTH: f32 = 0.25;
const DASH: f32 = 1.7;

#[derive(Clone, Copy, PartialEq, Debug)]
enum Act {
    Bask,
    /// A few quick steps, until `goal` on its line.
    Step,
    Flee,
    Hidden,
    Emerge,
}

/// It always moves along a line over the block: from `from` on the top towards `dir`, over the edge and down the side.
pub struct Lizard {
    stone: Stone,
    act: Act,
    t: f32,
    span: f32,
    from: Vec2,
    dir: Vec2,
    /// Where it wants to look at.
    want: Vec2,
    along: f32,
    goal: f32,
    /// Comes up the line instead of going down.
    rising: bool,
    wriggle: f32,
    nod: f32,
}

/// Point of the line with its frame: up is away from the stone.
struct Step {
    at: Vec3,
    up: Vec3,
    ahead: Vec3,
}

impl Lizard {
    pub fn new(stone: Stone, dice: &mut Dice) -> Self {
        let a = dice.around();
        let dir = vec2(a.cos(), a.sin());
        let mut l = Self {
            stone,
            act: Act::Bask,
            t: 0.0,
            span: dice.range(1.0, 6.0),
            from: Vec2::ZERO,
            dir,
            want: dir,
            along: 0.0,
            goal: 0.0,
            rising: false,
            wriggle: 0.0,
            nod: 0.0,
        };
        l.from = l.place(dice);
        l
    }
    pub fn home(&self) -> Vec3 {
        self.stone.at
    }
    #[cfg(test)]
    pub fn at(&self) -> Vec3 {
        self.world(self.step(self.along).at)
    }
    fn world(&self, p: Vec3) -> Vec3 {
        self.stone.at + self.stone.rot * p
    }

    /// Somewhere on the top, away from the edges.
    fn place(&self, dice: &mut Dice) -> Vec2 {
        let room = (vec2(self.stone.half.x, self.stone.half.z) - Vec2::splat(0.13)).max(Vec2::ZERO);
        vec2(dice.range(-1.0, 1.0), dice.range(-1.0, 1.0)) * room
    }

    /// Distance from `from` to the edge, and the side of the block that begins there.
    fn edge(&self) -> (f32, Vec3) {
        let half = vec2(self.stone.half.x, self.stone.half.z);
        let to = |p: f32, d: f32, h: f32| if d.abs() < 1e-4 { f32::MAX } else { (h * d.signum() - p) / d };
        let (x, z) = (to(self.from.x, self.dir.x, half.x), to(self.from.y, self.dir.y, half.y));
        if x < z { (x, Vec3::X * self.dir.x.signum()) } else { (z, Vec3::Z * self.dir.y.signum()) }
    }
    /// Length of the line until the whole body is under the ground.
    fn depth(&self) -> f32 {
        self.edge().0 + self.stone.half.y * 2.0 + LENGTH
    }

    fn step(&self, s: f32) -> Step {
        // The corners of the blocks are chamfered: it takes them in a curve.
        const BEND: f32 = 0.09;
        let (edge, side) = self.edge();
        let flat = vec3(self.dir.x, 0.0, self.dir.y);
        let corner = vec3(self.from.x, self.stone.half.y, self.from.y) + flat * edge;
        let k = ((s - edge) / BEND * 0.5 + 0.5).clamp(0.0, 1.0);
        let (before, after) = ((edge - s).max(BEND * (1.0 - k)), (s - edge).max(BEND * k));
        let at = corner - flat * before * (1.0 - k) + Vec3::NEG_Y * after * k;
        let ahead = flat.lerp(Vec3::NEG_Y, k);
        let up = Vec3::Y.lerp(side, k).reject_from(ahead).normalize_or(side);
        Step { at, up, ahead: ahead.normalize_or(flat) }
    }

    pub fn update(&mut self, s: &Sense, dice: &mut Dice) {
        self.t += s.dt;
        let top = self.world(Vec3::Y * self.stone.half.y);
        let danger = s.danger(top, 0.62);
        if let Some(from) = danger.filter(|_| !matches!(self.act, Act::Flee | Act::Hidden)) {
            self.flee(from);
        }
        match self.act {
            Act::Bask => {
                self.nod = ease(self.nod, 0.12 + 0.12 * (self.t * 1.1).sin().max(0.0) * (self.t * 11.0).sin(), 10.0, s.dt);
                if self.t > self.span {
                    let edge = self.edge().0;
                    (self.act, self.t) = (Act::Step, 0.0);
                    let turn = dice.range(-1.3, 1.3);
                    self.want = Vec2::from_angle(turn).rotate(self.dir);
                    self.goal = if edge > 0.25 { dice.range(0.0, edge - 0.15) } else { 0.0 };
                }
            }
            Act::Step => {
                if self.face(s.dt) {
                    self.goal = self.goal.min(self.edge().0 - 0.1);
                    self.run(DASH * 0.45, s.dt);
                    if self.along >= self.goal {
                        self.settle(dice);
                    }
                }
            }
            Act::Flee => {
                if self.face(s.dt) {
                    self.run(DASH, s.dt);
                    if self.along > self.depth() {
                        (self.act, self.t, self.span) = (Act::Hidden, 0.0, dice.range(7.0, 14.0));
                    }
                }
            }
            Act::Hidden => {
                if danger.is_some() || top.distance(s.guest) < 4.5 {
                    self.t = 0.0;
                } else if self.t > self.span {
                    self.from = self.place(dice);
                    self.dir = Vec2::from_angle(dice.around());
                    (self.along, self.rising, self.act) = (self.depth(), true, Act::Emerge);
                }
            }
            Act::Emerge => {
                // Comes up carefully.
                self.run(-DASH * if (self.t * 2.4).sin() > 0.0 { 0.4 } else { 0.0 }, s.dt);
                if self.along <= 0.0 {
                    self.settle(dice);
                }
            }
        }
    }

    /// Heads for the edge that is farthest from the danger.
    fn flee(&mut self, danger: Vec3) {
        let d = self.stone.rot.inverse() * (danger - self.stone.at);
        if self.act == Act::Emerge {
            self.turn_back();
        } else {
            self.rest();
        }
        let away = -vec2(d.x, d.z).normalize_or(Vec2::X);
        self.want = if away.x.abs() > away.y.abs() { vec2(away.x.signum(), away.y * 0.4) } else { vec2(away.x * 0.4, away.y.signum()) }.normalize();
        (self.act, self.t) = (Act::Flee, 0.0);
    }
    /// On its way up it simply goes down again.
    fn turn_back(&mut self) {
        self.rising = false;
        self.along = self.along.max(0.0);
        self.want = self.dir;
    }
    /// Starts a new line where it is now.
    fn rest(&mut self) {
        self.from += self.dir * self.along;
        if self.rising {
            self.dir = -self.dir;
        }
        (self.along, self.rising) = (0.0, false);
    }
    fn settle(&mut self, dice: &mut Dice) {
        self.rest();
        (self.act, self.t, self.span) = (Act::Bask, 0.0, dice.range(2.0, 9.0));
    }

    /// Turns on the spot; true once it looks the right way.
    fn face(&mut self, dt: f32) -> bool {
        if self.along > 0.0 {
            return true;
        }
        let off = self.dir.angle_to(self.want);
        let now = off.clamp(-13.0 * dt, 13.0 * dt);
        self.dir = Vec2::from_angle(now).rotate(self.dir).normalize_or(Vec2::X);
        self.wriggle += now.abs() * 3.0;
        off.abs() < 0.03
    }
    fn run(&mut self, speed: f32, dt: f32) {
        self.nod = ease(self.nod, 0.05, 10.0, dt);
        self.along += speed * dt;
        self.wriggle += speed.abs() * dt * 62.0;
    }

    pub fn draw(&self, m: &models::Lizard, brush: &mut Brush) {
        if self.act == Act::Hidden || !brush.sees(self.stone.at, 34.0) {
            return;
        }
        let way = if self.rising { -1.0 } else { 1.0 };
        let sway = self.wriggle.sin();
        let on = |back: f32| self.step(self.along - back * way);
        // Every part reaches from one joint to the next, so the body stays in one piece over the edge. `ahead` is the origin of its mesh before the rear joint.
        let mut part = |mesh: MeshId, front: f32, rear: f32, ahead: f32, turn: f32, nod: f32| {
            let (a, b) = (on(front), on(rear));
            let along = (a.at - b.at).normalize_or(a.ahead * way);
            let up = (a.up + b.up).reject_from_normalized(along).normalize_or(b.up);
            let rot = self.stone.rot * Quat::from_mat3(&glam::Mat3::from_cols(up.cross(along), up, along));
            let rot = rot * Quat::from_rotation_y(turn) * Quat::from_rotation_x(-nod);
            brush.put(mesh, Mat4::from_scale_rotation_translation(Vec3::splat(1.25), rot, self.world(b.at + along * ahead)));
        };
        part(m.chest, -NECK, WAIST, WAIST, sway * 0.26, self.nod);
        part(m.hips, WAIST, TAIL, TAIL - HIPS, -sway * 0.3, 0.0);
        part(m.tail, TAIL, TAIL + 0.08, 0.08, sway * 0.42 + 0.2 * (self.t * 0.8).sin(), 0.0);
    }
}
