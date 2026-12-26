//! Kaia in the tall grass: how well it hides her, how she parts it, and how it is drawn.
use super::{build::Area, scene::Cone};
use crate::{
    types::*,
    world::{
        World,
        terrain::{Reed, Thicket, smooth},
    },
};

/// Density from which somebody stands in the grass, rather than next to it.
const INSIDE: f32 = 0.4;
/// How far a plant makes way at its tip, in metres.
const PUSH: f32 = 0.42;
/// How fast it gets out of the way and stands up again, per second.
const OPEN: f32 = 14.0;
const CLOSE: f32 = 1.8;
/// Seconds that somebody else keeps the grass open after rustling in it.
const LINGER: f32 = 1.0;

#[derive(Clone, Debug, Default)]
pub struct Cover {
    /// 0 = in plain sight, 1 = out of sight.
    pub value: f32,
    /// How far each plant leans out of the way, by patch. Empty where all of them stand straight.
    bent: Vec<Vec<Vec3>>,
    /// Where others rustle, and how much longer each place stays open.
    others: Vec<(Vec3, f32)>,
    walked: f32,
    rustles: u32,
}

impl Cover {
    pub fn update(&mut self, dt: f32, who: &Presence, thickets: &[(Area, Thicket)], ev: &mut Vec<Event>) {
        let density: f32 = thickets.iter().map(|(_, t)| t.density(who.pos)).sum();
        let speed = who.vel.with_y(0.0).length();
        let goal = if who.crouching { smooth(0.7, 0.95, density) * (1.0 - smooth(0.6, 4.0, speed)) } else { 0.0 };
        self.value += (goal - self.value).clamp(-4.0 * dt, 3.0 * dt);
        self.part(dt, who.pos, thickets);
        if density > INSIDE && speed > 0.5 {
            self.rustle(speed * dt, who, ev);
        }
    }

    /// Opens the grass around everybody in it and lets the rest stand up again.
    fn part(&mut self, dt: f32, her: Vec3, thickets: &[(Area, Thicket)]) {
        self.others.retain_mut(|(_, left)| {
            *left -= dt;
            *left > 0.0
        });
        self.bent.resize(thickets.len(), vec![]);
        for ((_, t), bent) in thickets.iter().zip(&mut self.bent) {
            let bodies = || self.others.iter().map(|(at, _)| (*at, 1.1)).chain([(her, 0.9)]).filter(|(at, girth)| t.near(*at, *girth));
            let entered = bodies().next().is_some();
            if !entered && bent.is_empty() {
                continue;
            }
            bent.resize(t.reeds.len(), Vec3::ZERO);
            let mut most = 0.0f32;
            for (r, lean) in t.reeds.iter().zip(bent.iter_mut()) {
                let (push, near) = pushed(r.foot(), bodies());
                *lean += (push - *lean) * (1.0 - (-dt * (CLOSE + (OPEN - CLOSE) * near * near)).exp());
                most = most.max(lean.length_squared());
            }
            if !entered && most < 1e-5 {
                bent.clear();
            }
        }
    }

    /// Others part the grass where they rustle. Hers does not count: `update` knows where she is.
    pub fn hear(&mut self, ev: &[Event], her: Vec3) {
        for e in ev {
            let Event::Sfx(Sfx::Rustle, at) = e else { continue };
            if at.distance(her) < 1.0 {
                continue;
            }
            // Close to the last one: the same body, a bit further on.
            match self.others.iter_mut().find(|o| o.0.distance(*at) < 1.0) {
                Some(o) => *o = (*at, LINGER),
                None => self.others.push((*at, LINGER)),
            }
        }
    }

    fn rustle(&mut self, step: f32, who: &Presence, ev: &mut Vec<Event>) {
        self.walked += step;
        if self.walked < if who.crouching { 0.9 } else { 1.6 } {
            return;
        }
        self.walked = 0.0;
        self.rustles += 1;
        ev.push(Event::Sfx(Sfx::Rustle, who.pos + Vec3::Y * 0.6));
        if self.rustles.is_multiple_of(2) {
            ev.push(Event::Burst(Burst::Leaves, who.pos + Vec3::Y * 0.9, Vec3::Y * 0.4));
        }
    }
}

/// Where the tip of a plant goes with those bodies around it, and how close they are: 1 = on top of it.
fn pushed(foot: Vec3, bodies: impl Iterator<Item = (Vec3, f32)>) -> (Vec3, f32) {
    let (mut push, mut near) = (Vec3::ZERO, 0.0f32);
    for (at, girth) in bodies {
        let away = (foot - at).with_y(0.0);
        let d = away.length();
        let k = 1.0 - smooth(0.15, girth, d);
        push += away / d.max(0.05) * k * PUSH;
        near = near.max(k);
    }
    (push.clamp_length_max(PUSH), near)
}

/// How much a plant stands between the camera and her: 1 = right in the way.
fn in_the_way(foot: Vec3, eye: Vec3, her: Vec3) -> f32 {
    let (line, d) = ((her - eye).with_y(0.0), (foot - eye).with_y(0.0));
    let t = (d.dot(line) / line.length_squared().max(1e-3)).clamp(0.0, 1.0);
    let beyond = smooth(0.0, 0.35, (d - line).dot(line.normalize_or_zero()));
    (1.0 - smooth(0.25, 0.8, (d - line * t).length())) * (1.0 - beyond)
}

impl World {
    /// Whether somebody at `p` stands in tall grass.
    pub fn overgrown(&self, p: Vec3) -> bool {
        self.level.thickets.iter().any(|(_, t)| t.density(p) > INSIDE)
    }

    pub(super) fn paint_thickets(&self, f: &mut Frame, seen: &impl Fn(Area, Vec3, f32) -> bool, cone: &Cone) {
        /// Beyond this the thinner clumps take over, and further on they are too small to matter.
        const THIN: f32 = 16.0;
        const LAST: f32 = 90.0;
        let (eye, her) = (f.camera.eye, f.player_pos);
        for (k, (area, t)) in self.level.thickets.iter().enumerate() {
            if !seen(*area, t.center, t.radius) || t.center.distance(eye) > LAST || !cone.sees(t.center + Vec3::Y * 0.6, t.radius + 1.0) {
                continue;
            }
            let bent = self.cover.bent.get(k).filter(|b| !b.is_empty());
            let straight = bent.is_none() && !between(t, eye, her);
            for (j, r) in t.reeds.iter().enumerate() {
                let foot = r.foot();
                let far = foot.distance_squared(eye) > THIN * THIN;
                let xf = if straight { r.xf } else { parted(r, bent.map_or(Vec3::ZERO, |b| b[j]), in_the_way(foot, eye, her)) };
                f.draws.push(Draw { tint: r.tint.extend(1.0), ..Draw::new(self.scene.reeds[r.kind][far as usize], xf) });
            }
        }
    }
}

/// Whether the camera looks at her across that patch.
fn between(t: &Thicket, eye: Vec3, her: Vec3) -> bool {
    let (line, d) = ((her - eye).with_y(0.0), (t.center - eye).with_y(0.0));
    let k = (d.dot(line) / line.length_squared().max(1e-3)).clamp(0.0, 1.0);
    (d - line * k).length() < t.radius + 1.0
}

/// A plant that leans out of the way, and is lower where it would hide her from the player.
fn parted(r: &Reed, lean: Vec3, hides: f32) -> Mat4 {
    let tall = (1.0 - 0.25 * lean.length()) * (1.0 - 0.36 * hides);
    let mut xf = r.xf;
    xf.y_axis = (xf.y_axis.truncate() * tall + lean).extend(0.0);
    xf
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::physics::Physics;

    const DT: f32 = 1.0 / 60.0;

    fn world() -> (World, Physics) {
        let mut ph = Physics::new();
        (World::from_level(crate::world::level::build(Default::default()), &mut ph), ph)
    }

    #[test]
    fn the_grass_closes_behind_her_without_a_jerk() {
        for speed in [1.6, 3.0, 5.2] {
            let (mut w, mut ph) = world();
            let t = w.level.thickets[0].1.clone();
            let mut pos = t.center - Vec3::X * (t.radius + 2.0);
            let mut last = vec![Vec3::ZERO; t.reeds.len()];
            let (mut open, mut jerk) = (0.0f32, 0.0f32);
            for _ in 0..((12.0 / speed + 4.0) / DT) as u32 {
                pos.x += speed * DT;
                w.guest = Presence { pos, vel: Vec3::X * speed, crouching: false };
                w.update(DT, &mut ph, pos, 0, &mut vec![]);
                let Some(bent) = w.cover.bent.first().filter(|b| !b.is_empty()) else { continue };
                for ((r, now), before) in t.reeds.iter().zip(bent).zip(&mut last) {
                    if (r.foot() - pos).with_y(0.0).length() > 1.0 {
                        jerk = jerk.max((*now - *before).length());
                    }
                    open = open.max(now.length());
                    *before = *now;
                }
            }
            assert!(open > 0.2 && jerk < 0.02, "at {speed} m/s it opens {open} m and jumps {jerk} m");
            assert!(w.cover.bent[0].is_empty(), "stands straight again");
        }
    }

    #[test]
    fn whoever_rustles_opens_the_grass_too() {
        let (mut w, mut ph) = world();
        let t = w.level.thickets[4].1.clone();
        let bent = |w: &World| w.cover.bent[4].iter().map(|b| b.length()).fold(0.0, f32::max);
        for _ in 0..30 {
            w.hear(&[Event::Sfx(Sfx::Rustle, t.center + Vec3::Y * 0.6)]);
            w.update(DT, &mut ph, Vec3::ZERO, 0, &mut vec![]);
        }
        assert!(bent(&w) > 0.2 && w.cover.others.len() == 1);
        (0..300).for_each(|_| w.update(DT, &mut ph, Vec3::ZERO, 0, &mut vec![]));
        assert_eq!(bent(&w), 0.0);
    }

    #[test]
    fn hidden_means_grass_on_every_side() {
        let (mut w, _) = world();
        let thickets = &w.level.thickets;
        let feet: Vec<Vec3> = thickets.iter().flat_map(|(_, t)| &t.reeds).map(Reed::foot).collect();
        for (_, t) in thickets {
            let (mut best, mut hidden, mut exposed) = (0.0f32, 0, 0);
            for (i, j) in (-9..=9).flat_map(|i| (-9..=9).map(move |j| (i, j))) {
                let pos = t.center + vec3(i as f32, 0.0, j as f32) * 0.3;
                w.cover = Default::default();
                (0..30).for_each(|_| w.cover.update(DT, &Presence { pos, vel: Vec3::ZERO, crouching: true }, thickets, &mut vec![]));
                best = best.max(w.cover.value);
                if w.cover.value < 0.5 {
                    continue;
                }
                let open = |a: f32| {
                    let near = |d: Vec3| (0.15..1.2).contains(&d.length()) && d.normalize().dot(yaw_dir(a)) > 0.7;
                    !feet.iter().any(|f| near((*f - pos).with_y(0.0)))
                };
                hidden += 1;
                exposed += (0..8).any(|k| open(k as f32 * std::f32::consts::FRAC_PI_4)) as i32;
            }
            assert!(best > 0.9 && hidden >= 9, "the patch at {} has {hidden} places to hide, the best {best}", t.center);
            assert!(exposed * 20 <= hidden, "{exposed} of {hidden} places at {} are open to one side", t.center);
        }
    }
}
