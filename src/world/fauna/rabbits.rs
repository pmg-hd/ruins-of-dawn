//! Shy rabbits: they nibble where the grass begins, sit up when they notice Kaia, and hide in the thick grass when she comes too close.
use super::{
    Brush, Dice, Sense,
    habitat::Glade,
    joint, models,
    motion::{bump, ease, stance, turn, wrap},
};
use crate::{types::*, world::physics::Surface};

#[derive(Clone, Copy, PartialEq, Debug)]
enum Act {
    Graze,
    /// Sits up and listens.
    Watch,
    Hop {
        from: Vec3,
        to: Vec3,
    },
    Hide,
}

pub struct Rabbit {
    glade: Glade,
    pub at: Vec3,
    act: Act,
    t: f32,
    span: f32,
    goal: Vec3,
    fleeing: bool,
    /// Already heard among the leaves on this flight.
    rustled: bool,
    yaw: f32,
    /// 0 = on all fours, 1 = sitting up.
    tall: f32,
    /// 0 = ears up, 1 = flat on the back.
    ears: f32,
    /// Head down to the grass.
    low: f32,
    look: f32,
}

impl Rabbit {
    pub fn new(glade: Glade, dice: &mut Dice) -> Self {
        let at = glade.open[0];
        Self {
            glade,
            at,
            act: Act::Graze,
            t: 0.0,
            span: dice.range(1.0, 4.0),
            goal: at,
            fleeing: false,
            rustled: false,
            yaw: dice.around(),
            tall: 0.0,
            ears: 0.2,
            low: 1.0,
            look: 0.0,
        }
    }

    pub fn update(&mut self, s: &Sense, dice: &mut Dice, ev: &mut Vec<Event>) {
        self.t += s.dt;
        let hidden = self.act == Act::Hide;
        let danger = s.danger(self.at, if hidden { 0.7 } else { 1.3 });
        let hopping = matches!(self.act, Act::Hop { .. });
        if danger.is_some() && !hopping && (!self.fleeing || hidden) {
            self.goal = self.refuge(s, dice);
            (self.fleeing, self.rustled) = (true, false);
            self.hop(s, dice);
        }
        let near = self.at.distance(s.guest);
        let suspicious = near < s.bother * 1.9 + 3.0;
        let (mut tall, mut ears, mut low, mut look) = (0.0, 0.25, 0.0, 0.0);
        match self.act {
            Act::Graze => {
                low = if self.t % 3.1 < 2.2 { 1.0 } else { 0.0 };
                if suspicious {
                    (self.act, self.t) = (Act::Watch, 0.0);
                } else if let Some(grass) = self.glade.turf.border(self.at) {
                    self.yaw = turn(self.yaw, dir_yaw(grass), 5.0, s.dt);
                }
                if self.act == Act::Graze && self.t > self.span {
                    if self.at.distance(self.goal) < 0.4 {
                        self.goal = self.glade.open[dice.index(self.glade.open.len())];
                    }
                    self.hop(s, dice);
                }
            }
            Act::Watch => {
                (tall, ears) = (1.0, 0.0);
                let side = wrap(dir_yaw(s.guest - self.at) - self.yaw);
                look = side.clamp(-1.1, 1.1);
                if side.abs() > 1.1 {
                    self.yaw = turn(self.yaw, self.yaw + side, 4.0, s.dt);
                }
                if !suspicious && self.t > 2.5 {
                    (self.act, self.t, self.span) = (Act::Graze, 0.0, dice.range(1.0, 4.0));
                }
            }
            Act::Hop { from, to } => {
                let k = (self.t / self.span).min(1.0);
                let far = from.distance(to);
                self.at = from.lerp(to, k) + Vec3::Y * bump(k) * (0.07 + far * 0.14);
                self.yaw = turn(self.yaw, dir_yaw(to - from), 16.0, s.dt);
                ears = if self.fleeing { 0.85 } else { 0.35 };
                if k >= 1.0 {
                    self.at = to;
                    self.land(s, dice, ev);
                }
            }
            Act::Hide => {
                (ears, low) = (1.0, 0.5);
                if near > 10.0 && self.t > self.span {
                    self.goal = self.glade.open[dice.index(self.glade.open.len())];
                    self.hop(s, dice);
                }
            }
        }
        self.tall = ease(self.tall, tall, 7.0, s.dt);
        self.ears = ease(self.ears, ears, 10.0, s.dt);
        self.low = ease(self.low, low, 6.0, s.dt);
        self.look = ease(self.look, look, 8.0, s.dt);
    }

    fn land(&mut self, s: &Sense, dice: &mut Dice, ev: &mut Vec<Event>) {
        self.t = 0.0;
        if self.fleeing && !self.rustled && self.in_the_grass() {
            self.rustled = true;
            ev.push(Event::Sfx(Sfx::Rustle, self.at));
        }
        let there = self.at.distance(self.goal) < 0.9;
        if self.fleeing && !there {
            self.hop(s, dice);
        } else if self.fleeing {
            self.fleeing = false;
            (self.act, self.span) = (Act::Hide, dice.range(9.0, 16.0));
        } else {
            // Short pauses on the way, a longer one to eat.
            self.act = Act::Graze;
            self.span = if self.at.distance(self.goal) < 0.4 { dice.range(3.0, 9.0) } else { dice.range(0.1, 0.7) };
        }
    }

    pub fn in_the_grass(&self) -> bool {
        !self.glade.turf.bare(self.at)
    }

    /// Thick grass, far from her and without passing by her.
    fn refuge(&self, s: &Sense, dice: &mut Dice) -> Vec3 {
        let away = (self.at - s.guest).with_y(0.0).normalize_or(Vec3::X);
        let score = |p: Vec3| p.distance(s.guest).min(14.0) + (p - self.at).with_y(0.0).normalize_or_zero().dot(away) * 6.0;
        let list = &self.glade.cover;
        let options = [(); 8].map(|_| list[dice.index(list.len())]);
        options.into_iter().max_by(|a, b| score(*a).total_cmp(&score(*b))).unwrap_or(self.at)
    }

    /// Next jump towards the goal, over ground that is really there.
    fn hop(&mut self, s: &Sense, dice: &mut Dice) {
        let to = self.goal - self.at;
        let (len, span) = if self.fleeing { (dice.range(1.0, 1.5), 0.25) } else { (dice.range(0.3, 0.5), 0.27) };
        let len = len.min(to.with_y(0.0).length().max(0.2));
        let heading = dir_yaw(to) + if self.fleeing { dice.range(-0.5, 0.5) } else { dice.range(-0.2, 0.2) };
        let landing = |turn: f32| {
            let d = yaw_dir(heading + turn);
            let chest = self.at + Vec3::Y * 0.2;
            if s.ph.ray(chest, d, len + 0.25).is_some() {
                return None;
            }
            let earth = |far: f32| s.ph.ray(chest + d * far + Vec3::Y * 0.7, Vec3::NEG_Y, 1.6).filter(|h| h.surface == Surface::Grass);
            // Not across the corner of a pavement either.
            (1..10).all(|k| earth(len * k as f32 * 0.1).is_some()).then_some(())?;
            earth(len).filter(|h| h.normal.y > 0.7 && (h.point.y - self.at.y).abs() < 0.2).map(|h| h.point)
        };
        let found = [0.0, 0.6, -0.6, 1.2, -1.2, 2.0, -2.0].into_iter().find_map(landing);
        (self.t, self.span) = (0.0, span);
        self.act = match found {
            Some(p) => Act::Hop { from: self.at, to: p },
            None => {
                self.goal = self.at;
                self.fleeing = false;
                Act::Hide
            }
        };
    }

    pub fn draw(&self, time: f32, m: &models::Rabbit, b: &mut Brush) {
        if !b.sees(self.at, 55.0) {
            return;
        }
        let k = if let Act::Hop { .. } = self.act { (self.t / self.span).min(1.0) } else { 0.0 };
        let air = bump(k);
        let flat = if self.act == Act::Hide { 0.84 } else { 1.0 };
        let grown = Mat4::from_scale(vec3(1.0 - 0.06 * air, flat * (1.0 - 0.06 * air), 1.0 + 0.14 * air) * 1.12);
        // Sits up on its hips; jumps nose first and lands on the front paws.
        let pitch = self.tall * 0.72 + if air > 0.0 { 0.42 * (k * std::f32::consts::PI).cos() } else { 0.0 };
        let hips = vec3(0.0, 0.05, -0.075);
        let root = joint(self.at, Quat::from_rotation_y(self.yaw)) * grown;
        let trunk = root * joint(hips, stance(0.0, pitch, 0.0)) * Mat4::from_translation(-hips);
        b.put(m.body, trunk);
        let nibble = if self.low > 0.8 { 0.05 * (time * 19.0).sin() } else { 0.0 };
        let neck = trunk.transform_point3(vec3(0.0, 0.17 - 0.075 * self.low, 0.11 + 0.045 * self.low));
        let head = joint(neck, stance(self.yaw + self.look, 0.08 - 0.62 * self.low + nibble + pitch * 0.12, 0.0)) * Mat4::from_scale(Vec3::splat(1.12));
        b.put(m.head, head);
        let twitch = |k: f32| 0.35 * ((time * 0.9 + k + self.goal.x).sin() * 14.0 - 13.0).max(0.0);
        for side in [-1.0f32, 1.0] {
            let back = 0.18 + 1.45 * self.ears + twitch(side);
            let rot = Quat::from_rotation_z(-side * (0.16 + 0.1 * self.ears)) * Quat::from_rotation_x(-back) * Quat::from_rotation_y(side * 0.35);
            b.put(m.ear, head * joint(vec3(side * 0.024, 0.076, -0.012), rot));
        }
        let reach = (k * std::f32::consts::PI).cos() * air.min(1.0);
        b.put(m.paws, trunk * joint(vec3(0.0, 0.108, 0.075), Quat::from_rotation_x(-0.9 * air * (0.4 + 0.6 * (1.0 - k)) - 0.75 * self.tall)));
        let kick = 1.0 * air * (1.0 - k) + 0.35 * reach.min(0.0).abs() - 0.0;
        b.put(m.feet, root * joint(vec3(0.0, 0.085 + 0.02 * air, -0.06), Quat::from_rotation_x(kick)));
    }
}
