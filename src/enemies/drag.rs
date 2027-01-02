//! Pulled off the feet by her hook: on whom it holds and off whom it glances, whether the way to her is free, and the flight along the rope.
//! `combat::pull` throws it.
use super::{
    Enemies, Field, Tokens,
    bodies::Attack,
    guardian::{Guardian, Mode},
    hazards::Hazards,
    reel::{Reel, light},
    rig::smooth,
    steer::{flat, ground, visible},
    tear, wits,
};
use crate::{types::*, world::physics::Physics};
use std::ops::Range;

/// How far from her somebody has to be at least, and at most.
pub const REACH: Range<f32> = 2.8..11.0;
/// From her middle to where he lands: a good step in front of her.
pub const LANDING: f32 = 1.5;
/// How much lower and how much higher than her he may stand.
const LEVEL: Range<f32> = -1.5..3.0;
/// From the bite until he leaves the floor.
pub const TAUT: f32 = 0.07;
/// Seconds that he stumbles after he has landed: half a second more than after a punch.
const OPEN: f32 = 1.12;
/// Seconds for which nobody is pulled a second time.
pub const HEELS: f32 = 12.0;
/// The bite hurts a little, but it ends nobody.
const BITE: f32 = 8.0;
/// Height of the arc over the straight way.
const ARC: f32 = 0.32;
/// A hole on the way may not be deeper than this.
const HOLE: f32 = 0.6;
/// How far a shield is in front of whoever carries it.
const SHIELD: f32 = 0.3;
/// What is left of his speed when he lands, and the most of it when the rope goes slack halfway.
const STUMBLE: f32 = 2.2;
const SLACK: f32 = 5.0;

/// What the hook does when it meets somebody.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Grip {
    Holds,
    /// Too heavy, behind a shield or behind cover, in the middle of a heavy blow, or braced for it.
    Slips,
}

/// The way through the air to a place in front of her.
#[derive(Clone, Copy, Debug)]
pub struct Way {
    from: Vec3,
    to: Vec3,
}
impl Way {
    fn at(&self, u: f32) -> Vec3 {
        self.from.lerp(self.to, u) + Vec3::Y * ARC * 4.0 * u * (1.0 - u)
    }
    /// Seconds in the air.
    pub fn time(&self) -> f32 {
        0.17 + 0.016 * flat(self.to - self.from).length()
    }
    /// Sweeps a body along it. Nothing may touch it, and there has to be a floor below all of it, so nobody ends up in a wall or in a hole.
    fn free(&self, ph: &Physics, radius: f32, tall: f32) -> bool {
        const PIECE: f32 = 0.5;
        let r = (radius * 0.75).min(0.34);
        let pieces = (self.from.distance(self.to) / PIECE).ceil().max(1.0) as usize;
        let lowest = self.from.y.min(self.to.y) - HOLE;
        (0..pieces).all(|k| {
            let (a, b) = (self.at(k as f32 / pieces as f32), self.at((k + 1) as f32 / pieces as f32));
            let open = [r + 0.1, (tall - r).max(r + 0.1)].iter().all(|h| ph.sphere_cast(a + Vec3::Y * *h, b - a, r, a.distance(b)).is_none());
            open && ground(ph, b, b.y - lowest).is_some_and(|y| y >= lowest)
        })
    }
}

/// Somebody on the rope, or just off it. Times count from the bite, like `Guardian::t`.
#[derive(Clone, Copy, Debug)]
pub(super) struct Drag {
    way: Way,
    time: f32,
    landed: bool,
}
impl Drag {
    pub fn span(&self) -> f32 {
        TAUT + self.time + OPEN
    }
    /// How far he leans towards her: chest first through the air, then a stumble.
    pub fn lean(&self, t: f32) -> f32 {
        let land = TAUT + self.time;
        let air = 0.22 * smooth(t / TAUT) + 0.78 * smooth((t - TAUT) / 0.14);
        let caught = smooth((t - land + 0.03) / 0.2);
        let stumble = 0.42 * (1.0 - smooth((t - land - 0.25) / (OPEN - 0.25)));
        air * (1.05 * (1.0 - caught) + stumble * caught)
    }
}

impl Guardian {
    /// For tests: there, after her, and in no hurry to strike.
    #[cfg(test)]
    pub(crate) fn stand(&mut self, at: Vec3, her: Vec3) {
        (self.pos, self.yaw, self.hostile, self.cooldown) = (at, dir_yaw(her - at), true, 9.0);
        self.go(Mode::Hunt);
    }
    /// On the rope.
    pub fn dragged(&self) -> bool {
        self.mode == Mode::Stagger && self.reel.drag.is_some_and(|d| !d.landed)
    }
    /// What the hook would do to him if it came from there. Nothing at all if he is no part of a fight, or is falling already.
    pub(super) fn grip(&self, from: Vec3) -> Option<Grip> {
        let there = self.hunting() && self.exposed() && !matches!(self.mode, Mode::Assemble | Mode::Enter);
        if !there || self.down() || self.reel.airborne() || self.dragged() { return None }
        let swings = self.mode == Mode::Strike && matches!(self.attack, Attack::Slam | Attack::Bash | Attack::Lunge);
        let firm = !light(self.kind) || self.heels > 0.0 || self.shield > 0.0 || self.blocks(self.pos - from) || self.ducking() || swings;
        Some(if firm { Grip::Slips } else { Grip::Holds })
    }
    /// The hook is in his chest: whatever he was up to is over.
    fn snatch(&mut self, f: &mut Field, tokens: &mut Tokens, hz: &mut Hazards, way: Way) {
        let to_her = flat(way.to - way.from).normalize_or(yaw_dir(self.yaw));
        self.hp -= BITE.min((self.hp - 1.0).max(0.0));
        self.flash = 1.0;
        self.recoil(tokens, hz, to_her);
        self.push(Vec3::ZERO);
        self.heels = HEELS;
        self.reel = Reel::pulled(Drag { way, time: way.time(), landed: false }, to_her, self.pos.y);
        self.cry(f);
    }
    /// One step on the rope.
    pub(super) fn ride(&mut self, f: &mut Field) {
        let Some(d) = self.reel.drag else { return };
        if self.t < TAUT { return }
        let u = ((self.t - TAUT) / d.time).min(1.0);
        let next = d.way.at(u);
        let step = next - self.pos;
        // The way was free when the hook bit, but doors shut and blocks move.
        if f.ph.sphere_cast(self.pos + Vec3::Y * self.stature(), step, self.radius() * 0.5, step.length()).is_some() {
            return self.cut_loose();
        }
        self.push(flat(step) / f.dt.max(1e-4));
        self.pos = next;
        if u >= 1.0 {
            self.reel.land();
            if let Some(d) = &mut self.reel.drag { d.landed = true }
            self.push(self.reel.way() * STUMBLE);
            f.burst(Burst::Dust, self.pos, Vec3::Y);
            f.sfx(Sfx::Land, self.pos);
        }
    }
    /// The rope goes slack. He drops where he is, and not past the place that was meant for him.
    pub(super) fn cut_loose(&mut self) {
        let Some(d) = self.reel.drag.filter(|d| !d.landed) else { return };
        self.reel.drag = Some(Drag { landed: true, time: (self.t - TAUT).max(0.0), ..d });
        if self.t >= TAUT {
            let left = flat(d.way.to - self.pos).length();
            self.push(self.reel.way() * (left / 0.35).min(SLACK));
            self.reel.drop_from(self.pos.y);
        }
    }
}

/// How far a point is from that line.
fn off(at: Vec3, from: Vec3, line: Vec3) -> f32 {
    let d = at - from;
    (d - line * (d.dot(line) / line.length_squared().max(1e-3)).clamp(0.0, 1.0)).length()
}

/// Somebody whom the hook could meet.
#[derive(Clone, Copy, Debug)]
pub struct Catch {
    pub id: u32,
    /// The middle of his body.
    pub at: Vec3,
    pub grip: Grip,
    /// He keeps his distance and shoots.
    pub shooter: bool,
}

impl Enemies {
    /// Everybody in reach of the hook who can be seen from her chest. Bosses are none of them.
    pub fn catches(&self, her: Vec3, chest: Vec3, ph: &Physics) -> Vec<Catch> {
        let men = self.guardians.iter().filter_map(|g| Some(Catch { id: g.id, at: g.center(), grip: g.grip(her)?, shooter: wits::shooter(g.kind) }).filter(|_| LEVEL.contains(&(g.pos.y - her.y))));
        men.filter(|c| REACH.contains(&flat(c.at - her).length()) && visible(ph, chest, c.at) && !self.shadowed(c, chest)).collect()
    }
    /// Somebody stands so squarely in front of him that the rope would have to go through that one.
    fn shadowed(&self, c: &Catch, chest: Vec3) -> bool {
        let way = c.at - chest;
        self.guardians.iter().filter(|o| o.id != c.id && o.awake() && o.exposed() && !o.down() && !o.dragged()).any(|o| {
            let line = flat(way);
            let u = flat(o.pos - chest).dot(line) / line.length_squared().max(1e-3);
            let height = chest.y + way.y * u - o.pos.y;
            (0.0..1.0).contains(&u) && off(flat(o.pos), flat(chest), line) < o.radius() * 0.6 && (0.0..o.stature() * 1.8).contains(&height)
        })
    }
    /// What the hook does to him now that it gets there.
    pub fn grip(&self, id: u32, her: Vec3) -> Option<Grip> {
        self.guardians.iter().find(|g| g.id == id)?.grip(her)
    }
    /// The way to her, if nothing stands in it and there is a floor all along. Neither somebody heavy nor a giant makes room.
    pub fn way_to(&self, id: u32, her: Vec3, ph: &Physics) -> Option<Way> {
        let g = self.guardians.iter().find(|g| g.id == id)?;
        let back = flat(g.pos - her).normalize_or_zero();
        let to = her + back * LANDING;
        let way = Way { from: g.pos, to: to.with_y(ground(ph, to, 0.5).filter(|y| (y - her.y).abs() < 0.5)?) };
        let (from, line) = (flat(way.from), flat(way.to - way.from));
        let blocked = self.guardians.iter().filter(|o| o.id != id && o.awake() && !light(o.kind) && (o.pos.y - her.y).abs() < 2.0).any(|o| off(flat(o.pos), from, line) < o.radius() + g.radius() * 0.6);
        let giant = self.columns().any(|(at, r)| {
            let level = at.y - 3.0 < way.from.y.max(way.to.y) && way.from.y.min(way.to.y) < at.y + r.max(1.2);
            level && off(flat(at), from, line) < r + g.radius() * 0.6
        });
        (!blocked && !giant && way.free(ph, g.radius(), g.stature() * 1.25)).then_some(way)
    }
    /// The hook holds, and she pulls.
    pub fn snatch(&mut self, id: u32, way: Way, ph: &Physics, ev: &mut Vec<Event>) {
        self.with(id, ph, ev, |g, f, tokens, hz| {
            let (at, back) = (g.center(), flat(way.to - way.from).normalize_or(Vec3::Z));
            tear::bite(f, at, back);
            g.snatch(f, tokens, hz, way);
        });
    }
    /// It finds no hold: sparks, and the sound of metal. Returns where: on the outside of him, or on the shield he holds before himself.
    pub fn glance(&mut self, id: u32, at: Vec3, back: Vec3, ph: &Physics, ev: &mut Vec<Event>) -> Vec3 {
        let out = self.guardians.iter().find(|g| g.id == id).map_or(0.0, |g| g.radius() + if g.shield > 0.0 { SHIELD } else { 0.0 });
        let at = at + back * out;
        self.with(id, ph, ev, |g, f, _, _| {
            g.rig.kick(-back * 1.5);
            f.burst(Burst::Sparkle, at, back);
            f.burst(Burst::Impact, at, back);
            f.sfx(Sfx::PlateClank, at);
            f.ev.push(Event::Rumble(0.25, 0.08));
        });
        at
    }
    /// She has let go of the rope before he was there.
    pub fn cut_loose(&mut self, id: u32) {
        self.guardians.iter_mut().filter(|g| g.id == id && g.dragged()).for_each(Guardian::cut_loose);
    }
    /// Where the hook sits in him, for as long as he is on the rope.
    pub fn on_the_hook(&self, id: u32) -> Option<Vec3> {
        self.guardians.iter().find(|g| g.id == id && g.dragged()).map(Guardian::center)
    }
    fn with(&mut self, id: u32, ph: &Physics, ev: &mut Vec<Event>, act: impl FnOnce(&mut Guardian, &mut Field, &mut Tokens, &mut Hazards)) {
        let Some(k) = self.guardians.iter().position(|g| g.id == id) else { return };
        // Taken out for the moment, so that the rest can be lent to the field.
        let mut g = std::mem::take(&mut self.guardians);
        let (mut tokens, mut hazards) = (std::mem::take(&mut self.tokens), std::mem::take(&mut self.hazards));
        act(&mut g[k], &mut self.field(ph, ev), &mut tokens, &mut hazards);
        (self.guardians, self.tokens, self.hazards) = (g, tokens, hazards);
    }
}
