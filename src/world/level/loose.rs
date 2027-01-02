//! Things that stand about, lean, lie or hang and have a weight of their own: how they look, what they weigh and the lines of `Builder`
//! that place them. `world::loose` moves them. They share the workshop of `wares.rs`, its materials and its pieces.
//!
//! They are dressing. Nobody can stand on them or hide behind them, so never let a route, a puzzle or a fight need one.
use super::{
    build::{Builder, Mat, Model, buf},
    shapes::{Buf, Frame3},
    wares::{Part, *},
};
use crate::{
    types::*,
    world::{
        loose::{Hold, Loose, Tie},
        terrain::hash,
    },
};
use std::f32::consts::{PI, TAU};

/// What it sounds like when it knocks against something.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Sound {
    #[default]
    Wood,
    Metal,
    Clay,
    Bone,
    Soft,
    Bell,
}
/// Simple solid that stands in for a part of it.
#[derive(Clone, Debug)]
pub enum Lump {
    Ball(f32),
    /// Radius and half its height, along Y.
    Can(f32, f32),
    Bar(Vec3),
    /// Rounded rod between two places.
    Rod(Vec3, Vec3, f32),
    /// The hull around some circles, each with its radius and height.
    Rings(Vec<(f32, f32)>),
}
/// How a thing behaves, at scale 1.
#[derive(Clone, Debug)]
pub struct Body {
    /// Kilograms.
    pub mass: f32,
    /// Solids with their place and turn, in the space of the model.
    pub lumps: Vec<(Lump, Vec3, Quat)>,
    pub grip: f32,
    pub bounce: f32,
    /// How soon it stops turning.
    pub lazy: f32,
    /// Part of it that is under water while it floats; 1 and more sinks.
    pub floats: f32,
    /// Speed of a blow that breaks it, metres per second, and how many bullets. Without them it never breaks.
    pub tough: Option<f32>,
    pub shots: Option<u8>,
    pub sound: Sound,
}
impl Default for Body {
    fn default() -> Self {
        Self { mass: 1.0, lumps: vec![lump(Lump::Ball(0.1), vec3(0.0, 0.1, 0.0))], grip: 0.6, bounce: 0.2, lazy: 0.6, floats: 0.5, tough: None, shots: None, sound: Sound::Wood }
    }
}
fn lump(l: Lump, at: Vec3) -> (Lump, Vec3, Quat) {
    (l, at, Quat::IDENTITY)
}
fn rod(a: Vec3, b: Vec3, r: f32) -> (Lump, Vec3, Quat) {
    lump(Lump::Rod(a, b, r), Vec3::ZERO)
}

// Measures that the models and their solids share.
const PAIL: (f32, f32, f32) = (0.125, 0.165, 0.30);
const SEAT: f32 = 0.44;
const LEGS: f32 = 0.155;
const BACK: f32 = 0.92;
const BOXES: [Vec3; 3] = [vec3(0.24, 0.16, 0.17), vec3(0.19, 0.19, 0.19), vec3(0.29, 0.12, 0.16)];
const BALL: f32 = 0.15;
const PLANKS: [Vec3; 2] = [vec3(0.105, 0.95, 0.019), vec3(0.075, 0.72, 0.016)];
const OAR: f32 = 2.05;
const SHIELD: f32 = 0.34;
const COG: f32 = 0.24;
const SACK: f32 = 0.60;
const BELL: f32 = 0.30;
const SIGN: Vec3 = vec3(0.34, 0.21, 0.018);
/// Of the dummy: trunk, upper arm, forearm, thigh and shin.
const TRUNK: f32 = 0.56;
const LIMBS: [(f32, f32); 4] = [(0.27, 0.052), (0.25, 0.048), (0.35, 0.070), (0.34, 0.058)];

/// How a ware moves when it is loose; `None` if it cannot be.
pub fn body(w: Ware) -> Option<Body> {
    let d = Body::default();
    Some(match w {
        Ware::Jar(_) | Ware::Urn(_) | Ware::Calabash => {
            let line = outline(w)?;
            let (mut belly, top) = ((0.0, 0.0), line[line.len() - 1]);
            for p in line {
                if p.0 > belly.0 { belly = *p }
            }
            let hull = vec![(line[0].0, 0.0), (belly.0 * 0.93, belly.1), (top.0 * 1.1, top.1 * 1.02)];
            let gourd = w == Ware::Calabash;
            let mass = if gourd { 0.9 } else { 46.0 * belly.0 * belly.0 * top.1 + 0.25 };
            Body {
                mass,
                lumps: vec![lump(Lump::Rings(hull), Vec3::ZERO), lump(Lump::Ball(belly.0.min(belly.1)), Vec3::Y * belly.1)],
                grip: 0.5,
                lazy: 0.9,
                floats: if gourd { 0.35 } else { 0.72 },
                tough: Some(if gourd { 6.5 } else { 3.9 }),
                shots: Some(if gourd { 2 } else { 1 }),
                sound: if gourd { Sound::Wood } else { Sound::Clay },
                ..d
            }
        }
        Ware::Basket(_) => Body { mass: 2.6, lumps: vec![lump(Lump::Rings(vec![(0.20, 0.0), (0.285, 0.34)]), Vec3::ZERO)], grip: 0.8, lazy: 1.4, tough: Some(5.2), shots: Some(2), sound: Sound::Soft, ..d },
        Ware::Barrel(_) => Body { mass: 17.0, lumps: vec![lump(Lump::Rings(vec![(0.30, 0.0), (0.372, 0.49), (0.30, 0.98)]), Vec3::ZERO)], floats: 0.45, tough: Some(9.0), shots: Some(5), ..d },
        Ware::Lantern(_) => Body { mass: 0.5, lumps: vec![lump(Lump::Ball(0.17), vec3(0.0, -0.28, 0.0))], lazy: 0.8, tough: Some(5.0), shots: Some(1), floats: 0.3, sound: Sound::Soft, ..d },
        Ware::Bucket(v) => {
            let iron = v % 2 == 1;
            Body {
                mass: if iron { 1.6 } else { 2.0 },
                lumps: vec![lump(Lump::Rings(vec![(PAIL.0, 0.0), (PAIL.1, PAIL.2)]), Vec3::ZERO)],
                grip: 0.45,
                bounce: 0.28,
                floats: 0.55,
                tough: (!iron).then_some(9.5),
                shots: (!iron).then_some(4),
                sound: if iron { Sound::Metal } else { Sound::Wood },
                ..d
            }
        }
        Ware::Stool(v) => {
            let n = if v % 2 == 0 { 3 } else { 4 };
            let mut lumps: Vec<_> = (0..n).map(|k| {
                let (top, foot) = leg(n, k);
                rod(foot + Vec3::Y * 0.018, top, 0.018)
            }).collect();
            lumps.push(if n == 3 { lump(Lump::Can(0.175, 0.02), Vec3::Y * (SEAT - 0.02)) } else { lump(Lump::Bar(vec3(0.17, 0.02, 0.17)), Vec3::Y * (SEAT - 0.02)) });
            Body { mass: 2.8, lumps, tough: Some(9.0), shots: Some(4), ..d }
        }
        Ware::Chair(_) => {
            let w = 0.20;
            let mut lumps = vec![lump(Lump::Bar(vec3(w + 0.01, 0.025, w + 0.01)), Vec3::Y * (SEAT - 0.02))];
            for x in [-w, w] {
                lumps.push(rod(vec3(x, 0.02, w), vec3(x, SEAT - 0.04, w), 0.02));
                lumps.push(rod(vec3(x, 0.02, -w), vec3(x, BACK - 0.02, -w - 0.05), 0.02));
            }
            lumps.push(lump(Lump::Bar(vec3(w, 0.09, 0.012)), vec3(0.0, BACK - 0.13, -w - 0.045)));
            Body { mass: 4.2, lumps, tough: Some(8.5), shots: Some(5), ..d }
        }
        Ware::Box(v) => {
            let h = BOXES[v as usize % 3];
            Body { mass: 3.6, lumps: vec![lump(Lump::Bar(h), Vec3::Y * h.y)], grip: 0.55, floats: 0.45, tough: Some(6.2), shots: Some(3), ..d }
        }
        Ware::Ball(_) => Body { mass: 0.5, lumps: vec![lump(Lump::Ball(BALL), Vec3::Y * BALL)], grip: 0.7, bounce: 0.62, lazy: 0.55, floats: 0.36, sound: Sound::Soft, ..d },
        Ware::Melon(v) => {
            let r = MELONS[v as usize % 2].0;
            Body { mass: 3.0, lumps: vec![lump(Lump::Ball(r), Vec3::Y * r)], lazy: 0.8, bounce: 0.15, floats: 0.8, tough: Some(4.6), shots: Some(1), sound: Sound::Soft, ..d }
        }
        Ware::Plank(v) => match v % 3 {
            2 => Body { mass: 2.4, lumps: vec![rod(vec3(0.0, 0.03, 0.0), vec3(0.0, OAR - 0.03, 0.0), 0.024), lump(Lump::Bar(vec3(0.07, 0.26, 0.012)), vec3(0.0, OAR - 0.27, 0.0))], floats: 0.55, ..d },
            k => {
                let h = PLANKS[k as usize];
                Body { mass: 2200.0 * h.x * h.y * h.z + 0.6, lumps: vec![lump(Lump::Bar(h), Vec3::Y * h.y)], floats: 0.55, ..d }
            }
        },
        Ware::Skull => Body { mass: 0.9, lumps: vec![lump(Lump::Ball(0.085), vec3(0.0, 0.115, -0.015)), lump(Lump::Bar(vec3(0.045, 0.045, 0.045)), vec3(0.0, 0.05, 0.045))], lazy: 1.2, floats: 1.3, sound: Sound::Bone, ..d },
        Ware::Bone => Body { mass: 0.5, lumps: vec![rod(vec3(-0.19, 0.032, 0.0), vec3(0.19, 0.032, 0.0), 0.03)], lazy: 1.6, floats: 1.3, sound: Sound::Bone, ..d },
        Ware::Helmet(_) => Body { mass: 1.5, lumps: vec![lump(Lump::Rings(vec![(0.155, 0.0), (0.135, 0.10), (0.06, 0.20)]), Vec3::ZERO)], grip: 0.4, bounce: 0.35, floats: 2.5, sound: Sound::Metal, ..d },
        Ware::Shield(_) => Body { mass: 4.0, lumps: vec![(Lump::Can(SHIELD, 0.018), Vec3::Y * SHIELD, Quat::from_rotation_x(PI * 0.5)), lump(Lump::Ball(0.07), vec3(0.0, SHIELD, 0.0))], grip: 0.5, floats: 0.8, ..d },
        Ware::Cog(_) => Body { mass: 5.0, lumps: vec![(Lump::Can(COG, 0.025), Vec3::Y * COG, Quat::from_rotation_x(PI * 0.5))], grip: 0.5, bounce: 0.3, floats: 4.0, sound: Sound::Metal, ..d },
        Ware::Pan => Body { mass: 1.8, lumps: vec![lump(Lump::Rings(vec![(0.12, 0.0), (0.165, 0.06), (0.155, 0.17)]), Vec3::ZERO)], grip: 0.4, bounce: 0.32, floats: 0.6, sound: Sound::Metal, ..d },
        Ware::Sack(_) => Body { mass: 9.0, lumps: vec![lump(Lump::Rings(vec![(0.15, 0.0), (0.20, 0.10), (0.19, 0.30), (0.06, 0.48)]), Vec3::ZERO)], grip: 0.9, bounce: 0.0, lazy: 2.2, floats: 1.2, sound: Sound::Soft, ..d },
        Ware::Bell => Body { mass: 4.5, lumps: vec![lump(Lump::Rings(vec![(0.15, 0.0), (0.095, 0.12), (0.05, 0.25)]), Vec3::ZERO)], lazy: 0.35, bounce: 0.3, floats: 5.0, sound: Sound::Bell, ..d },
        Ware::Sign(_) => Body { mass: 3.0, lumps: vec![lump(Lump::Bar(SIGN), Vec3::Y * SIGN.y)], lazy: 0.5, ..d },
        Ware::Doll(part) => {
            let straw = Body { grip: 0.8, bounce: 0.05, lazy: 1.1, floats: 0.35, sound: Sound::Soft, ..d };
            match part {
                0 => Body { mass: 5.0, lumps: vec![rod(vec3(-0.045, 0.13, 0.0), vec3(-0.06, TRUNK - 0.15, 0.0), 0.12), rod(vec3(0.045, 0.13, 0.0), vec3(0.06, TRUNK - 0.15, 0.0), 0.12)], ..straw },
                1 => Body { mass: 1.2, lumps: vec![lump(Lump::Ball(0.115), Vec3::Y * 0.14)], ..straw },
                _ => {
                    let (long, r) = LIMBS[(part as usize - 2) % 4];
                    Body { mass: 30.0 * long * r, lumps: vec![rod(Vec3::NEG_Y * r, Vec3::NEG_Y * (long - r * 0.6), r)], ..straw }
                }
            }
        }
        _ => return None,
    })
}
/// Where it hangs from, in the space of its model.
fn hooks(w: Ware) -> Vec<Vec3> {
    match w {
        Ware::Sign(_) => [-1.0, 1.0].map(|x| vec3(x * (SIGN.x - 0.05), SIGN.y * 2.0 + 0.03, 0.0)).to_vec(),
        Ware::Sack(_) => vec![Vec3::Y * SACK],
        Ware::Bell => vec![Vec3::Y * BELL],
        Ware::Lantern(_) => vec![Vec3::ZERO],
        Ware::Calabash => vec![Vec3::Y * 0.5],
        // By the shoulders, like a puppet.
        Ware::Doll(_) => [-0.15, 0.15].map(|x| vec3(x, TRUNK - 0.045, -0.045)).to_vec(),
        _ => panic!("{w:?} has nothing to hang from"),
    }
}

impl Builder {
    fn let_loose(&mut self, ware: Ware, pos: Vec3, rot: Quat, scale: f32) -> usize {
        let make = self.level.wares.make(ware);
        assert!(make.body.is_some(), "{ware:?} has no weight, it cannot be loose");
        let k = self.level.loose.len();
        self.level.loose.push(Loose { ware, pos, rot, scale, group: k });
        k
    }

    /// Puts something down that moves when it is pushed, kicked, shot or blown away. `pos` is the middle of its foot.
    pub fn loose(&mut self, ware: Ware, pos: Vec3, yaw: f32, scale: f32) -> usize {
        self.let_loose(ware, pos, Quat::from_rotation_y(yaw), scale)
    }

    /// The same lying on its side, with its top towards `yaw`. `pos` is on the floor below its middle.
    pub fn lay(&mut self, ware: Ware, pos: Vec3, yaw: f32, scale: f32) -> usize {
        let turn = Quat::from_rotation_y(yaw) * Quat::from_rotation_x(PI * 0.5);
        let body = body(ware).unwrap_or_default();
        let most = |d: Vec3| body.lumps.iter().map(|l| reach(l, d)).fold(f32::MIN, f32::max);
        let middle = (most(Vec3::Y) - most(Vec3::NEG_Y)) * 0.5;
        // Its lowest place touches the floor.
        let low = most(turn.inverse() * Vec3::NEG_Y);
        self.let_loose(ware, pos + (Vec3::Y * low - turn * Vec3::Y * middle) * scale + Vec3::Y * 0.002, turn, scale)
    }

    /// Leans a plank, an oar, a shield or a cog against a wall. `foot` is where the wall meets the floor and `normal` points out of it.
    pub fn lean(&mut self, ware: Ware, foot: Vec3, normal: Vec3, scale: f32) -> usize {
        let (long, thick, tilt) = match ware {
            Ware::Plank(v) if v % 3 == 2 => (OAR, 0.026, 0.20),
            Ware::Plank(v) => (PLANKS[v as usize % 3].y * 2.0, PLANKS[v as usize % 3].z, 0.24),
            Ware::Shield(_) => (SHIELD * 2.0, 0.07, 0.26),
            Ware::Cog(_) => (COG * 2.0, 0.027, 0.24),
            _ => (0.5, 0.1, 0.2),
        };
        // Its back touches the wall with the upper edge, and the floor with the lower one.
        let (sn, cs) = (tilt as f32).sin_cos();
        let out = (long * sn + thick * cs + 0.004) * scale;
        let rot = Quat::from_rotation_y(dir_yaw(normal)) * Quat::from_rotation_x(-tilt);
        let round = matches!(ware, Ware::Shield(_) | Ware::Cog(_));
        let up = if round { long * 0.5 * (1.0 - cs) + 0.018 * sn } else { thick * sn };
        self.let_loose(ware, foot + normal * out + Vec3::Y * (up * scale + 0.002), rot, scale)
    }

    /// Hangs something from `anchor` on so many metres of chain or rope. It swings when it is bumped or shot.
    pub fn swing(&mut self, ware: Ware, anchor: Vec3, long: f32, yaw: f32, scale: f32) -> usize {
        let hooks = hooks(ware);
        let rot = Quat::from_rotation_y(yaw);
        let top = hooks.iter().sum::<Vec3>() / hooks.len() as f32;
        let k = self.let_loose(ware, anchor - Vec3::Y * long - rot * top * scale, rot, scale);
        let pos = self.level.loose[k].pos;
        // Its rope or chain is made for its length, to the decimetre, and stretched a little.
        let n = (long * 10.0).round().clamp(1.0, 60.0) as u8;
        let line = if matches!(ware, Ware::Bell | Ware::Sign(_)) { Ware::Chain(n) } else { Ware::Rope(n) };
        let model = self.level.wares.make(line).model;
        for h in hooks {
            let at = pos + rot * h * scale;
            self.level.ties.push(Tie { of: k, at, hold: Hold::Chain { anchor: at + Vec3::Y * long, long, model } });
        }
        k
    }

    /// A dummy of sackcloth and straw that flops about: 1.55 m, hanging by its shoulders on two ropes of so many metres.
    /// `anchor` is the middle between their upper ends, which are 0.3 m apart along its shoulders: put a bar there.
    pub fn dummy(&mut self, anchor: Vec3, long: f32, yaw: f32) -> usize {
        let down = vec3(0.0, -1.0, 0.0);
        let out = |x: f32| vec3(x * 0.16, -1.0, 0.05).normalize();
        let k = self.swing(Ware::Doll(0), anchor, long, yaw, 1.0);
        self.limbs(k, [-1.0, 1.0].map(out), [down, down], [-1.0, 1.0].map(|x| vec3(x * 0.05, -1.0, 0.0).normalize()), [down, down]);
        k
    }
    /// The same sitting on the floor against a wall. `pos` is the place it sits on, 0.16 m from the wall, and it looks towards `yaw`.
    pub fn dummy_at_rest(&mut self, pos: Vec3, yaw: f32) -> usize {
        let rot = Quat::from_rotation_y(yaw) * Quat::from_rotation_x(-0.08);
        let k = self.let_loose(Ware::Doll(0), pos + Vec3::Y * 0.012, rot, 1.0);
        let arm = |x: f32| vec3(x * 0.30, -1.0, 0.16).normalize();
        let hand = |x: f32| vec3(x * 0.34, -0.42, 1.0).normalize();
        self.limbs(k, [-1.0, 1.0].map(arm), [-1.0, 1.0].map(hand), [-1.0, 1.0].map(|x| vec3(x * 0.22, 0.10, 1.0).normalize()), [-1.0, 1.0].map(|x| vec3(x * 0.16, -0.26, 1.0).normalize()));
        k
    }
    /// Head, arms and legs for the trunk `k`, each limb towards a direction in its space.
    fn limbs(&mut self, k: usize, arms: [Vec3; 2], hands: [Vec3; 2], thighs: [Vec3; 2], shins: [Vec3; 2]) {
        let (pos, rot) = (self.level.loose[k].pos, self.level.loose[k].rot);
        let mut add = |part: u8, to: usize, at: Vec3, dir: Vec3, bend: f32, twist: f32| {
            let turn = if part == 1 { Quat::IDENTITY } else { Quat::from_rotation_arc(Vec3::NEG_Y, dir) };
            let n = self.let_loose(Ware::Doll(part), pos + rot * at, rot * turn, 1.0);
            self.level.loose[n].group = k;
            self.level.ties.push(Tie { of: n, at: pos + rot * at, hold: Hold::Limb { to, bend, twist } });
            n
        };
        add(1, k, vec3(0.0, TRUNK - 0.015, 0.0), Vec3::Y, 0.75, 0.9);
        for s in 0..2 {
            let x = [-1.0, 1.0][s];
            let shoulder = vec3(x * 0.185, TRUNK - 0.07, 0.0);
            let upper = add(2, k, shoulder, arms[s], 1.35, 0.8);
            add(3, upper, shoulder + arms[s] * LIMBS[0].0, hands[s], 1.15, 0.5);
            let hip = vec3(x * 0.095, 0.06, 0.0);
            let thigh = add(4, k, hip, thighs[s], 1.2, 0.5);
            add(5, thigh, hip + thighs[s] * LIMBS[2].0, shins[s], 1.0, 0.3);
        }
    }
}
/// How far a solid reaches in a direction.
fn reach((l, at, turn): &(Lump, Vec3, Quat), d: Vec3) -> f32 {
    at.dot(d) + match l {
        Lump::Ball(r) => *r,
        Lump::Can(r, half) => {
            let along = (*turn * Vec3::Y).dot(d);
            half * along.abs() + r * (1.0 - along * along).max(0.0).sqrt()
        }
        Lump::Bar(half) => (turn.inverse() * d).abs().dot(*half),
        Lump::Rod(a, b, r) => a.dot(d).max(b.dot(d)) + r,
        Lump::Rings(rings) => rings.iter().map(|(r, y)| y * d.y + r * d.with_y(0.0).length()).fold(f32::MIN, f32::max),
    }
}

// ---------- Models ----------

const LINEN: Vec3 = vec3(0.80, 0.69, 0.50);
const BONE: Vec3 = vec3(0.90, 0.85, 0.72);
const BRONZE: Vec3 = vec3(0.74, 0.55, 0.32);
/// Iron of other tools is bluish, and looks violet in the sun.
const STEEL: Vec3 = vec3(0.50, 0.53, 0.52);
const COPPER: Vec3 = vec3(0.80, 0.45, 0.31);
const LEAF: Vec3 = vec3(0.34, 0.52, 0.26);
/// Radius, how tall for it, gores and the two colours of the skin, and the flesh.
const MELONS: [(f32, f32, usize, Vec3, Vec3, Vec3); 2] = [
    (0.155, 1.0, 14, vec3(0.24, 0.42, 0.20), vec3(0.56, 0.70, 0.34), vec3(0.90, 0.28, 0.25)),
    (0.165, 0.84, 10, vec3(0.93, 0.50, 0.15), vec3(0.97, 0.58, 0.19), vec3(0.98, 0.75, 0.34)),
];

/// Foot and top of a leg of a stool.
fn leg(n: usize, k: usize) -> (Vec3, Vec3) {
    let a = (k as f32 + 0.5) / n as f32 * TAU;
    let d = vec3(a.sin(), 0.0, a.cos());
    let wide = if n == 4 { 1.22 } else { 1.0 };
    (d * (LEGS * 0.78 * wide) + Vec3::Y * (SEAT - 0.03), d * (LEGS * 1.2 * wide))
}

pub(super) fn draft(w: Ware) -> Draft {
    let pick = |v: u8, n: usize| v as usize % n;
    match w {
        Ware::Bucket(v) => if pick(v, 2) == 0 { wooden_pail() } else { metal_pail() },
        Ware::Stool(v) => stool(pick(v, 2)),
        Ware::Chair(v) => chair(pick(v, 3)),
        Ware::Box(v) => small_box(pick(v, 3)),
        Ware::Ball(v) => ball(pick(v, 3)),
        Ware::Melon(v) => melon(pick(v, 2)),
        Ware::Plank(v) => plank(pick(v, 3)),
        Ware::Skull => skull(),
        Ware::Bone => bone(),
        Ware::Helmet(v) => helmet(pick(v, 2)),
        Ware::Shield(v) => shield(pick(v, 2)),
        Ware::Cog(v) => cog(pick(v, 2)),
        Ware::Pan => pan(),
        Ware::Sack(v) => sack(pick(v, 3)),
        Ware::Bell => bell(),
        Ware::Sign(v) => sign(pick(v, 3)),
        Ware::Doll(v) => doll(v),
        Ware::Chain(n) => chain(n as f32 * 0.1),
        Ware::Rope(n) => rope(n as f32 * 0.1),
        _ => unreachable!("{w:?} is made in wares.rs"),
    }
}
/// Something in one piece, which nothing breaks.
fn solid(m: Model, half: Vec3) -> Draft {
    Draft { stuff: Stuff::Wood, core: m, pieces: vec![], half }
}

/// A turned surface that need not be quite round: `skin` gives the radius over the turn and the way up, both from 0 to 1.
fn turned(g: &mut Buf, f: Frame3, cols: usize, rows: usize, from: f32, to: f32, line: &impl Fn(f32) -> (f32, f32), wobble: &impl Fn(f32, f32) -> f32) {
    g.surface(cols, rows, |u, v| {
        let a = (from + (to - from) * u) * TAU;
        let (r, y) = line(v);
        let r = r * wobble(from + (to - from) * u, v);
        f.p(vec3(a.sin() * r, y, a.cos() * r))
    });
}
/// Gores of two colours around a ball with its foot at the origin.
fn gores(g: &mut Buf, r: f32, tall: f32, n: usize, colours: &[Vec3], ribs: f32) {
    for k in 0..n {
        g.tint = colours[k % colours.len()];
        let rib = |u: f32, _: f32| 1.0 - ribs * (1.0 - (u * n as f32 * PI).sin().abs()).powi(2);
        turned(g, Frame3::at(Vec3::ZERO), 3, 14, k as f32 / n as f32, (k + 1) as f32 / n as f32, &|v| ((v * PI).sin() * r, (1.0 - (v * PI).cos()) * r * tall), &rib);
    }
    g.tint = Vec3::ONE;
}
fn bar(m: &mut Model, a: Vec3, b: Vec3, half: Vec2, seed: i32, tone: Vec3) {
    let way = b - a;
    let mut own = Buf { uv_scale: 1.0, ..Default::default() };
    board(&mut own, Vec3::ZERO, vec3(half.x, way.length() * 0.5, half.y), seed, tone);
    buf(m, Mat::Wood).append(&own, Mat4::from_rotation_translation(Quat::from_rotation_arc(Vec3::Y, way.normalize()), (a + b) * 0.5));
}

fn wooden_pail() -> Draft {
    const STAVES: usize = 12;
    let (lo, hi, h) = PAIL;
    let wide = |y: f32| lo + (hi - lo) * y / h;
    let tone = PLANK * vec3(0.96, 0.92, 0.86);
    let mut pieces: Vec<Part> = vec![];
    for s in 0..STAVES {
        let mut g = Buf { uv_scale: 1.0, ..Default::default() };
        g.tint = tone * (0.86 + 0.26 * hash(s as i32, 3, 91));
        let edges = [(0.0, -0.006), (0.16, 0.0), (0.5, 0.003), (0.84, 0.0), (1.0, -0.006)];
        // The tops are not cut quite even.
        let top = h + 0.008 * (hash(s as i32, 5, 92) - 0.5);
        for r in 0..=2 {
            let y = top * r as f32 / 2.0;
            for (u, dent) in edges {
                let (sn, cs) = ((s as f32 + 0.01 + 0.98 * u) / STAVES as f32 * TAU).sin_cos();
                let r = wide(y) + dent;
                g.vert(vec3(sn * r, y, cs * r), vec3(sn, -(hi - lo) / h, cs).normalize(), [8.0 + (s * 5) as f32 * 0.37 + u * 0.07, y + s as f32 * 0.7], Vec3::splat(0.8 + 0.2 * (y * 8.0).min(1.0)), 0.0);
            }
        }
        for r in 0..2u32 {
            for c in 0..4u32 {
                let i = r * 5 + c;
                g.idx.extend([i, i + 1, i + 6, i, i + 6, i + 5]);
            }
        }
        thicken(&mut g, 0.016, tone * 0.62);
        pieces.push(one(Mat::Wood, g).into());
    }
    for y in [0.055, h - 0.07] {
        let mut m = Model::new();
        let g = buf(&mut m, Mat::Ware);
        g.tint = IRON;
        let (r, w) = (|d: f32| wide(y + d) + 0.007, 0.013);
        g.lathe(Frame3::at(Vec3::Y * y), &[(r(-w) - 0.01, -w), (r(-w), -w + 0.003), (r(w), w - 0.003), (r(w) - 0.01, w), (r(-w) - 0.01, -w)], 24, false);
        g.tint = Vec3::ONE;
        pieces.push(m.into());
    }
    let mut m = Model::new();
    let g = buf(&mut m, Mat::Wood);
    for k in -1..2 {
        let x = k as f32 * 0.076;
        board(g, vec3(x, 0.03, 0.0), vec3(0.036, 0.009, (0.0125 - x * x).max(0.001).sqrt()), 70 + k, tone * 0.8);
    }
    pieces.push(m.into());
    // The bail leans on the rim.
    let mut m = Model::new();
    bail(&mut m, hi, h - 0.03, 0.5);
    pieces.push(m.into());
    Draft { stuff: Stuff::Wood, core: Model::new(), pieces, half: vec3(hi * 0.9, h * 0.5, hi * 0.9) }
}
fn bail(m: &mut Model, r: f32, y: f32, lean: f32) {
    let g = buf(m, Mat::Ware);
    g.tint = IRON;
    let f = Frame3 { at: Vec3::Y * y, rot: Quat::from_rotation_x(lean) };
    let line: Vec<Vec3> = (0..=14).map(|k| {
        let (sn, cs) = (PI * k as f32 / 14.0).sin_cos();
        f.p(vec3(-cs * (r + 0.006), sn * (r + 0.02), 0.0))
    }).collect();
    g.tube(&line, 0.0055, 0.0055, 6);
    g.tint = PLANK * 0.7;
    g.tube(&line[6..=8], 0.013, 0.013, 8);
    g.tint = IRON * 1.15;
    for x in [-1.0, 1.0] {
        g.bevel_box(Frame3::at(vec3(x * (r + 0.002), y, 0.0)), vec3(0.006, 0.02, 0.014), 0.003);
    }
    g.tint = Vec3::ONE;
}
fn metal_pail() -> Draft {
    let (lo, hi, h) = PAIL;
    let mut m = Model::new();
    let g = buf(&mut m, Mat::Ware);
    g.ground_shade = 0.2;
    g.tint = BRONZE * 0.94;
    g.lathe(Frame3::at(Vec3::ZERO), &[(0.0, 0.006), (lo - 0.012, 0.006), (lo - 0.006, 0.0), (lo, 0.004), (lo + 0.011, 0.085), (lo + 0.016, 0.09), (lo + 0.016, 0.1), (lo + 0.014, 0.105), (hi - 0.006, h - 0.03), (hi, h - 0.012), (hi + 0.007, h - 0.006), (hi + 0.006, h + 0.003), (hi - 0.004, h + 0.002)], 28, true);
    g.ground_shade = 0.0;
    g.tint = BRONZE * 0.42;
    g.lathe(Frame3::at(Vec3::ZERO), &[(hi - 0.004, h + 0.002), (hi - 0.014, h - 0.06), (lo + 0.006, 0.05), (lo - 0.01, 0.014), (0.0, 0.014)], 28, true);
    g.tint = TEAL * 0.9;
    // Verdigris where the water stood.
    g.lathe(Frame3::at(Vec3::ZERO), &[(hi - 0.0125, h - 0.035), (hi - 0.0086, h - 0.028)], 28, false);
    g.tint = Vec3::ONE;
    bail(&mut m, hi, h - 0.035, 1.1);
    solid(m, vec3(hi * 0.9, h * 0.5, hi * 0.9))
}

fn stool(v: usize) -> Draft {
    let n = 3 + v;
    let tone = [PLANK * vec3(1.0, 0.94, 0.86), PLANK * vec3(0.78, 0.68, 0.64)][v];
    let mut pieces: Vec<Part> = vec![];
    for k in 0..n {
        let (top, foot) = leg(n, k);
        let mut m = Model::new();
        if v == 0 {
            // Turned on the lathe.
            let g = buf(&mut m, Mat::Ware);
            g.tint = tone * 0.9;
            let f = Frame3 { at: foot, rot: Quat::from_rotation_arc(Vec3::Y, (top - foot).normalize()) };
            let h = top.distance(foot);
            g.lathe(f, &[(0.0, 0.0), (0.013, 0.0), (0.016, h * 0.2), (0.021, h * 0.32), (0.016, h * 0.36), (0.024, h * 0.5), (0.024, h * 0.66), (0.016, h * 0.78), (0.021, h * 0.82), (0.017, h)], 10, true);
            g.tint = Vec3::ONE;
        } else {
            bar(&mut m, foot, top + Vec3::Y * 0.01, vec2(0.019, 0.019), k as i32, tone);
        }
        pieces.push(m.into());
        let mut m = Model::new();
        let y = 0.34 + 0.12 * (k % 2) as f32;
        let (a, b) = (foot.lerp(top, y), { let (t, f) = leg(n, (k + 1) % n); f.lerp(t, y) });
        let g = buf(&mut m, Mat::Ware);
        g.tint = tone * 0.82;
        g.tube(&[a, a.lerp(b, 0.5), b], 0.0105, 0.0105, 7);
        g.tint = Vec3::ONE;
        pieces.push(m.into());
    }
    if v == 0 {
        for k in -1..2 {
            // Boards with a round edge.
            let mut m = Model::new();
            let x = k as f32 * 0.118;
            let g = buf(&mut m, Mat::Wood);
            let rim = |x: f32| (0.18f32 * 0.18 - x * x).max(0.0).sqrt();
            let (l, r) = (x - 0.0575, x + 0.0575);
            let edge: Vec<Vec3> = (0..=6).map(|i| l + (r - l) * i as f32 / 6.0).map(|x| vec3(x, 0.0, rim(x.clamp(-0.178, 0.178)))).collect();
            let ring: Vec<Vec3> = edge.iter().copied().chain(edge.iter().rev().map(|p| vec3(p.x, 0.0, -p.z))).collect();
            g.tint = tone * (1.0 + 0.07 * k as f32);
            slab(g, &ring, SEAT - 0.035, SEAT);
            grain(g, 0, 2, 31 + k);
            g.tint = Vec3::ONE;
            pieces.push(m.into());
        }
    } else {
        pieces.extend(woven_seat(0.175, OCHRE));
    }
    Draft { stuff: Stuff::Wood, core: Model::new(), pieces, half: vec3(0.17, SEAT * 0.5, 0.17) }
}
/// Flat body with that outline, seen from above against the clock.
fn slab(g: &mut Buf, ring: &[Vec3], lo: f32, hi: f32) {
    let n = ring.len();
    let mid = ring.iter().sum::<Vec3>() / n as f32;
    for (y, up) in [(hi, 1.0), (lo, -1.0)] {
        let c = g.vert(mid.with_y(y), Vec3::Y * up, [0.0; 2], Vec3::ONE, 0.0);
        let ids: Vec<u32> = ring.iter().map(|p| g.vert(p.with_y(y), Vec3::Y * up, [0.0; 2], Vec3::splat(0.96), 0.0)).collect();
        for k in 0..n {
            let (a, b) = (ids[k], ids[(k + 1) % n]);
            let out = (Vec3::from(g.verts[a as usize].pos) - mid.with_y(y)).cross(Vec3::from(g.verts[b as usize].pos) - mid.with_y(y)).y * up > 0.0;
            if out { g.tri(c, a, b) } else { g.tri(c, b, a) }
        }
    }
    for k in 0..n {
        let (a, b) = (ring[k], ring[(k + 1) % n]);
        if a.distance(b) < 1e-4 {
            continue;
        }
        let side = (b - a).cross(Vec3::Y).normalize();
        let out = if side.dot((a + b) * 0.5 - mid) > 0.0 { side } else { -side };
        let q = [a.with_y(lo), b.with_y(lo), b.with_y(hi), a.with_y(hi)].map(|p| g.vert(p, out, [0.0; 2], Vec3::splat(0.8), 0.0));
        if (b - a).cross(Vec3::Y).dot(out) > 0.0 { g.idx.extend([q[0], q[1], q[2], q[0], q[2], q[3]]) } else { g.idx.extend([q[0], q[2], q[1], q[0], q[3], q[2]]) }
    }
}
/// Rush seat: four triangles of cord that meet in the middle, on a frame. Each is a piece.
fn woven_seat(w: f32, thread: Vec3) -> Vec<Part> {
    (0..4).map(|s| {
        let turn = Mat4::from_rotation_y(s as f32 * PI * 0.5);
        let mut own = Buf::default();
        const N: usize = 7;
        for k in 0..N {
            // Cords parallel to the edge, shorter towards the middle.
            let t = (k as f32 + 0.5) / N as f32;
            let (x, z) = (w * (1.0 - t) + 0.004, w * (1.0 - t));
            own.tint = STRAW.lerp(thread, if k == 2 || k == 3 { 0.75 } else { 0.0 }) * (0.88 + 0.16 * hash(k as i32, s, 37));
            let y = SEAT - 0.012 - 0.010 * (t * PI * 0.5).sin();
            own.tube(&[vec3(-x, y, z), vec3(0.0, y - 0.003, z), vec3(x, y, z)], w / N as f32 * 0.56, w / N as f32 * 0.56, 6);
        }
        own.tint = PLANK * 0.8;
        own.tube(&[vec3(-w, SEAT - 0.016, w), vec3(w, SEAT - 0.016, w)], 0.014, 0.014, 7);
        own.tint = Vec3::ONE;
        let mut g = Buf::default();
        g.append(&own, turn);
        one(Mat::Ware, g).into()
    }).collect()
}

fn chair(v: usize) -> Draft {
    let w = 0.20;
    let tone = [PLANK * vec3(0.92, 0.84, 0.78), TEAL.lerp(PLANK, 0.25), OXBLOOD.lerp(PLANK, 0.2)][v];
    let mut pieces: Vec<Part> = vec![];
    let lean = |y: f32| -w - 0.05 * ((y - SEAT) / (BACK - SEAT)).max(0.0);
    for (k, x) in [-w, w].into_iter().enumerate() {
        let mut m = Model::new();
        bar(&mut m, vec3(x, 0.0, w), vec3(x, SEAT - 0.02, w), vec2(0.019, 0.019), k as i32, tone);
        pieces.push(m.into());
        let mut m = Model::new();
        bar(&mut m, vec3(x, 0.0, -w), vec3(x, SEAT, -w), vec2(0.019, 0.019), 10 + k as i32, tone);
        bar(&mut m, vec3(x, SEAT - 0.01, lean(SEAT)), vec3(x, BACK, lean(BACK)), vec2(0.018, 0.018), 12 + k as i32, tone);
        // A turned knob on top.
        let g = buf(&mut m, Mat::Ware);
        g.tint = tone * 1.06;
        g.lathe(Frame3::at(vec3(x, BACK - 0.004, lean(BACK))), &[(0.012, 0.0), (0.020, 0.012), (0.021, 0.022), (0.012, 0.036), (0.0, 0.040)], 10, true);
        g.tint = Vec3::ONE;
        pieces.push(m.into());
        // Rungs at the sides, and one in front and behind.
        let mut m = Model::new();
        let g = buf(&mut m, Mat::Ware);
        g.tint = tone * 0.86;
        g.tube(&[vec3(x, 0.17, -w), vec3(x, 0.17, w)], 0.0105, 0.0105, 7);
        let z = [-w, w][k];
        g.tube(&[vec3(-w, 0.25, z), vec3(w, 0.25, z)], 0.0105, 0.0105, 7);
        g.tint = Vec3::ONE;
        pieces.push(m.into());
    }
    for (k, y) in [0.58, 0.69, 0.80].into_iter().enumerate() {
        let mut m = Model::new();
        let own = buf(&mut m, Mat::Wood);
        // Slats bend with a back.
        let tall = if k == 2 { 0.042 } else { 0.03 };
        let mut g = Buf { uv_scale: 1.0, ..Default::default() };
        g.tint = tone * (1.0 + 0.05 * k as f32);
        let bow = |x: f32| lean(y) - 0.03 * (1.0 - (x / w) * (x / w));
        for i in 0..6 {
            let (a, b) = (-w + w / 3.0 * i as f32, -w + w / 3.0 * (i + 1) as f32);
            let (pa, pb) = (vec3(a, 0.0, bow(a)), vec3(b, 0.0, bow(b)));
            let crown = |x: f32| if k == 2 { 0.026 * (x / w * PI * 0.5).cos() } else { 0.0 };
            let n = (pb - pa).cross(Vec3::Y).normalize();
            let n = if n.z < 0.0 { -n } else { n };
            for (s, t) in [(n, 0.008), (-n, 0.008)] {
                g.quad(quad_for([pa + s * t - Vec3::Y * tall, pb + s * t - Vec3::Y * tall, pb + s * t + Vec3::Y * (tall + crown(b)), pa + s * t + Vec3::Y * (tall + crown(a))], s), s, [[0.0; 2]; 4], [1.0; 4]);
            }
            let top = [pa + n * 0.008 + Vec3::Y * (tall + crown(a)), pb + n * 0.008 + Vec3::Y * (tall + crown(b)), pb - n * 0.008 + Vec3::Y * (tall + crown(b)), pa - n * 0.008 + Vec3::Y * (tall + crown(a))];
            g.quad(quad_for(top, Vec3::Y), Vec3::Y, [[0.0; 2]; 4], [1.1; 4]);
            let low = top.map(|p| p.with_y(-tall));
            g.quad(quad_for(low, Vec3::NEG_Y), Vec3::NEG_Y, [[0.0; 2]; 4], [0.7; 4]);
        }
        grain(&mut g, 0, 0, 41 + k as i32);
        own.append(&g, Mat4::from_translation(Vec3::Y * y));
        pieces.push(m.into());
    }
    pieces.extend(woven_seat(w - 0.006, [INDIGO, OXBLOOD, TEAL][v]));
    Draft { stuff: Stuff::Wood, core: Model::new(), pieces, half: vec3(w, BACK * 0.5, w) }
}
/// The corners in the order that faces `n`.
fn quad_for(q: [Vec3; 4], n: Vec3) -> [Vec3; 4] {
    if (q[1] - q[0]).cross(q[2] - q[0]).dot(n) > 0.0 { q } else { [q[0], q[3], q[2], q[1]] }
}

fn small_box(v: usize) -> Draft {
    let h = BOXES[v];
    let tone = [PLANK, TEAL.lerp(PLANK, 0.35), PLANK * vec3(0.82, 0.7, 0.62)][v];
    let mut core = Model::new();
    let g = buf(&mut core, Mat::Wood);
    g.tint = PLANK * 0.28;
    g.bevel_box(Frame3::at(Vec3::Y * h.y), h - 0.022, 0.006);
    g.tint = Vec3::ONE;
    let mut pieces: Vec<Part> = vec![];
    for side in 0..4 {
        let (wide, deep) = if side % 2 == 0 { (h.x, h.z) } else { (h.z, h.x) };
        let turn = Mat4::from_rotation_y(side as f32 * PI * 0.5);
        for k in 0..2 {
            let mut g = Buf { uv_scale: 1.0, ..Default::default() };
            let y = h.y * (k as f32 + 0.5);
            board(&mut g, vec3(0.0, y, deep - 0.011), vec3(wide - if side % 2 == 0 { 0.002 } else { 0.024 }, h.y * 0.5 - 0.004, 0.010), side * 7 + k + v as i32 * 40, tone);
            let mut m = Model::new();
            buf(&mut m, Mat::Wood).append(&g, turn);
            if side % 2 == 0 {
                let mut g = Model::new();
                for x in [-1.0, 1.0] {
                    nail(&mut g, vec3(x * (wide - 0.022), y, deep), Vec3::Z);
                }
                buf(&mut m, Mat::Ware).append(&g[&Mat::Ware], turn);
            }
            pieces.push(m.into());
        }
    }
    for k in 0..2 {
        let mut m = Model::new();
        let z = (k as f32 - 0.5) * h.z;
        board(buf(&mut m, Mat::Wood), vec3(0.0, h.y * 2.0 - 0.009, z), vec3(h.x + 0.004, 0.010, h.z * 0.5 - 0.002), 81 + k + v as i32 * 9, tone * 1.05);
        pieces.push(m.into());
    }
    // A strap of iron, a cord or two painted bands hold it together.
    let mut m = Model::new();
    let g = buf(&mut m, Mat::Ware);
    for x in [-0.55, 0.55] {
        let (x, r, c) = match v {
            0 => (x * h.x, vec2(0.014, 0.003), IRON),
            1 => (x * h.x * 1.15, vec2(0.022, 0.0025), OCHRE),
            _ => (x * h.x, vec2(0.007, 0.007), STRAW * 0.92),
        };
        g.tint = c;
        let (y, z) = (h.y + 0.001, h.z + 0.001);
        for (at, half) in [(vec3(x, y * 2.0, 0.0), vec3(r.x, r.y, z + r.y)), (vec3(x, y, z), vec3(r.x, y + r.y, r.y)), (vec3(x, y, -z), vec3(r.x, y + r.y, r.y))] {
            g.bevel_box(Frame3::at(at), half, r.y * 0.6);
        }
    }
    g.tint = Vec3::ONE;
    pieces.push(m.into());
    Draft { stuff: Stuff::Wood, core, pieces, half: h }
}

fn ball(v: usize) -> Draft {
    let c: [&[Vec3]; 3] = [&[OXBLOOD, CREAM, OCHRE, CREAM], &[TEAL, CREAM], &[INDIGO, OCHRE, CREAM]];
    let mut g = Buf::default();
    gores(&mut g, BALL, 1.0, [8, 8, 9][v], c[v], 0.0);
    // Caps where the gores meet.
    g.tint = c[v][0] * 0.8;
    for (y, turn) in [(BALL * 2.0 - 0.004, 0.0), (0.004, PI)] {
        g.lathe(Frame3 { at: Vec3::Y * y, rot: Quat::from_rotation_x(turn) }, &[(0.034, -0.002), (0.028, 0.0035), (0.0, 0.0055)], 12, true);
    }
    g.tint = Vec3::ONE;
    solid(one(Mat::Ware, g), Vec3::splat(BALL * 0.9))
}

fn melon(v: usize) -> Draft {
    let (r, tall, n, a, b, flesh) = MELONS[v];
    let mut g = Buf::default();
    gores(&mut g, r, tall, n, &[a, b], if v == 1 { 0.16 } else { 0.0 });
    let pieces = shards(Mat::Ware, &g, 7, 0.026, flesh);
    let mut core = one(Mat::Ware, g);
    let g = buf(&mut core, Mat::Ware);
    let top = r * tall * 2.0;
    g.tint = LEAF * 0.8;
    g.tube(&[vec3(0.0, top - 0.012, 0.0), vec3(0.006, top + 0.02, 0.0), vec3(0.026, top + 0.034, 0.01)], 0.011, 0.007, 6);
    g.tint = Vec3::ONE;
    let mut pieces = pieces;
    for k in 0..4 {
        let a = k as f32 * 2.4;
        pieces.push(Part { shown: false, ..rolling(fruit(vec3(a.sin() * 0.05, r + 0.03 * k as f32 - 0.05, a.cos() * 0.05), 0.034, 0.8, flesh, 0.4)) });
    }
    Draft { stuff: Stuff::Pulp, core, pieces, half: vec3(r * 0.9, r * tall, r * 0.9) }
}

fn plank(v: usize) -> Draft {
    let mut m = Model::new();
    if v < 2 {
        let h = PLANKS[v];
        board(buf(&mut m, Mat::Wood), Vec3::Y * h.y, h, 17 + v as i32, [PLANK, PLANK * vec3(0.78, 0.72, 0.70)][v]);
        // Nails that held something once, and a band of old paint.
        for (x, y) in [(-0.5, 0.06), (0.45, 0.075), (-0.4, 0.94), (0.5, 0.92)] {
            nail(&mut m, vec3(x * h.x, y * h.y * 2.0, h.z + 0.003), Vec3::Z);
        }
        if v == 1 {
            let g = buf(&mut m, Mat::Ware);
            g.tint = TEAL * 0.95;
            g.bevel_box(Frame3::at(vec3(0.0, h.y * 1.5, 0.0)), vec3(h.x + 0.006, 0.09, h.z + 0.006), 0.004);
            g.tint = Vec3::ONE;
        }
        return solid(m, h);
    }
    let g = buf(&mut m, Mat::Wood);
    g.tint = PLANK * vec3(0.92, 0.84, 0.76);
    g.lathe(Frame3::at(Vec3::ZERO), &[(0.0, 0.0), (0.018, 0.002), (0.022, 0.03), (0.018, 0.13), (0.023, 0.16), (0.024, 0.9), (0.021, OAR - 0.5), (0.014, OAR - 0.1), (0.0, OAR - 0.06)], 10, true);
    grain(g, 0, 1, 5);
    // The blade, thin towards its edges.
    let first = g.verts.len();
    let wide = |t: f32| 0.022 + 0.052 * (t * 1.9).min(1.0).powf(0.7) * (1.0 - ((t - 0.9) * 10.0).max(0.0).powi(2) * 0.45);
    for side in [1.0, -1.0] {
        g.surface(6, 10, |u, t| {
            let x = (u * 2.0 - 1.0) * wide(t) * side;
            vec3(x, OAR - 0.52 + 0.52 * t, side * (0.004 + 0.012 * (1.0 - (u * 2.0 - 1.0).powi(2)) * (1.0 - t * 0.5)))
        });
    }
    grain(g, first, 1, 6);
    g.tint = Vec3::ONE;
    let g = buf(&mut m, Mat::Ware);
    g.tint = OXBLOOD;
    for side in [1.0, -1.0] {
        g.surface(6, 3, |u, t| {
            let t = 0.62 + 0.16 * t;
            let x = (u * 2.0 - 1.0) * (wide(t) + 0.001) * side;
            vec3(x, OAR - 0.52 + 0.52 * t, side * (0.0065 + 0.012 * (1.0 - (u * 2.0 - 1.0).powi(2)) * (1.0 - t * 0.5)))
        });
    }
    g.tint = STRAW * 0.8;
    g.lathe(Frame3::at(Vec3::Y * 0.72), &[(0.024, 0.0), (0.029, 0.008), (0.029, 0.10), (0.024, 0.108)], 10, false);
    g.tint = Vec3::ONE;
    solid(m, vec3(0.06, OAR * 0.5, 0.02))
}

fn skull() -> Draft {
    let mut g = Buf::default();
    g.tint = BONE;
    // The vault, longer than wide, over the cheeks and the jaw.
    let vault = Frame3 { at: vec3(0.0, 0.125, -0.012), rot: Quat::IDENTITY };
    g.surface(18, 12, |u, v| {
        let (a, b) = (u * TAU, v * PI);
        let d = vec3(a.sin() * b.sin(), -b.cos(), a.cos() * b.sin());
        let brow = 1.0 + 0.06 * (-((d.y - 0.05) / 0.22).powi(2)).exp() * d.z.max(0.0);
        vault.p(d * vec3(0.074, 0.080, 0.094) * brow)
    });
    let face = |g: &mut Buf, at: Vec3, half: Vec3, tilt: f32| g.bevel_box(Frame3 { at, rot: Quat::from_rotation_x(tilt) }, half, 0.018);
    face(&mut g, vec3(0.0, 0.078, 0.050), vec3(0.046, 0.034, 0.032), 0.12);
    g.tint = BONE * 0.94;
    for x in [-1.0, 1.0] {
        g.tube(&[vec3(x * 0.040, 0.086, 0.066), vec3(x * 0.066, 0.088, 0.040), vec3(x * 0.070, 0.092, 0.0)], 0.010, 0.008, 7);
        g.tube(&[vec3(x * 0.060, 0.080, -0.006), vec3(x * 0.055, 0.032, 0.006), vec3(x * 0.034, 0.016, 0.060), vec3(0.0, 0.014, 0.078)], 0.011, 0.012, 7);
    }
    // Teeth.
    g.tint = CREAM * 1.04;
    for k in 0..8 {
        let a = (k as f32 - 3.5) * 0.26;
        for y in [0.047, 0.031] {
            g.bevel_box(Frame3::yaw(vec3(a.sin() * 0.040, y, 0.042 + a.cos() * 0.040), a), vec3(0.0044, 0.0075, 0.004), 0.002);
        }
    }
    g.tint = SOOT * 0.42;
    for x in [-1.0, 1.0] {
        let f = Frame3 { at: vec3(x * 0.029, 0.112, 0.0765), rot: Quat::from_rotation_y(x * 0.28) * Quat::from_rotation_x(PI * 0.5 - 0.08) };
        g.lathe(f, &[(0.021, -0.006), (0.019, 0.004), (0.0, 0.005)], 12, true);
    }
    g.bevel_box(Frame3 { at: vec3(0.0, 0.086, 0.082), rot: Quat::from_rotation_z(PI * 0.25) }, vec3(0.008, 0.008, 0.004), 0.002);
    g.tint = Vec3::ONE;
    solid(one(Mat::Ware, g), vec3(0.06, 0.09, 0.07))
}
fn bone() -> Draft {
    let mut g = Buf::default();
    g.tint = BONE;
    let line: Vec<Vec3> = (0..=8).map(|k| {
        let t = k as f32 / 8.0;
        vec3((t - 0.5) * 0.36, 0.032 + 0.008 * (t * PI).sin(), 0.006 * (t * TAU).sin())
    }).collect();
    g.tube(&line, 0.0165, 0.0145, 9);
    for (x, s) in [(-0.185, 1.0), (0.185, 0.9)] {
        for z in [-0.017, 0.017] {
            g.surface(10, 7, |u, v| {
                let (a, b) = (u * TAU, v * PI);
                vec3(x, 0.032, z * s) + vec3(a.sin() * b.sin() * 0.026, -b.cos() * 0.025, a.cos() * b.sin() * 0.023) * s
            });
        }
    }
    g.tint = Vec3::ONE;
    solid(one(Mat::Ware, g), vec3(0.18, 0.03, 0.03))
}

fn helmet(v: usize) -> Draft {
    let mut g = Buf::default();
    let c = [STEEL, BRONZE][v];
    g.ground_shade = 0.15;
    g.tint = c;
    // A dome over a brim that dips at the sides.
    let dome: &[(f32, f32)] = &[(0.112, 0.03), (0.114, 0.07), (0.106, 0.115), (0.085, 0.16), (0.048, 0.188), (0.0, 0.196)];
    g.lathe(Frame3::at(Vec3::ZERO), dome, 24, true);
    let brim = |r: f32, a: f32, y: f32| vec3(a.sin() * r, y + 0.026 * (a * 2.0).cos() * (r - 0.11) / 0.05, a.cos() * r);
    for (up, c2) in [(1.0, 1.0), (-1.0, 0.5)] {
        g.tint = c * c2;
        g.surface(28, 3, |u, w| {
            let w = if up > 0.0 { 1.0 - w } else { w };
            brim(0.108 + 0.052 * w, u * TAU, 0.034 - 0.010 * w - if up > 0.0 { 0.0 } else { 0.006 })
        });
    }
    g.tint = c * 0.35;
    g.lathe(Frame3::at(Vec3::ZERO), &[(0.0, 0.186), (0.078, 0.155), (0.104, 0.07), (0.106, 0.026)], 20, true);
    g.ground_shade = 0.0;
    // The comb, and a painted band with rivets.
    g.tint = [c * 1.1, OXBLOOD][v];
    let comb: Vec<Vec3> = (0..=10).map(|k| {
        let a = (k as f32 / 10.0 - 0.5) * 2.5;
        vec3(0.0, 0.085 + 0.118 * a.cos(), 0.118 * a.sin())
    }).collect();
    for w in comb.windows(2) {
        let (mid, way) = ((w[0] + w[1]) * 0.5, w[1] - w[0]);
        g.bevel_box(Frame3 { at: mid, rot: Quat::from_rotation_arc(Vec3::Z, way.normalize()) }, vec3(0.006, 0.016 + 0.01 * v as f32, way.length() * 0.54), 0.003);
    }
    g.tint = [TEAL, INDIGO][v];
    g.lathe(Frame3::at(Vec3::ZERO), &[(0.1135, 0.048), (0.1165, 0.052), (0.1165, 0.066), (0.1145, 0.070)], 24, false);
    let mut m = one(Mat::Ware, g);
    for k in 0..10 {
        let a = (k as f32 + 0.5) / 10.0 * TAU;
        let d = vec3(a.sin(), 0.0, a.cos());
        nail(&mut m, d * 0.114 + Vec3::Y * 0.059, d);
    }
    solid(m, vec3(0.13, 0.1, 0.13))
}

/// A round shield on its edge, its face towards +Z.
fn shield(v: usize) -> Draft {
    let mut m = Model::new();
    let r = SHIELD;
    let face = Frame3 { at: Vec3::Y * r, rot: Quat::from_rotation_x(PI * 0.5) };
    let g = buf(&mut m, Mat::Ware);
    // The axis of the lathe points out of the face. Rings of paint on a slightly domed board.
    let dome = |q: f32| 0.016 + 0.030 * (1.0 - (q / r).powi(2));
    let bands: &[(f32, f32, Vec3)] = [
        &[(0.0, 0.10, OXBLOOD), (0.10, 0.118, CREAM), (0.118, 0.24, OCHRE), (0.24, 0.255, CREAM), (0.255, 0.325, OXBLOOD)][..],
        &[(0.0, 0.10, TEAL), (0.10, 0.116, CREAM), (0.116, 0.21, INDIGO), (0.21, 0.225, CREAM), (0.225, 0.325, TEAL)][..],
    ][v];
    for (a, b, c) in bands {
        g.tint = *c;
        g.lathe(face, &[(*b, dome(*b)), (*a, dome(*a))], 32, true);
    }
    // Rays of the sun between the rings.
    g.tint = [CREAM, OCHRE][v];
    let at = |a: f32, q: f32| face.p(vec3(a.sin() * q, dome(q) + 0.0025, a.cos() * q));
    for k in 0..12 {
        let a = k as f32 / 12.0 * TAU;
        let (lo, hi) = [(0.124, 0.232), (0.122, 0.204)][v];
        let q = [at(a - 0.14, lo), at(a + 0.14, lo), at(a, hi)];
        let id = q.map(|p| g.vert(p, Vec3::Z, [0.0; 2], Vec3::ONE, 0.0));
        if (q[1] - q[0]).cross(q[2] - q[0]).z > 0.0 { g.tri(id[0], id[1], id[2]) } else { g.tri(id[0], id[2], id[1]) }
    }
    g.tint = IRON * 1.2;
    g.lathe(face, &[(r - 0.022, 0.02), (r - 0.02, 0.026), (r - 0.004, 0.024), (r, 0.016), (r, -0.012), (r - 0.006, -0.018), (r - 0.022, -0.018)], 32, false);
    g.lathe(face, &[(0.075, 0.040), (0.072, 0.052), (0.055, 0.056), (0.045, 0.078), (0.02, 0.094), (0.0, 0.097)], 20, true);
    g.tint = Vec3::ONE;
    for k in 0..12 {
        let a = (k as f32 + 0.5) / 12.0 * TAU;
        nail(&mut m, face.p(vec3(a.sin() * (r - 0.013), 0.025, a.cos() * (r - 0.013))), Vec3::Z);
    }
    // The back: boards, and a grip.
    let g = buf(&mut m, Mat::Wood);
    for k in -2..3 {
        let x = k as f32 * 0.128;
        let z = ((r - 0.014f32).powi(2) - (x.abs() + 0.05).powi(2)).max(0.003).sqrt();
        board(g, vec3(x, r, -0.004), vec3(0.0625, z, 0.008), 90 + k, PLANK * 0.8);
    }
    let g = buf(&mut m, Mat::Ware);
    g.tint = UMBER * 0.7;
    g.tube(&[vec3(0.0, r - 0.1, -0.014), vec3(0.0, r - 0.07, -0.045), vec3(0.0, r + 0.07, -0.045), vec3(0.0, r + 0.1, -0.014)], 0.011, 0.011, 7);
    g.tint = Vec3::ONE;
    solid(m, vec3(r * 0.9, r, 0.03))
}

/// A cog of some clockwork on its edge.
fn cog(v: usize) -> Draft {
    let mut g = Buf::default();
    let c = [BRONZE, STEEL * 0.9][v];
    let (r, t) = (COG, 0.022);
    let face = Frame3 { at: Vec3::Y * r, rot: Quat::from_rotation_x(PI * 0.5) };
    let n = [14, 12][v];
    g.tint = c * 0.95;
    // Rim, hub and spokes.
    g.lathe(face, &[(r * 0.66, -t), (r * 0.84, -t), (r * 0.84, t), (r * 0.66, t), (r * 0.66, -t)], 32, false);
    g.tint = c * 1.05;
    g.lathe(face, &[(0.028, -t * 1.5), (0.058, -t * 1.5), (0.062, -t * 1.2), (0.062, t * 1.2), (0.058, t * 1.5), (0.028, t * 1.5), (0.028, -t * 1.5)], 20, false);
    g.tint = c * 0.9;
    for k in 0..5 {
        let a = k as f32 / 5.0 * TAU;
        g.bevel_box(Frame3 { at: face.at + vec3(a.sin(), a.cos(), 0.0) * (r * 0.44), rot: Quat::from_rotation_z(-a) }, vec3(0.016, r * 0.25, t * 0.6), 0.005);
    }
    for k in 0..n {
        // One is missing: that is why it lies here.
        if k == 3 { continue }
        let a = k as f32 / n as f32 * TAU;
        g.tint = c * (0.92 + 0.14 * hash(k as i32, v as i32, 61));
        g.bevel_box(Frame3 { at: face.at + vec3(a.sin(), a.cos(), 0.0) * (r * 0.90), rot: Quat::from_rotation_z(-a) }, vec3(0.020, r * 0.10, t * 0.92), 0.006);
    }
    // Verdigris in the angles.
    g.tint = TEAL.lerp(c, 0.35);
    g.lathe(face, &[(r * 0.70, t + 0.001), (r * 0.76, t + 0.0015), (r * 0.80, t + 0.001)], 32, false);
    g.lathe(face, &[(r * 0.80, -t - 0.001), (r * 0.76, -t - 0.0015), (r * 0.70, -t - 0.001)], 32, false);
    g.tint = Vec3::ONE;
    solid(one(Mat::Ware, g), vec3(r * 0.9, r, t))
}

fn pan() -> Draft {
    let mut g = Buf::default();
    g.ground_shade = 0.35;
    g.tint = COPPER;
    g.lathe(Frame3::at(Vec3::ZERO), &[(0.0, 0.0), (0.09, 0.002), (0.135, 0.022), (0.160, 0.06), (0.162, 0.10), (0.150, 0.145), (0.148, 0.16), (0.166, 0.168), (0.166, 0.174), (0.150, 0.176)], 28, true);
    g.ground_shade = 0.0;
    g.tint = COPPER * 0.38;
    g.lathe(Frame3::at(Vec3::ZERO), &[(0.150, 0.176), (0.140, 0.15), (0.150, 0.09), (0.120, 0.03), (0.0, 0.02)], 24, true);
    g.tint = BRONZE * 1.1;
    for s in [-1.0, 1.0] {
        let line: Vec<Vec3> = (0..=8).map(|k| {
            let a = PI * k as f32 / 8.0;
            vec3(s * (0.150 + 0.052 * a.sin()), 0.135 + 0.014 * a.sin(), a.cos() * 0.046)
        }).collect();
        g.tube(&line, 0.0075, 0.0075, 7);
    }
    g.tint = COPPER * 1.25;
    g.lathe(Frame3::at(Vec3::ZERO), &[(0.1625, 0.070), (0.1660, 0.074), (0.1660, 0.082), (0.1632, 0.086)], 28, false);
    g.tint = Vec3::ONE;
    solid(one(Mat::Ware, g), vec3(0.145, 0.087, 0.145))
}

fn sack(v: usize) -> Draft {
    let mut g = Buf::default();
    let cloth = [LINEN, LINEN * vec3(0.86, 0.80, 0.74), STRAW * vec3(0.9, 0.92, 0.96)][v];
    let line = |t: f32| {
        // It bulges over its foot and narrows to the knot.
        let y = 0.50 * t;
        let r = 0.205 * ((t * 5.5).min(1.0)).sqrt() * (1.0 - 0.12 * t) * (1.0 - ((t - 0.55).max(0.0) / 0.45).powi(2) * 0.84);
        (r.max(0.002), y)
    };
    let folds = move |u: f32, t: f32| {
        let pull = ((t - 0.45).max(0.0) / 0.55).powi(2);
        1.0 + 0.035 * (u * TAU * 3.0 + v as f32).sin() * (1.0 - pull) + pull * 0.13 * (u * TAU * 11.0).sin()
    };
    // Broad stripes woven in.
    for (a, b, c) in [(0.0, 0.34, cloth), (0.34, 0.40, cloth.lerp([OXBLOOD, INDIGO, TEAL][v], 0.75)), (0.40, 0.44, cloth), (0.44, 0.50, cloth.lerp([OXBLOOD, INDIGO, TEAL][v], 0.75)), (0.50, 1.0, cloth)] {
        g.tint = c;
        turned(&mut g, Frame3::at(Vec3::ZERO), 33, if b - a > 0.2 { 9 } else { 2 }, 0.0, 1.0, &|t| line(a + (b - a) * t), &|u, t| folds(u, a + (b - a) * t));
    }
    g.tint = cloth * 0.5;
    g.lathe(Frame3::at(Vec3::ZERO), &[(0.0, 0.001), (0.05, 0.001)], 12, false);
    // The mouth above the knot, and the loop it hangs from.
    g.tint = cloth * 1.05;
    turned(&mut g, Frame3::at(Vec3::Y * 0.495), 33, 3, 0.0, 1.0, &|t| (0.034 + 0.040 * t, 0.055 * t), &|u, t| 1.0 + 0.22 * t * (u * TAU * 7.0).sin());
    g.tint = cloth * 0.45;
    turned(&mut g, Frame3::at(Vec3::Y * 0.495), 22, 2, 0.0, 1.0, &|t| (0.070 * (1.0 - t) + 0.001, 0.053 - 0.03 * t), &|_, _| 1.0);
    g.tint = STRAW * 0.72;
    for k in 0..3 {
        g.lathe(Frame3::at(Vec3::Y * (0.484 + 0.011 * k as f32)), &[(0.030, -0.006), (0.042, 0.0), (0.030, 0.006)], 12, true);
    }
    let loop_: Vec<Vec3> = (0..=12).map(|k| {
        let a = k as f32 / 12.0 * TAU;
        vec3(0.026 * a.sin(), 0.545 - 0.055 * a.cos(), 0.0)
    }).collect();
    g.tube(&loop_, 0.0065, 0.0065, 6);
    g.tint = Vec3::ONE;
    solid(one(Mat::Ware, g), vec3(0.18, 0.25, 0.18))
}

fn bell() -> Draft {
    let mut g = Buf::default();
    g.ground_shade = 0.12;
    g.tint = BRONZE;
    g.lathe(Frame3::at(Vec3::ZERO), &[(0.136, 0.0), (0.150, 0.004), (0.148, 0.018), (0.120, 0.055), (0.100, 0.10), (0.092, 0.155), (0.084, 0.195), (0.060, 0.226), (0.030, 0.238), (0.0, 0.240)], 30, true);
    g.ground_shade = 0.0;
    g.tint = BRONZE * 0.34;
    g.lathe(Frame3::at(Vec3::ZERO), &[(0.0, 0.215), (0.060, 0.20), (0.080, 0.12), (0.112, 0.045), (0.136, 0.0)], 24, true);
    g.tint = BRONZE * 1.2;
    for (y, r) in [(0.034, 0.1375), (0.128, 0.0975), (0.140, 0.0955)] {
        g.lathe(Frame3::at(Vec3::Y * y), &[(r - 0.004, -0.005), (r, 0.0), (r - 0.005, 0.005)], 30, true);
    }
    // Small suns around the waist.
    g.tint = TEAL.lerp(BRONZE, 0.3);
    for k in 0..8 {
        let a = k as f32 / 8.0 * TAU;
        let d = vec3(a.sin(), 0.16, a.cos()).normalize();
        g.lathe(Frame3 { at: vec3(a.sin() * 0.1055, 0.088, a.cos() * 0.1055), rot: Quat::from_rotation_arc(Vec3::Y, d) }, &[(0.014, -0.002), (0.010, 0.003), (0.0, 0.0045)], 8, true);
    }
    g.tint = IRON;
    g.tube(&[vec3(0.0, 0.21, 0.0), vec3(0.004, 0.02, 0.0)], 0.006, 0.006, 6);
    g.lathe(Frame3::at(vec3(0.004, -0.018, 0.0)), &[(0.0, 0.0), (0.019, 0.010), (0.022, 0.024), (0.010, 0.042), (0.0, 0.046)], 10, true);
    g.tint = BRONZE * 0.9;
    let crown: Vec<Vec3> = (0..=10).map(|k| {
        let a = k as f32 / 10.0 * TAU;
        vec3(0.022 * a.sin(), 0.268 - 0.032 * a.cos(), 0.0)
    }).collect();
    g.tube(&crown, 0.0085, 0.0085, 7);
    g.tint = Vec3::ONE;
    solid(one(Mat::Ware, g), vec3(0.12, 0.12, 0.12))
}

fn sign(v: usize) -> Draft {
    let h = SIGN;
    let mut m = Model::new();
    let g = buf(&mut m, Mat::Wood);
    let ground = [TEAL, INDIGO, OXBLOOD][v].lerp(PLANK, 0.18);
    for k in 0..3 {
        board(g, Vec3::Y * (h.y * 2.0 / 3.0 * (k as f32 + 0.5)), vec3(h.x - 0.012 * (k % 2) as f32, h.y / 3.0 - 0.003, h.z * 0.72), 130 + k + v as i32 * 5, ground);
    }
    // Battens hold the boards and carry the eyes for the chain.
    for x in [-1.0, 1.0] {
        board(g, vec3(x * (h.x - 0.05), h.y, 0.0), vec3(0.020, h.y + 0.012, h.z), 140 + x as i32, PLANK * 0.72);
    }
    let g = buf(&mut m, Mat::Ware);
    g.tint = IRON;
    for x in [-1.0, 1.0] {
        let ring: Vec<Vec3> = (0..=10).map(|k| {
            let a = k as f32 / 10.0 * TAU;
            vec3(x * (h.x - 0.05), h.y * 2.0 + 0.024 - 0.015 * a.cos(), 0.015 * a.sin())
        }).collect();
        g.tube(&ring, 0.0042, 0.0042, 6);
    }
    // What is sold here, on both sides: a jar, a fish or a loaf with the sun on it.
    let z = h.z * 0.72 + 0.0045;
    let mut flat = |ring: &[Vec2], c: Vec3, up: f32| {
        for s in [1.0, -1.0] {
            g.tint = c;
            let mid = ring.iter().sum::<Vec2>() / ring.len() as f32;
            let p = |q: Vec2| vec3(q.x, h.y + q.y, s * (z + up));
            let c = g.vert(p(mid), Vec3::Z * s, [0.0; 2], Vec3::ONE, 0.0);
            let ids: Vec<u32> = ring.iter().map(|q| g.vert(p(*q), Vec3::Z * s, [0.0; 2], Vec3::ONE, 0.0)).collect();
            for k in 0..ids.len() {
                let (a, b) = (ids[k], ids[(k + 1) % ids.len()]);
                let out = (ring[k] - mid).perp_dot(ring[(k + 1) % ids.len()] - mid) * s > 0.0;
                if out { g.tri(c, a, b) } else { g.tri(c, b, a) }
            }
        }
    };
    let round = |at: Vec2, r: Vec2, n: usize| -> Vec<Vec2> { (0..n).map(|k| at + Vec2::from_angle(k as f32 / n as f32 * TAU) * r).collect() };
    match v {
        0 => {
            let half: Vec<Vec2> = [(0.05, -0.14), (0.095, -0.08), (0.11, 0.0), (0.085, 0.065), (0.045, 0.10), (0.045, 0.125), (0.065, 0.145)].map(|(x, y)| vec2(x, y)).to_vec();
            let all: Vec<Vec2> = half.iter().copied().chain(half.iter().rev().map(|p| vec2(-p.x, p.y))).collect();
            flat(&all, CREAM, 0.0);
            flat(&[vec2(-0.104, -0.02), vec2(0.104, -0.02), vec2(0.109, 0.02), vec2(-0.109, 0.02)], OXBLOOD, 0.0015);
        }
        1 => {
            flat(&round(vec2(0.03, 0.0), vec2(0.15, 0.065), 22), CREAM, 0.0);
            flat(&[vec2(-0.09, 0.0), vec2(-0.19, 0.07), vec2(-0.16, 0.0), vec2(-0.19, -0.07)], CREAM, 0.0008);
            flat(&round(vec2(0.115, 0.014), Vec2::splat(0.012), 10), SOOT, 0.0016);
            for k in 0..3 {
                flat(&[vec2(0.06 - 0.05 * k as f32, 0.035), vec2(0.068 - 0.05 * k as f32, 0.035), vec2(0.048 - 0.05 * k as f32, -0.035), vec2(0.040 - 0.05 * k as f32, -0.035)], TEAL, 0.0016);
            }
        }
        _ => {
            flat(&round(Vec2::ZERO, Vec2::splat(0.062), 24), OCHRE, 0.0016);
            for k in 0..12 {
                let d = |a: f32, r: f32| Vec2::from_angle(a / 12.0 * TAU) * r;
                let k = k as f32;
                flat(&[d(k + 0.14, 0.076), d(k + 0.86, 0.076), d(k + 0.5, 0.128)], OCHRE, 0.0);
            }
        }
    }
    g.tint = Vec3::ONE;
    solid(m, h)
}

/// Parts of the dummy. The trunk stands on its foot, the head on its neck, and the limbs hang down from where they are sewn on.
fn doll(part: u8) -> Draft {
    let mut g = Buf::default();
    let seam = |g: &mut Buf, line: &[Vec3]| {
        g.tint = UMBER * 0.8;
        g.tube(line, 0.0035, 0.0035, 4);
        g.tint = Vec3::ONE;
    };
    match part {
        0 => {
            let line = |t: f32| {
                let y = TRUNK * t;
                let r = [(0.0, 0.03), (0.05, 0.105), (0.18, 0.148), (0.38, 0.136), (0.62, 0.155), (0.82, 0.165), (0.93, 0.115), (1.0, 0.045)];
                let k = r.iter().rposition(|p| p.0 <= t).unwrap_or(0).min(r.len() - 2);
                let s = ((t - r[k].0) / (r[k + 1].0 - r[k].0)).clamp(0.0, 1.0);
                (r[k].1 + (r[k + 1].1 - r[k].1) * (s * s * (3.0 - 2.0 * s)), y)
            };
            let wide = |u: f32, t: f32| {
                let a = u * TAU;
                // Broader than deep, and stuffed unevenly.
                (1.0 + 0.20 * (a.sin().abs() - 0.5)) * (1.0 + 0.02 * (a * 5.0 + t * 9.0).sin())
            };
            g.tint = LINEN;
            turned(&mut g, Frame3::at(Vec3::ZERO), 26, 22, 0.0, 1.0, &line, &wide);
            // Painted rings to aim at.
            for (r, c, up) in [(0.105, OXBLOOD, 0.004), (0.078, CREAM, 0.0055), (0.050, OXBLOOD, 0.007), (0.022, CREAM, 0.0085)] {
                g.tint = c;
                let on = |q: Vec2| {
                    let y = TRUNK * 0.60 + q.y;
                    let (w, _) = line(y / TRUNK);
                    let a = (q.x / w).asin();
                    let r = w * wide(a / TAU, y / TRUNK) + up;
                    vec3(a.sin() * r, y, a.cos() * r)
                };
                let c = g.vert(on(Vec2::ZERO), Vec3::Z, [0.0; 2], Vec3::ONE, 0.0);
                let mut last = None;
                for k in 0..=20 {
                    let q = Vec2::from_angle(k as f32 / 20.0 * TAU) * r;
                    let p = on(q);
                    let id = g.vert(p, p.with_y(0.0).normalize(), [0.0; 2], Vec3::ONE, 0.0);
                    if let Some(l) = last { g.tri(c, l, id) }
                    last = Some(id);
                }
            }
            // A cord for a belt, and a patch.
            g.tint = STRAW * 0.66;
            for y in [0.205, 0.222] {
                let ring: Vec<Vec3> = (0..=20).map(|k| {
                    let u = k as f32 / 20.0;
                    let r = line(y / TRUNK).0 * wide(u, y / TRUNK) + 0.004;
                    vec3((u * TAU).sin() * r, y, (u * TAU).cos() * r)
                }).collect();
                g.tube(&ring, 0.0085, 0.0085, 6);
            }
            g.tube(&[vec3(0.03, 0.212, 0.15), vec3(0.05, 0.15, 0.165), vec3(0.04, 0.10, 0.158)], 0.0075, 0.006, 6);
            g.tint = Vec3::ONE;
            tuft(&mut g, vec3(0.0, TRUNK - 0.01, 0.0), Vec3::Y, 9, 0.07, 1);
        }
        1 => {
            g.tint = LINEN * 1.03;
            let line = |t: f32| ((t * PI).sin().max(0.0).powf(0.8) * 0.112 * (0.86 + 0.14 * (t * PI).sin()) + 0.012 * (1.0 - t), 0.005 + 0.255 * t);
            turned(&mut g, Frame3::at(Vec3::ZERO), 20, 14, 0.0, 1.0, &line, &|u, t| 1.0 + 0.02 * (u * TAU * 4.0 + t * 7.0).sin());
            g.tint = Vec3::ONE;
            // Eyes sewn with crosses and a stitched mouth.
            let on = |x: f32, y: f32| {
                let r = line(y / 0.255).0 + 0.004;
                let a = x / r;
                vec3(a.sin() * r, y + 0.005, a.cos() * r)
            };
            for x in [-0.040, 0.040] {
                seam(&mut g, &[on(x - 0.014, 0.135), on(x, 0.150), on(x + 0.014, 0.165)]);
                seam(&mut g, &[on(x - 0.014, 0.165), on(x, 0.150), on(x + 0.014, 0.135)]);
            }
            seam(&mut g, &(0..=6).map(|k| on((k as f32 - 3.0) * 0.016, 0.086 + 0.0016 * (k as f32 - 3.0).powi(2))).collect::<Vec<_>>());
            for k in 0..5 {
                let x = (k as f32 - 2.0) * 0.018;
                seam(&mut g, &[on(x, 0.078), on(x, 0.098)]);
            }
            // The neck is tied, and straw sticks out on top under a painted cap.
            g.tint = OXBLOOD;
            g.lathe(Frame3::at(Vec3::Y * 0.018), &[(0.050, -0.012), (0.062, -0.002), (0.058, 0.014), (0.048, 0.02)], 14, true);
            g.tint = INDIGO.lerp(TEAL, 0.3);
            g.lathe(Frame3::at(Vec3::Y * 0.172), &[(0.120, -0.004), (0.123, 0.004), (0.108, 0.044), (0.075, 0.078), (0.035, 0.094), (0.022, 0.096)], 20, true);
            g.tint = Vec3::ONE;
            tuft(&mut g, vec3(0.0, 0.262, 0.0), Vec3::Y, 11, 0.08, 2);
        }
        _ => {
            let (long, r) = LIMBS[(part as usize - 2) % 4];
            let end = part % 2 == 1;
            g.tint = [LINEN * 0.97, LINEN * 0.92][end as usize];
            let line = |t: f32| (r * ((t * 7.0).min(1.0) * ((1.0 - t) * 7.0 + 0.35).min(1.0)).max(0.0).sqrt() * (1.0 + 0.10 * (t * PI).sin()), -long * (1.0 - t));
            turned(&mut g, Frame3::at(Vec3::ZERO), 14, 10, 0.0, 1.0, &line, &|u, t| 1.0 + 0.04 * (u * TAU * 3.0 + t * 8.0).sin());
            // A band of cord above its end.
            g.tint = if end { STRAW * 0.66 } else { [OXBLOOD, INDIGO][part as usize / 4 % 2] };
            let y = if end { -long * 0.84 } else { -long * 0.14 };
            g.lathe(Frame3::at(Vec3::Y * y), &[(r * 0.84, -0.012), (r * 1.10, -0.006), (r * 1.10, 0.006), (r * 0.84, 0.012)], 14, true);
            g.tint = Vec3::ONE;
            if end {
                tuft(&mut g, Vec3::NEG_Y * (long * 0.95), Vec3::NEG_Y, 14, if part == 3 { 0.10 } else { 0.085 }, 3 + part as i32);
            }
        }
    }
    g.tint = Vec3::ONE;
    solid(one(Mat::Ware, g), Vec3::splat(0.1))
}
/// Blades of straw that stick out of a seam.
fn tuft(g: &mut Buf, at: Vec3, dir: Vec3, n: usize, long: f32, seed: i32) {
    let side = dir.any_orthonormal_vector();
    for k in 0..n {
        let h = |s: i32| hash(k as i32, seed, s);
        let out = Quat::from_axis_angle(dir, k as f32 * 2.4) * side;
        let way = (dir + out * (0.25 + 0.6 * h(1))).normalize();
        let (a, l) = (at + out * 0.014, long * (0.7 + 0.5 * h(2)));
        g.tint = STRAW * (0.86 + 0.3 * h(3));
        g.tube(&[a, a + way * l * 0.55, a + way * l + out * 0.02 * h(4) - Vec3::Y * 0.012], 0.0055, 0.0025, 4);
    }
    g.tint = Vec3::ONE;
}

/// Iron links, down from the origin.
fn chain(long: f32) -> Draft {
    let n = (long / 0.062).round().max(1.0) as usize;
    let pitch = long / n as f32;
    let mut g = Buf::default();
    g.tint = IRON * 1.1;
    for k in 0..n {
        let turn = Quat::from_rotation_y(k as f32 * PI * 0.5 + 0.3);
        let mid = -pitch * (k as f32 + 0.5);
        let link: Vec<Vec3> = (0..=10).map(|i| {
            let (sn, cs) = (i as f32 / 10.0 * TAU).sin_cos();
            turn * vec3(sn * 0.013, 0.0, 0.0) + Vec3::Y * (mid + cs * (pitch * 0.5 + 0.006))
        }).collect();
        g.tube(&link, 0.0046, 0.0046, 5);
    }
    g.tint = Vec3::ONE;
    solid(one(Mat::Ware, g), vec3(0.01, long * 0.5, 0.01))
}
/// Two twisted strands, down from the origin.
fn rope(long: f32) -> Draft {
    let mut g = Buf::default();
    let n = (long / 0.028).ceil() as usize;
    for (k, c) in [(0.0, STRAW * 0.9), (PI, STRAW * 0.68)] {
        g.tint = c;
        let line: Vec<Vec3> = (0..=n).map(|i| {
            let t = i as f32 / n as f32;
            let (sn, cs) = (t * long * 44.0 + k).sin_cos();
            vec3(sn * 0.0055, -t * long, cs * 0.0055)
        }).collect();
        g.tube(&line, 0.0075, 0.0075, 5);
    }
    g.tint = Vec3::ONE;
    solid(one(Mat::Ware, g), vec3(0.01, long * 0.5, 0.01))
}

#[cfg(test)]
pub(crate) fn all() -> Vec<Ware> {
    let many = |f: fn(u8) -> Ware, n: u8| (0..n).map(f);
    many(Ware::Bucket, 2).chain(many(Ware::Stool, 2)).chain(many(Ware::Chair, 3)).chain(many(Ware::Box, 3)).chain(many(Ware::Ball, 3)).chain(many(Ware::Melon, 2)).chain(many(Ware::Plank, 3))
        .chain(many(Ware::Helmet, 2)).chain(many(Ware::Shield, 2)).chain(many(Ware::Cog, 2)).chain(many(Ware::Sack, 3)).chain(many(Ware::Sign, 3)).chain(many(Ware::Doll, 6))
        .chain([Ware::Skull, Ware::Bone, Ware::Pan, Ware::Bell, Ware::Calabash]).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What collides covers what shows, give or take a handle, and breakable things have pieces to fall into.
    #[test]
    fn every_loose_thing_has_a_body_of_its_size() {
        let mut w = Wares::default();
        for ware in all() {
            let make = w.make(ware);
            let b = make.body.clone().unwrap_or_else(|| panic!("{ware:?} has no weight"));
            assert!((0.2..20.0).contains(&b.mass), "{ware:?} weighs {}", b.mass);
            assert_eq!(b.tough.is_some(), make.pieces.len() >= 6, "{ware:?}: {} pieces", make.pieces.len());
            assert!(make.pieces.len() <= 24, "{ware:?}: {} pieces", make.pieces.len());
            let (lo, hi) = bounds(&w.models[make.model]);
            for l in &b.lumps {
                for d in [Vec3::X, Vec3::Y, Vec3::Z] {
                    let (most, least) = (reach(l, d), -reach(l, -d));
                    assert!(least > lo.dot(d) - 0.035 && most < hi.dot(d) + 0.035, "{ware:?}: {l:?} reaches along {d} from {least} to {most}, out of {lo} {hi}");
                }
            }
            let m = &w.models[make.model];
            let finite = |v: &Vertex| v.pos.iter().chain(&v.normal).all(|x| x.is_finite()) && (Vec3::from(v.normal).length() - 1.0).abs() < 0.01;
            assert!(m.values().flat_map(|g| &g.verts).all(finite), "{ware:?}");
            let count: usize = m.values().map(|g| g.idx.len() / 3).sum();
            assert!(count < 3000, "{ware:?} has {count} triangles");
            // Every face looks the way its light says.
            for g in m.values() {
                let wrong = g.idx.chunks(3).filter(|t| {
                    let v = |i: usize| g.verts[t[i] as usize];
                    let p = |i: usize| Vec3::from(v(i).pos);
                    let (f, n) = ((p(1) - p(0)).cross(p(2) - p(0)), (0..3).map(|i| Vec3::from(v(i).normal)).sum::<Vec3>());
                    f.length() > 1e-7 && f.normalize().dot(n.normalize_or(f)) < -0.1
                }).count();
                assert!(wrong * 50 < g.idx.len() / 3, "{ware:?}: {wrong} of {} faces look inwards", g.idx.len() / 3);
            }
        }
    }
}
