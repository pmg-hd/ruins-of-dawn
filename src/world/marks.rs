//! Things that are not worked by hand: they answer to a shot, to the hook of her rope or to the light of her lamp.
use super::{World, level::build::Flag, physics::Physics, terrain::{hash, smooth}};
use crate::types::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum How {
    Shot,
    /// The hook of her rope, from where she stands.
    Hook,
    /// It has to lie in the cone of her flashlight for a moment.
    Lamp,
}

#[derive(Clone, Copy, Debug)]
pub struct Mark {
    pub pos: Vec3,
    pub radius: f32,
    pub how: How,
    pub needs: Option<Flag>,
    pub sets: Flag,
    /// From which side it can be reached, if not from everywhere.
    pub facing: Vec3,
}

/// Ids of marks as targets start here, far above those of any enemy.
pub const FIRST: u32 = 0xF000_0000;
/// Seconds of light until a picture wakes up.
const REVEAL: f32 = 0.9;
/// How far the hook flies.
const HOOK: f32 = 22.0;
/// What can be hit or pulled stirs when she is as near as this, one after the other, every few seconds. Nobody tells her what to do with it.
const NEAR: f32 = 15.0;
const STIRS: f32 = 3.4;
/// From this far a picture that waits for light catches some of any light that passes.
const GLINT: f32 = 24.0;

#[derive(Clone, Debug, Default)]
pub struct Marks {
    /// For each mark: how far the light has brought it out, 0..1.
    pub lit: Vec<f32>,
    /// Seconds since it was done, for its flash.
    pub since: Vec<f32>,
    /// Seconds since it stirred.
    pub stir: Vec<f32>,
    /// How close the light of her lamp has come to it, 0..1.
    pub glint: Vec<f32>,
}

impl World {
    #[cfg(test)]
    pub(crate) fn clock(&self) -> f32 {
        self.state.time
    }
    /// The gust at a place has just passed: time to run.
    #[cfg(test)]
    pub(crate) fn lull(&self, p: Vec3) -> bool {
        match self.level.chapter {
            crate::chapter::Chapter::Roots => super::level::roots::lull(p, self.clock(), &self.state.flags),
            _ => super::level::orrery::lull(self.clock()),
        }
    }
    #[cfg(test)]
    pub(crate) fn marks(&self) -> &[Mark] {
        &self.level.marks
    }
    fn open_mark(&self, m: &Mark) -> bool {
        !self.achieved(m.sets) && m.needs.is_none_or(|f| self.achieved(f))
    }
    /// What she can shoot at besides enemies.
    pub fn shot_marks(&self) -> Vec<Target> {
        let list = (FIRST..).zip(&self.level.marks);
        list.filter(|(_, m)| m.how == How::Shot && self.open_mark(m)).map(|(id, m)| Target { id, pos: m.pos, radius: m.radius, hp: 1.0, boss: false }).collect()
    }
    /// The mark that her hook would catch from there.
    pub fn hook_mark(&self, chest: Vec3, eye: Vec3, view: Vec3, ph: &Physics) -> Option<Vec3> {
        let angle = |m: &Mark| view.angle_between((m.pos - eye).normalize_or(view));
        let reach = |m: &&Mark| {
            let d = m.pos - chest;
            d.length() < HOOK && angle(m) < 0.6 && m.facing.dot(d) <= 0.0 && ph.ray(chest, d.normalize_or(Vec3::Y), d.length() - m.radius - 0.15).is_none()
        };
        self.level.marks.iter().filter(|m| m.how == How::Hook && self.open_mark(m)).filter(reach).min_by(|a, b| angle(a).total_cmp(&angle(b))).map(|m| m.pos)
    }
    /// Her hook has pulled at that place.
    pub fn pull_mark(&mut self, at: Vec3, ev: &mut Vec<Event>) {
        if let Some(k) = self.level.marks.iter().position(|m| m.how == How::Hook && m.pos.distance(at) < 0.1) {
            self.answer(k, ev);
        }
    }
    /// Takes the hits on marks out of the events.
    pub fn strike_marks(&mut self, ev: &mut Vec<Event>) {
        let mut hit = vec![];
        ev.retain(|e| match e {
            Event::HitEnemy { id, .. } if *id >= FIRST => {
                hit.push((*id - FIRST) as usize);
                false
            }
            _ => true,
        });
        hit.into_iter().for_each(|k| self.answer(k, ev));
    }
    /// What gives way to a shot gives way to a blow, a kick or a slide as well, if she gets that close.
    pub(super) fn beat_marks(&mut self, rush: super::breakables::Rush, strike: &impl Fn(Vec3, f32) -> Option<Vec3>, ev: &mut Vec<Event>) {
        let hit: Vec<usize> = (0..self.level.marks.len()).filter(|k| {
            let m = &self.level.marks[*k];
            let d = m.pos - rush.feet;
            if m.how != How::Shot || d.length_squared() > 16.0 || !self.open_mark(m) {
                return false;
            }
            let kicked = rush.hard && d.with_y(0.0).length() < m.radius + 0.9 && (-0.3..1.9).contains(&d.y) && d.dot(rush.way) > 0.0;
            kicked || strike(m.pos, m.radius).is_some()
        }).collect();
        hit.into_iter().for_each(|k| self.answer(k, ev));
    }
    fn answer(&mut self, k: usize, ev: &mut Vec<Event>) {
        let Some(m) = self.level.marks.get(k).copied().filter(|m| self.open_mark(m)) else { return };
        self.state.flags.insert(m.sets);
        if let Some(t) = self.state.marks.since.get_mut(k) {
            *t = 0.0;
        }
        ev.extend([
            Event::Sfx(if m.how == How::Lamp { Sfx::Gem } else { Sfx::Bell }, m.pos),
            Event::Burst(Burst::Sparkle, m.pos, Vec3::Y),
            Event::Rumble(0.4, 0.15),
        ]);
    }

    pub(super) fn light_marks(&mut self, dt: f32, player: Vec3, ph: &Physics, ev: &mut Vec<Event>) {
        let count = self.level.marks.len();
        if count == 0 {
            return;
        }
        self.state.marks.lit.resize(count, 0.0);
        self.state.marks.since.resize(count, 99.0);
        self.state.marks.stir.resize(count, 0.0);
        self.state.marks.glint.resize(count, 0.0);
        for k in 0..count {
            let m = self.level.marks[k];
            self.state.marks.since[k] += dt;
            if !self.open_mark(&m) {
                continue;
            }
            if m.how == How::Lamp {
                // Gold leaf answers to light that only brushes past.
                let near = self.torch.map_or(0.0, |t| {
                    let d = m.pos - t.pos;
                    let off = t.dir.angle_between(d.normalize_or(t.dir));
                    if d.length() < GLINT && m.facing.dot(d) <= 0.0 { smooth(0.75, 0.15, off) } else { 0.0 }
                });
                let g = &mut self.state.marks.glint[k];
                *g += (near - *g) * (1.0 - (-dt * 6.0).exp());
            } else {
                let stir = &mut self.state.marks.stir[k];
                *stir += dt;
                if player.distance(m.pos) < NEAR && *stir > STIRS + k as f32 * 0.37 {
                    *stir = 0.0;
                    ev.extend([Event::Sfx(Sfx::Tick, m.pos), Event::Burst(Burst::Dust, m.pos, -Vec3::Y * 0.3)]);
                }
            }
            if m.how == How::Lamp {
                let lit = self.torch.is_some_and(|t| {
                    let d = m.pos - t.pos;
                    t.lights(m.pos, m.radius) && m.facing.dot(d) <= 0.0 && ph.ray(t.pos, d.normalize_or(Vec3::Y), d.length() - 0.3).is_none()
                });
                let old = self.state.marks.lit[k];
                let now = (old + if lit { dt / REVEAL } else { -dt * 0.5 }).clamp(0.0, 1.0);
                self.state.marks.lit[k] = now;
                if (old * 4.0).ceil() < (now * 4.0).ceil() && now < 1.0 {
                    ev.push(Event::Sfx(Sfx::Tick, m.pos));
                }
                if now >= 1.0 {
                    self.answer(k, ev);
                }
            }
        }
    }

    /// The glint that tells her what can be shot or hooked, and the glow of what she has found.
    pub(super) fn draw_marks(&self, f: &mut Frame) {
        let pulse = 0.5 + 0.5 * (f.time * 2.6).sin();
        for (k, m) in self.level.marks.iter().enumerate() {
            let (lit, since) = (self.state.marks.lit.get(k).copied().unwrap_or(0.0), self.state.marks.since.get(k).copied().unwrap_or(99.0));
            let at = m.pos + m.facing * (m.radius + 0.06);
            if m.how == How::Lamp && f.camera.eye.distance(at) < 40.0 {
                // Light that brushes past already shows the first stroke of it.
                let brushed = self.state.marks.glint.get(k).map_or(0.0, |g| 0.24 * g);
                picture(f, m, k, self.revealed(m.sets).max(brushed));
            }
            let mut add = |sprite, size, rot, color: Vec4| f.particles.push(Particle { pos: at, size, rot, color, sprite, additive: true, stretch: Vec3::ZERO });
            if since < 1.2 {
                let k = 1.0 - since / 1.2;
                add(Sprite::Ring, 0.4 + since * 2.4, 0.0, vec4(1.0, 0.86, 0.5, k));
                add(Sprite::Star, 0.5 + 0.9 * k, since * 3.0, vec4(1.0, 0.92, 0.7, k));
            }
            if !self.open_mark(m) || f.camera.eye.distance(at) > 45.0 {
                continue;
            }
            // What has just stirred flashes up and trembles.
            let stir = self.state.marks.stir.get(k).map_or(0.0, |t| (1.0 - t / 0.9).max(0.0));
            if m.how != How::Lamp && stir > 0.0 {
                add(Sprite::Star, m.radius * (0.9 + 1.5 * stir), 0.3 * (f.time * 40.0).sin() * stir, vec4(1.0, 0.9, 0.65, 0.8 * stir));
            }
            let glint = self.state.marks.glint.get(k).copied().unwrap_or(0.0);
            if m.how == How::Lamp && lit <= 0.0 {
                // A few grains of gold that sparkle one after the other, more of them the closer the light is.
                let side = Vec3::Y.cross(m.facing).normalize_or(Vec3::X);
                for n in 0..14 {
                    let h = |s: i32| hash(k as i32 * 17 + n, s, 551);
                    let blink = ((f.time * (0.35 + 0.3 * h(1)) + h(2)).fract() * 8.0 - 7.0 + 1.6 * glint).clamp(0.0, 1.0);
                    let on = (blink * std::f32::consts::PI).sin() * (0.3 + 0.7 * glint);
                    if on > 0.02 && (n < 4 || glint > 0.1) {
                        let q = Vec2::from_angle(h(3) * std::f32::consts::TAU) * h(4).sqrt() * m.radius;
                        let pos = at + side * q.x + Vec3::Y * q.y;
                        f.particles.push(Particle { pos, size: 0.09 + 0.09 * glint, rot: h(5) * 3.0, color: vec4(1.0, 0.85, 0.5, on), sprite: Sprite::Star, additive: true, stretch: Vec3::ZERO });
                    }
                }
                continue;
            }
            match m.how {
                How::Shot => add(Sprite::Soft, m.radius * (1.1 + 0.25 * pulse), 0.0, vec4(1.0, 0.45, 0.3, 0.26 + 0.14 * pulse)),
                How::Hook => add(Sprite::Ring, m.radius * (1.1 + 0.3 * pulse), 0.0, vec4(0.5, 0.95, 1.0, 0.4 + 0.3 * pulse)),
                How::Lamp if lit > 0.0 => add(Sprite::Ring, 0.3 + 1.3 * (1.0 - lit), 0.0, vec4(1.0, 0.9, 0.6, lit)),
                How::Lamp => {}
            }
        }
    }
    /// How far the light has brought out a hidden picture: 1 once it has been found.
    pub(crate) fn revealed(&self, sets: Flag) -> f32 {
        if self.achieved(sets) {
            return 1.0;
        }
        let k = self.level.marks.iter().position(|m| m.sets == sets);
        k.and_then(|k| self.state.marks.lit.get(k)).copied().unwrap_or(0.0)
    }
}

/// What the light brings out of a wall: a sun, a moon or a star, drawn in points of light.
fn picture(f: &mut Frame, m: &Mark, k: usize, shown: f32) {
    use std::f32::consts::TAU;
    const DOTS: usize = 40;
    if shown <= 0.01 {
        return;
    }
    let side = Vec3::Y.cross(m.facing).normalize_or(Vec3::X);
    let at = m.pos + m.facing * 0.06;
    for i in 0..DOTS {
        let u = i as f32 / DOTS as f32;
        // The lines draw themselves from their beginning.
        let here = ((shown * 1.3 - u) * 6.0).clamp(0.0, 1.0);
        if here <= 0.0 {
            break;
        }
        let q = match k % 3 {
            0 if i % 2 == 0 => Vec2::from_angle(u * TAU) * 0.55,
            0 => Vec2::from_angle(((i / 4) as f32 / 10.0) * TAU) * (0.72 + 0.14 * (i % 4) as f32),
            1 if u < 0.55 => Vec2::from_angle(0.9 + u / 0.55 * (TAU - 1.8)) * 0.9,
            1 => vec2(0.42, 0.0) + Vec2::from_angle(1.35 + (u - 0.55) / 0.45 * (TAU - 2.7)) * 0.72,
            _ => {
                let (n, t) = ((u * 5.0) as i32, (u * 5.0).fract());
                let tip = |n: i32| Vec2::from_angle(TAU * (0.25 + 0.4 * n as f32)) * 1.0;
                tip(n).lerp(tip(n + 1), t)
            }
        };
        let p = at + (side * q.x + Vec3::Y * q.y) * m.radius;
        let glow = here * (0.75 + 0.25 * (f.time * 2.0 + i as f32 * 1.7).sin());
        f.particles.push(Particle { pos: p, size: 0.05 * m.radius.max(0.6), rot: 0.0, color: vec4(1.0, 0.84, 0.5, 0.85 * glow), sprite: Sprite::Spark, additive: true, stretch: Vec3::ZERO });
        f.particles.push(Particle { pos: p, size: 0.17 * m.radius.max(0.6), rot: 0.0, color: vec4(1.0, 0.7, 0.34, 0.2 * glow), sprite: Sprite::Soft, additive: true, stretch: Vec3::ZERO });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::chapter::Chapter;

    fn place() -> (World, Physics) {
        let mut ph = Physics::new();
        let w = World::from_level(crate::world::level::build(Chapter::Orrery), &mut ph);
        ph.step(1.0 / 60.0);
        (w, ph)
    }
    fn mark(w: &World, sets: Flag) -> (usize, Mark) {
        w.marks().iter().copied().enumerate().find(|(_, m)| m.sets == sets).unwrap()
    }

    #[test]
    fn a_picture_wakes_up_in_steady_light_only() {
        let (mut w, mut ph) = place();
        let (k, m) = mark(&w, Flag::PilgrimGate);
        let feet = m.pos + m.facing * 5.0 - Vec3::Y * (m.pos.y - 12.0);
        let hand = feet + Vec3::Y * 1.3;
        let mut shine = |w: &mut World, dir: Option<Vec3>, ticks: usize| {
            for _ in 0..ticks {
                w.torch = dir.map(|dir| Torch { pos: hand, dir });
                w.update(1.0 / 60.0, &mut ph, feet, 0, &mut vec![]);
            }
        };
        let at = (m.pos - hand).normalize();
        shine(&mut w, None, 120);
        shine(&mut w, Some(-at), 120);
        assert!(!w.achieved(m.sets), "opened in the dark");
        // A glance over it is not enough, and fades again.
        shine(&mut w, Some(at), 20);
        assert!(w.state.marks.lit[k] > 0.2 && !w.achieved(m.sets));
        shine(&mut w, None, 60);
        assert_eq!(w.state.marks.lit[k], 0.0);
        shine(&mut w, Some(at), 70);
        assert!(w.achieved(m.sets));
    }

    #[test]
    fn every_mark_answers_to_its_own_tool_and_only_once() {
        let (mut w, ph) = place();
        let (k, cord) = mark(&w, Flag::VaneCord);
        let (_, ring) = mark(&w, Flag::VaneHook);
        let hit = || Event::HitEnemy { id: FIRST + k as u32, amount: 9.0, at: cord.pos, dir: Vec3::X };
        // What waits for another deed cannot be done before it.
        assert!(cord.needs.is_some() && w.shot_marks().iter().all(|t| t.id != FIRST + k as u32));
        let mut ev = vec![hit()];
        w.strike_marks(&mut ev);
        assert!(!w.achieved(cord.sets) && ev.is_empty(), "a hit on a mark must not reach the enemies");
        w.state.flags.extend(cord.needs.iter().chain(&ring.needs));
        let mut ev = vec![hit()];
        w.strike_marks(&mut ev);
        assert!(w.achieved(cord.sets) && !w.achieved(ring.sets) && !ev.is_empty());
        let mut ev = vec![hit()];
        w.strike_marks(&mut ev);
        assert!(ev.is_empty());
        // The hook does not go through walls, nor behind her back.
        let chest = vec3(86.0, 63.8, 152.0);
        let view = (ring.pos - chest).normalize();
        assert!(w.hook_mark(chest, chest, view, &ph).is_some());
        assert!(w.hook_mark(chest, chest, -view, &ph).is_none());
        w.pull_mark(ring.pos, &mut vec![]);
        assert!(w.achieved(ring.sets));
    }
}
